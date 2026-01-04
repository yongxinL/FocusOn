/// Database migration system
use rusqlite::{Connection, Result};

const MIGRATIONS: &[&str] = &[
    // Migration 1: Initial schema
    include_str!("../../migrations/001_initial_schema.sql"),
    // Migration 2: Add indexes
    include_str!("../../migrations/002_add_indexes.sql"),
];

/// Run all pending migrations
pub fn run_migrations(conn: &Connection) -> Result<()> {
    // Create migrations table if it doesn't exist
    conn.execute(
        "CREATE TABLE IF NOT EXISTS migrations (
            version INTEGER PRIMARY KEY,
            applied_at INTEGER NOT NULL
        )",
        [],
    )?;

    // Get current version
    let current_version: i32 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM migrations",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    // Apply pending migrations
    for (i, migration) in MIGRATIONS.iter().enumerate() {
        let version = (i + 1) as i32;
        if version > current_version {
            println!("Applying migration {}", version);
            conn.execute_batch(migration)?;

            let now = chrono::Utc::now().timestamp();
            conn.execute(
                "INSERT INTO migrations (version, applied_at) VALUES (?1, ?2)",
                [version, now as i32],
            )?;
        }
    }

    Ok(())
}
