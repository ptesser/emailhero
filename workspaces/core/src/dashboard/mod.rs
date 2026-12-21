//! Figures on the downloaded mail.

use std::collections::{BTreeMap, HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, params, params_from_iter};
use serde::Serialize;

use crate::{
    annotations::TagLabel,
    mail_text::{AUTOMATIC_LABELS, asks, is_machine},
    messages::{GmailLabel, LabelCount, SOURCE, THREAD},
    search::{Conditions, Filters, earlier_months},
    storage::Database,
};

const DAY: i64 = 24 * 60 * 60 * 1000;
/// A reply is not late before this.
const PATIENCE: i64 = 2 * DAY;
const TOP_SENDERS: usize = 5;
const LISTED_THREADS: usize = 50;
const TOP_LABELS: usize = 10;

/// What to look at.
#[derive(Debug, Clone, Default)]
pub struct Scope {
    /// With all the mail, the months from the oldest message.
    pub filters: Filters,
    /// The Gmail label of the conversations where the user waits for a reply.
    pub waiting_label: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    /// The first day, as `2026-01-01`.
    pub since: String,
    /// The days with mail in them, from the first message in the period to now.
    pub days: i64,
    pub received: i64,
    pub sent: i64,
    /// Received messages that Gmail had as unread at the last sync.
    pub unread: i64,
    /// The median time the user takes to reply; None when they never did.
    pub reply_minutes: Option<i64>,
    pub months: Vec<Month>,
    pub senders: Vec<Sender>,
    /// Received messages by day of the week, from Monday, and by two hours.
    pub arrivals: [[i64; 12]; 7],
    pub waiting_for_user: Waiting,
    pub waiting_for_others: Waiting,
    pub tags: Vec<TagCount>,
    /// The Gmail labels with the most messages, system labels and categories left out.
    pub labels: Vec<LabelCount>,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Month {
    /// As `2026-01`.
    pub month: String,
    pub received: i64,
    pub sent: i64,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Sender {
    pub name: String,
    pub address: String,
    pub messages: i64,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct TagCount {
    pub tag: TagLabel,
    pub messages: i64,
}

/// Conversations without a reply, from the latest.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Waiting {
    pub total: usize,
    pub threads: Vec<WaitingThread>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WaitingThread {
    /// The last message.
    pub message_id: i64,
    pub subject: String,
    /// Whoever wrote it, or got it from the user.
    pub person: String,
    /// Unix milliseconds.
    pub sent_at: i64,
    /// The conversation is here for its label, not for a question.
    pub by_label: bool,
}

struct Message {
    id: i64,
    thread: (i64, String),
    sent_at: i64,
    sender: String,
    mine: bool,
    unread: bool,
}

/// The figures of a period that ends now, in Unix milliseconds. Drafts do not count.
pub fn read(database: &Database, scope: &Scope, now: i64) -> rusqlite::Result<Dashboard> {
    let connection = database.connection();
    let messages = all_messages(connection, &scope.filters)?;
    let months = match scope.filters.months {
        Some(months) => months,
        None => months_back_to(connection, messages.iter().map(|m| m.sent_at).min(), now)?,
    };
    let (since, since_day) = first_moment(connection, months, now)?;
    let in_period = || messages.iter().filter(|message| message.sent_at >= since);

    let mut months = empty_months(connection, &since_day, months)?;
    let mut arrivals = [[0; 12]; 7];
    let mut clock = connection
        .prepare("SELECT strftime('%Y-%m %u %H', ?1 / 1000, 'unixepoch', 'localtime')")?;
    let mut senders: HashMap<&str, (i64, &Message)> = HashMap::new();
    let mut unread = 0;
    for message in in_period() {
        let moment: String = clock.query_row([message.sent_at], |row| row.get(0))?;
        let month = months.entry(moment[..7].to_string()).or_default();
        if message.mine {
            month.1 += 1;
            continue;
        }
        month.0 += 1;
        unread += i64::from(message.unread);
        let day: usize = moment[8..9].parse().unwrap_or(1);
        let hour: usize = moment[10..12].parse().unwrap_or(0);
        arrivals[day - 1][hour / 2] += 1;
        let sender = senders.entry(&message.sender).or_insert((0, message));
        sender.0 += 1;
        if message.sent_at > sender.1.sent_at {
            sender.1 = message;
        }
    }
    let months: Vec<Month> = months
        .into_iter()
        .map(|(month, (received, sent))| Month {
            month,
            received,
            sent,
        })
        .collect();
    let first = in_period().map(|message| message.sent_at).min();
    let (waiting_for_user, waiting_for_others) = waiting(connection, &messages, scope, since, now)?;
    Ok(Dashboard {
        since: since_day,
        days: first.map_or(1, |first| (now - first) / DAY + 1),
        received: months.iter().map(|month| month.received).sum(),
        sent: months.iter().map(|month| month.sent).sum(),
        unread,
        reply_minutes: median_reply(&messages, since),
        months,
        senders: top_senders(connection, senders)?,
        arrivals,
        waiting_for_user,
        waiting_for_others,
        tags: tags(connection, &scope.filters, since)?,
        labels: labels(connection, &scope.filters, since)?,
    })
}

fn first_moment(connection: &Connection, months: u32, now: i64) -> rusqlite::Result<(i64, String)> {
    connection.query_row(
        "SELECT unixepoch(first, 'utc') * 1000, first FROM
         (SELECT date(?1 / 1000, 'unixepoch', 'localtime', 'start of month', ?2) AS first)",
        params![now, earlier_months(months)],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
}

/// The calendar months from the one of the oldest message to the current one.
fn months_back_to(connection: &Connection, oldest: Option<i64>, now: i64) -> rusqlite::Result<u32> {
    let Some(oldest) = oldest else {
        return Ok(1);
    };
    connection.query_row(
        "SELECT max(1, (strftime('%Y', ?2 / 1000, 'unixepoch', 'localtime')
                      - strftime('%Y', ?1 / 1000, 'unixepoch', 'localtime')) * 12
                     + strftime('%m', ?2 / 1000, 'unixepoch', 'localtime')
                     - strftime('%m', ?1 / 1000, 'unixepoch', 'localtime') + 1)",
        params![oldest, now],
        |row| row.get(0),
    )
}

/// The conditions of the filters but the months, as the figures go back to see replies.
fn chosen(filters: &Filters) -> (String, Conditions) {
    let mut conditions = Conditions::default();
    filters.add_to(&mut conditions);
    (conditions.after_others(), conditions)
}

fn empty_months(
    connection: &Connection,
    first_day: &str,
    months: u32,
) -> rusqlite::Result<BTreeMap<String, (i64, i64)>> {
    let mut month = connection.prepare("SELECT strftime('%Y-%m', ?1, ?2)")?;
    (0..months.max(1))
        .map(|later| {
            let name = month.query_row(params![first_day, format!("+{later} months")], |row| {
                row.get(0)
            })?;
            Ok((name, (0, 0)))
        })
        .collect()
}

/// Conversation by conversation, each from its oldest message.
fn all_messages(connection: &Connection, filters: &Filters) -> rusqlite::Result<Vec<Message>> {
    let (chosen, conditions) = chosen(filters);
    connection
        .prepare(&format!(
            "SELECT m.id, m.account_id, {THREAD}, m.sent_at, lower(m.sender_address),
                 lower(m.sender_address) = lower(a.email) OR EXISTS (
                     SELECT 1 FROM cache.message_labels l
                     WHERE l.message_id = m.id AND l.remote_label_id = 'SENT'),
                 EXISTS (
                     SELECT 1 FROM cache.message_labels l
                     WHERE l.message_id = m.id AND l.remote_label_id = 'UNREAD')
             FROM {SOURCE}
             WHERE NOT EXISTS (
                 SELECT 1 FROM cache.message_labels l
                 WHERE l.message_id = m.id AND l.remote_label_id = 'DRAFT'){chosen}
             ORDER BY m.account_id, {THREAD}, m.sent_at"
        ))?
        .query_map(params_from_iter(&conditions.parameters), |row| {
            Ok(Message {
                id: row.get(0)?,
                thread: (row.get(1)?, row.get(2)?),
                sent_at: row.get(3)?,
                sender: row.get(4)?,
                mine: row.get(5)?,
                unread: row.get(6)?,
            })
        })?
        .collect()
}

/// From the last message of others to the first one the user writes after it.
fn median_reply(messages: &[Message], since: i64) -> Option<i64> {
    let mut minutes: Vec<i64> = messages
        .windows(2)
        .filter(|pair| {
            pair[0].thread == pair[1].thread
                && !pair[0].mine
                && pair[1].mine
                && pair[1].sent_at >= since
        })
        .map(|pair| (pair[1].sent_at - pair[0].sent_at) / 60_000)
        .collect();
    minutes.sort_unstable();
    minutes.get(minutes.len() / 2).copied()
}

fn top_senders(
    connection: &Connection,
    senders: HashMap<&str, (i64, &Message)>,
) -> rusqlite::Result<Vec<Sender>> {
    let mut senders: Vec<_> = senders.into_iter().collect();
    senders.sort_unstable_by_key(|(address, (messages, _))| (-messages, *address));
    senders
        .into_iter()
        .take(TOP_SENDERS)
        .map(|(address, (messages, latest))| {
            Ok(Sender {
                name: connection.query_row(
                    "SELECT sender_name FROM cache.messages WHERE id = ?1",
                    [latest.id],
                    |row| row.get(0),
                )?,
                address: address.to_string(),
                messages,
            })
        })
        .collect()
}

/// The conversations where others wait for the user, and those where the user waits for others.
fn waiting(
    connection: &Connection,
    messages: &[Message],
    scope: &Scope,
    since: i64,
    now: i64,
) -> rusqlite::Result<(Waiting, Waiting)> {
    let labelled = match &scope.waiting_label {
        Some(label) => labelled_threads(connection, label)?,
        None => HashSet::new(),
    };
    let mut automatic = connection.prepare(&format!(
        "SELECT EXISTS (SELECT 1 FROM cache.message_labels
                        WHERE message_id = ?1 AND remote_label_id IN ({AUTOMATIC_LABELS}))"
    ))?;
    let mut text = connection.prepare("SELECT body_text FROM cache.messages WHERE id = ?1")?;

    let mut last: Vec<&Message> = messages
        .chunk_by(|one, next| one.thread == next.thread)
        .filter_map(<[Message]>::last)
        .filter(|message| message.sent_at >= since)
        .collect();
    last.sort_unstable_by_key(|message| -message.sent_at);

    let mut for_user = Waiting::default();
    let mut for_others = Waiting::default();
    for message in last {
        let by_label = message.mine && labelled.contains(&message.thread);
        let waiting = if message.mine {
            if !by_label
                && !text.query_row([message.id], |row| Ok(asks(row.get_ref(0)?.as_str()?)))?
            {
                continue;
            }
            &mut for_others
        } else {
            if now - message.sent_at <= PATIENCE
                || is_machine(&message.sender)
                || automatic.query_row([message.id], |row| row.get(0))?
            {
                continue;
            }
            &mut for_user
        };
        waiting.total += 1;
        if waiting.threads.len() < LISTED_THREADS {
            waiting
                .threads
                .push(waiting_thread(connection, message, by_label)?);
        }
    }
    Ok((for_user, for_others))
}

fn labelled_threads(
    connection: &Connection,
    label: &str,
) -> rusqlite::Result<HashSet<(i64, String)>> {
    connection
        .prepare(&format!(
            "SELECT DISTINCT m.account_id, {THREAD} FROM cache.labels l
             JOIN cache.message_labels ml ON ml.remote_label_id = l.remote_label_id
             JOIN cache.messages m ON m.id = ml.message_id AND m.account_id = l.account_id
             WHERE l.name = ?1 COLLATE NOCASE"
        ))?
        .query_map([label], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

fn waiting_thread(
    connection: &Connection,
    message: &Message,
    by_label: bool,
) -> rusqlite::Result<WaitingThread> {
    let (subject, sender): (String, String) = connection.query_row(
        "SELECT subject, coalesce(nullif(sender_name, ''), sender_address)
         FROM cache.messages WHERE id = ?1",
        [message.id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let person = if message.mine {
        connection
            .query_row(
                "SELECT coalesce(nullif(name, ''), address) FROM cache.message_recipients
                 WHERE message_id = ?1 ORDER BY kind = 'to' DESC, position LIMIT 1",
                [message.id],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or_default()
    } else {
        sender
    };
    Ok(WaitingThread {
        message_id: message.id,
        subject,
        person,
        sent_at: message.sent_at,
        by_label,
    })
}

fn tags(connection: &Connection, filters: &Filters, since: i64) -> rusqlite::Result<Vec<TagCount>> {
    let (chosen, conditions) = chosen(filters);
    let parameters = std::iter::once(since.into()).chain(conditions.parameters);
    connection
        .prepare(&format!(
            "SELECT t.id, t.name, t.color, count(*) AS messages FROM main.message_refs r
             JOIN main.message_tags mt ON mt.message_ref_id = r.id
             JOIN main.tags t ON t.id = mt.tag_id
             JOIN ({SOURCE}) ON a.id = r.account_id
                  AND m.remote_message_id = r.remote_message_id
             WHERE m.sent_at >= ?{chosen}
             GROUP BY t.id ORDER BY messages DESC, t.name"
        ))?
        .query_map(
            params_from_iter(parameters.collect::<Vec<rusqlite::types::Value>>()),
            |row| {
                Ok(TagCount {
                    tag: TagLabel {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        color: row.get(2)?,
                    },
                    messages: row.get(3)?,
                })
            },
        )?
        .collect()
}

fn labels(
    connection: &Connection,
    filters: &Filters,
    since: i64,
) -> rusqlite::Result<Vec<LabelCount>> {
    let (chosen, conditions) = chosen(filters);
    let parameters = std::iter::once(since.into()).chain(conditions.parameters);
    connection
        .prepare(&format!(
            "SELECT min(gl.name), min(gl.background_color), min(gl.text_color),
                    count(DISTINCT m.id) AS messages
             FROM {SOURCE}
             JOIN cache.message_labels ml ON ml.message_id = m.id
             JOIN cache.labels gl ON gl.account_id = m.account_id
                  AND gl.remote_label_id = ml.remote_label_id
             WHERE NOT gl.is_system AND m.sent_at >= ?{chosen}
             GROUP BY gl.name COLLATE NOCASE
             ORDER BY messages DESC, min(gl.name) COLLATE NOCASE LIMIT {TOP_LABELS}"
        ))?
        .query_map(
            params_from_iter(parameters.collect::<Vec<rusqlite::types::Value>>()),
            |row| {
                Ok(LabelCount {
                    label: GmailLabel {
                        name: row.get(0)?,
                        background: row.get(1)?,
                        text: row.get(2)?,
                    },
                    messages: row.get(3)?,
                })
            },
        )?
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::Place;
    use tempfile::TempDir;

    /// Local time, as the figures are by the day of the user.
    fn at(database: &Database, moment: &str) -> i64 {
        database
            .connection()
            .query_row("SELECT unixepoch(?1, 'utc') * 1000", [moment], |row| {
                row.get(0)
            })
            .unwrap()
    }

    struct Mail {
        _dir: TempDir,
        database: Database,
        now: i64,
    }

    impl Mail {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let database = Database::open_in(&dir);
            database
                .connection()
                .execute_batch(
                    "INSERT INTO main.accounts (id, provider, fingerprint, email, created_at) VALUES
                         (1, 'gmail', 'f1', 'ada@example.com', 0),
                         (2, 'gmail', 'f2', 'work@example.com', 0);
                     INSERT INTO cache.accounts VALUES (11, 'gmail', 'f1'), (12, 'gmail', 'f2');
                     INSERT INTO cache.labels (account_id, remote_label_id, name, is_system)
                         VALUES (11, 'L1', 'In attesa', 0), (12, 'L9', 'in attesa', 0),
                         (11, 'SENT', 'SENT', 1);",
                )
                .unwrap();
            let now = at(&database, "2026-12-19 12:00");
            Self {
                _dir: dir,
                database,
                now,
            }
        }

        /// In the account and conversation, such as `1 a`.
        fn add(&self, place: &str, moment: &str, sender: &str, text: &str, labels: &[&str]) -> i64 {
            let (account, thread) = place.split_once(' ').unwrap();
            let connection = self.database.connection();
            let id: i64 = connection
                .query_row(
                    "INSERT INTO cache.messages (account_id, remote_message_id, remote_thread_id,
                         sender_address, subject, body_text, sent_at)
                     VALUES (?1, hex(randomblob(8)), ?2, ?3, ?2, ?4, ?5) RETURNING id",
                    params![
                        10 + account.parse::<i64>().unwrap(),
                        thread,
                        sender,
                        text,
                        at(&self.database, moment)
                    ],
                    |row| row.get(0),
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
            connection
                .execute(
                    "INSERT INTO cache.message_recipients VALUES (?1, 'cc', 0, '', 'cc@example.com'),
                         (?1, 'to', 1, 'Bob', 'bob@example.com')",
                    [id],
                )
                .unwrap();
            id
        }

        fn read(&self, months: u32, account_id: Option<i64>) -> Dashboard {
            self.read_with(Filters {
                account_id,
                months: Some(months),
                ..Filters::default()
            })
        }

        fn read_with(&self, filters: Filters) -> Dashboard {
            let scope = Scope {
                filters,
                waiting_label: Some("In attesa".into()),
            };
            read(&self.database, &scope, self.now).unwrap()
        }
    }

    fn subjects(waiting: &Waiting) -> Vec<&str> {
        assert_eq!(waiting.total, waiting.threads.len());
        waiting.threads.iter().map(|t| t.subject.as_str()).collect()
    }

    #[test]
    fn counts_by_month_hour_and_sender() {
        let mail = Mail::new();
        mail.add("1 a", "2026-09-30 23:59", "old@example.com", "", &[]);
        mail.add("1 a", "2026-10-01 00:30", "Bob@example.com", "", &[]);
        mail.add("1 b", "2026-12-18 10:00", "bob@example.com", "", &[]);
        mail.add("2 c", "2026-12-18 11:59", "eve@example.com", "", &[]);
        mail.add("2 c", "2026-12-18 13:00", "work@example.com", "", &[]);
        mail.add(
            "2 d",
            "2026-12-18 14:00",
            "alias@example.com",
            "",
            &["SENT"],
        );
        mail.add(
            "2 d",
            "2026-12-18 15:00",
            "work@example.com",
            "",
            &["DRAFT"],
        );

        let dashboard = mail.read(3, None);

        assert_eq!(dashboard.since, "2026-10-01");
        assert_eq!((dashboard.received, dashboard.sent), (3, 2));
        assert_eq!(dashboard.days, 80);
        let months: Vec<_> = dashboard
            .months
            .iter()
            .map(|m| (m.month.as_str(), m.received, m.sent))
            .collect();
        assert_eq!(
            months,
            [("2026-10", 1, 0), ("2026-11", 0, 0), ("2026-12", 2, 2)]
        );
        // a Thursday after midnight, and a Friday before noon
        assert_eq!(dashboard.arrivals[3][0], 1);
        assert_eq!(dashboard.arrivals[4][5], 2);
        let senders: Vec<_> = dashboard
            .senders
            .iter()
            .map(|s| (s.address.as_str(), s.messages))
            .collect();
        assert_eq!(senders, [("bob@example.com", 2), ("eve@example.com", 1)]);

        assert_eq!(mail.read(3, Some(1)).received, 2);
        assert_eq!(mail.read(12, None).received, 4);
    }

    #[test]
    fn takes_the_median_of_the_replies() {
        let mail = Mail::new();
        assert_eq!(mail.read(1, None).reply_minutes, None);
        for (thread, reply) in [("1 a", "10:10"), ("1 b", "11:00"), ("1 c", "23:00")] {
            mail.add(thread, "2026-12-10 09:00", "bob@example.com", "", &[]);
            mail.add(thread, "2026-12-10 10:00", "bob@example.com", "", &[]);
            let reply = format!("2026-12-10 {reply}");
            mail.add(thread, &reply, "ada@example.com", "", &[]);
            mail.add(thread, "2026-12-11 10:00", "ada@example.com", "", &[]);
        }

        assert_eq!(mail.read(1, None).reply_minutes, Some(60));
    }

    #[test]
    fn lists_who_waits_for_the_user() {
        let mail = Mail::new();
        mail.add("1 late", "2026-12-10 10:00", "bob@example.com", "", &[]);
        mail.add("1 later", "2026-12-12 10:00", "bob@example.com", "", &[]);
        mail.add("1 recent", "2026-12-18 10:00", "bob@example.com", "", &[]);
        mail.add("1 replied", "2026-12-10 10:00", "bob@example.com", "", &[]);
        mail.add("1 replied", "2026-12-11 10:00", "ada@example.com", "", &[]);
        mail.add(
            "1 robot",
            "2026-12-10 10:00",
            "no-reply@example.com",
            "",
            &[],
        );
        mail.add(
            "1 offer",
            "2026-12-10 10:00",
            "shop@example.com",
            "",
            &["CATEGORY_PROMOTIONS"],
        );

        let waiting = mail.read(1, None).waiting_for_user;

        assert_eq!(subjects(&waiting), ["later", "late"]);
        assert_eq!(waiting.threads[0].person, "bob@example.com");
    }

    #[test]
    fn lists_whom_the_user_waits_for() {
        let mail = Mail::new();
        let add = |thread, day, sender, text, labels: &[&str]| {
            mail.add(
                thread,
                &format!("2026-12-{day} 10:00"),
                sender,
                text,
                labels,
            );
        };
        add("1 question", 18, "ada@example.com", "Quando?", &[]);
        add("1 thanks", 17, "ada@example.com", "Grazie", &[]);
        add("1 labelled", 10, "bob@example.com", "", &["L1"]);
        add("1 labelled", 11, "ada@example.com", "Fammi sapere", &[]);
        add("2 labelled too", 10, "work@example.com", "Ok", &["L9"]);
        add("1 answered", 10, "ada@example.com", "Quando?", &["L1"]);
        add("1 answered", 18, "bob@example.com", "Domani", &[]);

        let waiting = mail.read(1, None).waiting_for_others;

        assert_eq!(subjects(&waiting), ["question", "labelled", "labelled too"]);
        assert_eq!(waiting.threads[0].person, "Bob");
        let by_label: Vec<_> = waiting.threads.iter().map(|t| t.by_label).collect();
        assert_eq!(by_label, [false, true, true]);
    }

    #[test]
    fn counts_the_tags_of_the_period() {
        let mut mail = Mail::new();
        let old = mail.add("1 a", "2026-01-10 10:00", "bob@example.com", "", &[]);
        let new = mail.add("1 b", "2026-12-10 10:00", "bob@example.com", "", &[]);
        for (message, tag) in [(old, "Alfa"), (new, "Alfa"), (new, "Beta"), (old, "Gamma")] {
            crate::annotations::tag_message(&mut mail.database, message, tag).unwrap();
        }

        let tags = |months| -> Vec<(String, i64)> {
            let dashboard = mail.read(months, None);
            let tags = dashboard.tags.into_iter();
            tags.map(|t| (t.tag.name, t.messages)).collect()
        };
        assert_eq!(tags(1), [("Alfa".into(), 1), ("Beta".into(), 1)]);
        assert_eq!(tags(12)[0], ("Alfa".into(), 2));
    }

    #[test]
    fn counts_only_the_conversations_that_pass_the_filters() {
        let mail = Mail::new();
        mail.add("1 a", "2026-12-10 09:00", "bob@example.com", "", &["INBOX"]);
        mail.add("1 a", "2026-12-10 10:00", "ada@example.com", "", &[]);
        mail.add("1 b", "2026-12-11 09:00", "news@example.com", "", &["L1"]);
        mail.add("1 c", "2025-06-01 09:00", "old@example.com", "", &[]);
        let figures = |place, label: Option<&str>| {
            let dashboard = mail.read_with(Filters {
                place,
                label: label.map(String::from),
                months: Some(12),
                ..Filters::default()
            });
            (dashboard.received, dashboard.sent)
        };

        assert_eq!(figures(Place::Inbox, None), (1, 1));
        assert_eq!(figures(Place::Archived, None), (1, 0));
        assert_eq!(figures(Place::All, Some("in attesa")), (1, 0));
    }

    #[test]
    fn counts_the_unread_mail_and_the_gmail_labels_of_the_period() {
        let mail = Mail::new();
        mail.add(
            "1 a",
            "2026-12-10 09:00",
            "bob@example.com",
            "",
            &["UNREAD", "L1"],
        );
        mail.add(
            "1 a",
            "2026-12-10 10:00",
            "ada@example.com",
            "",
            &["UNREAD"],
        );
        mail.add(
            "2 b",
            "2026-12-11 09:00",
            "eve@example.com",
            "",
            &["L9", "SENT"],
        );
        mail.add(
            "1 c",
            "2026-12-12 09:00",
            "eve@example.com",
            "",
            &["UNREAD"],
        );
        mail.add(
            "1 d",
            "2025-06-01 09:00",
            "old@example.com",
            "",
            &["UNREAD", "L1"],
        );

        let dashboard = mail.read(12, None);

        assert_eq!(dashboard.unread, 2);
        let labels: Vec<_> = dashboard
            .labels
            .iter()
            .map(|l| (l.label.name.as_str(), l.messages))
            .collect();
        assert_eq!(labels, [("In attesa", 2)]);
        assert_eq!(mail.read(12, Some(2)).labels[0].messages, 1);
    }

    #[test]
    fn goes_back_to_the_oldest_message_with_all_the_mail() {
        let mail = Mail::new();
        mail.add("1 a", "2025-06-15 09:00", "old@example.com", "", &[]);
        mail.add("1 b", "2026-12-10 09:00", "bob@example.com", "", &[]);

        let dashboard = mail.read_with(Filters::default());

        assert_eq!(dashboard.since, "2025-06-01");
        assert_eq!(dashboard.months.len(), 19);
        assert_eq!(dashboard.received, 2);
        assert_eq!(dashboard.months[0].received, 1);
    }
}
