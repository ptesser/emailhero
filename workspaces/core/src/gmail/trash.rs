//! Gmail's trash, used in the app at once and sent to Gmail by the sync.

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::{
    messages::{SOURCE, THREAD},
    storage::Database,
};

/// What one action moved to the trash, to take it back out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trashed {
    /// In `cache.db`.
    pub account: i64,
    /// Gmail ids.
    pub messages: Vec<String>,
}

/// Moves a message to the trash. Returns its account and what moved, None when there is no such
/// message.
pub fn trash_message(
    database: &mut Database,
    message_id: i64,
) -> rusqlite::Result<Option<(i64, Trashed)>> {
    trash(database, message_id, "m.id = o.id")
}

/// Moves to the trash every message of the conversation of a message.
pub fn trash_conversation(
    database: &mut Database,
    message_id: i64,
) -> rusqlite::Result<Option<(i64, Trashed)>> {
    trash(
        database,
        message_id,
        &format!("{THREAD} = coalesce(o.remote_thread_id, o.remote_message_id)"),
    )
}

/// The messages of `o`, the given one, that meet `together` go.
fn trash(
    database: &mut Database,
    message_id: i64,
    together: &str,
) -> rusqlite::Result<Option<(i64, Trashed)>> {
    let transaction = database.write()?;
    let found: Vec<(i64, i64, String)> = transaction
        .prepare(&format!(
            "SELECT a.id, m.account_id, m.remote_message_id FROM {SOURCE}
             JOIN cache.messages o ON o.id = ?1
             WHERE m.account_id = o.account_id AND {together} ORDER BY m.sent_at, m.id"
        ))?
        .query_map([message_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect::<Result<_, _>>()?;
    let Some(&(account_id, account, _)) = found.first() else {
        return Ok(None);
    };
    let messages: Vec<String> = found.into_iter().map(|(_, _, id)| id).collect();
    for id in &messages {
        transaction.execute(
            "INSERT INTO cache.trash_changes (account_id, remote_message_id, trashed)
             VALUES (?1, ?2, 1)
             ON CONFLICT (account_id, remote_message_id) DO UPDATE SET trashed = 1, sent = 0",
            params![account, id],
        )?;
    }
    transaction.commit()?;
    Ok(Some((account_id, Trashed { account, messages })))
}

/// Takes back out of the trash what an action moved there. Returns the account, None when it is
/// no longer here.
pub fn untrash(database: &mut Database, trashed: &Trashed) -> rusqlite::Result<Option<i64>> {
    let transaction = database.write()?;
    let account_id = transaction
        .query_row(
            "SELECT a.id FROM cache.accounts ca
             JOIN main.accounts a ON a.provider = ca.provider AND a.fingerprint = ca.fingerprint
             WHERE ca.id = ?1",
            [trashed.account],
            |row| row.get(0),
        )
        .optional()?;
    let Some(account_id) = account_id else {
        return Ok(None);
    };
    for id in &trashed.messages {
        // Gmail never heard of it: forgetting is enough
        let forgotten = transaction.execute(
            "DELETE FROM cache.trash_changes
             WHERE account_id = ?1 AND remote_message_id = ?2 AND trashed AND NOT sent",
            params![trashed.account, id],
        )?;
        if forgotten == 0 {
            transaction.execute(
                "INSERT INTO cache.trash_changes (account_id, remote_message_id, trashed)
                 VALUES (?1, ?2, 0)
                 ON CONFLICT (account_id, remote_message_id) DO UPDATE SET trashed = 0, sent = 0",
                params![trashed.account, id],
            )?;
        }
    }
    transaction.commit()?;
    Ok(Some(account_id))
}

/// The Gmail ids to send, by whether they go to the trash.
pub(crate) fn changes(connection: &Connection, account: i64) -> rusqlite::Result<[Vec<String>; 2]> {
    let mut by_state = [Vec::new(), Vec::new()];
    let mut query = connection.prepare(
        "SELECT remote_message_id, trashed FROM cache.trash_changes
         WHERE account_id = ?1 AND NOT sent ORDER BY remote_message_id",
    )?;
    for change in query.query_map([account], |row| Ok((row.get(0)?, row.get::<_, bool>(1)?)))? {
        let (id, trashed) = change?;
        by_state[usize::from(trashed)].push(id);
    }
    Ok(by_state)
}

/// Gmail has it now, unless the user changed it again meanwhile. A trashed message stays hidden
/// until the history drops it.
pub(crate) fn sent(
    connection: &Connection,
    account: i64,
    remote_id: &str,
    trashed: bool,
) -> rusqlite::Result<()> {
    let statement = if trashed {
        "UPDATE cache.trash_changes SET sent = 1
         WHERE account_id = ?1 AND remote_message_id = ?2 AND trashed AND NOT sent"
    } else {
        "DELETE FROM cache.trash_changes
         WHERE account_id = ?1 AND remote_message_id = ?2 AND NOT trashed AND NOT sent"
    };
    connection.execute(statement, params![account, remote_id])?;
    Ok(())
}

/// The message left `cache.db`: there is nothing left to hide or to send to the trash.
pub(crate) fn forget(
    connection: &Connection,
    account: i64,
    remote_id: &str,
) -> rusqlite::Result<()> {
    connection.execute(
        "DELETE FROM cache.trash_changes
         WHERE account_id = ?1 AND remote_message_id = ?2 AND trashed",
        params![account, remote_id],
    )?;
    Ok(())
}
