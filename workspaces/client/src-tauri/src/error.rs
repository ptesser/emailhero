use email_enhancer_core::{
    accounts::AccountError,
    annotations::AnnotationError,
    auth::AuthError,
    compose::{ComposeError, SendError},
    export::ExportError,
    gmail::{LabelError, SyncError},
    rusqlite,
    semantic::SemanticError,
};
use serde::Serialize;

/// The UI translates the code; the detail is for whoever has to find out what happened.
#[derive(Debug, Serialize)]
pub struct CommandError {
    pub code: &'static str,
    pub detail: String,
}

impl CommandError {
    pub fn new(code: &'static str, detail: impl ToString) -> Self {
        Self {
            code,
            detail: detail.to_string(),
        }
    }
}

impl From<AuthError> for CommandError {
    fn from(error: AuthError) -> Self {
        let code = match error {
            AuthError::Cancelled => "cancelled",
            AuthError::TimedOut => "timed-out",
            AuthError::Expired => "expired",
            AuthError::Denied => "denied",
            AuthError::MissingPermission => "missing-permission",
            AuthError::ApiDisabled => "api-disabled",
            AuthError::Rejected(_) => "rejected",
            AuthError::Network(_) => "network",
            AuthError::Browser(_) => "browser",
            AuthError::Io(_) => "unknown",
        };
        Self::new(code, error)
    }
}

impl From<AccountError> for CommandError {
    fn from(error: AccountError) -> Self {
        let code = match error {
            AccountError::Secrets(_) | AccountError::Format(_) => "keychain",
            AccountError::Database(_) => "storage",
            AccountError::Unknown => "unknown",
        };
        Self::new(code, error)
    }
}

impl From<SyncError> for CommandError {
    fn from(error: SyncError) -> Self {
        match error {
            SyncError::Auth(error) => error.into(),
            SyncError::Account(error) => error.into(),
            SyncError::RateLimited => Self::new("rate-limited", error),
            SyncError::Database(_) => Self::new("storage", error),
            SyncError::NotFound => Self::new("unknown", error),
            SyncError::Conflict => Self::new("label-exists", error),
        }
    }
}

impl From<rusqlite::Error> for CommandError {
    fn from(error: rusqlite::Error) -> Self {
        Self::new("storage", error)
    }
}

impl From<SemanticError> for CommandError {
    fn from(error: SemanticError) -> Self {
        let code = match error {
            SemanticError::NotRunning => "ollama-not-running",
            SemanticError::MissingModel(_) => "ollama-model-missing",
            SemanticError::Ollama(_) => "ollama",
            SemanticError::Sqlite(_) => "storage",
        };
        Self::new(code, error)
    }
}

impl From<AnnotationError> for CommandError {
    fn from(error: AnnotationError) -> Self {
        let code = match error {
            AnnotationError::NameTaken => "tag-exists",
            AnnotationError::Gone => "gone",
            AnnotationError::Empty => "unknown",
            AnnotationError::Database(_) => "storage",
        };
        Self::new(code, error)
    }
}

impl From<ExportError> for CommandError {
    fn from(error: ExportError) -> Self {
        let code = match error {
            ExportError::NotAnExport => "not-an-export",
            ExportError::NewerVersion => "newer-export",
            ExportError::Damaged(_) | ExportError::Json(_) => "damaged-export",
            ExportError::Io(_) | ExportError::Zip(_) => "file",
            ExportError::Database(_) => "storage",
        };
        Self::new(code, error)
    }
}

impl From<ComposeError> for CommandError {
    fn from(error: ComposeError) -> Self {
        let code = match error {
            ComposeError::UnknownAccount | ComposeError::Json(_) => "unknown",
            ComposeError::UnknownDraft => "gone",
            ComposeError::File(_) => "file",
            ComposeError::Database(_) => "storage",
        };
        Self::new(code, error)
    }
}

impl From<SendError> for CommandError {
    fn from(error: SendError) -> Self {
        let code = match error {
            SendError::Compose(error) => return error.into(),
            SendError::Gmail(error) => return error.into(),
            SendError::NoRecipient => "no-recipient",
            SendError::InvalidAddress(_) => "invalid-address",
            SendError::TooLarge => "too-large",
            SendError::MissingFile(_) => "missing-file",
            SendError::Mime(_) => "unknown",
        };
        Self::new(code, error)
    }
}

impl From<LabelError> for CommandError {
    fn from(error: LabelError) -> Self {
        let code = match error {
            LabelError::InvalidName => "label-name",
            LabelError::NameTaken => "label-exists",
            LabelError::Gone => "gone",
            LabelError::InvalidColor => "unknown",
            LabelError::Database(_) => "storage",
        };
        Self::new(code, error)
    }
}
