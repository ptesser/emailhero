//! Gmail labels changed here at once, then on Gmail with a sync of each account concerned.

use email_enhancer_core::gmail::{self, Accounts, LabelColor, Mark};
use tauri::{AppHandle, Manager};

use crate::{data::Data, error::CommandError, sync};

/// Puts a mark on the conversations of messages, or takes it off. Returns a message of each
/// conversation that changed, to undo.
#[tauri::command(async)]
pub fn mark_conversations(
    app: AppHandle,
    ids: Vec<i64>,
    mark: Mark,
    added: bool,
) -> Result<Vec<i64>, CommandError> {
    let marked = app
        .state::<Data>()
        .with(|database| Ok(gmail::mark_conversations(database, &ids, &mark, added)?))?;
    start(&app, &marked.accounts);
    Ok(marked.changed)
}

#[tauri::command]
pub fn label_palette() -> Vec<LabelColor> {
    gmail::palette()
}

#[tauri::command(async)]
pub fn create_label(
    app: AppHandle,
    name: String,
    color: Option<LabelColor>,
    accounts: Accounts,
) -> Result<(), CommandError> {
    let made = app.state::<Data>().with(|database| {
        Ok(gmail::create_label(
            database,
            &name,
            color.as_ref(),
            &accounts,
        )?)
    })?;
    start(&app, &made);
    Ok(())
}

/// Renames a label, with those inside it, and changes its colour when given.
#[tauri::command(async)]
pub fn edit_label(
    app: AppHandle,
    name: String,
    new_name: String,
    color: Option<LabelColor>,
) -> Result<(), CommandError> {
    let accounts = app.state::<Data>().with(|database| {
        Ok(gmail::edit_label(
            database,
            &name,
            &new_name,
            color.as_ref(),
        )?)
    })?;
    start(&app, &accounts);
    Ok(())
}

#[tauri::command(async)]
pub fn delete_label(app: AppHandle, name: String) -> Result<(), CommandError> {
    let accounts = app
        .state::<Data>()
        .with(|database| Ok(gmail::delete_label(database, &name)?))?;
    start(&app, &accounts);
    Ok(())
}

#[tauri::command(async)]
pub fn tag_to_label(app: AppHandle, tag: i64, remove_tag: bool) -> Result<(), CommandError> {
    let accounts = app
        .state::<Data>()
        .with(|database| Ok(gmail::tag_to_label(database, tag, remove_tag)?))?;
    start(&app, &accounts);
    Ok(())
}

fn start(app: &AppHandle, accounts: &[i64]) {
    for &account in accounts {
        sync::start(app, account);
    }
}
