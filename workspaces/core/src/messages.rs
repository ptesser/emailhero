//! Reads the downloaded mail.

use rusqlite::{OptionalExtension, Row, params, params_from_iter, types::Type, types::Value};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{
    annotations::{self, Note, TagLabel},
    gmail::{self, Attachment},
    search::{self, Filters},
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
    pub labels: Vec<GmailLabel>,
    pub starred: bool,
    pub important: bool,
    pub inbox: bool,
    /// The message in Gmail.
    pub url: String,
}

/// A label the user made in Gmail, with the colours chosen there as `#rrggbb`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GmailLabel {
    pub name: String,
    pub background: Option<String>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LabelCount {
    #[serde(flatten)]
    pub label: GmailLabel,
    pub messages: i64,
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
    pub attachments: Vec<Attachment>,
    pub notes: Vec<Note>,
    /// False when the account was connected to read only.
    pub can_change_mail: bool,
    /// Read or unread was changed here and Gmail does not have it yet.
    pub change_pending: bool,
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
     WHERE r.account_id = a.id AND r.remote_message_id = m.remote_message_id),
    (SELECT json_group_array(json_object('name', l.name, 'background', l.background_color,
                                         'text', l.text_color) ORDER BY l.name COLLATE NOCASE)
     FROM cache.message_labels ml
     JOIN cache.labels l ON l.account_id = m.account_id AND l.remote_label_id = ml.remote_label_id
     WHERE ml.message_id = m.id AND NOT l.is_system),
    EXISTS (SELECT 1 FROM cache.message_labels l
            WHERE l.message_id = m.id AND l.remote_label_id = 'STARRED'),
    EXISTS (SELECT 1 FROM cache.message_labels l
            WHERE l.message_id = m.id AND l.remote_label_id = 'IMPORTANT'),
    m.remote_message_id,
    EXISTS (SELECT 1 FROM cache.message_labels l
            WHERE l.message_id = m.id AND l.remote_label_id = 'INBOX')";
/// A message without a conversation is one of its own.
pub(crate) const THREAD: &str = "coalesce(m.remote_thread_id, m.remote_message_id)";
/// Not moved to the trash in the app: such a message is hidden until Gmail's history drops it.
macro_rules! kept {
    () => {
        "NOT EXISTS (SELECT 1 FROM cache.trash_changes t WHERE t.account_id = m.account_id
                     AND t.remote_message_id = m.remote_message_id AND t.trashed)"
    };
}
pub(crate) const SOURCE: &str = concat!(
    "cache.messages m
    JOIN cache.accounts ca ON ca.id = m.account_id AND ",
    kept!(),
    "
    JOIN main.accounts a ON a.provider = ca.provider AND a.fingerprint = ca.fingerprint"
);

/// The newest messages that match a search; `now` is in Unix milliseconds.
pub fn find(
    database: &Database,
    query: &str,
    filters: &Filters,
    now: i64,
    limit: u32,
) -> rusqlite::Result<Found> {
    let (matching, mut parameters) = matching(query, filters, now);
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
    filters: &Filters,
    now: i64,
    limit: u32,
) -> rusqlite::Result<FoundThreads> {
    let (matching, mut parameters) = matching(query, filters, now);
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
fn matching(query: &str, filters: &Filters, now: i64) -> (String, Vec<Value>) {
    let mut conditions = search::conditions(query);
    filters.add_with_months(&mut conditions, now);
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
                "SELECT {SUMMARY}, m.body_text, m.body_html, a.can_change_mail,
                     EXISTS (SELECT 1 FROM cache.label_changes c WHERE c.account_id = m.account_id
                             AND c.remote_message_id = m.remote_message_id
                             AND c.remote_label_id = 'UNREAD')
                 FROM {SOURCE} WHERE m.id = ?1"
            ),
            [id],
            |row| {
                let state = (row.get(18)?, row.get(19)?);
                Ok((read_summary(row)?, row.get(16)?, row.get(17)?, state))
            },
        )
        .optional()?;
    let Some((summary, text, html, (can_change_mail, change_pending))) = found else {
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
    Ok(Some(MessageDetail {
        text,
        html,
        recipients,
        attachments: gmail::attachments(database, id)?,
        notes: annotations::notes(database, id)?,
        can_change_mail,
        change_pending,
        summary,
    }))
}

