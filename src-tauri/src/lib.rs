/// FocusOn - AI-Powered Meeting Intelligence & PKM
///
/// This is the main library for the FocusOn Tauri application.
/// It contains all the backend logic, commands, and state management.
pub mod commands;
pub mod state;
pub mod utils;

use state::AppState;
use utils::setup_logging;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    setup_logging();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::new())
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
