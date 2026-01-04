/// Application state management module
///
/// This module provides centralized state management for the FocusOn application.
/// All application settings and state are managed through the AppState struct.
pub mod app_state;

pub use app_state::{AppSettings, AppState};
