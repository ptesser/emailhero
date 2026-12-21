//! The search language of the app, a subset of Gmail's.

use rusqlite::types::Value;
use serde::Deserialize;

use crate::messages::THREAD;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Filter {
    Text(String),
    From(String),
    To(String),
    Subject(String),
    Label(String),
    Tag(String),
    HasAttachment,
    HasNote,
    After(String),
    Before(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Term {
    filter: Filter,
    negated: bool,
}

/// SQL conditions on `cache.messages m` of `main.accounts a`, all to be met, and their parameters in order.
#[derive(Debug, Default)]
pub struct Conditions {
    pub sql: Vec<String>,
    pub parameters: Vec<Value>,
}

impl Conditions {
    /// To follow other conditions of a `WHERE`.
    pub fn after_others(&self) -> String {
        self.sql
            .iter()
            .map(|condition| format!(" AND {condition}"))
            .collect()
    }
}

/// Where in the mailbox, as Gmail tells it by the label of the inbox.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    /// Conversations with a message in the inbox.
    Inbox,
    /// Conversations with none, as when a filter of Gmail skips the inbox.
    Archived,
    #[default]
    All,
}

/// What the user chose beside the words of a search, the same for the list and the figures.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Filters {
    /// By its id in workspace.db; None for all.
    pub account_id: Option<i64>,
    #[serde(default)]
    pub place: Place,
    /// Conversations with a label made in Gmail, by name, in any account that has it.
    pub label: Option<String>,
    /// Calendar months that end now, the current one included; None for all the mail.
    pub months: Option<u32>,
}

impl Filters {
    /// The conditions on the account and the conversation of each message, whenever it was sent.
    pub fn add_to(&self, conditions: &mut Conditions) {
        if let Some(account) = self.account_id {
            conditions.sql.push("a.id = ?".into());
            conditions.parameters.push(account.into());
        }
        match self.place {
            Place::Inbox => conditions.sql.push(in_conversation(INBOX)),
            Place::Archived => conditions
                .sql
                .push(format!("NOT {}", in_conversation(INBOX))),
            Place::All => {}
        }
        if let Some(label) = &self.label {
            conditions.sql.push(in_conversation(
                "cl.remote_label_id IN (SELECT remote_label_id FROM cache.labels
                 WHERE account_id = m.account_id AND name = ? COLLATE NOCASE)",
            ));
            conditions.parameters.push(label.clone().into());
        }
    }

    /// The same, and only the messages sent in the months chosen, by the day of the user.
    pub fn add_with_months(&self, conditions: &mut Conditions, now: i64) {
        self.add_to(conditions);
        if let Some(months) = self.months {
            conditions.sql.push(
                "m.sent_at >= unixepoch(date(? / 1000, 'unixepoch', 'localtime',
                 'start of month', ?), 'utc') * 1000"
                    .into(),
            );
            conditions.parameters.push(now.into());
            conditions.parameters.push(earlier_months(months).into());
        }
    }
}

const INBOX: &str = "cl.remote_label_id = 'INBOX'";

/// A message of the conversation of `m`, called c with its labels cl, meets the condition.
fn in_conversation(condition: &str) -> String {
    format!(
        "EXISTS (SELECT 1 FROM cache.messages c
         JOIN cache.message_labels cl ON cl.message_id = c.id
         WHERE c.account_id = m.account_id
           AND coalesce(c.remote_thread_id, c.remote_message_id) = {THREAD} AND {condition})"
    )
}

/// The modifier of SQLite dates that goes back to the first of the months, the current one included.
pub fn earlier_months(months: u32) -> String {
    format!("-{} months", months.saturating_sub(1))
}

/// Every word must be found, by its beginning. What is not a known filter is searched as text.
pub fn conditions(query: &str) -> Conditions {
    let mut conditions = Conditions::default();
    for term in parse(query) {
        let (sql, parameters) = term.filter.condition();
        conditions.sql.push(if term.negated {
            format!("NOT ({sql})")
        } else {
            format!("({sql})")
        });
        conditions.parameters.extend(parameters);
    }
    conditions
}

impl Filter {
    fn condition(self) -> (String, Vec<Value>) {
        const TEXT: &str =
            "m.id IN (SELECT rowid FROM cache.messages_fts WHERE messages_fts MATCH ?)";
        let (sql, parameter) = match self {
            Self::Text(text) => {
                let notes = annotated("main.notes", "instr(lower(n.body), lower(?)) > 0");
                return (
                    format!("{TEXT} OR {notes}"),
                    vec![phrase(&text).into(), text.into()],
                );
            }
            Self::From(text) => (
                TEXT,
                format!("{{sender_name sender_address}} : {}", phrase(&text)),
            ),
            Self::Subject(text) => (TEXT, format!("subject : {}", phrase(&text))),
            Self::To(text) => (
                "EXISTS (SELECT 1 FROM cache.message_recipients r WHERE r.message_id = m.id
                 AND instr(lower(r.name || ' ' || r.address), lower(?)) > 0)",
                text,
            ),
            Self::Label(name) => (
                "EXISTS (SELECT 1 FROM cache.message_labels ml JOIN cache.labels l
                 ON l.account_id = m.account_id AND l.remote_label_id = ml.remote_label_id
                 WHERE ml.message_id = m.id AND l.name = ? COLLATE NOCASE)",
                name,
            ),
            // the day of the user, not the one in Greenwich
            Self::After(day) => ("m.sent_at >= unixepoch(?, 'utc') * 1000", day),
            Self::Before(day) => ("m.sent_at < unixepoch(?, 'utc') * 1000", day),
            Self::Tag(name) => {
                let tagged = annotated(
                    "main.message_tags",
                    "n.tag_id IN (SELECT id FROM main.tags WHERE name = ?)",
                );
                return (tagged, vec![name.into()]);
            }
            Self::HasNote => return (annotated("main.notes", "TRUE"), Vec::new()),
            Self::HasAttachment => {
                let attached = "EXISTS (SELECT 1 FROM cache.attachments f
                     WHERE f.message_id = m.id AND NOT f.is_inline)";
                return (attached.to_string(), Vec::new());
            }
        };
        (sql.to_string(), vec![Value::Text(parameter)])
    }
}

