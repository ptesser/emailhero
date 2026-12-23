use std::path::Path;

use rusqlite::{OptionalExtension, Row, params};
use serde::Serialize;

use super::{ComposeError, DraftContent, files};
use crate::{accounts::now, storage::Database};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Draft {
    pub id: i64,
    pub account_id: i64,
    /// Unix milliseconds.
    pub updated_at: i64,
    pub content: DraftContent,
}

/// Saves a new draft when `id` is None. Returns it as kept.
pub fn save_draft(
    database: &Database,
    id: Option<i64>,
    account_id: i64,
    content: &DraftContent,
) -> Result<Draft, ComposeError> {
    let json = serde_json::to_string(content)?;
    let connection = database.connection();
    let saved = match id {
        None => connection
            .query_row(
                "INSERT INTO drafts (account_id, content, updated_at)
                 SELECT id, ?2, ?3 FROM accounts WHERE id = ?1 RETURNING id, updated_at",
                params![account_id, json, now()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or(ComposeError::UnknownAccount)?,
        Some(id) => connection
            .query_row(
                "UPDATE drafts SET account_id = ?2, content = ?3, updated_at = ?4 WHERE id = ?1
                 RETURNING id, updated_at",
                params![id, account_id, json, now()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or(ComposeError::UnknownDraft)?,
    };
    Ok(Draft {
        id: saved.0,
        account_id,
        updated_at: saved.1,
        content: content.clone(),
    })
}

/// The drafts, the latest first.
pub fn drafts(database: &Database) -> Result<Vec<Draft>, ComposeError> {
    let mut query = database.connection().prepare(
        "SELECT id, account_id, updated_at, content FROM drafts ORDER BY updated_at DESC, id DESC",
    )?;
    let rows: Vec<(i64, i64, i64, String)> =
        query.query_map([], read)?.collect::<Result<_, _>>()?;
    rows.into_iter().map(parse).collect()
}

pub fn draft(database: &Database, id: i64) -> Result<Option<Draft>, ComposeError> {
    database
        .connection()
        .query_row(
            "SELECT id, account_id, updated_at, content FROM drafts WHERE id = ?1",
            [id],
            read,
        )
        .optional()?
        .map(parse)
        .transpose()
}

/// Throws a draft away, with the copies of its files.
pub fn delete_draft(database: &Database, outgoing: &Path, id: i64) -> Result<(), ComposeError> {
    let Some(found) = draft(database, id)? else {
        return Ok(());
    };
    database
        .connection()
        .execute("DELETE FROM drafts WHERE id = ?1", [id])?;
    for file in &found.content.files {
        files::detach(outgoing, &file.id)?;
    }
    Ok(())
}

fn read(row: &Row) -> rusqlite::Result<(i64, i64, i64, String)> {
    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
}

fn parse(
    (id, account_id, updated_at, content): (i64, i64, i64, String),
) -> Result<Draft, ComposeError> {
    Ok(Draft {
        id,
        account_id,
        updated_at,
        content: serde_json::from_str(&content)?,
    })
}
