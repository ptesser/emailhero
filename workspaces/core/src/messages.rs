//! Reads the downloaded mail.

use rusqlite::{OptionalExtension, Row, params, params_from_iter, types::Type, types::Value};
use serde::Serialize;

use crate::{
    annotations::{self, Note, TagLabel},
    gmail::{self, Attachment},
    search,
    storage::Database,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageSummary {
    pub id: i64,
    pub account: String,
    pub sender_name: String,
    pub sender_address: String,
    pub subject: String,
    pub snippet: String,
    /// Unix milliseconds.
    pub sent_at: i64,
    pub unread: bool,
    pub has_attachments: bool,
    pub has_notes: bool,
    pub tags: Vec<TagLabel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Found {
    pub total: i64,
    pub messages: Vec<MessageSummary>,
}

/// Conversations, each with all its messages from the oldest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FoundThreads {
    pub total: i64,
    pub threads: Vec<Vec<MessageSummary>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Recipient {
    pub kind: String,
    pub name: String,
    pub address: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageDetail {
    #[serde(flatten)]
    pub summary: MessageSummary,
    pub text: String,
    pub html: Option<String>,
    pub recipients: Vec<Recipient>,
    /// The labels the user gave in Gmail.
    pub labels: Vec<String>,
    pub attachments: Vec<Attachment>,
    pub notes: Vec<Note>,
    /// The message in Gmail.
    pub url: String,
}

const SUMMARY: &str = "m.id, a.email, m.sender_name, m.sender_address, m.subject, m.snippet,
    m.sent_at,
    EXISTS (SELECT 1 FROM cache.message_labels l
            WHERE l.message_id = m.id AND l.remote_label_id = 'UNREAD'),
    EXISTS (SELECT 1 FROM cache.attachments f WHERE f.message_id = m.id AND NOT f.is_inline),
    EXISTS (SELECT 1 FROM main.message_refs r JOIN main.notes n ON n.message_ref_id = r.id
            WHERE r.account_id = a.id AND r.remote_message_id = m.remote_message_id),
    (SELECT json_group_array(json_object('id', t.id, 'name', t.name, 'color', t.color)
                             ORDER BY t.name)
     FROM main.message_refs r
     JOIN main.message_tags mt ON mt.message_ref_id = r.id
     JOIN main.tags t ON t.id = mt.tag_id
     WHERE r.account_id = a.id AND r.remote_message_id = m.remote_message_id)";
/// A message without a conversation is one of its own.
pub(crate) const THREAD: &str = "coalesce(m.remote_thread_id, m.remote_message_id)";
pub(crate) const SOURCE: &str = "cache.messages m
    JOIN cache.accounts ca ON ca.id = m.account_id
    JOIN main.accounts a ON a.provider = ca.provider AND a.fingerprint = ca.fingerprint";

/// The newest messages that match a search, of one account (by its id in workspace.db) or of all.
pub fn find(
    database: &Database,
    query: &str,
    account_id: Option<i64>,
    limit: u32,
) -> rusqlite::Result<Found> {
    let (matching, mut parameters) = matching(query, account_id);
    let connection = database.connection();
    let total = connection.query_row(
        &format!("SELECT count(*) FROM {matching}"),
        params_from_iter(&parameters),
        |row| row.get(0),
    )?;
    parameters.push(Value::from(limit));
    let messages = connection
        .prepare(&format!(
            "SELECT {SUMMARY} FROM {matching} ORDER BY m.sent_at DESC, m.id DESC LIMIT ?"
        ))?
        .query_map(params_from_iter(&parameters), read_summary)?
        .collect::<Result<_, _>>()?;
    Ok(Found { total, messages })
}

/// The conversations with a message that matches, from the one where the latest of these is newest.
pub fn find_threads(
    database: &Database,
    query: &str,
    account_id: Option<i64>,
    limit: u32,
) -> rusqlite::Result<FoundThreads> {
    let (matching, mut parameters) = matching(query, account_id);
    let connection = database.connection();
    let total = connection.query_row(
        &format!("SELECT count(DISTINCT m.account_id || ' ' || {THREAD}) FROM {matching}"),
        params_from_iter(&parameters),
        |row| row.get(0),
    )?;
    parameters.push(Value::from(limit));
    let found: Vec<(i64, String)> = connection
        .prepare(&format!(
            "SELECT m.account_id, {THREAD} AS thread FROM {matching}
             GROUP BY m.account_id, thread ORDER BY max(m.sent_at) DESC, max(m.id) DESC LIMIT ?"
        ))?
        .query_map(params_from_iter(&parameters), |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<_, _>>()?;
    let mut messages = connection.prepare(&format!(
        "SELECT {SUMMARY} FROM {SOURCE}
         WHERE m.account_id = ?1 AND {THREAD} = ?2 ORDER BY m.sent_at, m.id"
    ))?;
    let threads = found
        .iter()
        .map(|(account, thread)| {
            messages
                .query_map(params![account, thread], read_summary)?
                .collect()
        })
        .collect::<Result<_, _>>()?;
    Ok(FoundThreads { total, threads })
}

/// The messages a search asks for, as the rest of a query, with its parameters.
fn matching(query: &str, account_id: Option<i64>) -> (String, Vec<Value>) {
    let mut conditions = search::conditions(query);
    if let Some(account) = account_id {
        conditions.sql.push("a.id = ?".into());
        conditions.parameters.push(account.into());
    }
    let source = if conditions.sql.is_empty() {
        SOURCE.to_string()
    } else {
        format!("{SOURCE} WHERE {}", conditions.sql.join(" AND "))
    };
    (source, conditions.parameters)
}

/// None when the message is gone, as when a sync removed it meanwhile.
pub fn read(database: &Database, id: i64) -> rusqlite::Result<Option<MessageDetail>> {
    let connection = database.connection();
    let found = connection
        .query_row(
            &format!(
                "SELECT {SUMMARY}, m.body_text, m.body_html, m.remote_message_id
                 FROM {SOURCE} WHERE m.id = ?1"
            ),
            [id],
            |row| {
                let remote_id: String = row.get(13)?;
                Ok((read_summary(row)?, row.get(11)?, row.get(12)?, remote_id))
            },
        )
        .optional()?;
    let Some((summary, text, html, remote_id)) = found else {
        return Ok(None);
    };
    let recipients = connection
        .prepare(
            "SELECT kind, name, address FROM cache.message_recipients
             WHERE message_id = ?1 ORDER BY position",
        )?
        .query_map([id], |row| {
            Ok(Recipient {
                kind: row.get(0)?,
                name: row.get(1)?,
                address: row.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    let labels = connection
        .prepare(
            "SELECT l.name FROM cache.message_labels ml
             JOIN cache.messages m ON m.id = ml.message_id
             JOIN cache.labels l
               ON l.account_id = m.account_id AND l.remote_label_id = ml.remote_label_id
             WHERE ml.message_id = ?1 AND NOT l.is_system ORDER BY l.name COLLATE NOCASE",
        )?
        .query_map(params![id], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    Ok(Some(MessageDetail {
        text,
        html,
        recipients,
        labels,
        attachments: gmail::attachments(database, id)?,
        notes: annotations::notes(database, id)?,
        url: gmail::message_url(&summary.account, &remote_id),
        summary,
    }))
}

fn read_summary(row: &Row) -> rusqlite::Result<MessageSummary> {
    let tags: String = row.get(10)?;
    Ok(MessageSummary {
        id: row.get(0)?,
        account: row.get(1)?,
        sender_name: row.get(2)?,
        sender_address: row.get(3)?,
        subject: row.get(4)?,
        snippet: row.get(5)?,
        sent_at: row.get(6)?,
        unread: row.get(7)?,
        has_attachments: row.get(8)?,
        has_notes: row.get(9)?,
        tags: serde_json::from_str(&tags).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(10, Type::Text, Box::new(error))
        })?,
    })
}

#[cfg(test)]
pub(crate) mod testing {
    use crate::storage::Database;
    use tempfile::TempDir;

    /// Two accounts; the subjects name the messages, from the oldest to the newest.
    pub fn mail() -> (TempDir, Database) {
        let dir = tempfile::tempdir().unwrap();
        let database = Database::open_in(&dir);
        database
            .connection()
            .execute_batch(
                "INSERT INTO main.accounts (id, provider, fingerprint, email, created_at) VALUES
                     (1, 'gmail', 'f1', 'ada@example.com', 0), (2, 'gmail', 'f2', 'work@example.com', 0);
                 INSERT INTO cache.accounts VALUES (11, 'gmail', 'f1'), (12, 'gmail', 'f2');
                 INSERT INTO cache.labels VALUES
                     (11, 'INBOX', 'INBOX', 1), (11, 'UNREAD', 'UNREAD', 1), (11, 'L1', 'Da fare', 0);
                 INSERT INTO cache.messages (id, account_id, remote_message_id, remote_thread_id, sender_name,
                     sender_address, subject, body_text, body_html, sent_at) VALUES
                     (1, 11, 'r1', 't1', 'Bob Verdi', 'bob@shop.example', 'Fattura', 'Perché pagare', NULL,
                      unixepoch('2026-03-01 00:30', 'utc') * 1000),
                     (2, 11, 'r2', 't1', 'Eve', 'eve@example.com', 'Riunione', 'fattura di bob', '<p>x</p>',
                      unixepoch('2026-03-02 12:00', 'utc') * 1000),
                     (3, 12, 'r3', NULL, 'Bob Verdi', 'bob@shop.example', 'Ordine', 'C++ (nuovo)', NULL,
                      unixepoch('2026-03-03 23:30', 'utc') * 1000);
                 INSERT INTO cache.message_labels VALUES (1, 'INBOX'), (1, 'L1'), (2, 'UNREAD');
                 INSERT INTO cache.message_recipients VALUES
                     (1, 'to', 0, 'Ada', 'ada@example.com'), (1, 'cc', 1, '', 'Team@Example.com');
                 INSERT INTO cache.attachments (message_id, part_id, file_name, mime_type, size_bytes,
                     is_inline) VALUES (1, '1', 'a.pdf', 'application/pdf', 5, 0),
                                       (2, '1', 'logo.png', 'image/png', 5, 1);",
            )
            .unwrap();
        (dir, database)
    }
}

#[cfg(test)]
mod tests {
    use super::{testing::mail, *};

    fn subjects(database: &Database, query: &str, account: Option<i64>) -> Vec<String> {
        let found = find(database, query, account, 50).unwrap();
        assert_eq!(found.total as usize, found.messages.len());
        found.messages.into_iter().map(|m| m.subject).collect()
    }

    #[test]
    fn lists_the_newest_first_up_to_the_limit() {
        let (_dir, database) = mail();
        let found = find(&database, "", None, 2).unwrap();
        assert_eq!(found.total, 3);
        let listed: Vec<_> = found.messages.iter().map(|m| m.subject.as_str()).collect();
        assert_eq!(listed, ["Ordine", "Riunione"]);
        assert!(found.messages[1].unread && !found.messages[1].has_attachments);
        assert_eq!(subjects(&database, "", Some(1)), ["Riunione", "Fattura"]);
    }

    #[test]
    fn finds_by_words_and_filters() {
        let (_dir, database) = mail();
        for (query, expected) in [
            ("fatt", vec!["Riunione", "Fattura"]),
            ("perche", vec!["Fattura"]),
            ("fattura -riunione", vec!["Fattura"]),
            ("from:bob", vec!["Ordine", "Fattura"]),
            ("from:bob@shop.example fattura", vec!["Fattura"]),
            ("to:team@", vec!["Fattura"]),
            ("subject:fattura", vec!["Fattura"]),
            ("label:\"da fare\"", vec!["Fattura"]),
            ("is:unread", vec!["Riunione"]),
            ("has:attachment", vec!["Fattura"]),
            ("-has:attachment", vec!["Ordine", "Riunione"]),
            ("after:2026-03-03", vec!["Ordine"]),
            ("after:2026-03-01 before:2026-03-02", vec!["Fattura"]),
            ("C++ (nuovo) \" AND NEAR(", vec![]),
            ("c++ nuovo", vec!["Ordine"]),
        ] {
            assert_eq!(subjects(&database, query, None), expected, "{query}");
        }
    }

    #[test]
    fn reads_a_whole_message() {
        let (_dir, database) = mail();
        let message = read(&database, 1).unwrap().unwrap();
        assert_eq!(message.summary.account, "ada@example.com");
        assert_eq!(message.text, "Perché pagare");
        assert_eq!(message.labels, ["Da fare"]);
        assert_eq!(message.recipients.len(), 2);
        assert_eq!(message.attachments[0].file_name, "a.pdf");
        assert!(message.url.ends_with("#all/r1"));
        assert_eq!(read(&database, 99).unwrap(), None);
    }

    #[test]
    fn lists_whole_conversations_from_the_one_that_matches_latest() {
        let (_dir, database) = mail();
        let subjects = |query: &str, limit| {
            let found = find_threads(&database, query, None, limit).unwrap();
            let threads: Vec<Vec<String>> = found
                .threads
                .into_iter()
                .map(|thread| thread.into_iter().map(|m| m.subject).collect())
                .collect();
            (found.total, threads)
        };
        let ordine = vec!["Ordine".to_string()];
        let fattura = vec!["Fattura".to_string(), "Riunione".to_string()];

        assert_eq!(subjects("", 50), (2, vec![ordine.clone(), fattura.clone()]));
        assert_eq!(subjects("", 1), (2, vec![ordine]));
        assert_eq!(subjects("subject:fattura", 50), (1, vec![fattura]));
    }
}
