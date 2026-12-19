use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use email_enhancer_core::{
    accounts::{self, Account, AccountError, LocalData},
    auth::{
        AuthError, SIGN_IN_TIMEOUT,
        google::{self, GoogleClient, GoogleEndpoints},
    },
    secrets::SystemKeychain,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::data::Data;

pub struct Keychain(pub SystemKeychain);

/// Tells the sign-in under way to stop.
#[derive(Default)]
pub struct SignIn(std::sync::Mutex<Arc<AtomicBool>>);

impl SignIn {
    /// A new sign-in replaces the one whose browser tab was left behind.
    fn start(&self) -> Arc<AtomicBool> {
        let mut current = self.0.lock().unwrap_or_else(|broken| broken.into_inner());
        current.store(true, Ordering::Relaxed);
        *current = Arc::default();
        current.clone()
    }

    fn cancel(&self) {
        let current = self.0.lock().unwrap_or_else(|broken| broken.into_inner());
        current.store(true, Ordering::Relaxed);
    }
}

/// The UI translates the code; the detail is for whoever has to find out what happened.
#[derive(Debug, Serialize)]
pub struct CommandError {
    code: &'static str,
    detail: String,
}

impl CommandError {
    fn new(code: &'static str, detail: impl ToString) -> Self {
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewGoogleClient {
    client_id: String,
    client_secret: Option<String>,
}

/// The secret stays on this side: the window only needs to know whether there is one.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleClientInfo {
    client_id: String,
    has_secret: bool,
}

impl From<GoogleClient> for GoogleClientInfo {
    fn from(client: GoogleClient) -> Self {
        Self {
            has_secret: client.client_secret.is_some(),
            client_id: client.client_id,
        }
    }
}

// The commands that may wait (keychain prompts, network) are async, to run off the main thread.

#[tauri::command(async)]
pub fn google_client(
    keychain: State<'_, Keychain>,
) -> Result<Option<GoogleClientInfo>, CommandError> {
    Ok(accounts::google_client(&keychain.0)?.map(Into::into))
}

#[tauri::command(async)]
pub fn set_google_client(
    keychain: State<'_, Keychain>,
    client: NewGoogleClient,
) -> Result<(), CommandError> {
    let client = GoogleClient {
        client_id: client.client_id,
        client_secret: client.client_secret,
    };
    Ok(accounts::set_google_client(&keychain.0, &client)?)
}

#[tauri::command(async)]
pub fn list_accounts(data: State<'_, Data>) -> Result<Vec<Account>, CommandError> {
    data.with(|database| Ok(accounts::list(database)?))
}

#[tauri::command(async)]
pub fn connect_google(app: AppHandle, landing_text: String) -> Result<Account, CommandError> {
    let keychain = app.state::<Keychain>();
    let client = accounts::google_client(&keychain.0)?
        .ok_or_else(|| CommandError::new("no-client", "no Google client is set"))?;
    let cancelled = app.state::<SignIn>().start();
    let authorization = google::sign_in(
        &client,
        &GoogleEndpoints::default(),
        &landing_text,
        SIGN_IN_TIMEOUT,
        &cancelled,
        |url| {
            app.opener()
                .open_url(url, None::<&str>)
                .map_err(|error| error.to_string())
        },
    )?;
    app.state::<Data>().with(|database| {
        Ok(accounts::connect_google(
            database,
            &keychain.0,
            &authorization,
        )?)
    })
}

#[tauri::command]
pub fn cancel_sign_in(sign_in: State<'_, SignIn>) {
    sign_in.cancel();
}

#[tauri::command(async)]
pub fn remove_account(
    data: State<'_, Data>,
    keychain: State<'_, Keychain>,
    id: i64,
    erase: bool,
) -> Result<(), CommandError> {
    let local_data = if erase {
        LocalData::Erase
    } else {
        LocalData::Keep
    };
    data.with(|database| Ok(accounts::remove(database, &keychain.0, id, local_data)?))
}

#[tauri::command(async)]
pub fn open_google_console(app: AppHandle) -> Result<(), CommandError> {
    app.opener()
        .open_url(
            "https://console.cloud.google.com/auth/clients",
            None::<&str>,
        )
        .map_err(|error| CommandError::new("browser", error))
}

impl Data {
    fn with<T>(
        &self,
        work: impl FnOnce(&mut email_enhancer_core::storage::Database) -> Result<T, CommandError>,
    ) -> Result<T, CommandError> {
        let database = self
            .database()
            .map_err(|error| CommandError::new("storage", error))?;
        work(&mut database.lock().unwrap_or_else(|broken| broken.into_inner()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_hands_the_client_secret_to_the_window() {
        let info = GoogleClientInfo::from(GoogleClient {
            client_id: "client-1".into(),
            client_secret: Some("secret-1".into()),
        });
        let sent = serde_json::to_string(&info).unwrap();
        assert_eq!(sent, r#"{"clientId":"client-1","hasSecret":true}"#);
    }

    #[test]
    fn cancels_the_sign_in_under_way_and_not_the_next() {
        let sign_in = SignIn::default();
        let first = sign_in.start();
        sign_in.cancel();
        assert!(first.load(Ordering::Relaxed));
        let second = sign_in.start();
        assert!(!second.load(Ordering::Relaxed));
        sign_in.start();
        assert!(second.load(Ordering::Relaxed));
    }
}
