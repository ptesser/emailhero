use std::{collections::HashSet, sync::atomic::AtomicBool};

use rusqlite::{OptionalExtension, params};

use super::{
    SyncError,
    api::{GmailClient, HistoryRecord, Pace},
    message::Message,
    read_state,
    store::{self, Listing},
    trash,
};
use crate::{
    accounts::{self, AccountError},
    auth::{AuthError, google::GoogleEndpoints},
    secrets::SecretStore,
    storage::Database,
};

const YEAR: i64 = 365 * 24 * 60 * 60 * 1000;
// Between a batch and the next, a long first sync looks for new mail.
const BATCH: usize = 100;
/// The most messages Gmail changes in one call.
const CHANGES_AT_ONCE: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extension {
    OneYear,
    Everything,
}

/// Moves back the date from which the user wants the mail; the next sync downloads the rest.
pub fn extend(database: &Database, account_id: i64, by: Extension) -> Result<(), SyncError> {
    let first = accounts::now() - YEAR;
    database.connection().execute(
        "UPDATE main.accounts SET sync_since = ?2 * max(coalesce(sync_since, ?3) - ?4, 0)
         WHERE id = ?1",
        params![account_id, by == Extension::OneYear, first, YEAR],
    )?;
    Ok(())
}

/// Brings `cache.db` up to date with the mailbox of an account, newest messages first. The first
/// time it goes back one year. It can stop at any moment: the next call goes on from there.
pub fn sync_account(
    database: &mut Database,
    secrets: &dyn SecretStore,
    endpoints: &GoogleEndpoints,
    account_id: i64,
    cancelled: &AtomicBool,
) -> Result<(), SyncError> {
    sync_at_pace(
        database,
        secrets,
        endpoints,
        account_id,
        cancelled,
        Pace::default(),
    )
}

fn sync_at_pace(
    database: &mut Database,
    secrets: &dyn SecretStore,
    endpoints: &GoogleEndpoints,
    account_id: i64,
    cancelled: &AtomicBool,
    pace: Pace,
) -> Result<(), SyncError> {
    let (fingerprint, since, can_change_mail) = open_account(database, account_id)?;
    let credentials =
        accounts::google_credentials(secrets, &fingerprint)?.ok_or(AuthError::Expired)?;
    let account = cache_account(database, &fingerprint)?;
    let mut mailbox = Mailbox {
        client: GmailClient::new(endpoints, credentials, pace, cancelled)?,
        database,
        account,
        account_id,
        since,
        can_change_mail,
    };
    mailbox.update_labels()?;
    // Gmail's changes first, so that those made after the app's win
    loop {
        mailbox.update_listing()?;
        mailbox.send_changes()?;
        let done = mailbox.download(BATCH)?;
        read_state::keep_changes(mailbox.database.connection(), account)?;
        if done {
            break;
        }
    }
    // what the user marked during the last batch; Gmail's changes since are seconds old
    mailbox.send_changes()?;
    store::set_synced(mailbox.database.connection(), account, accounts::now())?;
    Ok(())
}

fn open_account(database: &Database, account_id: i64) -> Result<(String, i64, bool), SyncError> {
    let account = database
        .connection()
        .query_row(
            "UPDATE main.accounts SET sync_since = coalesce(sync_since, ?2)
             WHERE id = ?1 AND disconnected_at IS NULL
             RETURNING fingerprint, sync_since, can_change_mail",
            [account_id, accounts::now() - YEAR],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    Ok(account.ok_or(AccountError::Unknown)?)
}

fn cache_account(database: &Database, fingerprint: &str) -> Result<i64, SyncError> {
    Ok(database.connection().query_row(
        "INSERT INTO cache.accounts (provider, fingerprint) VALUES ('gmail', ?1)
         ON CONFLICT (provider, fingerprint) DO UPDATE SET provider = excluded.provider
         RETURNING id",
        [fingerprint],
        |row| row.get(0),
    )?)
}

struct Mailbox<'a> {
    client: GmailClient<'a>,
    database: &'a mut Database,
    /// In `cache.db`.
    account: i64,
    /// In `workspace.db`.
    account_id: i64,
    since: i64,
    can_change_mail: bool,
}

