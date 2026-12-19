use std::{path::Path, sync::Mutex};

use email_enhancer_core::storage::{Database, StorageLayout};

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
}
