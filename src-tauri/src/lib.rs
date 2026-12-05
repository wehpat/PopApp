#[macro_use]
pub mod helpers;

mod commands;
mod database;

use database::db::{init_db, DbState};
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let env_result = dotenvy::dotenv()
        .or_else(|_| dotenvy::from_filename("../.env"))
        .or_else(|_| {
            let manifest_env = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.env");
            dotenvy::from_path(&manifest_env).map(|_| manifest_env)
        });
    match env_result {
        Ok(path) => {
            dev_log!("Loaded .env from: {:?}", path);
        }
        Err(err) => {
            dev_log!("No .env file loaded (using environment/fallback): {}", err);
        }
    }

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
            commands::transactions::upload_data,
            commands::transactions::create_transaction,
            commands::transactions::get_transactions,
            commands::transactions::run_fifo_settlement,
            commands::transactions::open_transaction_evidence,
            commands::transactions::delete_transactions,
            commands::transactions::get_transaction_dashboard_summary,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}