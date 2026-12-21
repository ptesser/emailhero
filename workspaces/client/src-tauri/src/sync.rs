use std::{thread, time::Duration};

use email_enhancer_core::{
    accounts,
    auth::google::GoogleEndpoints,
    gmail::{self, Extension, SyncError, SyncStatus},
    storage::{Database, StorageLayout},
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::{accounts::Keychain, data::Data, error::CommandError, semantic, workers::Workers};

const INTERVAL: Duration = Duration::from_secs(5 * 60);

/// The syncs under way, at most one for each account.
pub struct Syncs(pub Workers);

impl Default for Syncs {
    fn default() -> Self {
        Self(Workers::new("sync of account"))
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSync {
    account_id: i64,
    running: bool,
    error: Option<&'static str>,
    #[serde(flatten)]
    status: SyncStatus,
}

pub fn start(app: &AppHandle, account: i64) {
    let handle = app.clone();
    app.state::<Syncs>().0.start(account, move |cancelled| {
        let layout: &StorageLayout = &handle.state::<Data>().layout;
        let mut database =
            Database::connect(layout).map_err(|error| CommandError::new("storage", error))?;
        gmail::sync_account(
            &mut database,
            &handle.state::<Keychain>().0,
            &GoogleEndpoints::default(),
            account,
            cancelled,
        )?;
        semantic::start(&handle);
        Ok(())
    });
}

/// Syncs every connected account now and then every few minutes, as long as the app is open.
pub fn start_schedule(app: AppHandle) {
    thread::spawn(move || {
        loop {
            let accounts = app
                .state::<Data>()
                .with(|database| Ok(accounts::list(database)?))
                .unwrap_or_default();
            for account in accounts.iter().filter(|account| account.connected) {
                start(&app, account.id);
            }
            thread::sleep(INTERVAL);
        }
    });
}

#[tauri::command(async)]
pub fn sync_status(
    data: State<'_, Data>,
    syncs: State<'_, Syncs>,
) -> Result<Vec<AccountSync>, CommandError> {
    // the database is released first: `without` holds the syncs while it waits for the database
    let accounts = data.with(|database| {
        accounts::list(database)?
            .into_iter()
            .map(|account| {
                let status = gmail::status(database, account.id).map_err(SyncError::from)?;
                Ok((account.id, status))
            })
            .collect::<Result<Vec<_>, CommandError>>()
    })?;
    Ok(accounts
        .into_iter()
        .map(|(account_id, status)| AccountSync {
            account_id,
            running: syncs.0.is_running(account_id),
            error: syncs.0.failure(account_id),
            status,
        })
        .collect())
}

#[tauri::command(async)]
pub fn sync_account(app: AppHandle, id: i64) {
    start(&app, id);
}

#[tauri::command(async)]
pub fn extend_sync(app: AppHandle, id: i64, everything: bool) -> Result<(), CommandError> {
    let extension = if everything {
        Extension::Everything
    } else {
        Extension::OneYear
    };
    app.state::<Syncs>().0.without(id, || {
        app.state::<Data>()
            .with(|database| Ok(gmail::extend(database, id, extension)?))
    })?;
    start(&app, id);
    Ok(())
}
