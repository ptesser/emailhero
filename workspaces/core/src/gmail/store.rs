use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use url::Url;

use super::{api::Label, message::Message, trash};
use crate::storage::Database;

// All functions take the id of the account in cache.db, unless they say otherwise.

pub struct Listing {
    pub history_id: String,
    pub listed_since: i64,
}

pub struct Pending {
    pub id: i64,
    pub remote_message_id: String,
    pub labels_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    pub messages: i64,
    pub pending: i64,
    /// Unix milliseconds; null before the first sync, zero for all the mail.
    pub since: Option<i64>,
    pub last_synced_at: Option<i64>,
    /// Changes made in the app that Gmail does not have yet.
    pub changes: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    pub file_name: String,
    pub mime_type: String,
    pub size_bytes: Option<i64>,
    pub is_inline: bool,
    /// Opens the message in Gmail: Google has no public address for a single attachment.
    pub url: String,
}

/// The page of a message in Gmail, whatever accounts the browser is signed in to.
pub fn message_url(email: &str, remote_message_id: &str) -> String {
    let mut url = Url::parse("https://mail.google.com/mail/").expect("a constant address");
    url.query_pairs_mut().append_pair("authuser", email);
    url.set_fragment(Some(&format!("all/{remote_message_id}")));
    url.into()
}

/// The attachments of a message, by its id in cache.db.
pub fn attachments(database: &Database, message_id: i64) -> rusqlite::Result<Vec<Attachment>> {
    database
        .connection()
        .prepare(
            "SELECT f.file_name, f.mime_type, f.size_bytes, f.is_inline, a.email,
                    m.remote_message_id
             FROM cache.attachments f
             JOIN cache.messages m ON m.id = f.message_id
             JOIN cache.accounts ca ON ca.id = m.account_id
             JOIN main.accounts a ON a.provider = ca.provider AND a.fingerprint = ca.fingerprint
             WHERE f.message_id = ?1 ORDER BY f.id",
        )?
        .query_map([message_id], |row| {
            Ok(Attachment {
                file_name: row.get(0)?,
                mime_type: row.get(1)?,
                size_bytes: row.get(2)?,
                is_inline: row.get(3)?,
                url: message_url(&row.get::<_, String>(4)?, &row.get::<_, String>(5)?),
            })
        })?
        .collect()
}

/// How far the copy of an account is, by its id in workspace.db.
pub fn status(database: &Database, account_id: i64) -> rusqlite::Result<SyncStatus> {
    database.connection().query_row(
        "SELECT (SELECT count(*) FROM cache.messages WHERE account_id = ca.id),
                (SELECT count(*) FROM cache.pending_messages WHERE account_id = ca.id),
                a.sync_since,
                (SELECT last_synced_at FROM cache.gmail_sync WHERE account_id = ca.id),
                (SELECT count(*) FROM cache.label_changes WHERE account_id = ca.id)
                + (SELECT count(*) FROM cache.labels WHERE account_id = ca.id AND change IS NOT NULL)
                + (SELECT count(*) FROM cache.trash_changes WHERE account_id = ca.id AND NOT sent)
         FROM main.accounts a
         LEFT JOIN cache.accounts ca
           ON ca.provider = a.provider AND ca.fingerprint = a.fingerprint
         WHERE a.id = ?1",
        [account_id],
        |row| {
            Ok(SyncStatus {
                messages: row.get(0)?,
                pending: row.get(1)?,
                since: row.get(2)?,
                last_synced_at: row.get(3)?,
                changes: row.get(4)?,
            })
        },
    )
}

pub fn listing(db: &Connection, account: i64) -> rusqlite::Result<Option<Listing>> {
    db.query_row(
        "SELECT history_id, listed_since FROM cache.gmail_sync WHERE account_id = ?1",
        [account],
        |row| {
            Ok(Listing {
                history_id: row.get(0)?,
                listed_since: row.get(1)?,
            })
        },
    )
    .optional()
}

pub fn set_listing(db: &Connection, account: i64, listing: &Listing) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO cache.gmail_sync (account_id, history_id, listed_since) VALUES (?1, ?2, ?3)
         ON CONFLICT (account_id) DO UPDATE
         SET history_id = excluded.history_id, listed_since = excluded.listed_since",
        params![account, listing.history_id, listing.listed_since],
    )?;
    Ok(())
}

pub fn set_synced(db: &Connection, account: i64, now: i64) -> rusqlite::Result<()> {
    db.execute(
        "UPDATE cache.gmail_sync SET last_synced_at = ?2 WHERE account_id = ?1",
        [account, now],
    )?;
    Ok(())
}

