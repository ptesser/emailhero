use std::{path::Path, sync::Mutex};

use email_enhancer_core::storage::{Database, StorageLayout};

use crate::error::CommandError;

/// The local databases. A failure to open them is kept, so that the window can open and tell it.
pub struct Data {
    pub layout: StorageLayout,
    database: Result<Mutex<Database>, String>,
}

impl Data {
    pub fn open(data_dir: &Path) -> Self {
        let layout = StorageLayout::from_app_data_dir(data_dir);
        let database = Database::open(&layout)
            .map(Mutex::new)
            .map_err(|error| error.to_string());
        Self { layout, database }
    }

    pub fn database(&self) -> Result<&Mutex<Database>, String> {
        self.database.as_ref().map_err(Clone::clone)
    }

    /// A connection of its own, so long work does not hold the one the window uses.
    pub fn connect(&self) -> Result<Database, CommandError> {
        self.database()
            .map_err(|error| CommandError::new("storage", error))?;
        Database::connect(&self.layout).map_err(|error| CommandError::new("storage", error))
    }

    pub fn with<T>(
        &self,
        work: impl FnOnce(&mut Database) -> Result<T, CommandError>,
    ) -> Result<T, CommandError> {
        let database = self
            .database()
            .map_err(|error| CommandError::new("storage", error))?;
        work(&mut database.lock().unwrap_or_else(|broken| broken.into_inner()))
    }
}
