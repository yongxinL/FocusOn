/// Database module for FocusOn
/// Handles all database operations including schema initialization, migrations, and CRUD operations
pub mod migrations;
pub mod models;
pub mod notes;
pub mod tags;
pub mod tasks;

use rusqlite::{Connection, Result};
use std::path::PathBuf;
use std::sync::Mutex;

/// Main database struct that manages the SQLite connection
/// Wrapped in Mutex for thread-safe access from Tauri commands
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Create a new database connection and initialize schema
    pub fn new(db_path: PathBuf) -> Result<Self> {
        // Create parent directories if they don't exist
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }

        let conn = Connection::open(db_path)?;

        // Enable foreign keys
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;

        // Initialize schema and run migrations
        migrations::run_migrations(&conn)?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Get a reference to the connection (locked)
    pub fn connection(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().expect("Database lock poisoned")
    }

    /// Get database statistics
    pub fn get_stats(&self) -> Result<DatabaseStats> {
        let conn = self.connection();
        let notes_count = notes::count(&conn)?;
        let tasks_count = tasks::count(&conn)?;
        let tags_count = tags::count(&conn)?;
        let todo_count = tasks::count_by_status(&conn, "todo")?;
        let in_progress_count = tasks::count_by_status(&conn, "in_progress")?;
        let done_count = tasks::count_by_status(&conn, "done")?;

        Ok(DatabaseStats {
            notes_count,
            tasks_count,
            tags_count,
            todo_count,
            in_progress_count,
            done_count,
        })
    }
}

/// Database statistics
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct DatabaseStats {
    pub notes_count: i64,
    pub tasks_count: i64,
    pub tags_count: i64,
    pub todo_count: i64,
    pub in_progress_count: i64,
    pub done_count: i64,
}
