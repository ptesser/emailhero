use serde::Serialize;
use tauri::{AppHandle, State};

use crate::data::Data;

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: String,
    workspace_db: String,
}

impl AppInfo {
    fn new(version: String, data: &Data) -> Result<Self, String> {
        data.database()?;
        Ok(Self {
            version,
            workspace_db: data.layout.workspace_db.display().to_string(),
        })
    }
}

#[tauri::command]
pub fn app_info(app: AppHandle, data: State<'_, Data>) -> Result<AppInfo, String> {
    AppInfo::new(app.package_info().version.to_string(), &data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn points_to_the_workspace_database_it_created() {
        let dir = tempfile::tempdir().unwrap();
        let info = AppInfo::new("0.1.0".to_string(), &Data::open(dir.path())).unwrap();

        let expected = dir.path().join("workspace.db");
        assert!(expected.exists());
        assert_eq!(info.version, "0.1.0");
        assert_eq!(info.workspace_db, expected.display().to_string());
    }

    #[test]
    fn reports_a_workspace_that_cannot_be_opened() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("workspace.db"),
            "not a database".repeat(100),
        )
        .unwrap();

        let error = AppInfo::new("0.1.0".to_string(), &Data::open(dir.path())).unwrap_err();

        assert!(error.contains("damaged"), "{error}");
    }
}
