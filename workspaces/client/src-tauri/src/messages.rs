use email_enhancer_core::{
    accounts::now,
    gmail,
    messages::{self, Found, FoundThreads, LabelCount, MessageDetail},
    search::Filters,
};
use tauri::{AppHandle, Manager, State};

use crate::{data::Data, error::CommandError, sync};

#[tauri::command(async)]
pub fn find_messages(
    data: State<'_, Data>,
    query: String,
    filters: Filters,
    limit: u32,
) -> Result<Found, CommandError> {
    data.with(|database| Ok(messages::find(database, &query, &filters, now(), limit)?))
}

#[tauri::command(async)]
pub fn find_threads(
    data: State<'_, Data>,
    query: String,
    filters: Filters,
    limit: u32,
) -> Result<FoundThreads, CommandError> {
    data.with(|database| {
        Ok(messages::find_threads(
            database,
            &query,
            &filters,
            now(),
            limit,
        )?)
    })
}

#[tauri::command(async)]
pub fn read_message(data: State<'_, Data>, id: i64) -> Result<Option<MessageDetail>, CommandError> {
    data.with(|database| Ok(messages::read(database, id)?))
}

#[tauri::command(async)]
pub fn gmail_labels(data: State<'_, Data>) -> Result<Vec<LabelCount>, CommandError> {
    data.with(|database| Ok(messages::labels(database)?))
}

/// Marks a message read or unread here at once, then on Gmail with a sync of its account.
#[tauri::command(async)]
pub fn mark_read(app: AppHandle, id: i64, unread: bool) -> Result<(), CommandError> {
    let account = app
        .state::<Data>()
        .with(|database| Ok(gmail::mark(database, id, unread)?))?;
    if let Some(account) = account {
        sync::start(&app, account);
    }
    Ok(())
}

/// Marks read the conversation of a message, as on opening it; tells whether anything changed.
#[tauri::command(async)]
pub fn mark_conversation_read(app: AppHandle, id: i64) -> Result<bool, CommandError> {
    let account = app
        .state::<Data>()
        .with(|database| Ok(gmail::mark_conversation_read(database, id)?))?;
    if let Some(account) = account {
        sync::start(&app, account);
    }
    Ok(account.is_some())
}
