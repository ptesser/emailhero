use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

use crate::error::CommandError;

struct Running {
    cancelled: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

/// Work in the background, at most one for each key, each on its thread.
pub struct Workers {
    /// What they do, for the log.
    name: &'static str,
    running: Mutex<HashMap<i64, Running>>,
    failures: Arc<Mutex<HashMap<i64, &'static str>>>,
}

impl Workers {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            running: Mutex::default(),
            failures: Arc::default(),
        }
    }

    /// Does nothing when the work of the key is already under way.
    pub fn start(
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
        let name = self.name;
        let thread = thread::spawn({
            let cancelled = cancelled.clone();
            move || {
                let result = work(&cancelled);
                let mut failures = lock(&failures);
                match result {
                    Err(error) if error.code != "cancelled" => {
                        eprintln!("{name} {account}: {}", error.detail);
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

    /// Runs `work` while nothing works for the key, stopping the work under way.
    pub fn without<T>(&self, account: i64, work: impl FnOnce() -> T) -> T {
        let mut running = lock(&self.running);
        if let Some(sync) = running.remove(&account) {
            sync.cancelled.store(true, Ordering::Relaxed);
            let _ = sync.thread.join();
        }
        work()
    }

    pub fn is_running(&self, account: i64) -> bool {
        lock(&self.running)
            .get(&account)
            .is_some_and(|sync| !sync.thread.is_finished())
    }

    pub fn failure(&self, account: i64) -> Option<&'static str> {
        lock(&self.failures).get(&account).copied()
    }
}

pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|broken| broken.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use email_enhancer_core::{auth::AuthError, gmail::SyncError};
    use std::{sync::mpsc, time::Duration};

    fn wait_for_cancel(cancelled: &AtomicBool) -> Result<(), CommandError> {
        while !cancelled.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(1));
        }
        Err(SyncError::Auth(AuthError::Cancelled).into())
    }

    #[test]
    fn works_once_at_a_time_for_a_key_and_stops_on_request() {
        let workers = Workers::new("test");
        workers.start(1, wait_for_cancel);
        workers.start(1, |_| panic!("started twice"));
        assert!(workers.is_running(1));

        let running = workers.without(1, || "nothing runs");

        assert_eq!(running, "nothing runs");
        assert!(!workers.is_running(1));
        assert_eq!(workers.failure(1), None, "stopping is not a failure");
    }

    #[test]
    fn remembers_a_failure_until_the_next_success() {
        let workers = Workers::new("test");
        let (done, finished) = mpsc::channel();
        workers.start(1, |_| Err(SyncError::RateLimited.into()));
        while workers.is_running(1) {
            thread::yield_now();
        }
        assert_eq!(workers.failure(1), Some("rate-limited"));

        workers.start(1, move |_| {
            done.send(()).unwrap();
            Ok(())
        });
        finished.recv().unwrap();
        while workers.is_running(1) {
            thread::yield_now();
        }
        assert_eq!(workers.failure(1), None);
    }
}
