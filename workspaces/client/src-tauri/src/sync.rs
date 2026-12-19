use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use email_enhancer_core::{
    accounts,
    auth::google::GoogleEndpoints,
    gmail::{self, Extension, SyncError, SyncStatus},
    storage::{Database, StorageLayout},
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::{accounts::Keychain, data::Data, error::CommandError};

const INTERVAL: Duration = Duration::from_secs(5 * 60);

struct Running {
    cancelled: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

/// The syncs under way, at most one for each account, each on its thread.
#[derive(Default)]
pub struct Syncs {
    running: Mutex<HashMap<i64, Running>>,
    failures: Arc<Mutex<HashMap<i64, &'static str>>>,
}

impl Syncs {
    /// Does nothing when the account is already being synced.
    fn start(
        &self,
        account: i64,
        work: impl FnOnce(&AtomicBool) -> Result<(), CommandError> + Send + 'static,
    ) {
        let mut running = lock(&self.running);
        if running
            .get(&account)
            .is_some_and(|sync| !sync.thread.is_finished())
        {
            return;
        }
        let cancelled = Arc::<AtomicBool>::default();
        let failures = self.failures.clone();
        let thread = thread::spawn({
            let cancelled = cancelled.clone();
            move || {
                let result = work(&cancelled);
                let mut failures = lock(&failures);
                match result {
                    Err(error) if error.code != "cancelled" => {
                        eprintln!("sync of account {account}: {}", error.detail);
                        failures.insert(account, error.code);
                    }
                    _ => {
                        failures.remove(&account);
                    }
                }
            }
        });
        running.insert(account, Running { cancelled, thread });
    }

    /// Runs `work` while nothing syncs the account, stopping the sync under way.
    pub fn without<T>(&self, account: i64, work: impl FnOnce() -> T) -> T {
        let mut running = lock(&self.running);
        if let Some(sync) = running.remove(&account) {
            sync.cancelled.store(true, Ordering::Relaxed);
            let _ = sync.thread.join();
        }
        work()
    }

    fn is_running(&self, account: i64) -> bool {
        lock(&self.running)
            .get(&account)
            .is_some_and(|sync| !sync.thread.is_finished())
    }

    fn failure(&self, account: i64) -> Option<&'static str> {
        lock(&self.failures).get(&account).copied()
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|broken| broken.into_inner())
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
    app.state::<Syncs>().start(account, move |cancelled| {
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
            running: syncs.is_running(account_id),
            error: syncs.failure(account_id),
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
    app.state::<Syncs>().without(id, || {
        app.state::<Data>()
            .with(|database| Ok(gmail::extend(database, id, extension)?))
    })?;
    start(&app, id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use email_enhancer_core::auth::AuthError;
    use std::sync::mpsc;

    fn wait_for_cancel(cancelled: &AtomicBool) -> Result<(), CommandError> {
        while !cancelled.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(1));
        }
        Err(SyncError::Auth(AuthError::Cancelled).into())
    }

    #[test]
    fn syncs_an_account_once_at_a_time_and_stops_on_request() {
        let syncs = Syncs::default();
        syncs.start(1, wait_for_cancel);
        syncs.start(1, |_| panic!("started twice"));
        assert!(syncs.is_running(1));

        let running = syncs.without(1, || "nothing runs");

        assert_eq!(running, "nothing runs");
        assert!(!syncs.is_running(1));
        assert_eq!(syncs.failure(1), None, "stopping is not a failure");
    }

    #[test]
    fn remembers_a_failure_until_the_next_success() {
        let syncs = Syncs::default();
        let (done, finished) = mpsc::channel();
        syncs.start(1, |_| Err(SyncError::RateLimited.into()));
        while syncs.is_running(1) {
            thread::yield_now();
        }
        assert_eq!(syncs.failure(1), Some("rate-limited"));

        syncs.start(1, move |_| {
            done.send(()).unwrap();
            Ok(())
        });
        finished.recv().unwrap();
        while syncs.is_running(1) {
            thread::yield_now();
        }
        assert_eq!(syncs.failure(1), None);
    }
}
