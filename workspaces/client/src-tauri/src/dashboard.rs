use email_enhancer_core::{
    accounts::now,
    dashboard::{self, Dashboard, Scope},
    search::Filters,
};
use tauri::State;

use crate::{data::Data, error::CommandError};

#[tauri::command(async)]
pub fn read_dashboard(
    data: State<'_, Data>,
    filters: Filters,
    waiting_label: Option<String>,
) -> Result<Dashboard, CommandError> {
    let scope = Scope {
        filters,
        waiting_label,
    };
    data.with(|database| Ok(dashboard::read(database, &scope, now())?))
}