/// The labels made in Gmail, by name, as accounts can have the same ones, with their messages.
pub fn labels(database: &Database) -> rusqlite::Result<Vec<LabelCount>> {
    database
        .connection()
        .prepare(concat!(
            "SELECT min(l.name), min(l.background_color), min(l.text_color),
                    count(DISTINCT x.message_id)
             FROM cache.labels l
             LEFT JOIN (SELECT m.account_id, ml.remote_label_id, ml.message_id
                        FROM cache.message_labels ml JOIN cache.messages m ON m.id = ml.message_id
                        WHERE ",
            kept!(),
            ") x
               ON x.account_id = l.account_id AND x.remote_label_id = l.remote_label_id
             WHERE NOT l.is_system AND l.change IS NOT 'delete'
             GROUP BY l.name COLLATE NOCASE ORDER BY min(l.name) COLLATE NOCASE",
        ))?
        .query_map([], |row| {
            Ok(LabelCount {
                label: GmailLabel {
                    name: row.get(0)?,
                    background: row.get(1)?,
                    text: row.get(2)?,
                },
                messages: row.get(3)?,
            })
        })?
        .collect()
}

fn json_column<T: DeserializeOwned>(row: &Row, index: usize) -> rusqlite::Result<T> {
    let text: String = row.get(index)?;
    serde_json::from_str(&text).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(index, Type::Text, Box::new(error))
    })
}

