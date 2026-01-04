use crate::db::Database;
use crate::sync::Syncer;
use std::path::PathBuf;
/// Vault-related Tauri commands
use tauri::State;

/// Set the Obsidian vault path
#[tauri::command]
pub fn set_vault_path(path: String) -> Result<(), String> {
    let vault_path = PathBuf::from(&path);

    // Check if path exists
    if !vault_path.exists() {
        return Err(format!("Vault path does not exist: {}", path));
    }

    // Check if it's a directory
    if !vault_path.is_dir() {
        return Err(format!("Vault path is not a directory: {}", path));
    }

    // Store in app state or config file
    // For now, we'll just validate and return success
    Ok(())
}

/// Get the current vault path
#[tauri::command]
pub fn get_vault_path() -> Result<Option<String>, String> {
    // TODO: Retrieve from app state or config file
    Ok(None)
}

/// Sync vault with database (initial sync)
#[tauri::command]
pub fn sync_vault(db: State<Database>, vault_path: String) -> Result<usize, String> {
    let path = std::path::PathBuf::from(&vault_path);

    // Validate path
    if !path.exists() || !path.is_dir() {
        return Err(format!("Invalid vault path: {}", vault_path));
    }

    let syncer = Syncer::new(path);
    let conn = db.connection();

    syncer.sync_vault(&conn)
}

/// Sync a single file
#[tauri::command]
pub fn sync_file(
    db: State<Database>,
    vault_path: String,
    file_path: String,
) -> Result<i64, String> {
    let vault = std::path::PathBuf::from(&vault_path);
    let file = std::path::PathBuf::from(&file_path);

    // Validate paths
    if !vault.exists() || !vault.is_dir() {
        return Err(format!("Invalid vault path: {}", vault_path));
    }

    if !file.exists() || !file.is_file() {
        return Err(format!("Invalid file path: {}", file_path));
    }

    let syncer = Syncer::new(vault);
    let conn = db.connection();

    syncer.sync_file(&conn, &file)
}

/// Delete a file from database
#[tauri::command]
pub fn delete_file_from_vault(
    db: State<Database>,
    vault_path: String,
    file_path: String,
) -> Result<(), String> {
    let vault = std::path::PathBuf::from(&vault_path);
    let file = std::path::PathBuf::from(&file_path);

    // Validate vault path
    if !vault.exists() || !vault.is_dir() {
        return Err(format!("Invalid vault path: {}", vault_path));
    }

    let syncer = Syncer::new(vault);
    let conn = db.connection();

    syncer.delete_file(&conn, &file)
}

/// Get vault statistics
#[tauri::command]
pub fn get_vault_stats(db: State<Database>, vault_path: String) -> Result<VaultStats, String> {
    let path = std::path::PathBuf::from(&vault_path);

    // Validate path
    if !path.exists() || !path.is_dir() {
        return Err(format!("Invalid vault path: {}", vault_path));
    }

    // Count markdown files in vault
    let file_count = count_markdown_files(&path)?;

    // Get database stats
    let db_stats = db
        .get_stats()
        .map_err(|e| format!("Failed to get database stats: {}", e))?;

    Ok(VaultStats {
        vault_path,
        file_count,
        synced_count: db_stats.notes_count,
        unsynced_count: (file_count as i64 - db_stats.notes_count).max(0),
    })
}

/// Vault statistics
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct VaultStats {
    pub vault_path: String,
    pub file_count: usize,
    pub synced_count: i64,
    pub unsynced_count: i64,
}

/// Count markdown files in a directory recursively
fn count_markdown_files(dir: &std::path::Path) -> Result<usize, String> {
    let mut count = 0;

    let entries = std::fs::read_dir(dir).map_err(|e| format!("Failed to read directory: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed to read entry: {}", e))?;
        let path = entry.path();

        // Skip hidden files and directories
        if path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with('.'))
            .unwrap_or(false)
        {
            continue;
        }

        if path.is_dir() {
            count += count_markdown_files(&path)?;
        } else if is_markdown_file(&path) {
            count += 1;
        }
    }

    Ok(count)
}

/// Check if a file is a markdown file
fn is_markdown_file(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext == "md")
        .unwrap_or(false)
}
