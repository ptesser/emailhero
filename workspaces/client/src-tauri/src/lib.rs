mod app_info;
mod data;

use data::Data;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(Data::open(&app.path().app_data_dir()?));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![app_info::app_info])
        .run(tauri::generate_context!())
        .expect("the desktop app could not start");
}