fn read_summary(row: &Row) -> rusqlite::Result<MessageSummary> {
    let account: String = row.get(1)?;
    let remote_id: String = row.get(14)?;
    Ok(MessageSummary {
        id: row.get(0)?,
        url: gmail::message_url(&account, &remote_id),
        account,
        sender_name: row.get(2)?,
        sender_address: row.get(3)?,
        subject: row.get(4)?,
        snippet: row.get(5)?,
        sent_at: row.get(6)?,
        unread: row.get(7)?,
        has_attachments: row.get(8)?,
        has_notes: row.get(9)?,
        tags: json_column(row, 10)?,
        labels: json_column(row, 11)?,
        starred: row.get(12)?,
        important: row.get(13)?,
        inbox: row.get(15)?,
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
                 INSERT INTO cache.labels (account_id, remote_label_id, name, is_system,
                     background_color, text_color) VALUES
                     (11, 'INBOX', 'INBOX', 1, NULL, NULL), (11, 'UNREAD', 'UNREAD', 1, NULL, NULL),
                     (11, 'STARRED', 'STARRED', 1, NULL, NULL), (11, 'L1', 'Da fare', 0, '#fb4c2f', '#ffffff'),
                     (12, 'L5', 'da fare', 0, NULL, NULL), (12, 'L6', 'Archivio', 0, NULL, NULL);
                 INSERT INTO cache.messages (id, account_id, remote_message_id, remote_thread_id, sender_name,
                     sender_address, subject, body_text, body_html, sent_at) VALUES
                     (1, 11, 'r1', 't1', 'Bob Verdi', 'bob@shop.example', 'Fattura', 'Perché pagare', NULL,
                      unixepoch('2026-03-01 00:30', 'utc') * 1000),
                     (2, 11, 'r2', 't1', 'Eve', 'eve@example.com', 'Riunione', 'fattura di bob', '<p>x</p>',
                      unixepoch('2026-03-02 12:00', 'utc') * 1000),
                     (3, 12, 'r3', NULL, 'Bob Verdi', 'bob@shop.example', 'Ordine', 'C++ (nuovo)', NULL,
                      unixepoch('2026-03-03 23:30', 'utc') * 1000);
                 INSERT INTO cache.message_labels VALUES
                     (1, 'INBOX'), (1, 'L1'), (1, 'STARRED'), (2, 'UNREAD'), (3, 'L5');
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
    use crate::search::Place;

    /// After the last message of the fixture.
    const NOW: i64 = 1_775_000_000_000;

    fn of(account_id: Option<i64>, label: Option<&str>) -> Filters {
        Filters {
            account_id,
            label: label.map(String::from),
            ..Filters::default()
        }
    }

    fn subjects(database: &Database, query: &str, account: Option<i64>) -> Vec<String> {
        let found = find(database, query, &of(account, None), NOW, 50).unwrap();
        assert_eq!(found.total as usize, found.messages.len());
        found.messages.into_iter().map(|m| m.subject).collect()
    }

    #[test]
    fn lists_the_newest_first_up_to_the_limit() {
        let (_dir, database) = mail();
        let found = find(&database, "", &Filters::default(), NOW, 2).unwrap();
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
            ("label:\"da fare\"", vec!["Ordine", "Fattura"]),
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
        assert_eq!(message.recipients.len(), 2);
        assert_eq!(message.attachments[0].file_name, "a.pdf");
        assert!(message.summary.url.ends_with("#all/r1"));
        assert_eq!(read(&database, 99).unwrap(), None);
    }

    #[test]
    fn lists_whole_conversations_from_the_one_that_matches_latest() {
        let (_dir, database) = mail();
        let subjects = |query: &str, limit| {
            let found = find_threads(&database, query, &Filters::default(), NOW, limit).unwrap();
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

    #[test]
    fn tells_the_gmail_labels_of_each_message() {
        let (_dir, database) = mail();
        let found = find(&database, "", &Filters::default(), NOW, 50).unwrap();
        let fattura = &found.messages[2];
        assert_eq!(
            fattura.labels,
            [GmailLabel {
                name: "Da fare".into(),
                background: Some("#fb4c2f".into()),
                text: Some("#ffffff".into()),
            }]
        );
        assert!(fattura.starred && !fattura.important);
        assert!(found.messages[1].labels.is_empty() && !found.messages[1].starred);
    }

    #[test]
    fn filters_by_account_and_by_the_gmail_label_of_the_conversation() {
        let (_dir, database) = mail();
        let subjects = |filters: &Filters| -> Vec<String> {
            let found = find(&database, "", filters, NOW, 50).unwrap();
            found.messages.into_iter().map(|m| m.subject).collect()
        };
        assert_eq!(
            subjects(&of(None, Some("DA FARE"))),
            ["Ordine", "Riunione", "Fattura"]
        );
        assert_eq!(
            subjects(&of(Some(1), Some("Da fare"))),
            ["Riunione", "Fattura"]
        );
        assert!(subjects(&of(None, Some("Archivio"))).is_empty());
        let threads = find_threads(&database, "", &of(Some(2), None), NOW, 50).unwrap();
        assert_eq!(threads.total, 1);
    }

    #[test]
    fn tells_the_inbox_from_the_archive_by_conversation() {
        let (_dir, database) = mail();
        let subjects = |place| -> Vec<String> {
            let filters = Filters {
                place,
                ..Filters::default()
            };
            let found = find(&database, "", &filters, NOW, 50).unwrap();
            found.messages.into_iter().map(|m| m.subject).collect()
        };
        assert_eq!(subjects(Place::Inbox), ["Riunione", "Fattura"]);
        assert_eq!(subjects(Place::Archived), ["Ordine"]);
        assert_eq!(subjects(Place::All).len(), 3);
    }

    #[test]
    fn keeps_the_calendar_months_chosen() {
        let (_dir, database) = mail();
        let count = |months, now: &str| {
            let now: i64 = database
                .connection()
                .query_row("SELECT unixepoch(?1, 'utc') * 1000", [now], |row| {
                    row.get(0)
                })
                .unwrap();
            let filters = Filters {
                months,
                ..Filters::default()
            };
            find(&database, "", &filters, now, 50).unwrap().total
        };
        assert_eq!(count(Some(1), "2026-03-31 12:00"), 3);
        assert_eq!(count(Some(1), "2026-04-02 12:00"), 0);
        assert_eq!(count(Some(2), "2026-04-02 12:00"), 3);
        assert_eq!(count(None, "2027-01-01 12:00"), 3);
    }

    #[test]
    fn counts_the_messages_of_each_label_by_name() {
        let (_dir, database) = mail();
        let counted: Vec<_> = labels(&database)
            .unwrap()
            .into_iter()
            .map(|l| (l.label.name, l.messages))
            .collect();
        assert_eq!(counted, [("Archivio".into(), 0), ("Da fare".into(), 2)]);
    }
}
