mod accounts;
mod app_info;
mod data;

use accounts::{Keychain, SignIn};
use data::Data;
use email_enhancer_core::secrets::SystemKeychain;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            app.manage(Data::open(&app.path().app_data_dir()?));
            app.manage(Keychain(SystemKeychain::new(
                app.config().identifier.clone(),
            )));
            app.manage(SignIn::default());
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
        ])
        .run(tauri::generate_context!())
        .expect("the desktop app could not start");
}
