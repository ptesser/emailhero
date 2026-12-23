//! The content of the files of the archive. Messages are named by their stable key, never by a row
//! id of this computer.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Section;
pub(crate) use crate::compose::Signature;

pub(crate) const MANIFEST: &str = "manifest.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Manifest {
    pub schema_version: u32,
    pub app_version: String,
    /// Unix milliseconds.
    pub created_at: i64,
    pub sections: Vec<Section>,
    /// SHA-256 of each file, in hexadecimal.
    pub checksums: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AccountKey {
    pub provider: String,
    pub fingerprint: String,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) struct Annotations {
    pub tags: Vec<TagRecord>,
    pub accounts: Vec<AccountMessages>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TagRecord {
    pub name: String,
    pub color: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AccountMessages {
    #[serde(flatten)]
    pub account: AccountKey,
    pub messages: Vec<MessageRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct MessageRecord {
    pub remote_message_id: String,
    pub rfc_message_id: Option<String>,
    pub tags: Vec<TaggedRecord>,
    pub notes: Vec<NoteRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TaggedRecord {
    pub name: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct NoteRecord {
    pub body: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AccountRecord {
    #[serde(flatten)]
    pub account: AccountKey,
    pub sync_since: Option<i64>,
    /// Missing from the archives made before signatures.
    #[serde(default)]
    pub signature: Signature,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub(crate) struct Settings {
    /// The settings kept in workspace.db.
    pub workspace: BTreeMap<String, String>,
    /// The settings the window keeps, as it gave them.
    pub client: Option<serde_json::Value>,
}

/// A line of `messages.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct MailRecord {
    pub provider: String,
    pub fingerprint: String,
    pub remote_message_id: String,
    pub remote_thread_id: Option<String>,
    pub rfc_message_id: Option<String>,
    pub sender_name: String,
    pub sender_address: String,
    pub subject: String,
    pub body_text: String,
    pub body_html: Option<String>,
    pub sent_at: i64,
    pub recipients: Vec<RecipientRecord>,
    pub labels: Vec<String>,
    pub attachments: Vec<AttachmentRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RecipientRecord {
    pub kind: String,
    pub name: String,
    pub address: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AttachmentRecord {
    pub file_name: String,
    pub mime_type: String,
    pub size_bytes: Option<i64>,
}
