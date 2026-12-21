use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{Connection, params};
use serde::Serialize;

use super::{Embedder, SemanticError, normalized};
use crate::{
    mail_text::{AUTOMATIC_LABELS, is_machine, own_lines},
    storage::Database,
};

/// Texts sent to the model at once.
const BATCH: i64 = 32;
/// The start of a message tells what it is about; the rest would only slow the model.
const LONGEST: usize = 2000;

/// The messages that count, drafts left out, and whether the model has read each.
const MESSAGES: &str = "cache.messages m
    JOIN cache.accounts ca ON ca.id = m.account_id
    LEFT JOIN vectors.vectors v ON v.provider = ca.provider AND v.fingerprint = ca.fingerprint
        AND v.remote_message_id = m.remote_message_id AND v.model = ?1
    WHERE NOT EXISTS (SELECT 1 FROM cache.message_labels l
                      WHERE l.message_id = m.id AND l.remote_label_id = 'DRAFT')";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub done: i64,
    pub total: i64,
}

pub fn progress(database: &Database, model: &str) -> rusqlite::Result<Progress> {
    database.connection().query_row(
        &format!("SELECT count(v.id), count(*) FROM {MESSAGES}"),
        [model],
        |row| {
            Ok(Progress {
                done: row.get(0)?,
                total: row.get(1)?,
            })
        },
    )
}

struct Pending {
    provider: String,
    fingerprint: String,
    remote_message_id: String,
    /// None for mail nobody wrote for the user, or with nothing to read.
    text: Option<String>,
}

