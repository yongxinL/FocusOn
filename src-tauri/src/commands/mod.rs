/// Tauri commands module
///
/// This module contains all Tauri commands that can be invoked from the frontend.
/// Commands are organized by feature area (app, settings, db, vault, etc.).
pub mod app;
pub mod db;
pub mod settings;
pub mod vault;

// Re-export all commands for easy access in main
pub use app::*;
pub use db::*;
pub use settings::*;
pub use vault::*;
