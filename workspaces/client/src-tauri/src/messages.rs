use email_enhancer_core::{
    gmail::SyncError,
    messages::{self, Found, MessageDetail},
};
use tauri::State;

use crate::{data::Data, error::CommandError};

#[tauri::command(async)]
pub fn find_messages(
    data: State<'_, Data>,
    query: String,
    account_id: Option<i64>,
    limit: u32,
) -> Result<Found, CommandError> {
    data.with(|database| {
        Ok(messages::find(database, &query, account_id, limit).map_err(SyncError::from)?)
    })
}

#[tauri::command(async)]
pub fn read_message(data: State<'_, Data>, id: i64) -> Result<Option<MessageDetail>, CommandError> {
    data.with(|database| Ok(messages::read(database, id).map_err(SyncError::from)?))
}
