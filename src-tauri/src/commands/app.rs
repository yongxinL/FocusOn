/// Application-level commands
///
/// Commands for getting app information and managing the application lifecycle.

/// Get the application version
#[tauri::command]
pub fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Get the application name
#[tauri::command]
pub fn get_app_name() -> String {
    "FocusOn".to_string()
}

/// Ping command for testing connectivity
#[tauri::command]
pub fn ping() -> String {
    "pong".to_string()
}

/// Get system information
#[tauri::command]
pub fn get_system_info() -> SystemInfo {
    SystemInfo {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
    }
}

/// System information
#[derive(serde::Serialize)]
pub struct SystemInfo {
    pub os: String,
    pub arch: String,
}
