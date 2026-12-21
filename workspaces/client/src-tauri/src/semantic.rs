use std::sync::atomic::{AtomicBool, Ordering};

use email_enhancer_core::{
    accounts::now,
    search::Filters,
    semantic::{self, Ollama, Progress, SemanticError, Settings, Topic},
    storage::Database,
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::{data::Data, error::CommandError, workers::Workers};

/// The index has one worker for all accounts.
const INDEX: i64 = 0;

/// Reads the new mail with the local model, while the user wants it.
pub struct Indexer {
    workers: Workers,
    paused: AtomicBool,
}

impl Default for Indexer {
    fn default() -> Self {
        Self {
            workers: Workers::new("semantic index"),
            paused: AtomicBool::new(false),
        }
    }
}

impl Indexer {
    /// Runs `work` while nothing writes vectors.
    pub fn without<T>(&self, work: impl FnOnce() -> T) -> T {
        self.workers.without(INDEX, work)
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SemanticStatus {
    #[serde(flatten)]
    settings: Settings,
    /// What happens, from off to ready.
    state: &'static str,
    #[serde(flatten)]
    progress: Progress,
}

/// Reads what is new, unless the user turned the index off or paused it.
pub fn start(app: &AppHandle) {
    let indexer = app.state::<Indexer>();
    if indexer.paused.load(Ordering::Relaxed) {
        return;
    }
    let Ok(settings) = app
        .state::<Data>()
        .with(|database| Ok(semantic::settings(database)?))
    else {
        return;
    };
    if !settings.enabled {
        return;
    }
    let layout = app.state::<Data>().layout.clone();
    indexer.workers.start(INDEX, move |cancelled| {
        let mut database =
            Database::connect(&layout).map_err(|error| CommandError::new("storage", error))?;
        let ollama = Ollama::local();
        ollama.check(&settings.model)?;
        semantic::index(&mut database, &ollama, &settings.model, cancelled)?;
        Ok(())
    });
}

#[tauri::command(async)]
pub fn semantic_status(
    data: State<'_, Data>,
    indexer: State<'_, Indexer>,
) -> Result<SemanticStatus, CommandError> {
    let (settings, progress) = data.with(|database| {
        let settings = semantic::settings(database)?;
        let progress = semantic::progress(database, &settings.model)?;
        Ok((settings, progress))
    })?;
    let state = if !settings.enabled {
        "off"
    } else {
        match Ollama::local().check(&settings.model) {
            Err(SemanticError::NotRunning) => "not-running",
            Err(SemanticError::MissingModel(_)) => "missing-model",
            Err(_) => "failed",
            Ok(()) if indexer.workers.is_running(INDEX) => "working",
            Ok(()) if indexer.paused.load(Ordering::Relaxed) => "paused",
            Ok(()) if progress.done == progress.total => "ready",
            Ok(()) if indexer.workers.failure(INDEX).is_some() => "failed",
            Ok(()) => "waiting",
        }
    };
    Ok(SemanticStatus {
        settings,
        state,
        progress,
    })
}

#[tauri::command(async)]
pub fn set_semantic(app: AppHandle, enabled: bool, model: String) -> Result<(), CommandError> {
    let indexer = app.state::<Indexer>();
    indexer.without(|| {
        app.state::<Data>().with(|database| {
            Ok(semantic::set_settings(
                database,
                &Settings { enabled, model },
            )?)
        })
    })?;
    indexer.paused.store(false, Ordering::Relaxed);
    start(&app);
    Ok(())
}

/// Pauses the index, or goes on with it.
#[tauri::command(async)]
pub fn pause_index(app: AppHandle, paused: bool) {
    let indexer = app.state::<Indexer>();
    indexer.paused.store(paused, Ordering::Relaxed);
    if paused {
        indexer.without(|| ());
    } else {
        start(&app);
    }
}

#[tauri::command(async)]
pub fn find_topic(
    data: State<'_, Data>,
    query: String,
    filters: Filters,
) -> Result<Topic, CommandError> {
    let settings = data.with(|database| Ok(semantic::settings(database)?))?;
    if !settings.enabled {
        return Err(CommandError::new(
            "semantic-off",
            "the search by meaning is off",
        ));
    }
    let ollama = Ollama::local();
    // embedding the query can take a while: the database stays free meanwhile
    let layout = data.layout.clone();
    let database =
        Database::connect(&layout).map_err(|error| CommandError::new("storage", error))?;
    Ok(semantic::topic(
        &database,
        &ollama,
        &settings.model,
        &query,
        &filters,
        now(),
    )?)
}
