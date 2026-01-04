use crate::db::models::Note;
/// Sync module for synchronizing Obsidian files to database
use crate::db::notes;
use crate::parser::parse_markdown;
use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};

/// Syncer handles synchronization of Obsidian files to the database
pub struct Syncer {
    vault_path: PathBuf,
}

impl Syncer {
    /// Create a new syncer for the given vault path
    pub fn new(vault_path: PathBuf) -> Self {
        Self { vault_path }
    }

    /// Sync a file to the database (create or update)
    pub fn sync_file(
        &self,
        db: &std::sync::MutexGuard<Connection>,
        path: &Path,
    ) -> Result<i64, String> {
        // Only process markdown files
        if !is_markdown_file(path) {
            return Err("Not a markdown file".to_string());
        }

        // Read file content
        let content =
            fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))?;

        // Parse markdown
        let parsed = parse_markdown(&content);

        // Get relative path from vault
        let relative_path = path
            .strip_prefix(&self.vault_path)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();

        // Check if note exists by source_path
        let existing_note = self.find_note_by_path(db, path)?;

        if let Some(mut note) = existing_note {
            // Update existing note
            note.title = parsed.title;
            note.content = parsed.content;
            note.word_count = parsed.word_count as i32;
            note.updated_at = chrono::Utc::now().timestamp();

            notes::update(db, &note).map_err(|e| format!("Failed to update note: {}", e))?;

            Ok(note.id.unwrap_or(0))
        } else {
            // Create new note
            let mut note = Note::new(parsed.title, parsed.content);
            note.source_path = Some(relative_path);
            note.word_count = parsed.word_count as i32;

            let id =
                notes::create(db, &note).map_err(|e| format!("Failed to create note: {}", e))?;

            Ok(id)
        }
    }

    /// Delete a file from the database
    pub fn delete_file(
        &self,
        db: &std::sync::MutexGuard<Connection>,
        path: &Path,
    ) -> Result<(), String> {
        if let Some(note) = self.find_note_by_path(db, path)? {
            notes::delete(db, note.id.unwrap())
                .map_err(|e| format!("Failed to delete note: {}", e))?;
        }
        Ok(())
    }

    /// Find a note by file path
    fn find_note_by_path(
        &self,
        db: &std::sync::MutexGuard<Connection>,
        path: &Path,
    ) -> Result<Option<Note>, String> {
        let relative_path = path
            .strip_prefix(&self.vault_path)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();

        // Get all notes and find by source_path
        let all_notes = notes::list_all(db).map_err(|e| format!("Failed to list notes: {}", e))?;

        Ok(all_notes.into_iter().find(|note| {
            note.source_path
                .as_ref()
                .map(|p| p == &relative_path)
                .unwrap_or(false)
        }))
    }

    /// Sync entire vault (initial sync)
    pub fn sync_vault(&self, db: &std::sync::MutexGuard<Connection>) -> Result<usize, String> {
        let mut count = 0;

        // Walk through all markdown files in vault
        self.walk_vault(&self.vault_path.clone(), db, &mut count)?;

        Ok(count)
    }

    /// Recursively walk vault directory and sync files
    fn walk_vault(
        &self,
        dir: &Path,
        db: &std::sync::MutexGuard<Connection>,
        count: &mut usize,
    ) -> Result<(), String> {
        let entries = fs::read_dir(dir).map_err(|e| format!("Failed to read directory: {}", e))?;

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
                // Recursively process subdirectories
                self.walk_vault(&path, db, count)?;
            } else if is_markdown_file(&path) {
                // Sync markdown file
                match self.sync_file(db, &path) {
                    Ok(_) => *count += 1,
                    Err(e) => eprintln!("Failed to sync {}: {}", path.display(), e),
                }
            }
        }

        Ok(())
    }
}

/// Check if a file is a markdown file
fn is_markdown_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext == "md")
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_markdown_file() {
        assert!(is_markdown_file(Path::new("test.md")));
        assert!(!is_markdown_file(Path::new("test.txt")));
        assert!(!is_markdown_file(Path::new("test")));
    }
}
