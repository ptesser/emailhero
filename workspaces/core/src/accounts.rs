use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{OptionalExtension, Row, params};
use serde::Serialize;
use thiserror::Error;

use crate::{
    auth::google::{Authorization, GoogleClient, GoogleCredentials},
    provider::MailProviderKind,
    secrets::{SecretError, SecretStore},
    storage::Database,
};

const GOOGLE_CLIENT: &str = "google-client";

#[derive(Debug, Error)]
pub enum AccountError {
    #[error("the account does not exist")]
    Unknown,
    #[error(transparent)]
    Secrets(#[from] SecretError),
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
    #[error("a stored secret is not readable: {0}")]
    Format(#[from] serde_json::Error),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: i64,
    pub provider: String,
    pub email: String,
    /// False for an account that was removed while its tags and notes were kept.
    pub connected: bool,
    /// False for an account connected when the app only asked to read the mail.
    pub can_change_mail: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalData {
    Keep,
    Erase,
}

pub fn google_client(secrets: &dyn SecretStore) -> Result<Option<GoogleClient>, AccountError> {
    let stored = secrets.get(GOOGLE_CLIENT)?;
    Ok(stored
        .map(|client| serde_json::from_str(&client))
        .transpose()?)
}

pub fn set_google_client(
    secrets: &dyn SecretStore,
    client: &GoogleClient,
) -> Result<(), AccountError> {
    Ok(secrets.set(GOOGLE_CLIENT, &serde_json::to_string(client)?)?)
}

pub(crate) fn google_credentials(
    secrets: &dyn SecretStore,
    fingerprint: &str,
) -> Result<Option<GoogleCredentials>, AccountError> {
    let stored = secrets.get(&credentials_name(fingerprint))?;
    Ok(stored
        .map(|credentials| serde_json::from_str(&credentials))
        .transpose()?)
}

pub fn list(database: &Database) -> Result<Vec<Account>, AccountError> {
    let mut query = database.connection().prepare(
        "SELECT id, provider, email, disconnected_at IS NULL, can_change_mail FROM accounts
         ORDER BY email COLLATE NOCASE, provider",
    )?;
    let accounts = query
        .query_map([], read_account)?
        .collect::<Result<_, _>>()?;
    Ok(accounts)
}

/// Saves a signed-in account. One that was connected before finds its tags and notes again.
pub fn connect_google(
    database: &Database,
    secrets: &dyn SecretStore,
    authorization: &Authorization,
) -> Result<Account, AccountError> {
    let provider = MailProviderKind::Gmail;
    let fingerprint = provider.account_fingerprint(&authorization.email);
    secrets.set(
        &credentials_name(&fingerprint),
        &serde_json::to_string(&authorization.credentials)?,
    )?;
    Ok(database.connection().query_row(
        "INSERT INTO accounts (provider, fingerprint, email, created_at, can_change_mail)
         VALUES (?1, ?2, ?3, ?4, 1)
         ON CONFLICT (provider, fingerprint)
         DO UPDATE SET email = excluded.email, disconnected_at = NULL, can_change_mail = 1
         RETURNING id, provider, email, disconnected_at IS NULL, can_change_mail",
        params![provider.as_str(), fingerprint, authorization.email, now()],
        read_account,
    )?)
}

/// Forgets the access and the downloaded mail. Tags and notes stay unless asked otherwise.
pub fn remove(
    database: &mut Database,
    secrets: &dyn SecretStore,
    id: i64,
    local_data: LocalData,
) -> Result<(), AccountError> {
    let (provider, fingerprint): (String, String) = database
        .connection()
        .query_row(
            "SELECT provider, fingerprint FROM accounts WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or(AccountError::Unknown)?;
    secrets.delete(&credentials_name(&fingerprint))?;

    let transaction = database.write()?;
    for table in ["cache.accounts", "vectors.vectors"] {
        transaction.execute(
            &format!("DELETE FROM {table} WHERE provider = ?1 AND fingerprint = ?2"),
            [&provider, &fingerprint],
        )?;
    }
    if local_data == LocalData::Erase {
        for table in ["notes", "message_tags"] {
            transaction.execute(
                &format!(
                    "DELETE FROM {table} WHERE message_ref_id IN
                     (SELECT id FROM message_refs WHERE account_id = ?1)"
                ),
                [id],
            )?;
        }
    }
    transaction.execute(
        "DELETE FROM message_refs WHERE account_id = ?1
         AND id NOT IN (SELECT message_ref_id FROM notes)
         AND id NOT IN (SELECT message_ref_id FROM message_tags)",
        [id],
    )?;
    let kept = transaction.execute(
        "UPDATE accounts SET disconnected_at = ?2
         WHERE id = ?1 AND EXISTS (SELECT 1 FROM message_refs WHERE account_id = ?1)",
        [id, now()],
    )?;
    if kept == 0 {
        transaction.execute("DELETE FROM accounts WHERE id = ?1", [id])?;
    }
    transaction.commit()?;
    Ok(())
}

fn read_account(row: &Row) -> rusqlite::Result<Account> {
    Ok(Account {
        id: row.get(0)?,
        provider: row.get(1)?,
        email: row.get(2)?,
        connected: row.get(3)?,
        can_change_mail: row.get(4)?,
    })
}

fn credentials_name(fingerprint: &str) -> String {
    format!("account-{fingerprint}")
}

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::testing::MemorySecrets;
    use tempfile::TempDir;

    struct Fixture {
        _dir: TempDir,
        database: Database,
        secrets: MemorySecrets,
    }

    impl Fixture {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            Self {
                database: Database::open_in(&dir),
                secrets: MemorySecrets::default(),
                _dir: dir,
            }
        }

        fn connect(&self, email: &str) -> Account {
            let authorization = Authorization {
                email: email.into(),
                credentials: GoogleCredentials {
                    client: GoogleClient {
                        client_id: "client-1".into(),
                        client_secret: None,
                    },
                    refresh_token: "rt".into(),
                },
            };
            connect_google(&self.database, &self.secrets, &authorization).unwrap()
        }

        fn add_note(&self, account: &Account) {
            let connection = self.database.connection();
            connection
                .execute(
                    "INSERT INTO message_refs (account_id, remote_message_id) VALUES (?1, 'm1')",
                    [account.id],
                )
                .unwrap();
            connection
                .execute(
                    "INSERT INTO notes (message_ref_id, body, created_at, updated_at)
                     VALUES (last_insert_rowid(), 'call back', 0, 0)",
                    [],
                )
                .unwrap();
        }

        fn cache(&self, account: &Account) {
            self.database
                .connection()
                .execute(
                    "INSERT INTO cache.accounts (provider, fingerprint)
                     SELECT provider, fingerprint FROM accounts WHERE id = ?1",
                    [account.id],
                )
                .unwrap();
            self.database
                .connection()
                .execute(
                    "INSERT INTO vectors.vectors
                         (provider, fingerprint, remote_message_id, model, vector)
                     SELECT provider, fingerprint, 'm1', 'bge-m3', x'' FROM accounts WHERE id = ?1",
                    [account.id],
                )
                .unwrap();
        }

        fn remove(&mut self, account: &Account, local_data: LocalData) {
            remove(&mut self.database, &self.secrets, account.id, local_data).unwrap();
        }

        fn count(&self, table: &str) -> i64 {
            self.database
                .connection()
                .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                    row.get(0)
                })
                .unwrap()
        }
    }

