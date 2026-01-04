/// Tauri commands module
///
/// This module contains all Tauri commands that can be invoked from the frontend.
/// Commands are organized by feature area (app, settings, etc.).
pub mod app;
pub mod settings;

// Re-export all commands for easy access in main
pub use app::*;
pub use settings::*;
