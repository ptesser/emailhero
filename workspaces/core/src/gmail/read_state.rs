//! Read and unread, set in the app at once and sent to Gmail by the sync.

use rusqlite::{OptionalExtension, params};

use super::label_changes;
use crate::{
    messages::{SOURCE, THREAD},
    storage::Database,
};

/// Marks a message read or unread here and keeps the change for Gmail. Returns the account of the
/// message, None when there is no such message.
pub fn mark(
    database: &mut Database,
    message_id: i64,
    unread: bool,
) -> rusqlite::Result<Option<i64>> {
    let transaction = database.write()?;
    let found = transaction
        .query_row(
            &format!(
                "SELECT a.id, m.account_id, m.remote_message_id FROM {SOURCE} WHERE m.id = ?1"
            ),
            [message_id],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?;
    let Some((account, cache_account, remote_id)) = found else {
        return Ok(None);
    };
    label_changes::queue(&transaction, cache_account, &[remote_id], "UNREAD", unread)?;
    transaction.commit()?;
    Ok(Some(account))
}

/// Marks read every message of the conversation of a message, as Gmail does when one opens it.
/// Returns the account when something changed.
pub fn mark_conversation_read(
    database: &mut Database,
    message_id: i64,
) -> rusqlite::Result<Option<i64>> {
    let transaction = database.write()?;
    let found = transaction
        .query_row(
            &format!("SELECT a.id, m.account_id, {THREAD} FROM {SOURCE} WHERE m.id = ?1"),
            [message_id],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?;
    let Some((account, cache_account, thread)) = found else {
        return Ok(None);
    };
    let unread: Vec<String> = transaction
        .prepare(&format!(
            "SELECT m.remote_message_id FROM cache.messages m
             WHERE m.account_id = ?1 AND {THREAD} = ?2 AND EXISTS
                 (SELECT 1 FROM cache.message_labels l
                  WHERE l.message_id = m.id AND l.remote_label_id = 'UNREAD')"
        ))?
        .query_map(params![cache_account, thread], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    label_changes::queue(&transaction, cache_account, &unread, "UNREAD", false)?;
    transaction.commit()?;
    Ok((!unread.is_empty()).then_some(account))
}
