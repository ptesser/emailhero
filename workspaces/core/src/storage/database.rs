use std::{fs, io, path::Path, path::PathBuf, time::Duration};

use rusqlite::{Connection, ErrorCode, Transaction, TransactionBehavior};
use rusqlite_migration::{Error as MigrationError, MigrationDefinitionError, Migrations};
use thiserror::Error;

use super::StorageLayout;
use super::migrations::{CACHE_MIGRATIONS, EMBEDDINGS_MIGRATIONS, WORKSPACE_MIGRATIONS};

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("{0} was written by a newer version of the app")]
    NewerVersion(PathBuf),
    #[error("{0} is damaged")]
    Damaged(PathBuf),
    #[error("{0} is not a valid UTF-8 path")]
    InvalidPath(PathBuf),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Migration(MigrationError),
}

/// `workspace.db` as `main`, with `cache.db` attached as `cache` and `embeddings.db` as `vectors`.
#[derive(Debug)]
pub struct Database {
    connection: Connection,
}

impl Database {
    /// Creates or migrates the files. A cache or an index that cannot be used is rebuilt empty; the
    /// workspace holds the only copy of the user's data, so there the error is returned and the file
    /// kept.
    pub fn open(layout: &StorageLayout) -> Result<Self, StorageError> {
        for file in [
            &layout.workspace_db,
            &layout.cache_db,
            &layout.embeddings_db,
        ] {
            if let Some(folder) = file.parent() {
                create_private_dir(folder)?;
            }
        }
        migrate_rebuildable(&layout.cache_db, &CACHE_MIGRATIONS)?;
        migrate_rebuildable(&layout.embeddings_db, &EMBEDDINGS_MIGRATIONS)?;
        open_migrated(&layout.workspace_db, &WORKSPACE_MIGRATIONS)?;
        Self::connect(layout)
    }

    /// Another connection to files that `open` prepared, for work on another thread.
    pub fn connect(layout: &StorageLayout) -> Result<Self, StorageError> {
        let connection = connect(&layout.workspace_db)?;
        for (file, name) in [
            (&layout.cache_db, "cache"),
            (&layout.embeddings_db, "vectors"),
        ] {
            let path = file
                .to_str()
                .ok_or_else(|| StorageError::InvalidPath(file.clone()))?;
            connection.execute(&format!("ATTACH DATABASE ?1 AS {name}"), [path])?;
        }
        Ok(Self { connection })
    }

    #[cfg(test)]
    pub fn open_in(dir: &tempfile::TempDir) -> Self {
        Self::open(&StorageLayout::from_app_data_dir(dir.path())).unwrap()
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    /// Takes the write lock at once: one taken halfway fails when another thread is writing.
    pub fn write(&mut self) -> rusqlite::Result<Transaction<'_>> {
        self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
    }
}

fn migrate_rebuildable(path: &Path, migrations: &Migrations) -> Result<(), StorageError> {
    match open_migrated(path, migrations) {
        Err(StorageError::NewerVersion(_) | StorageError::Damaged(_)) => {
            remove_database(path)?;
            open_migrated(path, migrations).map(drop)
        }
        result => result.map(drop),
    }
}

fn open_migrated(path: &Path, migrations: &Migrations) -> Result<Connection, StorageError> {
    let migrate = || -> Result<Connection, MigrationError> {
        let mut connection = connect(path)?;
        migrations.to_latest(&mut connection)?;
        Ok(connection)
    };
    migrate().map_err(|error| classify(path, error))
}

fn connect(path: &Path) -> rusqlite::Result<Connection> {
    let connection = Connection::open(path)?;
    connection.busy_timeout(Duration::from_secs(10))?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "foreign_keys", true)?;
    Ok(connection)
}

