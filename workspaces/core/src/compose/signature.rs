use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use super::ComposeError;
use crate::storage::Database;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Signature {
    /// Empty for none.
    pub html: String,
    /// It also goes in replies and forwards, not only in new mail.
    pub on_replies: bool,
}

pub fn signature(database: &Database, account_id: i64) -> Result<Signature, ComposeError> {
    database
        .connection()
        .query_row(
            "SELECT signature_html, signature_on_replies FROM accounts WHERE id = ?1",
            [account_id],
            |row| {
                Ok(Signature {
                    html: row.get(0)?,
                    on_replies: row.get(1)?,
                })
            },
        )
        .optional()?
        .ok_or(ComposeError::UnknownAccount)
}

pub fn set_signature(
    database: &Database,
    account_id: i64,
    signature: &Signature,
) -> Result<(), ComposeError> {
    let changed = database.connection().execute(
        "UPDATE accounts SET signature_html = ?2, signature_on_replies = ?3 WHERE id = ?1",
        params![account_id, signature.html.trim(), signature.on_replies],
    )?;
    match changed {
        0 => Err(ComposeError::UnknownAccount),
        _ => Ok(()),
    }
}
