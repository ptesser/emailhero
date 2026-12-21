use std::collections::{BTreeSet, HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, params, params_from_iter, types::Value};
use serde::Serialize;

use super::{Embedder, SemanticError, dot, index::floats, normalized};
use crate::{
    annotations::TagLabel,
    messages::{SOURCE, THREAD},
    search::{Conditions, Filters},
    storage::Database,
};

/// The conversations closest to the topic that a graph can still show.
const SHOWN: usize = 50;
/// Below it, for bge-m3, a conversation is about something else: unrelated topics reach 0.47.
const RELATED: f32 = 0.5;
/// Two conversations closer than this are linked, each to at most `LINKS_EACH` others.
const LINKED: f32 = 0.6;
const STRONG: f32 = 0.75;
const LINKS_EACH: usize = 4;

/// The conversations about a topic, closest first, and how they are linked to each other.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Topic {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    /// The last message.
    pub message_id: i64,
    pub subject: String,
    /// Who wrote or got its messages, the user left out.
    pub people: Vec<String>,
    pub messages: i64,
    /// Unix milliseconds.
    pub first_at: i64,
    pub last_at: i64,
    /// How close it is to the topic, from 0 to 1.
    pub score: f32,
    /// Its first tag by name.
    pub tag: Option<TagLabel>,
}

/// Between two nodes, by their position.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub similarity: f32,
    pub strong: bool,
    pub shared_people: usize,
}

type Thread = (i64, String);

/// Of one account, by its id in workspace.db, or of all.
pub fn topic(
    database: &Database,
    embedder: &dyn Embedder,
    model: &str,
    query: &str,
    filters: &Filters,
    now: i64,
) -> Result<Topic, SemanticError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Topic::default());
    }
    let wanted = normalized(
        embedder
            .embed(model, &[query.to_string()])?
            .pop()
            .unwrap_or_default(),
    );
    let connection = database.connection();
    let mut closest: Vec<(f32, Thread, Vec<f32>)> = conversations(connection, model, filters, now)?
        .into_iter()
        .map(|(thread, vector)| (dot(&wanted, &vector), thread, vector))
        .filter(|(score, ..)| *score >= RELATED)
        .collect();
    closest.sort_by(|one, other| other.0.total_cmp(&one.0));
    closest.truncate(SHOWN);

    let mut nodes = Vec::with_capacity(closest.len());
    let mut people = Vec::with_capacity(closest.len());
    for (score, thread, _) in &closest {
        let (node, addresses) = describe(connection, thread, *score)?;
        nodes.push(node);
        people.push(addresses);
    }
    let vectors: Vec<&[f32]> = closest
        .iter()
        .map(|(.., vector)| vector.as_slice())
        .collect();
    Ok(Topic {
        edges: edges(&vectors, &people),
        nodes,
    })
}

/// The mean of the messages of each conversation.
fn conversations(
    connection: &Connection,
    model: &str,
    filters: &Filters,
    now: i64,
) -> rusqlite::Result<HashMap<Thread, Vec<f32>>> {
    let mut conditions = Conditions::default();
    filters.add_with_months(&mut conditions, now);
    let chosen = conditions.after_others();
    let parameters = std::iter::once(Value::from(model.to_string())).chain(conditions.parameters);
    let mut sums: HashMap<Thread, Vec<f32>> = HashMap::new();
    let mut statement = connection.prepare(&format!(
        "SELECT m.account_id, {THREAD}, v.vector FROM {SOURCE}
         JOIN vectors.vectors v ON v.provider = ca.provider AND v.fingerprint = ca.fingerprint
             AND v.remote_message_id = m.remote_message_id
         WHERE v.model = ? AND length(v.vector) > 0{chosen}"
    ))?;
    let mut rows = statement.query(params_from_iter(parameters))?;
    while let Some(row) = rows.next()? {
        let vector = floats(row.get_ref(2)?.as_blob()?);
        let sum = sums
            .entry((row.get(0)?, row.get(1)?))
            .or_insert_with(|| vec![0.0; vector.len()]);
        sum.iter_mut()
            .zip(vector)
            .for_each(|(total, x)| *total += x);
    }
    Ok(sums
        .into_iter()
        .map(|(thread, sum)| (thread, normalized(sum)))
        .collect())
}

fn describe(
    connection: &Connection,
    (account, thread): &Thread,
    score: f32,
) -> rusqlite::Result<(Node, HashSet<String>)> {
    let mut messages = connection.prepare_cached(&format!(
        "SELECT m.id, m.subject, m.sent_at, m.sender_name, lower(m.sender_address), lower(a.email)
         FROM {SOURCE} WHERE m.account_id = ?1 AND {THREAD} = ?2 ORDER BY m.sent_at, m.id"
    ))?;
    let mut recipients = connection.prepare_cached(
        "SELECT name, lower(address) FROM cache.message_recipients
         WHERE message_id = ?1 ORDER BY kind, position",
    )?;
    let mut node = Node {
        message_id: 0,
        subject: String::new(),
        people: Vec::new(),
        messages: 0,
        first_at: i64::MAX,
        last_at: 0,
        score,
        tag: None,
    };
    let mut addresses = HashSet::new();
    let mut rows = messages.query(params![account, thread])?;
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let subject: String = row.get(1)?;
        let sent_at: i64 = row.get(2)?;
        let own: String = row.get(5)?;
        if node.subject.is_empty() {
            node.subject = subject;
        }
        node.message_id = id;
        node.messages += 1;
        node.first_at = node.first_at.min(sent_at);
        node.last_at = node.last_at.max(sent_at);
        let mut met = vec![(row.get::<_, String>(3)?, row.get::<_, String>(4)?)];
        met.extend(
            recipients
                .query_map([id], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?,
        );
        for (name, address) in met {
            if address != own && !address.is_empty() && addresses.insert(address.clone()) {
                node.people
                    .push(if name.is_empty() { address } else { name });
            }
        }
    }
    node.tag = first_tag(connection, *account, thread)?;
    Ok((node, addresses))
}

