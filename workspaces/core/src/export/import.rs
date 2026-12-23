//! Merges an archive into this computer. The preview runs the same merge and rolls it back, so
//! what it counts is what the import does.

use std::{
    fs,
    path::{Path, PathBuf},
};

use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};

use super::{
    ExportError, Section,
    archive::ArchiveReader,
    records::{
        AccountKey, AccountRecord, Annotations, MessageRecord, NoteRecord, Settings, Signature,
        TagRecord,
    },
};
use crate::{accounts::now, storage::Database};

/// What happens to a tag or a note that is both here and in the file, but different.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MergeStrategy {
    /// The one changed last.
    #[default]
    KeepNewest,
    /// The one here.
    Skip,
    /// The one in the file.
    Overwrite,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportCounts {
    /// Tags and notes that are not here yet, on mail downloaded here.
    pub new: i64,
    /// Tags and notes here that the file has different.
    pub conflicting: i64,
    /// Tags and notes not here yet, on mail not downloaded here: they show once it is.
    pub orphaned: i64,
}

impl ImportCounts {
    fn add(&mut self, downloaded: bool) {
        if downloaded {
            self.new += 1;
        } else {
            self.orphaned += 1;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub app_version: String,
    /// Unix milliseconds.
    pub created_at: i64,
    pub sections: Vec<Section>,
    pub counts: ImportCounts,
    /// The addresses of the accounts the import adds, to connect again.
    pub new_accounts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOutcome {
    pub counts: ImportCounts,
    pub new_accounts: Vec<String>,
    /// The copy of the data as they were before the import.
    pub backup: PathBuf,
    /// The settings of the window from the file, when the import uses them.
    pub client_settings: Option<serde_json::Value>,
}

pub fn preview(database: &mut Database, file: &Path) -> Result<ImportPreview, ExportError> {
    let mut archive = ArchiveReader::open(file)?;
    let content = Content::read(&mut archive)?;
    let transaction = database.write()?;
    let merged = merge(&transaction, &content, MergeStrategy::KeepNewest)?;
    drop(transaction);
    let manifest = archive.manifest;
    Ok(ImportPreview {
        app_version: manifest.app_version,
        created_at: manifest.created_at,
        sections: manifest.sections,
        counts: merged.counts,
        new_accounts: merged.new_accounts,
    })
}

/// Copies the data as they are into `backups` first.
pub fn import(
    database: &mut Database,
    file: &Path,
    strategy: MergeStrategy,
    backups: &Path,
) -> Result<ImportOutcome, ExportError> {
    let content = Content::read(&mut ArchiveReader::open(file)?)?;
    let backup = back_up(database, backups)?;
    let transaction = database.write()?;
    let merged = merge(&transaction, &content, strategy)?;
    transaction.commit()?;
    Ok(ImportOutcome {
        counts: merged.counts,
        new_accounts: merged.new_accounts,
        backup,
        client_settings: merged.client_settings,
    })
}

/// A consistent copy of workspace.db, the only file the cache cannot download again.
fn back_up(database: &Database, backups: &Path) -> Result<PathBuf, ExportError> {
    fs::create_dir_all(backups)?;
    let backup = backups.join(format!("workspace-before-import-{}.db", now()));
    let path = backup
        .to_str()
        .ok_or_else(|| ExportError::Io(std::io::Error::other("the backup path is not UTF-8")))?;
    database
        .connection()
        .execute("VACUUM main INTO ?1", [path])?;
    Ok(backup)
}

struct Content {
    annotations: Annotations,
    settings: Option<Settings>,
    accounts: Vec<AccountRecord>,
}

impl Content {
    fn read(archive: &mut ArchiveReader) -> Result<Self, ExportError> {
        Ok(Self {
            annotations: archive
                .read(Section::Annotations)?
                .ok_or(ExportError::NotAnExport)?,
            settings: archive.read(Section::Settings)?,
            accounts: archive.read(Section::Accounts)?.unwrap_or_default(),
        })
    }
}

#[derive(Default)]
struct Merged {
    counts: ImportCounts,
    new_accounts: Vec<String>,
    client_settings: Option<serde_json::Value>,
}

fn merge(
    transaction: &Transaction,
    content: &Content,
    strategy: MergeStrategy,
) -> Result<Merged, ExportError> {
    let mut merged = Merged::default();
    for record in &content.accounts {
        let id = account(transaction, &record.account, record.sync_since, &mut merged)?;
        merge_signature(transaction, id, &record.signature, strategy)?;
    }
    for tag in &content.annotations.tags {
        merge_tag(transaction, tag, strategy, &mut merged.counts)?;
    }
    for group in &content.annotations.accounts {
        let account_id = account(transaction, &group.account, None, &mut merged)?;
        for message in &group.messages {
            merge_message(
                transaction,
                account_id,
                &group.account,
                message,
                strategy,
                &mut merged.counts,
            )?;
        }
    }
    if let Some(settings) = &content.settings {
        merged.client_settings = merge_settings(transaction, settings, strategy)?;
    }
    Ok(merged)
}

/// The account here, or a new one waiting to be connected again.
fn account(
    transaction: &Transaction,
    key: &AccountKey,
    sync_since: Option<i64>,
    merged: &mut Merged,
) -> rusqlite::Result<i64> {
    let found = transaction
        .query_row(
            "SELECT id FROM accounts WHERE provider = ?1 AND fingerprint = ?2",
            params![key.provider, key.fingerprint],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(id) = found {
        return Ok(id);
    }
    merged.new_accounts.push(key.email.clone());
    transaction.query_row(
        "INSERT INTO accounts (provider, fingerprint, email, created_at, disconnected_at, sync_since)
         VALUES (?1, ?2, ?3, ?4, ?4, ?5) RETURNING id",
        params![key.provider, key.fingerprint, key.email, now(), sync_since],
        |row| row.get(0),
    )
}

/// The signature here stays, unless there is none or the strategy overwrites.
fn merge_signature(
    transaction: &Transaction,
    account_id: i64,
    signature: &Signature,
    strategy: MergeStrategy,
) -> rusqlite::Result<()> {
    if signature.html.is_empty() {
        return Ok(());
    }
    transaction.execute(
        "UPDATE accounts SET signature_html = ?2, signature_on_replies = ?3
         WHERE id = ?1 AND (signature_html = '' OR ?4)",
        params![
            account_id,
            signature.html,
            signature.on_replies,
            strategy == MergeStrategy::Overwrite
        ],
    )?;
    Ok(())
}

fn takes_file(strategy: MergeStrategy, here_updated: i64, file_updated: i64) -> bool {
    match strategy {
        MergeStrategy::KeepNewest => file_updated > here_updated,
        MergeStrategy::Skip => false,
        MergeStrategy::Overwrite => true,
    }
}

fn merge_tag(
    transaction: &Transaction,
    tag: &TagRecord,
    strategy: MergeStrategy,
    counts: &mut ImportCounts,
) -> rusqlite::Result<()> {
    let here: Option<(i64, i64, i64)> = transaction
        .query_row(
            "SELECT id, color, updated_at FROM tags WHERE name = ?1",
            [&tag.name],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    match here {
        None => {
            transaction.execute(
                "INSERT INTO tags (name, color, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
                params![
                    tag.name.trim(),
                    tag.color.clamp(0, 7),
                    tag.created_at,
                    tag.updated_at
                ],
            )?;
            counts.new += 1;
        }
        Some((id, color, updated_at)) if color != tag.color => {
            counts.conflicting += 1;
            if takes_file(strategy, updated_at, tag.updated_at) {
                transaction.execute(
                    "UPDATE tags SET color = ?2, updated_at = ?3 WHERE id = ?1",
                    params![id, tag.color.clamp(0, 7), tag.updated_at],
                )?;
            }
        }
        Some(_) => {}
    }
    Ok(())
}

fn merge_message(
    transaction: &Transaction,
    account_id: i64,
    account: &AccountKey,
    message: &MessageRecord,
    strategy: MergeStrategy,
    counts: &mut ImportCounts,
) -> rusqlite::Result<()> {
    let downloaded = downloaded_id(transaction, account, message)?;
    let remote_id = downloaded.as_deref().unwrap_or(&message.remote_message_id);
    let message_ref: i64 = transaction.query_row(
        "INSERT INTO message_refs (account_id, remote_message_id, rfc_message_id)
         VALUES (?1, ?2, ?3)
         ON CONFLICT (account_id, remote_message_id)
         DO UPDATE SET rfc_message_id = coalesce(rfc_message_id, excluded.rfc_message_id)
         RETURNING id",
        params![account_id, remote_id, message.rfc_message_id],
        |row| row.get(0),
    )?;
    for tagged in &message.tags {
        let tag: i64 = transaction.query_row(
            "INSERT INTO tags (name, created_at, updated_at) VALUES (?1, ?2, ?2)
             ON CONFLICT (name) DO UPDATE SET name = name RETURNING id",
            params![tagged.name.trim(), tagged.created_at],
            |row| row.get(0),
        )?;
        if transaction.execute(
            "INSERT OR IGNORE INTO message_tags (message_ref_id, tag_id, created_at)
             VALUES (?1, ?2, ?3)",
            params![message_ref, tag, tagged.created_at],
        )? > 0
        {
            counts.add(downloaded.is_some());
        }
    }
    for note in message
        .notes
        .iter()
        .filter(|note| !note.body.trim().is_empty())
    {
        match merge_note(transaction, message_ref, note, strategy)? {
            NoteMerge::Added => counts.add(downloaded.is_some()),
            NoteMerge::Conflicting => counts.conflicting += 1,
            NoteMerge::Same => {}
        }
    }
    Ok(())
}

/// The id of the message as downloaded here, also when only its `Message-ID` matches.
fn downloaded_id(
    transaction: &Transaction,
    account: &AccountKey,
    message: &MessageRecord,
) -> rusqlite::Result<Option<String>> {
    transaction
        .query_row(
            "SELECT remote_message_id FROM cache.messages
             JOIN cache.accounts ON accounts.id = messages.account_id
             WHERE provider = ?1 AND fingerprint = ?2
               AND (remote_message_id = ?3 OR rfc_message_id = ?4 COLLATE NOCASE)
             ORDER BY remote_message_id = ?3 DESC LIMIT 1",
            params![
                account.provider,
                account.fingerprint,
                message.remote_message_id,
                message.rfc_message_id
            ],
            |row| row.get(0),
        )
        .optional()
}

enum NoteMerge {
    Added,
    Conflicting,
    Same,
}

/// The same note is the one written at the same time on the same message.
fn merge_note(
    transaction: &Transaction,
    message_ref: i64,
    note: &NoteRecord,
    strategy: MergeStrategy,
) -> rusqlite::Result<NoteMerge> {
    let here: Option<(i64, String, i64)> = transaction
        .query_row(
            "SELECT id, body, updated_at FROM notes WHERE message_ref_id = ?1 AND created_at = ?2",
            params![message_ref, note.created_at],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    Ok(match here {
        None => {
            transaction.execute(
                "INSERT INTO notes (message_ref_id, body, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    message_ref,
                    note.body.trim(),
                    note.created_at,
                    note.updated_at
                ],
            )?;
            NoteMerge::Added
        }
        Some((id, body, updated_at)) if body != note.body.trim() => {
            if takes_file(strategy, updated_at, note.updated_at) {
                transaction.execute(
                    "UPDATE notes SET body = ?2, updated_at = ?3 WHERE id = ?1",
                    params![id, note.body.trim(), note.updated_at],
                )?;
            }
            NoteMerge::Conflicting
        }
        Some(_) => NoteMerge::Same,
    })
}

/// Settings carry no date: those here stay, unless the file is to win or this computer has none.
fn merge_settings(
    transaction: &Transaction,
    settings: &Settings,
    strategy: MergeStrategy,
) -> rusqlite::Result<Option<serde_json::Value>> {
    let none_here: bool =
        transaction.query_row("SELECT NOT EXISTS (SELECT 1 FROM settings)", [], |row| {
            row.get(0)
        })?;
    let file_wins = strategy == MergeStrategy::Overwrite || none_here;
    let insert = if file_wins {
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value"
    } else {
        "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)"
    };
    for (key, value) in &settings.workspace {
        transaction.execute(insert, params![key, value])?;
    }
    Ok(file_wins.then(|| settings.client.clone()).flatten())
}
