use std::sync::atomic::AtomicBool;

use email_enhancer_core::{
    auth::google::GoogleEndpoints,
    compose::{self, Draft, DraftContent, Kind, OutgoingFile, Signature, Started},
};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::{
    accounts::Keychain,
    data::Data,
    error::CommandError,
    export::{FileDialog, local},
    sync,
};

#[tauri::command(async)]
pub fn signature(data: State<'_, Data>, account_id: i64) -> Result<Signature, CommandError> {
    data.with(|database| Ok(compose::signature(database, account_id)?))
}

#[tauri::command(async)]
pub fn set_signature(
    data: State<'_, Data>,
    account_id: i64,
    signature: Signature,
) -> Result<(), CommandError> {
    data.with(|database| Ok(compose::set_signature(database, account_id, &signature)?))
}

/// A new mail, or the reply to or forward of a message, not saved yet.
#[tauri::command(async)]
pub fn start_draft(
    data: State<'_, Data>,
    kind: Kind,
    message_id: Option<i64>,
    account_id: i64,
) -> Result<Started, CommandError> {
    data.with(|database| Ok(compose::start(database, kind, message_id, account_id)?))
}

/// Saves a new draft when `id` is None.
#[tauri::command(async)]
pub fn save_draft(
    data: State<'_, Data>,
    id: Option<i64>,
    account_id: i64,
    content: DraftContent,
) -> Result<Draft, CommandError> {
    data.with(|database| Ok(compose::save_draft(database, id, account_id, &content)?))
}

#[tauri::command(async)]
pub fn list_drafts(data: State<'_, Data>) -> Result<Vec<Draft>, CommandError> {
    data.with(|database| Ok(compose::drafts(database)?))
}

#[tauri::command(async)]
pub fn delete_draft(data: State<'_, Data>, id: i64) -> Result<(), CommandError> {
    data.with(|database| Ok(compose::delete_draft(database, &data.layout.outgoing, id)?))
}

/// Copies the files the user picks; none when the dialog is closed.
#[tauri::command(async)]
pub fn attach_files(
    app: AppHandle,
    data: State<'_, Data>,
    dialog: FileDialog,
) -> Result<Vec<OutgoingFile>, CommandError> {
    let picked = app
        .dialog()
        .file()
        .set_title(dialog.title)
        .blocking_pick_files()
        .unwrap_or_default();
    picked
        .into_iter()
        .map(|file| {
            let path = local(file.into_path())?;
            Ok(compose::attach(&data.layout.outgoing, &path)?)
        })
        .collect()
}

#[tauri::command(async)]
pub fn detach_file(data: State<'_, Data>, id: String) -> Result<(), CommandError> {
    Ok(compose::detach(&data.layout.outgoing, &id)?)
}

/// Sends a draft, then syncs its account to bring the sent message in.
#[tauri::command(async)]
pub fn send_draft(app: AppHandle, id: i64, html: String) -> Result<(), CommandError> {
    let data = app.state::<Data>();
    let database = data.connect()?;
    let account = compose::draft(&database, id)?
        .ok_or_else(|| CommandError::from(compose::ComposeError::UnknownDraft))?
        .account_id;
    compose::send(
        &database,
        &app.state::<Keychain>().0,
        &GoogleEndpoints::default(),
        &data.layout.outgoing,
        id,
        &html,
        &AtomicBool::new(false),
    )?;
    sync::start(&app, account);
    Ok(())
}

#[cfg(test)]
mod tests {
    use email_enhancer_core::{auth::AuthError, compose::SendError, gmail::SyncError};

    use crate::error::CommandError;

    #[test]
    fn tells_the_window_why_a_mail_did_not_go() {
        let codes = [
            SendError::NoRecipient,
            SendError::InvalidAddress("x".into()),
            SendError::TooLarge,
            SendError::MissingFile("a.pdf".into()),
            SendError::Gmail(SyncError::Auth(AuthError::MissingPermission)),
        ]
        .map(|error| CommandError::from(error).code);

        assert_eq!(
            codes,
            [
                "no-recipient",
                "invalid-address",
                "too-large",
                "missing-file",
                "missing-permission"
            ]
        );
    }
}
