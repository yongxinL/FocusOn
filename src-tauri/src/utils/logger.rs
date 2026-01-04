/// Logging utilities
///
/// This module provides logging setup for the application.
/// Currently uses println! for console logging in development.

/// Setup application logging
///
/// In development, logs are printed to console.
/// In production, logs could be written to a file.
pub fn setup_logging() {
    #[cfg(debug_assertions)]
    {
        println!("FocusOn - Development Mode");
        println!("Logging initialized");
    }
}

/// Log a message to console (development only)
#[allow(dead_code)]
pub fn log(_message: &str) {
    #[cfg(debug_assertions)]
    {
        println!("[FocusOn] {}", _message);
    }
}

/// Log an error message
#[allow(dead_code)]
pub fn log_error(message: &str) {
    eprintln!("[FocusOn ERROR] {}", message);
}