/// The message has a row, called n, in one of the tables with the data of the user.
fn annotated(table: &str, condition: &str) -> String {
    format!(
        "EXISTS (SELECT 1 FROM main.message_refs r JOIN {table} n ON n.message_ref_id = r.id
         WHERE r.account_id = a.id AND r.remote_message_id = m.remote_message_id AND {condition})"
    )
}

/// Quoted, as FTS5 has operators of its own.
fn phrase(text: &str) -> String {
    format!("\"{}\"*", text.replace('"', "\"\""))
}

fn parse(query: &str) -> Vec<Term> {
    split(query).iter().filter_map(|word| term(word)).collect()
}

/// Splits at spaces outside quotes, and drops the quotes.
fn split(query: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut quoted = false;
    for character in query.chars() {
        match character {
            '"' => quoted = !quoted,
            _ if character.is_whitespace() && !quoted => words.push(String::new()),
            _ => words.last_mut().expect("never empty").push(character),
        }
    }
    words
}

fn term(word: &str) -> Option<Term> {
    let (negated, word) = match word.strip_prefix('-') {
        Some(rest) if !rest.is_empty() => (true, rest),
        _ => (false, word),
    };
    let filter = word
        .split_once(':')
        .and_then(|(name, value)| filter(&name.to_lowercase(), value.trim()))
        .unwrap_or_else(|| Filter::Text(word.to_string()));
    // a text without a letter or a digit is empty for the index, which finds nothing for it
    let empty = matches!(&filter, Filter::Text(text) if !text.contains(char::is_alphanumeric));
    (!empty).then_some(Term { filter, negated })
}

fn filter(name: &str, value: &str) -> Option<Filter> {
    if !value.contains(char::is_alphanumeric) {
        return None;
    }
    let text = value.to_string();
    Some(match name {
        "from" => Filter::From(text),
        "to" => Filter::To(text),
        "subject" => Filter::Subject(text),
        "label" | "in" => Filter::Label(text),
        "is" if value.eq_ignore_ascii_case("unread") => Filter::Label(text),
        "tag" => Filter::Tag(text),
        "has" if value.eq_ignore_ascii_case("attachment") => Filter::HasAttachment,
        "has" if value.eq_ignore_ascii_case("note") => Filter::HasNote,
        "after" => Filter::After(day(value)?),
        "before" => Filter::Before(day(value)?),
        _ => return None,
    })
}

/// `2026-1-5` and `2026/01/05` as SQLite wants them.
fn day(value: &str) -> Option<String> {
    let parts: Vec<u32> = value
        .split(['-', '/'])
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    match parts[..] {
        [year @ 1970..=9999, month @ 1..=12, day @ 1..=31] => {
            Some(format!("{year:04}-{month:02}-{day:02}"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term(filter: Filter) -> Term {
        Term {
            filter,
            negated: false,
        }
    }

    #[test]
    fn reads_words_phrases_and_filters() {
        assert_eq!(
            parse(r#"fattura "ordine nuovo" from:Ada label:"Da fare" -bozza has:attachment"#),
            [
                term(Filter::Text("fattura".into())),
                term(Filter::Text("ordine nuovo".into())),
                term(Filter::From("Ada".into())),
                term(Filter::Label("Da fare".into())),
                Term {
                    filter: Filter::Text("bozza".into()),
                    negated: true
                },
                term(Filter::HasAttachment),
            ]
        );
    }

    #[test]
    fn writes_dates_as_sqlite_wants_them() {
        assert_eq!(
            parse("after:2026/1/5 before:2026-12-31"),
            [
                term(Filter::After("2026-01-05".into())),
                term(Filter::Before("2026-12-31".into())),
            ]
        );
    }

    #[test]
    fn searches_as_text_what_is_not_a_filter() {
        for text in ["https://example.com", "after:ieri", "from:", "has:love"] {
            assert_eq!(parse(text), [term(Filter::Text(text.into()))]);
        }
    }

    #[test]
    fn finds_nothing_to_search_in_spaces_and_signs() {
        assert_eq!(parse(r#"  - "" * ( "#), []);
    }
}
