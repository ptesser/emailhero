use email_enhancer_core::{
    accounts::now,
    messages::{self, Found, FoundThreads, LabelCount, MessageDetail},
    search::Filters,
};
use tauri::State;

use crate::{data::Data, error::CommandError};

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
