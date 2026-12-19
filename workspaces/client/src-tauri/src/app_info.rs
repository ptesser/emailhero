use std::path::Path;

use email_enhancer_core::storage::StorageLayout;
use serde::Serialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: String,
    workspace_db: String,
}

impl AppInfo {
    fn new(version: String, data_dir: &Path) -> Self {
        let layout = StorageLayout::from_app_data_dir(data_dir);
        Self {
            version,
            workspace_db: layout.workspace_db.display().to_string(),
        }
    }
}

#[tauri::command]
pub fn app_info(app: AppHandle) -> Result<AppInfo, String> {
    let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(AppInfo::new(
        app.package_info().version.to_string(),
        &data_dir,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_to_the_workspace_database_of_the_data_folder() {
        let info = AppInfo::new("0.1.0".to_string(), Path::new("data"));
        let expected = Path::new("data").join("workspace.db");
        assert_eq!(info.version, "0.1.0");
        assert_eq!(info.workspace_db, expected.display().to_string());
    }
}