/// Reads the messages the model has not read yet, from the latest, until none is left or the work
/// is cancelled. Returns how many it read.
pub fn index(
    database: &mut Database,
    embedder: &dyn Embedder,
    model: &str,
    cancelled: &AtomicBool,
) -> Result<usize, SemanticError> {
    let mut read = 0;
    while !cancelled.load(Ordering::Relaxed) {
        let batch = pending(database.connection(), model)?;
        if batch.is_empty() {
            break;
        }
        let texts: Vec<String> = batch.iter().filter_map(|item| item.text.clone()).collect();
        let mut vectors = if texts.is_empty() {
            Vec::new()
        } else {
            embedder.embed(model, &texts)?
        }
        .into_iter();

        let transaction = database.write()?;
        let mut store = transaction.prepare(
            "INSERT OR REPLACE INTO vectors.vectors
                 (provider, fingerprint, remote_message_id, model, vector)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for item in &batch {
            let vector = match item.text {
                Some(_) => bytes(&normalized(vectors.next().unwrap_or_default())),
                None => Vec::new(),
            };
            store.execute(params![
                item.provider,
                item.fingerprint,
                item.remote_message_id,
                model,
                vector
            ])?;
        }
        drop(store);
        transaction.commit()?;
        read += batch.len();
    }
    Ok(read)
}

fn pending(connection: &Connection, model: &str) -> rusqlite::Result<Vec<Pending>> {
    connection
        .prepare(&format!(
            "SELECT ca.provider, ca.fingerprint, m.remote_message_id, m.subject, m.body_text,
                 lower(m.sender_address), EXISTS (
                     SELECT 1 FROM cache.message_labels l
                     WHERE l.message_id = m.id AND l.remote_label_id IN ({AUTOMATIC_LABELS}))
             FROM {MESSAGES} AND v.id IS NULL
             ORDER BY m.sent_at DESC LIMIT ?2"
        ))?
        .query_map(params![model, BATCH], |row| {
            let sender: String = row.get(5)?;
            let automatic: bool = row.get(6)?;
            let text = readable(&row.get::<_, String>(3)?, &row.get::<_, String>(4)?);
            Ok(Pending {
                provider: row.get(0)?,
                fingerprint: row.get(1)?,
                remote_message_id: row.get(2)?,
                text: (!automatic && !is_machine(&sender))
                    .then_some(text)
                    .flatten(),
            })
        })?
        .collect()
}

/// The subject and what the writer wrote, without quoted mail and signature.
fn readable(subject: &str, body: &str) -> Option<String> {
    let own: Vec<&str> = own_lines(body).filter(|line| !line.is_empty()).collect();
    if own.is_empty() && subject.trim().is_empty() {
        return None;
    }
    let text = format!("{}\n\n{}", subject.trim(), own.join("\n"));
    Some(text.chars().take(LONGEST).collect())
}

pub(super) fn bytes(vector: &[f32]) -> Vec<u8> {
    vector.iter().flat_map(|x| x.to_le_bytes()).collect()
}

pub(super) fn floats(bytes: &[u8]) -> Vec<f32> {
    let (chunks, _) = bytes.as_chunks::<4>();
    chunks
        .iter()
        .map(|chunk| f32::from_le_bytes(*chunk))
        .collect()
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::cell::RefCell;
    use tempfile::TempDir;

    /// A model that reads each text as how many times it has the words "fattura" and "treno".
    #[derive(Default)]
    pub struct Words {
        pub sent: RefCell<Vec<String>>,
    }

    impl Embedder for Words {
        fn embed(&self, _: &str, texts: &[String]) -> Result<Vec<Vec<f32>>, SemanticError> {
            self.sent.borrow_mut().extend(texts.iter().cloned());
            Ok(texts
                .iter()
                .map(|text| {
                    let text = text.to_lowercase();
                    let count = |word| text.matches(word).count() as f32;
                    vec![count("fattura"), count("treno"), 0.1]
                })
                .collect())
        }
    }

    pub struct Mail {
        _dir: TempDir,
        pub database: Database,
    }

    impl Mail {
        pub fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let database = Database::open_in(&dir);
            database
                .connection()
                .execute_batch(
                    "INSERT INTO accounts (id, provider, fingerprint, email, created_at)
                     VALUES (1, 'gmail', 'f1', 'ada@example.com', 0);
                     INSERT INTO cache.accounts VALUES (11, 'gmail', 'f1');",
                )
                .unwrap();
            Self {
                _dir: dir,
                database,
            }
        }

        /// Returns the id of the message.
        pub fn add(&self, id: i64, thread: &str, sender: &str, body: &str, labels: &[&str]) -> i64 {
            let connection = self.database.connection();
            connection
                .execute(
                    "INSERT INTO cache.messages (id, account_id, remote_message_id, remote_thread_id,
                         sender_name, sender_address, subject, body_text, sent_at)
                     VALUES (?1, 11, 'r' || ?1, ?2, '', ?3, 'Subject ' || ?2, ?4, ?1 * 1000)",
                    params![id, thread, sender, body],
                )
                .unwrap();
            for label in labels {
                connection
                    .execute(
                        "INSERT INTO cache.message_labels VALUES (?1, ?2)",
                        params![id, label],
                    )
                    .unwrap();
            }
            id
        }
    }

    #[test]
    fn keeps_what_the_writer_wrote() {
        let text = readable(" Treno ", "Ciao,\n\nci vediamo?\n-- \nAda\n").unwrap();
        assert_eq!(text, "Treno\n\nCiao,\nci vediamo?");
        assert_eq!(readable("", "> only quoted"), None);
        assert_eq!(
            readable("", &"a".repeat(5000)).unwrap().chars().count(),
            LONGEST
        );
    }

    #[test]
    fn reads_each_message_once_from_the_latest() {
        let mut mail = Mail::new();
        mail.add(1, "t1", "bob@example.com", "La fattura di novembre", &[]);
        mail.add(2, "t2", "bob@example.com", "Il treno delle 7", &[]);
        mail.add(3, "t3", "no-reply@shop.example", "Fattura pronta", &[]);
        mail.add(
            4,
            "t4",
            "news@shop.example",
            "Offerte",
            &["CATEGORY_PROMOTIONS"],
        );
        mail.add(5, "t5", "ada@example.com", "Bozza", &["DRAFT"]);
        let words = Words::default();
        let never = AtomicBool::new(false);
        let model = "bge-m3";
        assert_eq!(
            progress(&mail.database, model).unwrap(),
            Progress { done: 0, total: 4 }
        );

        let read = index(&mut mail.database, &words, model, &never).unwrap();

        assert_eq!(read, 4);
        assert_eq!(
            *words.sent.borrow(),
            [
                "Subject t2\n\nIl treno delle 7",
                "Subject t1\n\nLa fattura di novembre"
            ]
        );
        assert_eq!(
            progress(&mail.database, model).unwrap(),
            Progress { done: 4, total: 4 }
        );
        mail.add(6, "t1", "bob@example.com", "Pagata la fattura", &[]);
        assert_eq!(index(&mut mail.database, &words, model, &never).unwrap(), 1);
        assert_eq!(
            index(&mut mail.database, &words, "other", &never).unwrap(),
            5
        );
    }

    #[test]
    fn stops_when_cancelled_and_keeps_the_work_done() {
        let mut mail = Mail::new();
        mail.add(1, "t1", "bob@example.com", "La fattura", &[]);
        let cancelled = AtomicBool::new(true);

        let read = index(&mut mail.database, &Words::default(), "bge-m3", &cancelled).unwrap();

        assert_eq!(read, 0);
    }

    #[test]
    fn stores_unit_vectors() {
        let mut mail = Mail::new();
        mail.add(1, "t1", "bob@example.com", "fattura fattura", &[]);
        index(
            &mut mail.database,
            &Words::default(),
            "bge-m3",
            &AtomicBool::new(false),
        )
        .unwrap();

        let stored: Vec<u8> = mail
            .database
            .connection()
            .query_row("SELECT vector FROM vectors.vectors", [], |row| row.get(0))
            .unwrap();
        let vector = floats(&stored);
        assert_eq!(vector.len(), 3);
        assert!((vector.iter().map(|x| x * x).sum::<f32>() - 1.0).abs() < 1e-6);
    }
}
