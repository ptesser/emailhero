//! Labels put on or taken off messages in the app, shown at once and sent to Gmail by the sync.

use rusqlite::{Connection, params};

/// Puts a label on messages, or takes it off, here at once; the sync sends it to Gmail.
pub(crate) fn queue(
    connection: &Connection,
    account: i64,
    remote_ids: &[String],
    label: &str,
    added: bool,
) -> rusqlite::Result<()> {
    let mut insert = connection.prepare_cached(
        "INSERT INTO cache.label_changes (account_id, remote_message_id, remote_label_id, added)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (account_id, remote_message_id, remote_label_id)
         DO UPDATE SET added = excluded.added",
    )?;
    for id in remote_ids {
        insert.execute(params![account, id, label, added])?;
    }
    keep_changes(connection, account)
}

/// Gmail's history tells that a label was put on or taken off a message since the last sync.
/// Unless it is what the app sent, the user changed it on Gmail after changing it here: Gmail wins.
pub(crate) fn changed_on_gmail(
    connection: &Connection,
    account: i64,
    remote_id: &str,
    label: &str,
    added: bool,
) -> rusqlite::Result<()> {
    let sent: bool = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM cache.sent_label_changes
                        WHERE account_id = ?1 AND remote_message_id = ?2 AND remote_label_id = ?3
                        AND added = ?4)",
        params![account, remote_id, label, added],
        |row| row.get(0),
    )?;
    if !sent {
        connection.execute(
            "DELETE FROM cache.label_changes
             WHERE account_id = ?1 AND remote_message_id = ?2 AND remote_label_id = ?3",
            params![account, remote_id, label],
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
        "DELETE FROM cache.message_labels WHERE (message_id, remote_label_id) IN
             (SELECT m.id, c.remote_label_id FROM cache.label_changes c JOIN cache.messages m
              ON m.account_id = c.account_id AND m.remote_message_id = c.remote_message_id
              WHERE c.account_id = ?1 AND NOT c.added)",
        [account],
    )?;
    connection.execute(
        "INSERT OR IGNORE INTO cache.message_labels (message_id, remote_label_id)
         SELECT m.id, c.remote_label_id FROM cache.label_changes c JOIN cache.messages m
             ON m.account_id = c.account_id AND m.remote_message_id = c.remote_message_id
         WHERE c.account_id = ?1 AND c.added",
        [account],
    )?;
    Ok(())
}

/// What to send: a label, whether it goes on, and the Gmail ids. Messages no longer here and
/// labels Gmail no longer has are dropped; labels Gmail has not made yet wait.
pub(crate) fn changes(
    connection: &Connection,
    account: i64,
) -> rusqlite::Result<Vec<(String, bool, Vec<String>)>> {
    connection.execute(
        "DELETE FROM cache.label_changes WHERE account_id = ?1 AND (
             NOT EXISTS (SELECT 1 FROM cache.messages m WHERE m.account_id = ?1
                         AND m.remote_message_id = label_changes.remote_message_id)
             OR (remote_label_id NOT IN ('UNREAD', 'INBOX', 'STARRED', 'IMPORTANT')
                 AND NOT EXISTS (SELECT 1 FROM cache.labels l WHERE l.account_id = ?1
                                 AND l.remote_label_id = label_changes.remote_label_id)))",
        [account],
    )?;
    let mut grouped: Vec<(String, bool, Vec<String>)> = Vec::new();
    let mut query = connection.prepare(
        "SELECT remote_label_id, added, remote_message_id FROM cache.label_changes
         WHERE account_id = ?1 AND remote_label_id NOT LIKE 'app:%'
         ORDER BY remote_label_id, added, remote_message_id",
    )?;
    let rows = query.query_map([account], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, bool>(1)?,
            row.get(2)?,
        ))
    })?;
    for row in rows {
        let (label, added, id) = row?;
        match grouped.last_mut() {
            Some((l, a, ids)) if *l == label && *a == added => ids.push(id),
            _ => grouped.push((label, added, vec![id])),
        }
    }
    Ok(grouped)
}

/// Forgets the changes Gmail now has, unless the user changed them again meanwhile.
pub(crate) fn sent(
    connection: &Connection,
    account: i64,
    ids: &[String],
    label: &str,
    added: bool,
) -> rusqlite::Result<()> {
    let mut forget = connection.prepare_cached(
        "DELETE FROM cache.label_changes WHERE account_id = ?1 AND remote_message_id = ?2
         AND remote_label_id = ?3 AND added = ?4",
    )?;
    let mut remember = connection.prepare_cached(
        "INSERT INTO cache.sent_label_changes
         (account_id, remote_message_id, remote_label_id, added) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (account_id, remote_message_id, remote_label_id)
         DO UPDATE SET added = excluded.added",
    )?;
    for id in ids {
        forget.execute(params![account, id, label, added])?;
        remember.execute(params![account, id, label, added])?;
    }
    Ok(())
}
