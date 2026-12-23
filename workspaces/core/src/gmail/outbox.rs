use std::sync::atomic::AtomicBool;

use rusqlite::OptionalExtension;

use super::{
    SyncError,
    api::{GmailClient, Pace},
    message::decode,
};
use crate::{
    accounts::{self, AccountError},
    auth::{AuthError, google::GoogleEndpoints},
    secrets::SecretStore,
    storage::Database,
};

/// What a sent message needs from the mailbox of one account.
pub struct Outbox<'a> {
    client: GmailClient<'a>,
    pub email: String,
}

/// The message answered or forwarded, as kept in `cache.db`.
pub struct Original {
    pub thread: Option<String>,
    pub rfc_message_id: Option<String>,
}

impl<'a> Outbox<'a> {
    /// The account must be connected with the right to change mail.
    pub fn open(
        database: &Database,
        secrets: &dyn SecretStore,
        endpoints: &'a GoogleEndpoints,
        account_id: i64,
        cancelled: &'a AtomicBool,
        pace: Pace,
    ) -> Result<Self, SyncError> {
        let (fingerprint, email, can_change_mail): (String, String, bool) = database
            .connection()
            .query_row(
                "SELECT fingerprint, email, can_change_mail FROM main.accounts
                 WHERE id = ?1 AND disconnected_at IS NULL",
                [account_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?
            .ok_or(AccountError::Unknown)?;
        if !can_change_mail {
            return Err(AuthError::MissingPermission.into());
        }
        let credentials =
            accounts::google_credentials(secrets, &fingerprint)?.ok_or(AuthError::Expired)?;
        Ok(Self {
            client: GmailClient::new(endpoints, credentials, pace, cancelled)?,
            email,
        })
    }

    /// The account's address with the name Gmail shows beside it, when one is set.
    pub fn sender(&mut self) -> Result<(String, String), SyncError> {
        let name = self.client.display_name(&self.email)?;
        Ok((name, self.email.clone()))
    }

    /// The content of the files of a message with these names and sizes, in that order; None for
    /// one it no longer has.
    pub fn files_of(
        &mut self,
        message: &str,
        wanted: &[(&str, Option<u64>)],
    ) -> Result<Vec<Option<Vec<u8>>>, SyncError> {
        let files = self.client.message(message)?.files();
        wanted
            .iter()
            .map(|(name, size)| {
                let Some(file) = files.iter().find(|file| {
                    file.file_name == *name
                        && size.is_none_or(|size| u64::try_from(file.size_bytes) == Ok(size))
                }) else {
                    return Ok(None);
                };
                let data = match (&file.data, &file.attachment_id) {
                    (Some(data), _) => data.clone(),
                    (None, Some(id)) => self.client.attachment(message, id)?,
                    (None, None) => return Ok(None),
                };
                Ok(decode(&data))
            })
            .collect()
    }

    pub fn send(&mut self, raw: &[u8], thread: Option<&str>) -> Result<(), SyncError> {
        self.client.send(raw, thread)
    }
}

/// The message of an account with this Gmail id, when the cache has it.
pub fn original(
    database: &Database,
    account_id: i64,
    remote_message_id: &str,
) -> Result<Option<Original>, SyncError> {
    Ok(database
        .connection()
        .query_row(
            "SELECT m.remote_thread_id, m.rfc_message_id FROM cache.messages m
             JOIN cache.accounts c ON c.id = m.account_id
             JOIN main.accounts a ON a.fingerprint = c.fingerprint
             WHERE a.id = ?1 AND m.remote_message_id = ?2",
            rusqlite::params![account_id, remote_message_id],
            |row| {
                Ok(Original {
                    thread: row.get(0)?,
                    rfc_message_id: row.get(1)?,
                })
            },
        )
        .optional()?)
}
