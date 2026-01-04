use crate::db::models::Note;
/// Note CRUD operations
use rusqlite::{params, Connection, Result};

/// Create a new note in the database
pub fn create(conn: &Connection, note: &Note) -> Result<i64> {
    let now = chrono::Utc::now().timestamp();

    conn.execute(
        "INSERT INTO notes (title, content, source_path, created_at, updated_at, word_count)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            note.title,
            note.content,
            note.source_path,
            now,
            now,
            note.word_count
        ],
    )?;

    Ok(conn.last_insert_rowid())
}

/// Read a note by ID
pub fn read(conn: &Connection, id: i64) -> Result<Note> {
    conn.query_row(
        "SELECT id, title, content, source_path, created_at, updated_at,
                last_accessed, is_favorite, word_count
         FROM notes WHERE id = ?1",
        params![id],
        |row| {
            Ok(Note {
                id: Some(row.get(0)?),
                title: row.get(1)?,
                content: row.get(2)?,
                source_path: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                last_accessed: row.get(6)?,
                is_favorite: row.get(7)?,
                word_count: row.get(8)?,
            })
        },
    )
}

/// Update an existing note
pub fn update(conn: &Connection, note: &Note) -> Result<()> {
    let now = chrono::Utc::now().timestamp();

    conn.execute(
        "UPDATE notes SET title = ?1, content = ?2, updated_at = ?3, word_count = ?4
         WHERE id = ?5",
        params![note.title, note.content, now, note.word_count, note.id],
    )?;

    Ok(())
}

/// Delete a note by ID
pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM notes WHERE id = ?1", params![id])?;
    Ok(())
}

/// List all notes ordered by updated_at descending
pub fn list_all(conn: &Connection) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, content, source_path, created_at, updated_at,
                last_accessed, is_favorite, word_count
         FROM notes ORDER BY updated_at DESC",
    )?;

    let notes = stmt.query_map([], |row| {
        Ok(Note {
            id: Some(row.get(0)?),
            title: row.get(1)?,
            content: row.get(2)?,
            source_path: row.get(3)?,
            created_at: row.get(4)?,
            updated_at: row.get(5)?,
            last_accessed: row.get(6)?,
            is_favorite: row.get(7)?,
            word_count: row.get(8)?,
        })
    })?;

    notes.collect()
}

/// Search notes using full-text search
pub fn search(conn: &Connection, query: &str) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare(
        "SELECT n.id, n.title, n.content, n.source_path, n.created_at, n.updated_at,
                n.last_accessed, n.is_favorite, n.word_count
         FROM notes n
         JOIN notes_fts ON n.id = notes_fts.rowid
         WHERE notes_fts MATCH ?1
         ORDER BY rank",
    )?;

    let notes = stmt.query_map(params![query], |row| {
        Ok(Note {
            id: Some(row.get(0)?),
            title: row.get(1)?,
            content: row.get(2)?,
            source_path: row.get(3)?,
            created_at: row.get(4)?,
            updated_at: row.get(5)?,
            last_accessed: row.get(6)?,
            is_favorite: row.get(7)?,
            word_count: row.get(8)?,
        })
    })?;

    notes.collect()
}

/// Toggle favorite status of a note
pub fn toggle_favorite(conn: &Connection, id: i64) -> Result<()> {
    let now = chrono::Utc::now().timestamp();

    conn.execute(
        "UPDATE notes SET is_favorite = NOT is_favorite, updated_at = ?1 WHERE id = ?2",
        params![now, id],
    )?;

    Ok(())
}

/// Update last accessed timestamp
pub fn update_last_accessed(conn: &Connection, id: i64) -> Result<()> {
    let now = chrono::Utc::now().timestamp();

    conn.execute(
        "UPDATE notes SET last_accessed = ?1 WHERE id = ?2",
        params![now, id],
    )?;

    Ok(())
}

/// Get notes by tag ID
pub fn get_by_tag(conn: &Connection, tag_id: i64) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare(
        "SELECT n.id, n.title, n.content, n.source_path, n.created_at, n.updated_at,
                n.last_accessed, n.is_favorite, n.word_count
         FROM notes n
         JOIN note_tags nt ON n.id = nt.note_id
         WHERE nt.tag_id = ?1
         ORDER BY n.updated_at DESC",
    )?;

    let notes = stmt.query_map(params![tag_id], |row| {
        Ok(Note {
            id: Some(row.get(0)?),
            title: row.get(1)?,
            content: row.get(2)?,
            source_path: row.get(3)?,
            created_at: row.get(4)?,
            updated_at: row.get(5)?,
            last_accessed: row.get(6)?,
            is_favorite: row.get(7)?,
            word_count: row.get(8)?,
        })
    })?;

    notes.collect()
}

/// Count total notes
pub fn count(conn: &Connection) -> Result<i64> {
    conn.query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))
}
