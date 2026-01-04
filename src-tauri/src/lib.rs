/// FocusOn - AI-Powered Meeting Intelligence & PKM
///
/// This is the main library for the FocusOn Tauri application.
/// It contains all the backend logic, commands, and state management.
pub mod commands;
pub mod db;
pub mod parser;
pub mod state;
pub mod sync;
pub mod utils;
pub mod watcher;

use db::Database;
use state::AppState;
use utils::setup_logging;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    setup_logging();

    // Initialize database
    let db_path = dirs::data_dir()
        .map(|p| p.join("focuson").join("focuson.db"))
        .expect("Failed to get data directory");

    let database = Database::new(db_path).expect("Failed to initialize database");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::new())
        .manage(database)
        .invoke_handler(tauri::generate_handler![
            // App commands
            commands::get_app_version,
            commands::get_app_name,
            commands::ping,
            commands::get_system_info,
            // Settings commands
            commands::get_settings,
            commands::update_settings,
            commands::update_setting,
            commands::reset_settings,
            // Database - Note commands
            commands::create_note,
            commands::get_note,
            commands::update_note,
            commands::delete_note,
            commands::list_notes,
            commands::search_notes,
            commands::toggle_note_favorite,
            commands::update_note_last_accessed,
            // Database - Task commands
            commands::create_task,
            commands::get_task,
            commands::update_task,
            commands::delete_task,
            commands::list_tasks,
            commands::list_tasks_by_status,
            commands::list_tasks_by_priority,
            // Database - Tag commands
            commands::create_tag,
            commands::get_tag,
            commands::update_tag,
            commands::delete_tag,
            commands::list_tags,
            commands::add_tag_to_note,
            commands::remove_tag_from_note,
            commands::get_note_tags,
            // Database - Stats
            commands::get_database_stats,
            // Vault commands
            commands::set_vault_path,
            commands::get_vault_path,
            commands::sync_vault,
            commands::sync_file,
            commands::delete_file_from_vault,
            commands::get_vault_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