fn classify(path: &Path, error: MigrationError) -> StorageError {
    let sqlite = match error {
        MigrationError::MigrationDefinition(MigrationDefinitionError::DatabaseTooFarAhead) => {
            return StorageError::NewerVersion(path.to_path_buf());
        }
        MigrationError::RusqliteError { err, .. } => err,
        other => return StorageError::Migration(other),
    };
    match sqlite.sqlite_error_code() {
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => {
            StorageError::Damaged(path.to_path_buf())
        }
        _ => StorageError::Sqlite(sqlite),
    }
}

/// SQLite keeps the latest writes beside the file, and would replay them into a new one.
fn remove_database(path: &Path) -> io::Result<()> {
    for suffix in ["", "-wal", "-shm"] {
        let mut file = path.as_os_str().to_owned();
        file.push(suffix);
        match fs::remove_file(file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(())
}

fn create_private_dir(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn layout() -> (TempDir, StorageLayout) {
        let dir = tempfile::tempdir().unwrap();
        let layout = StorageLayout::from_app_data_dir(dir.path().join("data"));
        (dir, layout)
    }

    fn count(database: &Database, query: &str) -> i64 {
        let connection = database.connection();
        connection.query_row(query, [], |row| row.get(0)).unwrap()
    }

    fn add_account_with_note(database: &Database) {
        database
            .connection()
            .execute_batch(
                "INSERT INTO accounts (id, provider, fingerprint, email, created_at)
                 VALUES (1, 'gmail', 'acct-1', 'ada@example.com', 0);
                 INSERT INTO message_refs VALUES (1, 1, 'msg-1', '<a@example.com>');
                 INSERT INTO notes VALUES (1, 1, 'call back', 0, 0);",
            )
            .unwrap();
    }

    fn add_cached_message(database: &Database) {
        database
            .connection()
            .execute_batch(
                "INSERT INTO cache.accounts VALUES (7, 'gmail', 'acct-1');
                 INSERT INTO cache.messages (id, account_id, remote_message_id, subject, sent_at)
                 VALUES (3, 7, 'msg-1', 'Perché è urgente', 0);",
            )
            .unwrap();
    }

    fn add_vector(database: &Database) {
        database
            .connection()
            .execute(
                "INSERT INTO vectors.vectors (provider, fingerprint, remote_message_id, model, vector)
                 VALUES ('gmail', 'acct-1', 'msg-1', 'bge-m3', x'0000803f')",
                [],
            )
            .unwrap();
    }

    fn search(database: &Database, words: &str) -> i64 {
        database
            .connection()
            .query_row(
                "SELECT count(*) FROM cache.messages_fts WHERE messages_fts MATCH ?1",
                [words],
                |row| row.get(0),
            )
            .unwrap()
    }

    #[test]
    fn keeps_the_data_when_opened_again() {
        let (_dir, layout) = layout();
        let database = Database::open(&layout).unwrap();
        add_account_with_note(&database);
        add_cached_message(&database);
        drop(database);

        let database = Database::open(&layout).unwrap();
        assert_eq!(count(&database, "SELECT count(*) FROM notes"), 1);
        assert_eq!(count(&database, "SELECT count(*) FROM cache.messages"), 1);
    }

    #[test]
    fn joins_notes_and_cached_messages_by_stable_key() {
        let (_dir, layout) = layout();
        let database = Database::open(&layout).unwrap();
        add_account_with_note(&database);
        add_cached_message(&database);

        let joined = count(
            &database,
            "SELECT count(*) FROM notes n
             JOIN message_refs r ON r.id = n.message_ref_id
             JOIN accounts a ON a.id = r.account_id
             JOIN cache.accounts ca ON ca.provider = a.provider AND ca.fingerprint = a.fingerprint
             JOIN cache.messages m
               ON m.account_id = ca.id AND m.remote_message_id = r.remote_message_id",
        );
        assert_eq!(joined, 1);
    }

    #[test]
    fn search_ignores_accents_and_follows_changes() {
        let (_dir, layout) = layout();
        let database = Database::open(&layout).unwrap();
        add_cached_message(&database);
        assert_eq!(search(&database, "perche"), 1);

        let connection = database.connection();
        connection
            .execute("UPDATE cache.messages SET subject = 'Fattura'", [])
            .unwrap();
        assert_eq!(search(&database, "perche"), 0);
        assert_eq!(search(&database, "fattura"), 1);

        // the whole account, as the cascade has to reach the index too
        connection
            .execute("DELETE FROM cache.accounts", [])
            .unwrap();
        assert_eq!(search(&database, "fattura"), 0);
    }

    #[test]
    fn refuses_to_delete_an_account_with_notes() {
        let (_dir, layout) = layout();
        let database = Database::open(&layout).unwrap();
        add_account_with_note(&database);

        let deleted = database.connection().execute("DELETE FROM accounts", []);

        assert!(deleted.is_err());
        assert_eq!(count(&database, "SELECT count(*) FROM notes"), 1);
    }

    #[test]
    fn rebuilds_a_damaged_or_newer_cache_without_touching_the_workspace() {
        let damage: fn(&Path) = |path| fs::write(path, "not a database".repeat(100)).unwrap();
        let newer: fn(&Path) = |path| {
            let connection = Connection::open(path).unwrap();
            connection.pragma_update(None, "user_version", 999).unwrap();
        };
        for spoil in [damage, newer] {
            let (_dir, layout) = layout();
            let database = Database::open(&layout).unwrap();
            add_account_with_note(&database);
            add_cached_message(&database);
            add_vector(&database);
            drop(database);
            spoil(&layout.cache_db);

            let database = Database::open(&layout).unwrap();
            assert_eq!(count(&database, "SELECT count(*) FROM cache.messages"), 0);
            assert_eq!(count(&database, "SELECT count(*) FROM notes"), 1);
            assert_eq!(count(&database, "SELECT count(*) FROM vectors.vectors"), 1);
        }
    }

    #[test]
    fn rebuilds_a_damaged_index_and_keeps_the_rest() {
        let (_dir, layout) = layout();
        let database = Database::open(&layout).unwrap();
        add_account_with_note(&database);
        add_cached_message(&database);
        add_vector(&database);
        drop(database);
        fs::write(&layout.embeddings_db, "not a database".repeat(100)).unwrap();

        let database = Database::open(&layout).unwrap();
        assert_eq!(count(&database, "SELECT count(*) FROM vectors.vectors"), 0);
        assert_eq!(count(&database, "SELECT count(*) FROM cache.messages"), 1);
        assert_eq!(count(&database, "SELECT count(*) FROM notes"), 1);
    }

    #[test]
    fn refuses_a_newer_workspace_and_keeps_it() {
        let (_dir, layout) = layout();
        let database = Database::open(&layout).unwrap();
        add_account_with_note(&database);
        database
            .connection()
            .pragma_update(None, "user_version", 999)
            .unwrap();
        drop(database);

        let error = Database::open(&layout).unwrap_err();

        assert!(matches!(error, StorageError::NewerVersion(_)), "{error:?}");
        let connection = Connection::open(&layout.workspace_db).unwrap();
        let notes: i64 = connection
            .query_row("SELECT count(*) FROM notes", [], |row| row.get(0))
            .unwrap();
        assert_eq!(notes, 1);
    }

    #[test]
    fn refuses_a_damaged_workspace_and_keeps_it() {
        let (_dir, layout) = layout();
        let content = "not a database".repeat(100);
        fs::create_dir_all(layout.workspace_db.parent().unwrap()).unwrap();
        fs::write(&layout.workspace_db, &content).unwrap();

        let error = Database::open(&layout).unwrap_err();

        assert!(matches!(error, StorageError::Damaged(_)), "{error:?}");
        assert_eq!(fs::read_to_string(&layout.workspace_db).unwrap(), content);
    }

    #[cfg(unix)]
    #[test]
    fn creates_a_folder_only_the_user_can_open() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, layout) = layout();
        Database::open(&layout).unwrap();

        let folder = layout.workspace_db.parent().unwrap();
        let mode = fs::metadata(folder).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
}
