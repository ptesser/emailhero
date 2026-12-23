use std::{collections::BTreeMap, io::Write, path::Path};

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use super::{
    ExportError, Section,
    archive::ArchiveWriter,
    records::{
        AccountKey, AccountMessages, AccountRecord, Annotations, AttachmentRecord, MailRecord,
        MessageRecord, NoteRecord, RecipientRecord, Settings, Signature, TagRecord, TaggedRecord,
    },
};
use crate::{accounts::now, storage::Database};

/// What goes in the archive besides tags and notes, which always do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportChoice {
    pub settings: bool,
    pub accounts: bool,
    pub mail: bool,
}

/// About how many bytes each part takes before compression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportEstimate {
    pub annotations: i64,
    pub mail: i64,
}

pub fn estimate(database: &Database) -> rusqlite::Result<ExportEstimate> {
    let connection = database.connection();
    let annotations = connection.query_row(
        "SELECT (SELECT coalesce(sum(length(body)), 0) + count(*) * 120 FROM notes)
              + (SELECT count(*) * 80 FROM message_tags)
              + (SELECT count(*) * 120 FROM message_refs)",
        [],
        |row| row.get(0),
    )?;
    let mail = connection.query_row(
        "SELECT coalesce(sum(length(subject) + length(body_text) + coalesce(length(body_html), 0)
                             + 400), 0)
         FROM cache.messages",
        [],
        |row| row.get(0),
    )?;
    Ok(ExportEstimate { annotations, mail })
}

/// Writes the archive to `target`. The settings of the window come in `client_settings`.
pub fn export(
    database: &Database,
    target: &Path,
    choice: ExportChoice,
    client_settings: Option<serde_json::Value>,
    app_version: &str,
) -> Result<(), ExportError> {
    let connection = database.connection();
    let mut archive = ArchiveWriter::create(target)?;
    archive.add_json(Section::Annotations, &annotations(connection)?)?;
    if choice.settings {
        let settings = Settings {
            workspace: workspace_settings(connection)?,
            client: client_settings,
        };
        archive.add_json(Section::Settings, &settings)?;
    }
    if choice.accounts {
        archive.add_json(Section::Accounts, &accounts(connection)?)?;
    }
    if choice.mail {
        archive.add_lines(Section::Mail, |out| mail(connection, out))?;
    }
    archive.finish(app_version, now())
}

fn annotations(connection: &Connection) -> rusqlite::Result<Annotations> {
    let tags = connection
        .prepare("SELECT name, color, created_at, updated_at FROM tags ORDER BY name")?
        .query_map([], |row| {
            Ok(TagRecord {
                name: row.get(0)?,
                color: row.get(1)?,
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;

    let mut tagged = connection.prepare(
        "SELECT tags.name, message_tags.created_at FROM message_tags
         JOIN tags ON tags.id = message_tags.tag_id
         WHERE message_ref_id = ?1 ORDER BY tags.name",
    )?;
    let mut notes = connection.prepare(
        "SELECT body, created_at, updated_at FROM notes WHERE message_ref_id = ?1
         ORDER BY created_at, id",
    )?;
    let mut refs = connection.prepare(
        "SELECT message_refs.id, provider, fingerprint, email, remote_message_id, rfc_message_id
         FROM message_refs JOIN accounts ON accounts.id = message_refs.account_id
         ORDER BY accounts.id, remote_message_id",
    )?;
    let mut rows = refs.query([])?;
    let mut accounts: Vec<AccountMessages> = Vec::new();
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let account = AccountKey {
            provider: row.get(1)?,
            fingerprint: row.get(2)?,
            email: row.get(3)?,
        };
        let message = MessageRecord {
            remote_message_id: row.get(4)?,
            rfc_message_id: row.get(5)?,
            tags: tagged
                .query_map([id], |row| {
                    Ok(TaggedRecord {
                        name: row.get(0)?,
                        created_at: row.get(1)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?,
            notes: notes
                .query_map([id], |row| {
                    Ok(NoteRecord {
                        body: row.get(0)?,
                        created_at: row.get(1)?,
                        updated_at: row.get(2)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?,
        };
        match accounts.last_mut() {
            Some(last) if last.account == account => last.messages.push(message),
            _ => accounts.push(AccountMessages {
                account,
                messages: vec![message],
            }),
        }
    }
    Ok(Annotations { tags, accounts })
}

fn workspace_settings(connection: &Connection) -> rusqlite::Result<BTreeMap<String, String>> {
    connection
        .prepare("SELECT key, value FROM settings")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

fn accounts(connection: &Connection) -> rusqlite::Result<Vec<AccountRecord>> {
    connection
        .prepare(
            "SELECT provider, fingerprint, email, sync_since, signature_html, signature_on_replies
             FROM accounts ORDER BY id",
        )?
        .query_map([], |row| {
            Ok(AccountRecord {
                account: AccountKey {
                    provider: row.get(0)?,
                    fingerprint: row.get(1)?,
                    email: row.get(2)?,
                },
                sync_since: row.get(3)?,
                signature: Signature {
                    html: row.get(4)?,
                    on_replies: row.get(5)?,
                },
            })
        })?
        .collect()
}

fn mail(connection: &Connection, out: &mut dyn Write) -> Result<(), ExportError> {
    let mut recipients = connection.prepare(
        "SELECT kind, name, address FROM cache.message_recipients WHERE message_id = ?1
         ORDER BY position, kind",
    )?;
    let mut labels = connection.prepare(
        "SELECT coalesce(labels.name, message_labels.remote_label_id)
         FROM cache.message_labels JOIN cache.messages ON messages.id = message_labels.message_id
         LEFT JOIN cache.labels ON labels.account_id = messages.account_id
          AND labels.remote_label_id = message_labels.remote_label_id
         WHERE message_labels.message_id = ?1 ORDER BY 1",
    )?;
    let mut attachments = connection.prepare(
        "SELECT file_name, mime_type, size_bytes FROM cache.attachments WHERE message_id = ?1
         ORDER BY id",
    )?;
    let mut messages = connection.prepare(
        "SELECT messages.id, provider, fingerprint, remote_message_id, remote_thread_id,
                rfc_message_id, sender_name, sender_address, subject, body_text, body_html, sent_at
         FROM cache.messages JOIN cache.accounts ON accounts.id = messages.account_id
         ORDER BY messages.account_id, sent_at, messages.id",
    )?;
    let mut rows = messages.query([])?;
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let record = MailRecord {
            provider: row.get(1)?,
            fingerprint: row.get(2)?,
            remote_message_id: row.get(3)?,
            remote_thread_id: row.get(4)?,
            rfc_message_id: row.get(5)?,
            sender_name: row.get(6)?,
            sender_address: row.get(7)?,
            subject: row.get(8)?,
            body_text: row.get(9)?,
            body_html: row.get(10)?,
            sent_at: row.get(11)?,
            recipients: recipients
                .query_map(params![id], |row| {
                    Ok(RecipientRecord {
                        kind: row.get(0)?,
                        name: row.get(1)?,
                        address: row.get(2)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?,
            labels: labels
                .query_map(params![id], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()?,
            attachments: attachments
                .query_map(params![id], |row| {
                    Ok(AttachmentRecord {
                        file_name: row.get(0)?,
                        mime_type: row.get(1)?,
                        size_bytes: row.get(2)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?,
        };
        serde_json::to_writer(&mut *out, &record)?;
        out.write_all(b"\n")?;
    }
    Ok(())
}
