use email_enhancer_core::dashboard::{self, Dashboard, Scope};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::State;

use crate::{data::Data, error::CommandError};

#[tauri::command(async)]
pub fn read_dashboard(
    data: State<'_, Data>,
    account_id: Option<i64>,
    months: u32,
    waiting_label: Option<String>,
) -> Result<Dashboard, CommandError> {
    let scope = Scope {
        account_id,
        months,
        waiting_label,
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as i64);
    data.with(|database| Ok(dashboard::read(database, &scope, now)?))
}

#[tauri::command(async)]
pub fn gmail_labels(data: State<'_, Data>) -> Result<Vec<String>, CommandError> {
    data.with(|database| Ok(dashboard::gmail_labels(database)?))
}
