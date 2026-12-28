mod accounts;
mod annotations;
mod app_info;
mod compose;
mod dashboard;
mod data;
mod error;
mod export;
mod labels;
mod links;
mod messages;
mod semantic;
mod sync;
mod workers;

use accounts::{Keychain, SignIn};
use data::Data;
use email_enhancer_core::secrets::SystemKeychain;
use sync::Syncs;
use tauri::{App, Manager, WebviewWindowBuilder, webview::NewWindowResponse};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            app.manage(Data::open(&app.path().app_data_dir()?));
            app.manage(Keychain(SystemKeychain::new(
                app.config().identifier.clone(),
            )));
            app.manage(SignIn::default());
            app.manage(Syncs::default());
            app.manage(semantic::Indexer::default());
            sync::start_schedule(app.handle().clone());
            open_window(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info::app_info,
            accounts::google_client,
            accounts::set_google_client,
            accounts::list_accounts,
            accounts::connect_google,
            accounts::cancel_sign_in,
            accounts::remove_account,
            accounts::open_google_console,
            compose::signature,
            compose::set_signature,
            compose::start_draft,
            compose::save_draft,
            compose::list_drafts,
            compose::delete_draft,
            compose::attach_files,
            compose::detach_file,
            compose::send_draft,
            messages::find_messages,
            messages::find_threads,
            messages::read_message,
            messages::gmail_labels,
            messages::mark_read,
            messages::mark_conversation_read,
            messages::trash_messages,
            messages::untrash_messages,
            labels::mark_conversations,
            labels::label_palette,
            labels::create_label,
            labels::edit_label,
            labels::delete_label,
            labels::tag_to_label,
            annotations::list_tags,
            annotations::create_tag,
            annotations::update_tag,
            annotations::merge_tag,
            annotations::delete_tag,
            annotations::tag_message,
            annotations::untag_message,
            annotations::add_note,
            annotations::update_note,
            annotations::delete_note,
            dashboard::read_dashboard,
            export::export_estimate,
            export::export_data,
            export::choose_import,
            export::import_data,
            semantic::semantic_status,
            semantic::set_semantic,
            semantic::pause_index,
            semantic::find_topic,
            sync::sync_status,
            sync::sync_account,
            sync::extend_sync,
        ])
        .run(tauri::generate_context!())
        .expect("the desktop app could not start");
}

/// The window of tauri.conf.json. It never opens another one: links go to the browser.
fn open_window(app: &App) -> tauri::Result<()> {
    let handle = app.handle().clone();
    WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?
        .on_new_window(move |url, _| {
            links::open(&handle, &url);
            NewWindowResponse::Deny
        })
        .build()?;
    Ok(())
}
