/// Application state and settings
///
/// This module defines the core application state that is shared between
/// the frontend and backend through Tauri's state management system.
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

/// Application settings that can be persisted and modified
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// Whether the main window should always stay on top
    pub always_on_top: bool,

    /// Whether the app should start minimized to tray
    pub start_minimized: bool,

    /// Current theme (light/dark)
    pub theme: String,

    /// Whether to enable notifications
    pub notifications_enabled: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            always_on_top: false,
            start_minimized: false,
            theme: "light".to_string(),
            notifications_enabled: true,
        }
    }
}

/// Main application state
///
/// This struct holds all mutable state for the application.
/// It uses Mutex for thread-safe access from multiple Tauri commands.
pub struct AppState {
    /// Application settings
    pub settings: Mutex<AppSettings>,
}

impl AppState {
    /// Create a new AppState with default settings
    pub fn new() -> Self {
        Self {
            settings: Mutex::new(AppSettings::default()),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
