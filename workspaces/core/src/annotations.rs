//! The tags and the notes of the user on the messages.

use rusqlite::{Connection, Error, OptionalExtension, Transaction, ffi, params};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{accounts::now, storage::Database};

/// The colours of the palette in the UI.
const COLORS: i64 = 8;

#[derive(Debug, Error)]
pub enum AnnotationError {
    #[error("the text is empty")]
    Empty,
    #[error("another tag has this name")]
    NameTaken,
    #[error("the tag or the message is no longer here")]
    Gone,
    #[error(transparent)]
    Database(Error),
}

impl From<Error> for AnnotationError {
    fn from(error: Error) -> Self {
        match &error {
            Error::SqliteFailure(failure, _)
                if failure.extended_code == ffi::SQLITE_CONSTRAINT_UNIQUE =>
            {
                Self::NameTaken
            }
            _ => Self::Database(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagLabel {
    pub id: i64,
    pub name: String,
    /// The position in the palette.
    pub color: i64,
}

/// A tag with what it is used for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tag {
    #[serde(flatten)]
    pub label: TagLabel,
    pub messages: i64,
    pub accounts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: i64,
    pub body: String,
    /// Unix milliseconds.
    pub created_at: i64,
}

pub fn tags(database: &Database) -> rusqlite::Result<Vec<Tag>> {
    let connection = database.connection();
    let mut accounts = connection.prepare(
        "SELECT DISTINCT a.email FROM message_tags mt
         JOIN message_refs r ON r.id = mt.message_ref_id
         JOIN accounts a ON a.id = r.account_id
         WHERE mt.tag_id = ?1 ORDER BY a.email COLLATE NOCASE",
    )?;
    connection
        .prepare(
            "SELECT t.id, t.name, t.color, count(mt.tag_id) FROM tags t
             LEFT JOIN message_tags mt ON mt.tag_id = t.id GROUP BY t.id ORDER BY t.name",
        )?
        .query_map([], |row| {
            let id = row.get(0)?;
            Ok(Tag {
                label: TagLabel {
                    id,
                    name: row.get(1)?,
                    color: row.get(2)?,
                },
                messages: row.get(3)?,
                accounts: accounts
                    .query_map([id], |row| row.get(0))?
                    .collect::<Result<_, _>>()?,
            })
        })?
        .collect()
}

/// The colour is the one that fewest tags have.
pub fn create_tag(database: &Database, name: &str) -> Result<(), AnnotationError> {
    insert_tag(database.connection(), &clean_name(name)?)?;
    Ok(())
}

pub fn update_tag(database: &Database, tag: &TagLabel) -> Result<(), AnnotationError> {
    let changed = database.connection().execute(
        "UPDATE tags SET name = ?2, color = ?3, updated_at = ?4 WHERE id = ?1",
        params![tag.id, clean_name(&tag.name)?, tag.color, now()],
    )?;
    found(changed)
}

/// Gives the messages of a tag to another one, and deletes it.
pub fn merge_tag(database: &mut Database, id: i64, into: i64) -> Result<(), AnnotationError> {
    if id == into {
        return Ok(());
    }
    let transaction = database.write()?;
    transaction.execute(
        "INSERT INTO message_tags (message_ref_id, tag_id, created_at)
         SELECT message_ref_id, ?2, created_at FROM message_tags WHERE tag_id = ?1
         ON CONFLICT DO NOTHING",
        [id, into],
    )?;
    found(transaction.execute("DELETE FROM tags WHERE id = ?1", [id])?)?;
    Ok(transaction.commit()?)
}

pub fn delete_tag(database: &mut Database, id: i64) -> Result<(), AnnotationError> {
    let transaction = database.write()?;
    found(transaction.execute("DELETE FROM tags WHERE id = ?1", [id])?)?;
    forget_unused_messages(&transaction)?;
    Ok(transaction.commit()?)
}

/// Puts a tag on a message, and creates it when there is none with this name.
pub fn tag_message(
    database: &mut Database,
    message_id: i64,
    name: &str,
) -> Result<(), AnnotationError> {
    let name = clean_name(name)?;
    let transaction = database.write()?;
    let message = message_ref(&transaction, message_id)?;
    let tag = transaction
        .query_row("SELECT id FROM tags WHERE name = ?1", [&name], |row| {
            row.get(0)
        })
        .optional()?
        .map_or_else(|| insert_tag(&transaction, &name), Ok)?;
    transaction.execute(
        "INSERT INTO message_tags (message_ref_id, tag_id, created_at) VALUES (?1, ?2, ?3)
         ON CONFLICT DO NOTHING",
        [message, tag, now()],
    )?;
    Ok(transaction.commit()?)
}

pub fn untag_message(
    database: &mut Database,
    message_id: i64,
    tag_id: i64,
) -> Result<(), AnnotationError> {
    let transaction = database.write()?;
    let message = message_ref(&transaction, message_id)?;
    transaction.execute(
        "DELETE FROM message_tags WHERE message_ref_id = ?1 AND tag_id = ?2",
        [message, tag_id],
    )?;
    forget_unused_messages(&transaction)?;
    Ok(transaction.commit()?)
}

/// The notes on a message, from the oldest.
pub fn notes(database: &Database, message_id: i64) -> rusqlite::Result<Vec<Note>> {
    database
        .connection()
        .prepare(
            "SELECT n.id, n.body, n.created_at FROM cache.messages m
             JOIN cache.accounts ca ON ca.id = m.account_id
             JOIN main.accounts a ON a.provider = ca.provider AND a.fingerprint = ca.fingerprint
             JOIN main.message_refs r
               ON r.account_id = a.id AND r.remote_message_id = m.remote_message_id
             JOIN main.notes n ON n.message_ref_id = r.id
             WHERE m.id = ?1 ORDER BY n.created_at, n.id",
        )?
        .query_map([message_id], |row| {
            Ok(Note {
                id: row.get(0)?,
                body: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?
        .collect()
}

pub fn add_note(
    database: &mut Database,
    message_id: i64,
    body: &str,
) -> Result<(), AnnotationError> {
    let body = clean_body(body)?;
    let transaction = database.write()?;
    let message = message_ref(&transaction, message_id)?;
    transaction.execute(
        "INSERT INTO notes (message_ref_id, body, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
        params![message, body, now()],
    )?;
    Ok(transaction.commit()?)
}

pub fn update_note(database: &Database, id: i64, body: &str) -> Result<(), AnnotationError> {
    let changed = database.connection().execute(
        "UPDATE notes SET body = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, clean_body(body)?, now()],
    )?;
    found(changed)
}

pub fn delete_note(database: &mut Database, id: i64) -> Result<(), AnnotationError> {
    let transaction = database.write()?;
    found(transaction.execute("DELETE FROM notes WHERE id = ?1", [id])?)?;
    forget_unused_messages(&transaction)?;
    Ok(transaction.commit()?)
}

fn clean_body(body: &str) -> Result<&str, AnnotationError> {
    let body = body.trim();
    if body.is_empty() {
        return Err(AnnotationError::Empty);
    }
    Ok(body)
}

/// Without the double quotes, which the search language uses around names.
fn clean_name(name: &str) -> Result<String, AnnotationError> {
    let name = name.replace('"', " ");
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(AnnotationError::Empty);
    }
    Ok(name)
}

fn insert_tag(connection: &Connection, name: &str) -> rusqlite::Result<i64> {
    let used: Vec<i64> = connection
        .prepare("SELECT color FROM tags")?
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    let color = (0..COLORS).min_by_key(|color| used.iter().filter(|used| *used == color).count());
    connection.query_row(
        "INSERT INTO tags (name, color, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)
         RETURNING id",
        params![name, color, now()],
        |row| row.get(0),
    )
}

/// The stable reference to a downloaded message, created the first time.
fn message_ref(transaction: &Transaction, message_id: i64) -> Result<i64, AnnotationError> {
    transaction
        .query_row(
            "INSERT INTO main.message_refs (account_id, remote_message_id, rfc_message_id)
             SELECT a.id, m.remote_message_id, m.rfc_message_id FROM cache.messages m
             JOIN cache.accounts ca ON ca.id = m.account_id
             JOIN main.accounts a ON a.provider = ca.provider AND a.fingerprint = ca.fingerprint
             WHERE m.id = ?1
             ON CONFLICT (account_id, remote_message_id)
             DO UPDATE SET rfc_message_id = coalesce(excluded.rfc_message_id, rfc_message_id)
             RETURNING id",
            [message_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(AnnotationError::Gone)
}

/// An account is kept after its removal only for the messages that still carry something.
pub(crate) fn forget_unused_messages(transaction: &Transaction) -> rusqlite::Result<()> {
    transaction.execute(
        "DELETE FROM message_refs
         WHERE NOT EXISTS (SELECT 1 FROM notes n WHERE n.message_ref_id = message_refs.id)
           AND NOT EXISTS (SELECT 1 FROM message_tags t WHERE t.message_ref_id = message_refs.id)",
        [],
    )?;
    Ok(())
}

fn found(changed: usize) -> Result<(), AnnotationError> {
    if changed == 0 {
        return Err(AnnotationError::Gone);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        messages::{find, read, testing::mail},
        search::Filters,
    };

    fn names(database: &Database, message: i64) -> Vec<String> {
        let message = read(database, message).unwrap().unwrap();
        message.summary.tags.into_iter().map(|t| t.name).collect()
    }

    fn subjects(database: &Database, query: &str) -> Vec<String> {
        let found = find(database, query, &Filters::default(), 0, 50).unwrap();
        found.messages.into_iter().map(|m| m.subject).collect()
    }

    fn references(database: &Database) -> i64 {
        database
            .connection()
            .query_row("SELECT count(*) FROM message_refs", [], |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn creates_a_tag_once_and_shares_it_between_accounts() {
        let (_dir, mut database) = mail();
        tag_message(&mut database, 1, "  Da   \"pagare\" ").unwrap();
        tag_message(&mut database, 1, "da pagare").unwrap();
        tag_message(&mut database, 3, "DA PAGARE").unwrap();
        tag_message(&mut database, 3, "Alfa").unwrap();

        assert_eq!(names(&database, 1), ["Da pagare"]);
        assert_eq!(names(&database, 3), ["Alfa", "Da pagare"]);
        let tags = tags(&database).unwrap();
        assert_eq!(tags.len(), 2);
        assert_eq!(tags[1].messages, 2);
        assert_eq!(tags[1].accounts, ["ada@example.com", "work@example.com"]);
        assert_ne!(tags[0].label.color, tags[1].label.color);
    }

    #[test]
    fn finds_by_tag_and_note() {
        let (_dir, mut database) = mail();
        tag_message(&mut database, 1, "Da pagare").unwrap();
        add_note(&mut database, 3, "Chiamare il fornitore").unwrap();

        assert_eq!(subjects(&database, "tag:\"da pagare\""), ["Fattura"]);
        assert_eq!(subjects(&database, "tag:pagare"), [""; 0]);
        assert_eq!(subjects(&database, "has:note"), ["Ordine"]);
        assert_eq!(subjects(&database, "fornitore"), ["Ordine"]);
        assert_eq!(
            subjects(&database, "-has:note -tag:\"Da pagare\""),
            ["Riunione"]
        );
    }

    #[test]
    fn keeps_notes_in_order_and_refuses_empty_ones() {
        let (_dir, mut database) = mail();
        add_note(&mut database, 1, " first\nline ").unwrap();
        add_note(&mut database, 1, "second").unwrap();
        assert!(matches!(
            add_note(&mut database, 1, " \n"),
            Err(AnnotationError::Empty)
        ));

        let message = read(&database, 1).unwrap().unwrap();
        let bodies: Vec<_> = message.notes.iter().map(|n| n.body.as_str()).collect();
        assert_eq!(bodies, ["first\nline", "second"]);
        assert!(message.summary.has_notes);
    }

    #[test]
    fn changes_the_text_of_a_note() {
        let (_dir, mut database) = mail();
        add_note(&mut database, 1, "first").unwrap();
        let note = notes(&database, 1).unwrap().remove(0);

        update_note(&database, note.id, " changed ").unwrap();
        let changed = notes(&database, 1).unwrap().remove(0);
        assert_eq!(changed.body, "changed");
        assert_eq!(changed.created_at, note.created_at);
        assert!(matches!(
            update_note(&database, note.id, " "),
            Err(AnnotationError::Empty)
        ));
        assert!(matches!(
            update_note(&database, 99, "text"),
            Err(AnnotationError::Gone)
        ));
    }

    #[test]
    fn forgets_a_message_with_nothing_left_on_it() {
        let (_dir, mut database) = mail();
        tag_message(&mut database, 1, "Alfa").unwrap();
        add_note(&mut database, 1, "note").unwrap();
        let tag = tags(&database).unwrap()[0].label.id;

        untag_message(&mut database, 1, tag).unwrap();
        assert_eq!(references(&database), 1);
        let note = notes(&database, 1).unwrap()[0].id;
        delete_note(&mut database, note).unwrap();
        assert_eq!(references(&database), 0);

        tag_message(&mut database, 1, "Alfa").unwrap();
        delete_tag(&mut database, tag).unwrap();
        assert_eq!(references(&database), 0);
        assert!(tags(&database).unwrap().is_empty());
    }

    #[test]
    fn renames_and_merges_tags() {
        let (_dir, mut database) = mail();
        for (message, tag) in [(1, "Alfa"), (1, "Beta"), (2, "Beta")] {
            tag_message(&mut database, message, tag).unwrap();
        }
        let [alfa, beta] = [0, 1].map(|i| tags(&database).unwrap()[i].label.clone());

        let taken = TagLabel {
            name: "ALFA".into(),
            ..beta.clone()
        };
        assert!(matches!(
            update_tag(&database, &taken),
            Err(AnnotationError::NameTaken)
        ));
        let renamed = TagLabel {
            id: alfa.id,
            name: "Gamma".into(),
            color: 7,
        };
        update_tag(&database, &renamed).unwrap();
        merge_tag(&mut database, beta.id, alfa.id).unwrap();

        let left = tags(&database).unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].label, renamed);
        assert_eq!(left[0].messages, 2);
    }

    #[test]
    fn refuses_what_is_gone() {
        let (_dir, mut database) = mail();
        tag_message(&mut database, 1, "Alfa").unwrap();
        let alfa = tags(&database).unwrap()[0].label.id;

        assert!(matches!(
            tag_message(&mut database, 99, "Alfa"),
            Err(AnnotationError::Gone)
        ));
        assert!(merge_tag(&mut database, alfa, 99).is_err());
        assert_eq!(names(&database, 1), ["Alfa"]);
    }
}
