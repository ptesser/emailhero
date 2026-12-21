pub mod google;
mod loopback;

use std::{io, time::Duration};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("the sign-in was cancelled")]
    Cancelled,
    #[error("nobody completed the sign-in in time")]
    TimedOut,
    #[error("the user refused the access")]
    Denied,
    #[error("the access has expired or was withdrawn")]
    Expired,
    #[error("the permission to read and change the mail was not granted")]
    MissingPermission,
    #[error("the Gmail API is not enabled in the Google Cloud project")]
    ApiDisabled,
    #[error("Google refused the client: {0}")]
    Rejected(String),
    #[error("Google could not be reached: {0}")]
    Network(String),
    #[error("the browser could not be opened: {0}")]
    Browser(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

/// How long the user has to complete the sign-in in the browser.
pub const SIGN_IN_TIMEOUT: Duration = Duration::from_secs(5 * 60);
