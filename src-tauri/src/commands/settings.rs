use crate::state::{AppSettings, AppState};
/// Settings management commands
///
/// Commands for getting and updating application settings.
use tauri::State;

/// Get current application settings
#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Result<AppSettings, String> {
    let settings = state
        .settings
        .lock()
        .map_err(|e| format!("Failed to lock settings: {}", e))?;
    Ok(settings.clone())
}

/// Update application settings
#[tauri::command]
pub fn update_settings(state: State<AppState>, settings: AppSettings) -> Result<(), String> {
    let mut current_settings = state
        .settings
        .lock()
        .map_err(|e| format!("Failed to lock settings: {}", e))?;
    *current_settings = settings;
    Ok(())
}

/// Update a single setting
#[tauri::command]
pub fn update_setting(
    state: State<AppState>,
    key: String,
    value: serde_json::Value,
) -> Result<(), String> {
    let mut settings = state
        .settings
        .lock()
        .map_err(|e| format!("Failed to lock settings: {}", e))?;

    match key.as_str() {
        "always_on_top" => {
            settings.always_on_top = value.as_bool().ok_or("Invalid value for always_on_top")?;
        }
        "start_minimized" => {
            settings.start_minimized =
                value.as_bool().ok_or("Invalid value for start_minimized")?;
        }
        "theme" => {
            settings.theme = value.as_str().ok_or("Invalid value for theme")?.to_string();
        }
        "notifications_enabled" => {
            settings.notifications_enabled = value
                .as_bool()
                .ok_or("Invalid value for notifications_enabled")?;
        }
        _ => return Err(format!("Unknown setting: {}", key)),
    }

    Ok(())
}

/// Reset settings to defaults
#[tauri::command]
pub fn reset_settings(state: State<AppState>) -> Result<(), String> {
    let mut settings = state
        .settings
        .lock()
        .map_err(|e| format!("Failed to lock settings: {}", e))?;
    *settings = AppSettings::default();
    Ok(())
}
