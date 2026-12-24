//! Writing mail: the signature of each account, drafts kept in `workspace.db` and the files they
//! attach, kept as copies until the draft is sent or thrown away.

mod drafts;
mod files;
mod send;
mod signature;
mod start;

pub use drafts::{Draft, delete_draft, draft, drafts, save_draft};
pub use files::{attach, detach};
pub use send::{MAX_BYTES, SendError, send};
pub use signature::{Signature, set_signature, signature};
pub use start::{Started, start};

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ComposeError {
    #[error("no such account")]
    UnknownAccount,
    #[error("no such draft")]
    UnknownDraft,
    #[error(transparent)]
    File(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    New,
    Reply,
    ReplyAll,
    Forward,
}

/// What the user writes, as kept between two sessions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftContent {
    pub kind: Kind,
    /// The Gmail id of the message answered or forwarded.
    pub original: Option<String>,
    /// Each as `Name <address>` or a bare address.
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    /// What the user wrote, without the signature and the quoted message.
    pub html: String,
    /// The signature of the account goes at the end.
    pub signature: bool,
    pub files: Vec<OutgoingFile>,
    /// The attachments of a forwarded message that go with it.
    pub forwarded: Vec<ForwardedFile>,
    /// The quoted message is in `html`, cut into pieces answered one by one.
    #[serde(default)]
    pub inline_quote: bool,
}

/// A copy of a file the user attached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutgoingFile {
    /// The name of the copy in the outgoing folder.
    pub id: String,
    pub name: String,
    pub size_bytes: u64,
}

/// An attachment of the forwarded message, found again by name and size when sending: Gmail gives
/// its attachments a new id each time it is read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForwardedFile {
    pub name: String,
    pub mime_type: String,
    pub size_bytes: Option<u64>,
}

#[cfg(test)]
mod send_tests;
#[cfg(test)]
mod tests;
