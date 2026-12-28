//! Gmail labels made, changed and deleted in the app, and put on or taken off conversations:
//! shown at once and sent to Gmail by the sync. Labels are known by name, as the UI shows the
//! same name of several accounts as one label.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{api, label_changes};
use crate::{
    annotations,
    messages::{SOURCE, THREAD},
    storage::Database,
};

/// Colours Gmail accepts for a label, as background and text, readable together.
const PALETTE: [(&str, &str); 16] = [
    ("#f6c5be", "#822111"),
    ("#ffe6c7", "#662e37"),
    ("#fce8b3", "#662e37"),
    ("#b9e4d0", "#076239"),
    ("#c9daf8", "#1c4587"),
    ("#e4d7f5", "#41236d"),
    ("#fcdee8", "#83334c"),
    ("#e7e7e7", "#464646"),
    ("#ac2b16", "#ffffff"),
    ("#a46a21", "#ffffff"),
    ("#0b804b", "#ffffff"),
    ("#285bac", "#ffffff"),
    ("#1c4587", "#ffffff"),
    ("#653e9b", "#ffffff"),
    ("#b65775", "#ffffff"),
    ("#464646", "#ffffff"),
];
/// The colour of the palette closest to each colour of the tags.
const TAG_COLORS: [usize; 8] = [11, 8, 10, 13, 9, 10, 9, 15];
const MAX_NAME: usize = 225;
/// Names Gmail keeps for its own labels.
const RESERVED: [&str; 11] = [
    "inbox",
    "spam",
    "trash",
    "unread",
    "starred",
    "important",
    "sent",
    "draft",
    "drafts",
    "chat",
    "chats",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelColor {
    pub background: String,
    pub text: String,
}

impl LabelColor {
    fn of(index: usize) -> Self {
        let (background, text) = PALETTE[index];
        Self {
            background: background.into(),
            text: text.into(),
        }
    }

    fn for_gmail(&self) -> api::LabelColor {
        api::LabelColor {
            background_color: Some(self.background.clone()),
            text_color: Some(self.text.clone()),
        }
    }
}

#[derive(Debug, Error)]
pub enum LabelError {
    #[error("the name is empty, too long or kept by Gmail")]
    InvalidName,
    #[error("another label has this name")]
    NameTaken,
    #[error("Gmail does not offer this colour")]
    InvalidColor,
    #[error("the label is no longer here")]
    Gone,
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
}

/// What to put on a conversation or take off it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", content = "name", rename_all = "camelCase")]
pub enum Mark {
    /// A label the user made, by name.
    Label(String),
    Inbox,
    Starred,
    Important,
}

/// The accounts where to make a label.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", content = "ids", rename_all = "camelCase")]
pub enum Accounts {
    /// From `workspace.db`.
    Listed(Vec<i64>),
    /// Of these messages.
    Of(Vec<i64>),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Marked {
    /// To sync, from `workspace.db`.
    pub accounts: Vec<i64>,
    /// A message of each conversation that changed, to undo.
    pub changed: Vec<i64>,
}

/// The colours a label can have.
pub fn palette() -> Vec<LabelColor> {
    (0..PALETTE.len()).map(LabelColor::of).collect()
}

/// Puts a mark on the conversations of messages, or takes it off, on every message of each. A
/// label the account of a conversation lacks is made there, with the colour it has elsewhere.
pub fn mark_conversations(
    database: &mut Database,
    message_ids: &[i64],
    mark: &Mark,
    added: bool,
) -> Result<Marked, LabelError> {
    let transaction = database.write()?;
    let marked = mark_in(&transaction, message_ids, mark, added)?;
    transaction.commit()?;
    Ok(marked)
}

/// Makes a label in each account that does not have one with this name; returns these.
pub fn create_label(
    database: &mut Database,
    name: &str,
    color: Option<&LabelColor>,
    accounts: &Accounts,
) -> Result<Vec<i64>, LabelError> {
    let name = clean_name(name)?;
    check_color(color)?;
    let transaction = database.write()?;
    let targets = match accounts {
        Accounts::Listed(ids) => listed_accounts(&transaction, ids)?,
        Accounts::Of(ids) => conversations(&transaction, ids)?
            .into_iter()
            .map(|c| (c.account_id, c.account))
            .collect(),
    };
    let made = create_in(&transaction, &name, color, &targets)?;
    if made.is_empty() {
        return Err(if targets.is_empty() {
            LabelError::Gone
        } else {
            LabelError::NameTaken
        });
    }
    transaction.commit()?;
    Ok(made)
}

/// Renames a label in every account that has it, with the labels inside it, and changes its colour
/// when given. Returns the accounts.
pub fn edit_label(
    database: &mut Database,
    name: &str,
    new_name: &str,
    color: Option<&LabelColor>,
) -> Result<Vec<i64>, LabelError> {
    let new_name = clean_name(new_name)?;
    check_color(color)?;
    let transaction = database.write()?;
    let found = named(&transaction, name)?;
    if found.is_empty() {
        return Err(LabelError::Gone);
    }
    for (_, account, id) in &found {
        let mut renames = vec![(id.clone(), new_name.clone())];
        renames.extend(
            inside(&transaction, *account, name)?
                .into_iter()
                .map(|(child, rest)| (child, format!("{new_name}/{rest}"))),
        );
        rename(&transaction, *account, &renames)?;
        if let Some(color) = color {
            transaction.execute(
                "UPDATE cache.labels SET background_color = ?3, text_color = ?4, change = 'save'
                 WHERE account_id = ?1 AND remote_label_id = ?2",
                params![account, id, color.background, color.text],
            )?;
        }
        add_parents(&transaction, *account, &new_name)?;
    }
    transaction.commit()?;
    Ok(accounts_of(&found))
}

/// Deletes a label in every account that has it; the labels inside it go up to the first level.
/// Returns the accounts.
pub fn delete_label(database: &mut Database, name: &str) -> Result<Vec<i64>, LabelError> {
    let transaction = database.write()?;
    let found = named(&transaction, name)?;
    if found.is_empty() {
        return Err(LabelError::Gone);
    }
    for (_, account, id) in &found {
        let renames = inside(&transaction, *account, name)?;
        rename(&transaction, *account, &renames)?;
        transaction.execute(
            "DELETE FROM cache.message_labels WHERE remote_label_id = ?2
             AND message_id IN (SELECT id FROM cache.messages WHERE account_id = ?1)",
            params![account, id],
        )?;
        transaction.execute(
            "DELETE FROM cache.label_changes WHERE account_id = ?1 AND remote_label_id = ?2",
            params![account, id],
        )?;
        // Gmail never heard of one made here
        transaction.execute(
            "DELETE FROM cache.labels
             WHERE account_id = ?1 AND remote_label_id = ?2 AND remote_label_id LIKE 'app:%'",
            params![account, id],
        )?;
        transaction.execute(
            "UPDATE cache.labels SET change = 'delete' WHERE account_id = ?1 AND remote_label_id = ?2",
            params![account, id],
        )?;
    }
    transaction.commit()?;
    Ok(accounts_of(&found))
}

/// Makes a tag a Gmail label: on the conversations of its messages, in their accounts, with the
/// closest colour. Returns the accounts; with `remove_tag` the tag goes when it was used.
pub fn tag_to_label(
    database: &mut Database,
    tag_id: i64,
    remove_tag: bool,
) -> Result<Vec<i64>, LabelError> {
    let transaction = database.write()?;
    let (name, color): (String, i64) = transaction
        .query_row(
            "SELECT name, color FROM main.tags WHERE id = ?1",
            [tag_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or(LabelError::Gone)?;
    let name = clean_name(&name)?;
    let color = LabelColor::of(TAG_COLORS[usize::try_from(color).unwrap_or(0) % TAG_COLORS.len()]);
    let messages: Vec<i64> = transaction
        .prepare(&format!(
            "SELECT m.id FROM {SOURCE}
             JOIN main.message_refs r ON r.account_id = a.id
                 AND r.remote_message_id = m.remote_message_id
             JOIN main.message_tags mt ON mt.message_ref_id = r.id
             WHERE mt.tag_id = ?1"
        ))?
        .query_map([tag_id], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    let targets: Vec<_> = conversations(&transaction, &messages)?
        .into_iter()
        .map(|c| (c.account_id, c.account))
        .collect();
    create_in(&transaction, &name, Some(&color), &targets)?;
    let marked = mark_in(&transaction, &messages, &Mark::Label(name), true)?;
    if remove_tag && !messages.is_empty() {
        transaction.execute("DELETE FROM main.tags WHERE id = ?1", [tag_id])?;
        annotations::forget_unused_messages(&transaction)?;
    }
    transaction.commit()?;
    Ok(marked.accounts)
}

struct Conversation {
    /// From `workspace.db`.
    account_id: i64,
    /// From `cache.db`.
    account: i64,
    thread: String,
    message: i64,
}

fn conversations(
    transaction: &Transaction,
    message_ids: &[i64],
) -> rusqlite::Result<Vec<Conversation>> {
    let mut query = transaction.prepare_cached(&format!(
        "SELECT a.id, m.account_id, {THREAD} FROM {SOURCE} WHERE m.id = ?1"
    ))?;
    let mut found: Vec<Conversation> = Vec::new();
    for &message in message_ids {
        let row = query
            .query_row([message], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .optional()?;
        if let Some((account_id, account, thread)) = row
            && !found
                .iter()
                .any(|c| c.account == account && c.thread == thread)
        {
            found.push(Conversation {
                account_id,
                account,
                thread,
                message,
            });
        }
    }
    Ok(found)
}

fn mark_in(
    transaction: &Transaction,
    message_ids: &[i64],
    mark: &Mark,
    added: bool,
) -> Result<Marked, LabelError> {
    let name = match mark {
        Mark::Label(name) => Some(clean_name(name)?),
        _ => None,
    };
    let mut marked = Marked::default();
    for conversation in conversations(transaction, message_ids)? {
        let account = conversation.account;
        let label = match (mark, &name) {
            (Mark::Inbox, _) => "INBOX".to_string(),
            (Mark::Starred, _) => "STARRED".to_string(),
            (Mark::Important, _) => "IMPORTANT".to_string(),
            (Mark::Label(_), Some(name)) => match label_id(transaction, account, name)? {
                Some(id) => id,
                None if added => {
                    let color = color_elsewhere(transaction, name)?;
                    insert_label(transaction, account, name, color.as_ref())?
                }
                None => continue,
            },
            (Mark::Label(_), None) => unreachable!("a label always has a name"),
        };
        let messages: Vec<(String, bool)> = transaction
            .prepare_cached(&format!(
                "SELECT m.remote_message_id, EXISTS (SELECT 1 FROM cache.message_labels l
                     WHERE l.message_id = m.id AND l.remote_label_id = ?3)
                 FROM {SOURCE} WHERE m.account_id = ?1 AND {THREAD} = ?2"
            ))?
            .query_map(params![account, conversation.thread, label], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?
            .collect::<Result<_, _>>()?;
        let had = messages.iter().any(|(_, has)| *has);
        if (added && messages.iter().all(|(_, has)| *has)) || (!added && !had) {
            continue;
        }
        let ids: Vec<String> = messages.into_iter().map(|(id, _)| id).collect();
        label_changes::queue(transaction, account, &ids, &label, added)?;
        if had != added {
            marked.changed.push(conversation.message);
        }
        if !marked.accounts.contains(&conversation.account_id) {
            marked.accounts.push(conversation.account_id);
        }
    }
    Ok(marked)
}

/// Returns the accounts where the label was made.
fn create_in(
    transaction: &Transaction,
    name: &str,
    color: Option<&LabelColor>,
    targets: &[(i64, i64)],
) -> rusqlite::Result<Vec<i64>> {
    let mut made = Vec::new();
    for &(account_id, account) in targets {
        if label_id(transaction, account, name)?.is_none() && !made.contains(&account_id) {
            insert_label(transaction, account, name, color)?;
            made.push(account_id);
        }
    }
    Ok(made)
}

/// Without a colour, Gmail gives its own.
fn insert_label(
    transaction: &Transaction,
    account: i64,
    name: &str,
    color: Option<&LabelColor>,
) -> rusqlite::Result<String> {
    add_parents(transaction, account, name)?;
    transaction.query_row(
        "INSERT INTO cache.labels
         (account_id, remote_label_id, name, is_system, background_color, text_color, change)
         VALUES (?1, 'app:' || lower(hex(randomblob(8))), ?2, 0, ?3, ?4, 'save')
         RETURNING remote_label_id",
        params![
            account,
            name,
            color.map(|c| &c.background),
            color.map(|c| &c.text)
        ],
        |row| row.get(0),
    )
}

/// Gmail shows `a/b` inside `a` only when `a` exists.
fn add_parents(transaction: &Transaction, account: i64, name: &str) -> rusqlite::Result<()> {
    let parts: Vec<&str> = name.split('/').collect();
    for end in 1..parts.len() {
        let parent = parts[..end].join("/");
        if label_id(transaction, account, &parent)?.is_none() {
            insert_label(transaction, account, &parent, None)?;
        }
    }
    Ok(())
}

fn label_id(connection: &Connection, account: i64, name: &str) -> rusqlite::Result<Option<String>> {
    connection
        .prepare_cached(
            "SELECT remote_label_id FROM cache.labels WHERE account_id = ?1
             AND name = ?2 COLLATE NOCASE AND NOT is_system AND change IS NOT 'delete'",
        )?
        .query_row(params![account, name], |row| row.get(0))
        .optional()
}

fn color_elsewhere(connection: &Connection, name: &str) -> rusqlite::Result<Option<LabelColor>> {
    connection
        .query_row(
            "SELECT background_color, text_color FROM cache.labels
             WHERE name = ?1 COLLATE NOCASE AND background_color IS NOT NULL
             AND text_color IS NOT NULL AND change IS NOT 'delete' LIMIT 1",
            [name],
            |row| {
                Ok(LabelColor {
                    background: row.get(0)?,
                    text: row.get(1)?,
                })
            },
        )
        .optional()
}

/// The label with this name in each account: the account in `workspace.db`, in `cache.db`, its id.
fn named(transaction: &Transaction, name: &str) -> rusqlite::Result<Vec<(i64, i64, String)>> {
    transaction
        .prepare(
            "SELECT a.id, l.account_id, l.remote_label_id FROM cache.labels l
             JOIN cache.accounts ca ON ca.id = l.account_id
             JOIN main.accounts a ON a.provider = ca.provider AND a.fingerprint = ca.fingerprint
             WHERE l.name = ?1 COLLATE NOCASE AND NOT l.is_system AND l.change IS NOT 'delete'",
        )?
        .query_map([name], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect()
}

/// The labels inside one, with the rest of their name after it.
fn inside(
    transaction: &Transaction,
    account: i64,
    name: &str,
) -> rusqlite::Result<Vec<(String, String)>> {
    transaction
        .prepare(
            "SELECT remote_label_id, substr(name, length(?2) + 2) FROM cache.labels
             WHERE account_id = ?1 AND lower(substr(name, 1, length(?2) + 1)) = lower(?2 || '/')
             AND NOT is_system AND change IS NOT 'delete'",
        )?
        .query_map(params![account, name], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// Gives labels their new names, unless another label of the account has one of them.
fn rename(
    transaction: &Transaction,
    account: i64,
    renames: &[(String, String)],
) -> Result<(), LabelError> {
    for (_, name) in renames {
        if let Some(other) = label_id(transaction, account, name)?
            && !renames.iter().any(|(renamed, _)| *renamed == other)
        {
            return Err(LabelError::NameTaken);
        }
    }
    for (id, name) in renames {
        transaction.execute(
            "UPDATE cache.labels SET name = ?3, change = 'save'
             WHERE account_id = ?1 AND remote_label_id = ?2",
            params![account, id, name],
        )?;
    }
    Ok(())
}

fn listed_accounts(transaction: &Transaction, ids: &[i64]) -> rusqlite::Result<Vec<(i64, i64)>> {
    let mut query = transaction.prepare(
        "SELECT ca.id FROM main.accounts a
         JOIN cache.accounts ca ON ca.provider = a.provider AND ca.fingerprint = a.fingerprint
         WHERE a.id = ?1 AND a.disconnected_at IS NULL",
    )?;
    let mut found = Vec::new();
    for &id in ids {
        if let Some(account) = query.query_row([id], |row| row.get(0)).optional()? {
            found.push((id, account));
        }
    }
    Ok(found)
}

fn accounts_of(found: &[(i64, i64, String)]) -> Vec<i64> {
    let mut accounts: Vec<i64> = found.iter().map(|(id, _, _)| *id).collect();
    accounts.dedup();
    accounts
}

/// Each level of the name trimmed; Gmail keeps the names of its own labels.
fn clean_name(name: &str) -> Result<String, LabelError> {
    let levels: Vec<&str> = name.split('/').map(str::trim).collect();
    let name = levels.join("/");
    let reserved = RESERVED.contains(&name.to_lowercase().as_str())
        || name.to_lowercase().starts_with("category_");
    if levels.iter().any(|level| level.is_empty()) || name.chars().count() > MAX_NAME || reserved {
        return Err(LabelError::InvalidName);
    }
    Ok(name)
}

fn check_color(color: Option<&LabelColor>) -> Result<(), LabelError> {
    match color {
        Some(color) if !palette().contains(color) => Err(LabelError::InvalidColor),
        _ => Ok(()),
    }
}

/// A label to make, change or delete on Gmail.
pub(crate) struct Edit {
    pub id: String,
    pub name: String,
    pub color: Option<LabelColor>,
    pub delete: bool,
}

impl Edit {
    pub fn gmail_color(&self) -> Option<api::LabelColor> {
        self.color.as_ref().map(LabelColor::for_gmail)
    }
}

/// The parents before the labels inside them, the deletions last.
pub(crate) fn edits(connection: &Connection, account: i64) -> rusqlite::Result<Vec<Edit>> {
    connection
        .prepare(
            "SELECT remote_label_id, name, background_color, text_color, change = 'delete'
             FROM cache.labels WHERE account_id = ?1 AND change IS NOT NULL
             ORDER BY change = 'delete', length(name), name",
        )?
        .query_map([account], |row| {
            let background: Option<String> = row.get(2)?;
            let text: Option<String> = row.get(3)?;
            Ok(Edit {
                id: row.get(0)?,
                name: row.get(1)?,
                color: background
                    .zip(text)
                    .map(|(background, text)| LabelColor { background, text }),
                delete: row.get(4)?,
            })
        })?
        .collect()
}

/// Gmail made a label made here: it takes the id Gmail gave it.
pub(crate) fn created(
    connection: &Connection,
    account: i64,
    app_id: &str,
    gmail_id: &str,
) -> rusqlite::Result<()> {
    connection.execute(
        "DELETE FROM cache.labels WHERE account_id = ?1 AND remote_label_id = ?3 AND change IS NULL",
        params![account, app_id, gmail_id],
    )?;
    connection.execute(
        "UPDATE cache.labels SET remote_label_id = ?3 WHERE account_id = ?1 AND remote_label_id = ?2",
        params![account, app_id, gmail_id],
    )?;
    connection.execute(
        "UPDATE OR IGNORE cache.message_labels SET remote_label_id = ?3 WHERE remote_label_id = ?2
         AND message_id IN (SELECT id FROM cache.messages WHERE account_id = ?1)",
        params![account, app_id, gmail_id],
    )?;
    connection.execute(
        "UPDATE OR REPLACE cache.label_changes SET remote_label_id = ?3
         WHERE account_id = ?1 AND remote_label_id = ?2",
        params![account, app_id, gmail_id],
    )?;
    forget(connection, account, app_id)
}

/// Gmail has the label as it was sent, unless the user changed it again meanwhile.
pub(crate) fn saved(connection: &Connection, account: i64, edit: &Edit) -> rusqlite::Result<()> {
    connection.execute(
        "UPDATE cache.labels SET change = NULL WHERE account_id = ?1 AND remote_label_id = ?2
         AND change = 'save' AND name = ?3 AND background_color IS ?4 AND text_color IS ?5",
        params![
            account,
            edit.id,
            edit.name,
            edit.color.as_ref().map(|c| &c.background),
            edit.color.as_ref().map(|c| &c.text)
        ],
    )?;
    Ok(())
}

/// Gmail deleted it.
pub(crate) fn deleted(connection: &Connection, account: i64, id: &str) -> rusqlite::Result<()> {
    connection.execute(
        "DELETE FROM cache.labels WHERE account_id = ?1 AND remote_label_id = ?2
         AND change = 'delete'",
        params![account, id],
    )?;
    Ok(())
}

/// Gmail refused the change, or no longer has the label: the next copy of Gmail's labels wins.
pub(crate) fn refused(connection: &Connection, account: i64, id: &str) -> rusqlite::Result<()> {
    if id.starts_with("app:") {
        connection.execute(
            "DELETE FROM cache.labels WHERE account_id = ?1 AND remote_label_id = ?2",
            params![account, id],
        )?;
        forget(connection, account, id)?;
    } else {
        connection.execute(
            "UPDATE cache.labels SET change = NULL WHERE account_id = ?1 AND remote_label_id = ?2",
            params![account, id],
        )?;
    }
    Ok(())
}

/// What is left on messages of a label that is no longer.
fn forget(connection: &Connection, account: i64, id: &str) -> rusqlite::Result<()> {
    connection.execute(
        "DELETE FROM cache.message_labels WHERE remote_label_id = ?2
         AND message_id IN (SELECT id FROM cache.messages WHERE account_id = ?1)",
        params![account, id],
    )?;
    connection.execute(
        "DELETE FROM cache.label_changes WHERE account_id = ?1 AND remote_label_id = ?2",
        params![account, id],
    )?;
    Ok(())
}
