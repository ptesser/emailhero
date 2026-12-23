use std::path::{Path, PathBuf};

pub const WORKSPACE_DB_FILE: &str = "workspace.db";
pub const CACHE_DB_FILE: &str = "cache.db";
pub const EMBEDDINGS_DB_FILE: &str = "embeddings.db";
pub const OUTGOING_DIR: &str = "outgoing";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageLayout {
    pub workspace_db: PathBuf,
    pub cache_db: PathBuf,
    pub embeddings_db: PathBuf,
    /// Copies of the files attached to drafts, until they are sent or thrown away.
    pub outgoing: PathBuf,
}

impl StorageLayout {
    pub fn from_app_data_dir(base_dir: impl AsRef<Path>) -> Self {
        let base = base_dir.as_ref();
        Self {
            workspace_db: base.join(WORKSPACE_DB_FILE),
            cache_db: base.join(CACHE_DB_FILE),
            embeddings_db: base.join(EMBEDDINGS_DB_FILE),
            outgoing: base.join(OUTGOING_DIR),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_the_databases() {
        let layout = StorageLayout::from_app_data_dir("/tmp/email-enhancer");
        assert_eq!(
            layout.workspace_db,
            PathBuf::from("/tmp/email-enhancer/workspace.db")
        );
        assert_eq!(
            layout.cache_db,
            PathBuf::from("/tmp/email-enhancer/cache.db")
        );
        assert_eq!(
            layout.embeddings_db,
            PathBuf::from("/tmp/email-enhancer/embeddings.db")
        );
        assert_ne!(layout.workspace_db, layout.cache_db);
    }
}
