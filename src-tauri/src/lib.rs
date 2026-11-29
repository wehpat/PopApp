#[macro_use]
pub mod helpers;

mod commands;
mod database;

use database::db::{init_db, DbState};
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_dir)?;

            let db_path = app_dir.join("pop.db");
            let conn = init_db(&db_path)?;

            app.manage(DbState(Mutex::new(conn)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::users::get_roles,
            commands::users::get_users,
            commands::users::search_users,
            commands::users::add_user,
            commands::users::switch_active_user,
            commands::users::decode_user_id,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}