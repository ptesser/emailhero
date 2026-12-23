//! Copies a Gmail mailbox into `cache.db` and keeps it up to date.

mod api;
mod message;
mod outbox;
mod read_state;
mod store;
mod sync;
mod trash;

pub use api::Pace;
pub use outbox::{Original, Outbox, original};
pub use read_state::{mark, mark_conversation_read};
pub use store::{Attachment, SyncStatus, attachments, message_url, status};
pub use sync::{Extension, extend, sync_account};
pub use trash::{Trashed, trash_conversation, trash_message, untrash};

use crate::{accounts::AccountError, auth::AuthError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SyncError {
    #[error(transparent)]
    Auth(#[from] AuthError),
    #[error(transparent)]
    Account(#[from] AccountError),
    #[error("Gmail does not have it any more")]
    NotFound,
    #[error("Gmail asks to slow down")]
    RateLimited,
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
}
