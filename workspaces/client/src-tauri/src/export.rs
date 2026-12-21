use std::path::{Path, PathBuf};

use email_enhancer_core::{
    export::{self, ExportChoice, ExportEstimate, ImportOutcome, ImportPreview, MergeStrategy},
    storage::Database,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::{data::Data, error::CommandError};

/// The texts of the file dialog, in the language of the window.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDialog {
    title: String,
    file_name: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportFile {
    path: String,
    name: String,
    preview: ImportPreview,
}

#[tauri::command(async)]
pub fn export_estimate(data: State<'_, Data>) -> Result<ExportEstimate, CommandError> {
    Ok(export::estimate(&own_connection(&data)?)?)
}

/// None when the user closes the dialog without a file.
#[tauri::command(async)]
pub fn export_data(
    app: AppHandle,
    data: State<'_, Data>,
    dialog: FileDialog,
    choice: ExportChoice,
    client_settings: Option<serde_json::Value>,
) -> Result<Option<String>, CommandError> {
    let mut builder = app
        .dialog()
        .file()
        .set_title(dialog.title)
        .add_filter("Zip", &["zip"]);
    if let Some(name) = dialog.file_name {
        builder = builder.set_file_name(name);
    }
    let Some(target) = builder.blocking_save_file() else {
        return Ok(None);
    };
    let target = local(target.into_path())?;
    let version = app.package_info().version.to_string();
    export::export(
        &own_connection(&data)?,
        &target,
        choice,
        client_settings,
        &version,
    )?;
    Ok(Some(target.display().to_string()))
}

#[tauri::command(async)]
pub fn choose_import(
    app: AppHandle,
    data: State<'_, Data>,
    dialog: FileDialog,
) -> Result<Option<ImportFile>, CommandError> {
    let picked = app
        .dialog()
        .file()
        .set_title(dialog.title)
        .add_filter("Zip", &["zip"])
        .blocking_pick_file();
    let Some(file) = picked else {
        return Ok(None);
    };
    let path = local(file.into_path())?;
    let preview = export::preview(&mut own_connection(&data)?, &path)?;
    Ok(Some(ImportFile {
        name: file_name(&path),
        path: path.display().to_string(),
        preview,
    }))
}

#[tauri::command(async)]
pub fn import_data(
    data: State<'_, Data>,
    path: String,
    strategy: MergeStrategy,
) -> Result<ImportOutcome, CommandError> {
    Ok(export::import(
        &mut own_connection(&data)?,
        Path::new(&path),
        strategy,
        &backups(&data)?,
    )?)
}

/// Beside the databases, where the user can find them.
fn backups(data: &Data) -> Result<PathBuf, CommandError> {
    data.layout
        .workspace_db
        .parent()
        .map(|folder| folder.join("backups"))
        .ok_or_else(|| CommandError::new("storage", "the data folder is unknown"))
}

/// A connection of its own, so a long export does not hold the one the window uses.
fn own_connection(data: &Data) -> Result<Database, CommandError> {
    data.database()
        .map_err(|error| CommandError::new("storage", error))?;
    Database::connect(&data.layout).map_err(|error| CommandError::new("storage", error))
}

fn local<E: ToString>(path: Result<PathBuf, E>) -> Result<PathBuf, CommandError> {
    path.map_err(|error| CommandError::new("file", error))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use email_enhancer_core::export::ExportError;

    #[test]
    fn keeps_the_backups_beside_the_data() {
        let dir = tempfile::tempdir().unwrap();
        let data = Data::open(dir.path());

        assert_eq!(backups(&data).unwrap(), dir.path().join("backups"));
        assert!(export::estimate(&own_connection(&data).unwrap()).is_ok());
    }

    #[test]
    fn tells_the_window_why_a_file_cannot_be_imported() {
        let codes = [
            ExportError::NotAnExport,
            ExportError::NewerVersion,
            ExportError::Damaged("annotations.json".into()),
        ]
        .map(|error| CommandError::from(error).code);

        assert_eq!(codes, ["not-an-export", "newer-export", "damaged-export"]);
    }
}
