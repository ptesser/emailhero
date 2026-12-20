use email_enhancer_core::annotations::{self, Tag, TagLabel};
use tauri::State;

use crate::{data::Data, error::CommandError};

#[tauri::command(async)]
pub fn list_tags(data: State<'_, Data>) -> Result<Vec<Tag>, CommandError> {
    data.with(|database| Ok(annotations::tags(database)?))
}

#[tauri::command(async)]
pub fn create_tag(data: State<'_, Data>, name: String) -> Result<(), CommandError> {
    data.with(|database| Ok(annotations::create_tag(database, &name)?))
}

#[tauri::command(async)]
pub fn update_tag(data: State<'_, Data>, tag: TagLabel) -> Result<(), CommandError> {
    data.with(|database| Ok(annotations::update_tag(database, &tag)?))
}

#[tauri::command(async)]
pub fn merge_tag(data: State<'_, Data>, id: i64, into: i64) -> Result<(), CommandError> {
    data.with(|database| Ok(annotations::merge_tag(database, id, into)?))
}

#[tauri::command(async)]
pub fn delete_tag(data: State<'_, Data>, id: i64) -> Result<(), CommandError> {
    data.with(|database| Ok(annotations::delete_tag(database, id)?))
}

#[tauri::command(async)]
pub fn tag_message(
    data: State<'_, Data>,
    message_id: i64,
    name: String,
) -> Result<(), CommandError> {
    data.with(|database| Ok(annotations::tag_message(database, message_id, &name)?))
}

#[tauri::command(async)]
pub fn untag_message(
    data: State<'_, Data>,
    message_id: i64,
    tag_id: i64,
) -> Result<(), CommandError> {
    data.with(|database| Ok(annotations::untag_message(database, message_id, tag_id)?))
}

#[tauri::command(async)]
pub fn add_note(data: State<'_, Data>, message_id: i64, body: String) -> Result<(), CommandError> {
    data.with(|database| Ok(annotations::add_note(database, message_id, &body)?))
}

#[tauri::command(async)]
pub fn update_note(data: State<'_, Data>, id: i64, body: String) -> Result<(), CommandError> {
    data.with(|database| Ok(annotations::update_note(database, id, &body)?))
}

#[tauri::command(async)]
pub fn delete_note(data: State<'_, Data>, id: i64) -> Result<(), CommandError> {
    data.with(|database| Ok(annotations::delete_note(database, id)?))
}
