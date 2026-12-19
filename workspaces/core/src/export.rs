pub const EXPORT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeStrategy {
    Skip,
    Overwrite,
    KeepNewest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportManifest {
    pub schema_version: u32,
    pub app_version: String,
    pub created_at: String,
    pub includes_messages: bool,
}

impl ExportManifest {
    pub fn new(
        app_version: impl Into<String>,
        created_at: impl Into<String>,
        includes_messages: bool,
    ) -> Self {
        Self {
            schema_version: EXPORT_SCHEMA_VERSION,
            app_version: app_version.into(),
            created_at: created_at.into(),
            includes_messages,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_current_schema_version() {
        let manifest = ExportManifest::new("0.1.0", "2026-12-19T00:00:00Z", false);
        assert_eq!(manifest.schema_version, EXPORT_SCHEMA_VERSION);
        assert!(!manifest.includes_messages);
    }
}