fn first_tag(
    connection: &Connection,
    account: i64,
    thread: &str,
) -> rusqlite::Result<Option<TagLabel>> {
    connection
        .prepare_cached(&format!(
            "SELECT t.id, t.name, t.color FROM {SOURCE}
             JOIN main.message_refs r
                 ON r.account_id = a.id AND r.remote_message_id = m.remote_message_id
             JOIN main.message_tags mt ON mt.message_ref_id = r.id
             JOIN main.tags t ON t.id = mt.tag_id
             WHERE m.account_id = ?1 AND {THREAD} = ?2
             ORDER BY t.name COLLATE NOCASE LIMIT 1"
        ))?
        .query_row(params![account, thread], |row| {
            Ok(TagLabel {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
            })
        })
        .optional()
}

/// The closest links of each conversation, so that the graph stays readable.
fn edges(vectors: &[&[f32]], people: &[HashSet<String>]) -> Vec<Edge> {
    let mut kept = BTreeSet::new();
    for (one, vector) in vectors.iter().enumerate() {
        let mut near: Vec<(f32, usize)> = vectors
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != one)
            .map(|(other, them)| (dot(vector, them), other))
            .filter(|(similarity, _)| *similarity >= LINKED)
            .collect();
        near.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, other) in near.into_iter().take(LINKS_EACH) {
            kept.insert((one.min(other), one.max(other)));
        }
    }
    kept.into_iter()
        .map(|(from, to)| {
            let similarity = dot(vectors[from], vectors[to]);
            Edge {
                from,
                to,
                similarity,
                strong: similarity >= STRONG,
                shared_people: people[from].intersection(&people[to]).count(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::semantic::index::{
        index,
        tests::{Mail, Words},
    };
    use std::sync::atomic::AtomicBool;

    fn of_account(account_id: i64) -> Filters {
        Filters {
            account_id: Some(account_id),
            ..Filters::default()
        }
    }

    fn indexed() -> Mail {
        let mut mail = Mail::new();
        mail.add(1, "t1", "bob@example.com", "La fattura di novembre", &[]);
        mail.add(2, "t1", "ada@example.com", "Pagata la fattura", &["SENT"]);
        mail.add(3, "t2", "bob@example.com", "Fattura sbagliata", &[]);
        mail.add(4, "t3", "eve@example.com", "Il treno delle 7", &[]);
        mail.database
            .connection()
            .execute_batch(
                "INSERT INTO cache.message_recipients VALUES (2, 'to', 0, 'Bob', 'Bob@example.com');
                 INSERT INTO tags (id, name, color, created_at, updated_at)
                 VALUES (1, 'Da pagare', 0, 0, 0), (2, 'Casa', 1, 0, 0);
                 INSERT INTO message_refs (id, account_id, remote_message_id) VALUES (1, 1, 'r2');
                 INSERT INTO message_tags (message_ref_id, tag_id, created_at) VALUES (1, 1, 0), (1, 2, 0);",
            )
            .unwrap();
        index(
            &mut mail.database,
            &Words::default(),
            "m",
            &AtomicBool::new(false),
        )
        .unwrap();
        mail
    }

    #[test]
    fn finds_the_conversations_of_a_topic_and_links_them() {
        let mail = indexed();

        let topic = topic(
            &mail.database,
            &Words::default(),
            "m",
            "fattura",
            &Filters::default(),
            0,
        )
        .unwrap();

        let subjects: Vec<_> = topic
            .nodes
            .iter()
            .map(|node| node.subject.as_str())
            .collect();
        assert_eq!(subjects.len(), 2, "the train is about something else");
        let conversation = topic
            .nodes
            .iter()
            .find(|node| node.subject == "Subject t1")
            .unwrap();
        assert_eq!(
            (
                conversation.message_id,
                conversation.messages,
                conversation.first_at,
                conversation.last_at
            ),
            (2, 2, 1000, 2000)
        );
        assert_eq!(conversation.people, ["bob@example.com"]);
        assert_eq!(conversation.tag.as_ref().unwrap().name, "Casa");
        assert!(conversation.score > 0.9);
        assert_eq!(topic.edges.len(), 1);
        let edge = &topic.edges[0];
        assert!(edge.strong && edge.similarity > 0.9);
        assert_eq!(edge.shared_people, 1);
    }

    #[test]
    fn keeps_to_one_account_and_needs_a_topic() {
        let mail = indexed();
        let words = Words::default();

        let other = topic(&mail.database, &words, "m", "fattura", &of_account(2), 0).unwrap();
        let empty = topic(&mail.database, &words, "m", "  ", &Filters::default(), 0).unwrap();

        assert_eq!(other, Topic::default());
        assert_eq!(empty, Topic::default());
        assert!(words.sent.borrow().iter().all(|text| text == "fattura"));
    }

    #[test]
    fn links_each_conversation_only_to_its_closest() {
        let vectors: Vec<Vec<f32>> = (0..7)
            .map(|i| normalized(vec![1.0, i as f32 * 0.01]))
            .collect();
        let slices: Vec<&[f32]> = vectors.iter().map(Vec::as_slice).collect();
        let people = vec![HashSet::new(); 7];

        let edges = edges(&slices, &people);

        let of_first = edges
            .iter()
            .filter(|edge| edge.from == 0 || edge.to == 0)
            .count();
        assert!(of_first <= LINKS_EACH + 2, "{of_first}");
        assert!(edges.len() < 7 * 6 / 2);
    }
}