    #[test]
    fn connects_several_accounts_and_each_only_once() {
        let fixture = Fixture::new();
        let ada = fixture.connect("ada@example.com");
        fixture.connect("bob@example.com");
        assert_eq!(fixture.connect("Ada@example.com").id, ada.id);

        let emails: Vec<_> = list(&fixture.database)
            .unwrap()
            .into_iter()
            .map(|account| account.email)
            .collect();
        assert_eq!(emails, ["Ada@example.com", "bob@example.com"]);
        assert_eq!(fixture.secrets.0.borrow().len(), 2);
    }

    #[test]
    fn lets_an_account_connected_to_read_only_change_the_mail_once_connected_again() {
        let fixture = Fixture::new();
        let ada = fixture.connect("ada@example.com");
        assert!(ada.can_change_mail);
        fixture
            .database
            .connection()
            .execute("UPDATE accounts SET can_change_mail = 0", [])
            .unwrap();
        assert!(!list(&fixture.database).unwrap()[0].can_change_mail);

        assert!(fixture.connect("ada@example.com").can_change_mail);
    }

    #[test]
    fn keeps_the_notes_of_a_removed_account_and_finds_them_again() {
        let mut fixture = Fixture::new();
        let ada = fixture.connect("ada@example.com");
        fixture.add_note(&ada);
        fixture.cache(&ada);

        fixture.remove(&ada, LocalData::Keep);

        let removed = &list(&fixture.database).unwrap()[0];
        assert!(!removed.connected);
        assert_eq!(fixture.count("notes"), 1);
        assert_eq!(fixture.count("cache.accounts"), 0);
        assert_eq!(fixture.count("vectors.vectors"), 0);
        assert!(fixture.secrets.0.borrow().is_empty());

        let again = fixture.connect("ada@example.com");
        assert_eq!((again.id, again.connected), (ada.id, true));
        assert_eq!(fixture.count("notes"), 1);
    }

    #[test]
    fn forgets_a_removed_account_that_has_nothing_to_keep() {
        let mut fixture = Fixture::new();
        let ada = fixture.connect("ada@example.com");
        fixture.remove(&ada, LocalData::Keep);
        assert_eq!(list(&fixture.database).unwrap(), []);
    }

    #[test]
    fn erases_one_account_and_leaves_the_others() {
        let mut fixture = Fixture::new();
        let ada = fixture.connect("ada@example.com");
        let bob = fixture.connect("bob@example.com");
        fixture.add_note(&ada);
        fixture.add_note(&bob);

        fixture.remove(&ada, LocalData::Erase);

        assert_eq!(list(&fixture.database).unwrap(), [bob]);
        assert_eq!(fixture.count("notes"), 1);
        assert_eq!(fixture.secrets.0.borrow().len(), 1);
    }

    #[test]
    fn remembers_the_google_client() {
        let secrets = MemorySecrets::default();
        assert!(google_client(&secrets).unwrap().is_none());
        let client = GoogleClient {
            client_id: "client-1".into(),
            client_secret: Some("secret-1".into()),
        };
        set_google_client(&secrets, &client).unwrap();
        assert!(google_client(&secrets).unwrap() == Some(client));
    }
}