impl Mailbox<'_> {
    fn update_labels(&mut self) -> Result<(), SyncError> {
        let labels = self.client.labels()?;
        let transaction = self.database.write()?;
        store::replace_labels(&transaction, self.account, &labels)?;
        Ok(transaction.commit()?)
    }

    /// Sends to Gmail what the user changed here: read or unread, and the trash.
    fn send_changes(&mut self) -> Result<(), SyncError> {
        if !self.can_change_mail {
            return Ok(());
        }
        match self.send_read_state().and_then(|()| self.send_trash()) {
            // the access was given to read only: the changes wait for a new one
            Err(SyncError::Auth(AuthError::MissingPermission)) => {
                self.database.connection().execute(
                    "UPDATE main.accounts SET can_change_mail = 0 WHERE id = ?1",
                    [self.account_id],
                )?;
                self.can_change_mail = false;
                Ok(())
            }
            sent => sent,
        }
    }

    fn send_read_state(&mut self) -> Result<(), SyncError> {
        let changes = read_state::changes(self.database.connection(), self.account)?;
        for (unread, ids) in [false, true].into_iter().zip(changes) {
            let (add, remove): (&[&str], &[&str]) = if unread {
                (&["UNREAD"], &[])
            } else {
                (&[], &["UNREAD"])
            };
            for chunk in ids.chunks(CHANGES_AT_ONCE) {
                self.client.change_labels(chunk, add, remove)?;
                read_state::sent(self.database.connection(), self.account, chunk, unread)?;
            }
        }
        Ok(())
    }

    fn send_trash(&mut self) -> Result<(), SyncError> {
        let changes = trash::changes(self.database.connection(), self.account)?;
        for (trashed, ids) in [false, true].into_iter().zip(changes) {
            for id in ids {
                let connection = self.database.connection();
                match self.client.trash(&id, trashed) {
                    Ok(()) => trash::sent(connection, self.account, &id, trashed)?,
                    Err(SyncError::NotFound) if trashed => {
                        store::remove_message(connection, self.account, &id)?
                    }
                    Err(SyncError::NotFound) => trash::sent(connection, self.account, &id, false)?,
                    Err(error) => return Err(error),
                }
            }
        }
        Ok(())
    }

    /// Finds what to download, without downloading it.
    fn update_listing(&mut self) -> Result<(), SyncError> {
        let Some(listing) = store::listing(self.database.connection(), self.account)? else {
            return self.list_all();
        };
        match self.client.history(&listing.history_id) {
            Ok((records, history_id)) => self.apply(&records, history_id, listing.listed_since)?,
            Err(SyncError::NotFound) => return self.list_all(),
            Err(error) => return Err(error),
        }
        if self.since < listing.listed_since {
            self.list_before(listing.listed_since)?;
        }
        Ok(())
    }

    /// Compares the whole period with the mailbox: at the first sync, or after so long that Gmail
    /// no longer knows what changed.
    fn list_all(&mut self) -> Result<(), SyncError> {
        // read before the list: what changes meanwhile is found again by the next history call
        let history_id = self.client.history_id()?;
        let found = self.client.search(&after(self.since))?;

        let transaction = self.database.write()?;
        let still_there: HashSet<_> = found.iter().collect();
        for stored in store::stored_since(&transaction, self.account, self.since)? {
            if !still_there.contains(&stored) {
                store::remove_message(&transaction, self.account, &stored)?;
            }
        }
        for id in &found {
            store::enqueue(&transaction, self.account, id, false)?;
        }
        let listing = Listing {
            history_id,
            listed_since: self.since,
        };
        store::set_listing(&transaction, self.account, &listing)?;
        Ok(transaction.commit()?)
    }

    fn list_before(&mut self, listed_since: i64) -> Result<(), SyncError> {
        let query = format!("{} before:{}", after(self.since), listed_since / 1000 + 1);
        let found = self.client.search(query.trim())?;

        let transaction = self.database.write()?;
        for id in &found {
            if !store::is_stored(&transaction, self.account, id)? {
                store::enqueue(&transaction, self.account, id, false)?;
            }
        }
        if let Some(listing) = store::listing(&transaction, self.account)? {
            let listing = Listing {
                listed_since: self.since,
                ..listing
            };
            store::set_listing(&transaction, self.account, &listing)?;
        }
        Ok(transaction.commit()?)
    }

    fn apply(
        &mut self,
        records: &[HistoryRecord],
        history_id: String,
        listed_since: i64,
    ) -> Result<(), SyncError> {
        let account = self.account;
        let transaction = self.database.write()?;
        for record in records {
            for (changes, unread) in [
                (&record.labels_added, true),
                (&record.labels_removed, false),
            ] {
                for change in changes
                    .iter()
                    .filter(|c| c.label_ids.iter().any(|l| l == "UNREAD"))
                {
                    read_state::changed_on_gmail(
                        &transaction,
                        account,
                        &change.message.id,
                        unread,
                    )?;
                }
            }
            for added in &record.messages_added {
                if !store::is_stored(&transaction, account, &added.message.id)? {
                    store::enqueue(&transaction, account, &added.message.id, true)?;
                }
            }
            for change in &record.labels_added {
                let id = &change.message.id;
                if is_discarded(&change.label_ids) {
                    store::remove_message(&transaction, account, id)?;
                } else {
                    store::add_message_labels(&transaction, account, id, &change.label_ids)?;
                }
            }
            for change in &record.labels_removed {
                let id = &change.message.id;
                if is_discarded(&change.label_ids) {
                    store::enqueue(&transaction, account, id, true)?;
                } else {
                    store::remove_message_labels(&transaction, account, id, &change.label_ids)?;
                }
            }
            for deleted in &record.messages_deleted {
                store::remove_message(&transaction, account, &deleted.message.id)?;
            }
        }
        read_state::keep_changes(&transaction, account)?;
        read_state::forget_sent(&transaction, account)?;
        let listing = Listing {
            history_id,
            listed_since,
        };
        store::set_listing(&transaction, account, &listing)?;
        Ok(transaction.commit()?)
    }

    /// Returns whether nothing is left to download.
    fn download(&mut self, limit: usize) -> Result<bool, SyncError> {
        for _ in 0..limit {
            let connection = self.database.connection();
            let Some(pending) = store::next_pending(connection, self.account)? else {
                return Ok(true);
            };
            let id = &pending.remote_message_id;
            let content = if pending.labels_only {
                self.client.message_labels(id).map(Content::Labels)
            } else {
                self.client
                    .message(id)
                    .map(|message| Content::Message(Box::new(message.into())))
            };
            let transaction = self.database.write()?;
            match content {
                Ok(content) if is_discarded(content.labels()) => {
                    store::remove_message(&transaction, self.account, id)?;
                }
                Ok(Content::Labels(labels)) => {
                    store::set_message_labels(&transaction, self.account, id, &labels)?;
                }
                Ok(Content::Message(message)) => {
                    store::insert_message(&transaction, self.account, &message)?;
                }
                // deleted after it was listed
                Err(SyncError::NotFound) => {
                    store::remove_message(&transaction, self.account, id)?;
                }
                Err(error) => return Err(error),
            }
            store::remove_pending(&transaction, pending.id)?;
            transaction.commit()?;
        }
        Ok(store::next_pending(self.database.connection(), self.account)?.is_none())
    }
}

enum Content {
    Labels(Vec<String>),
    Message(Box<Message>),
}

impl Content {
    fn labels(&self) -> &[String] {
        match self {
            Self::Labels(labels) => labels,
            Self::Message(message) => &message.label_ids,
        }
    }
}

fn after(since: i64) -> String {
    match since {
        0 => String::new(),
        _ => format!("after:{}", since / 1000),
    }
}

/// Spam and trash are not copied.
fn is_discarded(labels: &[String]) -> bool {
    labels
        .iter()
        .any(|label| label == "SPAM" || label == "TRASH")
}

#[cfg(test)]
#[path = "sync_tests.rs"]
mod tests;
