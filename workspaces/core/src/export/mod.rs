//! The portable archive of what the user made in the app: never tokens, secrets or embeddings.

mod archive;
mod import;
mod records;
#[cfg(test)]
mod tests;
mod write;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use import::{ImportCounts, ImportOutcome, ImportPreview, MergeStrategy, import, preview};
pub use write::{ExportChoice, ExportEstimate, estimate, export};

pub const EXPORT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum ExportError {
    #[error("the file is not an export of Email Enhancer")]
    NotAnExport,
    #[error("the file was exported by a newer version of the app")]
    NewerVersion,
    #[error("{0} in the file is damaged")]
    Damaged(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Zip(#[from] zip::result::ZipError),
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// A part of the archive, each in its own file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    /// Tags and notes, with the messages they are on: always there.
    Annotations,
    Settings,
    /// The addresses of the accounts, to connect them again.
    Accounts,
    /// A copy of the downloaded mail, to keep as an archive.
    Mail,
}

impl Section {
    pub(crate) fn file(self) -> &'static str {
        match self {
            Self::Annotations => "annotations.json",
            Self::Settings => "settings.json",
            Self::Accounts => "accounts.json",
            Self::Mail => "messages.jsonl",
        }
    }
}