pub fn replace_labels(db: &Connection, account: i64, labels: &[Label]) -> rusqlite::Result<()> {
    // what the app changed and Gmail does not have yet stays
    db.execute(
        "DELETE FROM cache.labels WHERE account_id = ?1 AND change IS NULL",
        [account],
    )?;
    let mut insert = db.prepare(
        "INSERT OR IGNORE INTO cache.labels
         (account_id, remote_label_id, name, is_system, background_color, text_color)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    for label in labels {
        let color = label.color.as_ref();
        insert.execute(params![
            account,
            label.id,
            label.name,
            label.kind == "system",
            color.and_then(|c| c.background_color.as_deref()),
            color.and_then(|c| c.text_color.as_deref()),
        ])?;
    }
    Ok(())
}

pub fn is_stored(db: &Connection, account: i64, remote_id: &str) -> rusqlite::Result<bool> {
    db.prepare_cached(
        "SELECT 1 FROM cache.messages WHERE account_id = ?1 AND remote_message_id = ?2",
    )?
    .exists(params![account, remote_id])
}

/// Queues a message, or only its labels when its content is already here.
pub fn enqueue(
    db: &Connection,
    account: i64,
    remote_id: &str,
    is_new: bool,
) -> rusqlite::Result<()> {
    let labels_only = is_stored(db, account, remote_id)?;
    db.prepare_cached(
        "INSERT INTO cache.pending_messages (account_id, remote_message_id, labels_only, is_new)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (account_id, remote_message_id) DO UPDATE SET is_new = max(is_new, excluded.is_new)",
    )?
    .execute(params![account, remote_id, labels_only, is_new])?;
    Ok(())
}

pub fn next_pending(db: &Connection, account: i64) -> rusqlite::Result<Option<Pending>> {
    db.prepare_cached(
        "SELECT id, remote_message_id, labels_only FROM cache.pending_messages
         WHERE account_id = ?1 ORDER BY is_new DESC, id LIMIT 1",
    )?
    .query_row([account], |row| {
        Ok(Pending {
            id: row.get(0)?,
            remote_message_id: row.get(1)?,
            labels_only: row.get(2)?,
        })
    })
    .optional()
}

pub fn remove_pending(db: &Connection, id: i64) -> rusqlite::Result<()> {
    db.execute("DELETE FROM cache.pending_messages WHERE id = ?1", [id])?;
    Ok(())
}

pub fn remove_message(db: &Connection, account: i64, remote_id: &str) -> rusqlite::Result<()> {
    for table in ["messages", "pending_messages"] {
        db.execute(
            &format!("DELETE FROM cache.{table} WHERE account_id = ?1 AND remote_message_id = ?2"),
            params![account, remote_id],
        )?;
    }
    trash::forget(db, account, remote_id)
}

pub fn stored_since(db: &Connection, account: i64, since: i64) -> rusqlite::Result<Vec<String>> {
    db.prepare(
        "SELECT remote_message_id FROM cache.messages WHERE account_id = ?1 AND sent_at >= ?2",
    )?
    .query_map([account, since], |row| row.get(0))?
    .collect()
}

pub fn set_message_labels(
    db: &Connection,
    account: i64,
    remote_id: &str,
    labels: &[String],
) -> rusqlite::Result<()> {
    db.execute(
        "DELETE FROM cache.message_labels WHERE message_id =
         (SELECT id FROM cache.messages WHERE account_id = ?1 AND remote_message_id = ?2)",
        params![account, remote_id],
    )?;
    add_message_labels(db, account, remote_id, labels)
}

pub fn add_message_labels(
    db: &Connection,
    account: i64,
    remote_id: &str,
    labels: &[String],
) -> rusqlite::Result<()> {
    let mut insert = db.prepare_cached(
        "INSERT OR IGNORE INTO cache.message_labels (message_id, remote_label_id)
         SELECT id, ?3 FROM cache.messages WHERE account_id = ?1 AND remote_message_id = ?2",
    )?;
    for label in labels {
        insert.execute(params![account, remote_id, label])?;
    }
    Ok(())
}

pub fn remove_message_labels(
    db: &Connection,
    account: i64,
    remote_id: &str,
    labels: &[String],
) -> rusqlite::Result<()> {
    let mut delete = db.prepare_cached(
        "DELETE FROM cache.message_labels WHERE remote_label_id = ?3 AND message_id =
         (SELECT id FROM cache.messages WHERE account_id = ?1 AND remote_message_id = ?2)",
    )?;
    for label in labels {
        delete.execute(params![account, remote_id, label])?;
    }
    Ok(())
}

pub fn insert_message(db: &Connection, account: i64, message: &Message) -> rusqlite::Result<()> {
    remove_message(db, account, &message.remote_message_id)?;
    let (name, address) = message
        .sender
        .as_ref()
        .map_or(("", ""), |sender| (&sender.name, &sender.address));
    db.prepare_cached(
        "INSERT INTO cache.messages (account_id, remote_message_id, remote_thread_id,
             rfc_message_id, sender_name, sender_address, subject, snippet, body_text, body_html,
             sent_at, size_bytes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
    )?
    .execute(params![
        account,
        message.remote_message_id,
        message.remote_thread_id,
        message.rfc_message_id,
        name,
        address,
        message.subject,
        message.snippet,
        message.body_text,
        message.body_html,
        message.sent_at,
        message.size_bytes,
    ])?;
    let id = db.last_insert_rowid();

    let mut insert = db.prepare_cached(
        "INSERT INTO cache.message_recipients (message_id, kind, position, name, address)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for (position, (kind, to)) in message.recipients.iter().enumerate() {
        insert.execute(params![id, kind, position as i64, to.name, to.address])?;
    }
    let mut insert = db.prepare_cached(
        "INSERT INTO cache.attachments
             (message_id, part_id, file_name, mime_type, size_bytes, is_inline)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    for file in &message.attachments {
        insert.execute(params![
            id,
            file.part_id,
            file.file_name,
            file.mime_type,
            file.size_bytes,
            file.is_inline,
        ])?;
    }
    add_message_labels(db, account, &message.remote_message_id, &message.label_ids)
}
