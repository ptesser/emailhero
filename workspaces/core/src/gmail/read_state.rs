//! Read and unread, set in the app at once and sent to Gmail by the sync.

use rusqlite::{Connection, OptionalExtension, params};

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
    transaction.execute(
        "INSERT INTO cache.label_changes (account_id, remote_message_id, unread) VALUES (?1, ?2, ?3)
         ON CONFLICT (account_id, remote_message_id) DO UPDATE SET unread = excluded.unread",
        params![cache_account, remote_id, unread],
    )?;
    keep_changes(&transaction, cache_account)?;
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
    let changed = transaction.execute(
        &format!(
            "INSERT INTO cache.label_changes (account_id, remote_message_id, unread)
             SELECT m.account_id, m.remote_message_id, 0 FROM cache.messages m
             WHERE m.account_id = ?1 AND {THREAD} = ?2 AND EXISTS
                 (SELECT 1 FROM cache.message_labels l
                  WHERE l.message_id = m.id AND l.remote_label_id = 'UNREAD')
             ON CONFLICT (account_id, remote_message_id) DO UPDATE SET unread = 0"
        ),
        params![cache_account, thread],
    )?;
    keep_changes(&transaction, cache_account)?;
    transaction.commit()?;
    Ok((changed > 0).then_some(account))
}

/// Gmail's history tells that a message became read or unread since the last sync. Unless it is
/// what the app sent, the user changed it on Gmail after marking it here: Gmail wins.
pub(crate) fn changed_on_gmail(
    connection: &Connection,
    account: i64,
    remote_id: &str,
    unread: bool,
) -> rusqlite::Result<()> {
    let sent: bool = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM cache.sent_label_changes
                        WHERE account_id = ?1 AND remote_message_id = ?2 AND unread = ?3)",
        params![account, remote_id, unread],
        |row| row.get(0),
    )?;
    if !sent {
        connection.execute(
            "DELETE FROM cache.label_changes WHERE account_id = ?1 AND remote_message_id = ?2",
            params![account, remote_id],
        )?;
    }
    Ok(())
}

/// After the history was read past what the app sent.
pub(crate) fn forget_sent(connection: &Connection, account: i64) -> rusqlite::Result<()> {
    connection.execute(
        "DELETE FROM cache.sent_label_changes WHERE account_id = ?1",
        [account],
    )?;
    Ok(())
}

/// Puts back the changes Gmail does not have yet, after the sync copied its own labels.
pub(crate) fn keep_changes(connection: &Connection, account: i64) -> rusqlite::Result<()> {
    connection.execute(
        "DELETE FROM cache.message_labels WHERE remote_label_id = 'UNREAD' AND message_id IN
             (SELECT m.id FROM cache.label_changes c JOIN cache.messages m
              ON m.account_id = c.account_id AND m.remote_message_id = c.remote_message_id
              WHERE c.account_id = ?1 AND NOT c.unread)",
        [account],
    )?;
    connection.execute(
        "INSERT OR IGNORE INTO cache.message_labels (message_id, remote_label_id)
         SELECT m.id, 'UNREAD' FROM cache.label_changes c JOIN cache.messages m
             ON m.account_id = c.account_id AND m.remote_message_id = c.remote_message_id
         WHERE c.account_id = ?1 AND c.unread",
        [account],
    )?;
    Ok(())
}

/// The Gmail ids to send, by whether they become unread; messages no longer here are dropped.
pub(crate) fn changes(connection: &Connection, account: i64) -> rusqlite::Result<[Vec<String>; 2]> {
    connection.execute(
        "DELETE FROM cache.label_changes WHERE account_id = ?1 AND NOT EXISTS
             (SELECT 1 FROM cache.messages m
              WHERE m.account_id = ?1 AND m.remote_message_id = label_changes.remote_message_id)",
        [account],
    )?;
    let mut by_state = [Vec::new(), Vec::new()];
    let mut query = connection.prepare(
        "SELECT remote_message_id, unread FROM cache.label_changes
         WHERE account_id = ?1 ORDER BY remote_message_id",
    )?;
    for change in query.query_map([account], |row| Ok((row.get(0)?, row.get::<_, bool>(1)?)))? {
        let (id, unread) = change?;
        by_state[usize::from(unread)].push(id);
    }
    Ok(by_state)
}

/// Forgets the changes Gmail now has, unless the user changed them again meanwhile.
pub(crate) fn sent(
    connection: &Connection,
    account: i64,
    ids: &[String],
    unread: bool,
) -> rusqlite::Result<()> {
    let mut forget = connection.prepare(
        "DELETE FROM cache.label_changes
         WHERE account_id = ?1 AND remote_message_id = ?2 AND unread = ?3",
    )?;
    let mut remember = connection.prepare(
        "INSERT INTO cache.sent_label_changes (account_id, remote_message_id, unread)
         VALUES (?1, ?2, ?3)
         ON CONFLICT (account_id, remote_message_id) DO UPDATE SET unread = excluded.unread",
    )?;
    for id in ids {
        forget.execute(params![account, id, unread])?;
        remember.execute(params![account, id, unread])?;
    }
    Ok(())
}
