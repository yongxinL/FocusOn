use crate::db::models::Tag;
/// Tag CRUD operations
use rusqlite::{params, Connection, Result};

/// Create a new tag in the database
pub fn create(conn: &Connection, tag: &Tag) -> Result<i64> {
    conn.execute(
        "INSERT INTO tags (name, color, created_at)
         VALUES (?1, ?2, ?3)",
        params![tag.name, tag.color, tag.created_at],
    )?;

    Ok(conn.last_insert_rowid())
}

/// Read a tag by ID
pub fn read(conn: &Connection, id: i64) -> Result<Tag> {
    conn.query_row(
        "SELECT id, name, color, created_at FROM tags WHERE id = ?1",
        params![id],
        |row| {
            Ok(Tag {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                color: row.get(2)?,
                created_at: row.get(3)?,
            })
        },
    )
}

/// Read a tag by name
pub fn read_by_name(conn: &Connection, name: &str) -> Result<Tag> {
    conn.query_row(
        "SELECT id, name, color, created_at FROM tags WHERE name = ?1",
        params![name],
        |row| {
            Ok(Tag {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                color: row.get(2)?,
                created_at: row.get(3)?,
            })
        },
    )
}

/// Update an existing tag
pub fn update(conn: &Connection, tag: &Tag) -> Result<()> {
    conn.execute(
        "UPDATE tags SET name = ?1, color = ?2 WHERE id = ?3",
        params![tag.name, tag.color, tag.id],
    )?;

    Ok(())
}

/// Delete a tag by ID
pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM tags WHERE id = ?1", params![id])?;
    Ok(())
}

/// List all tags ordered by name
pub fn list_all(conn: &Connection) -> Result<Vec<Tag>> {
    let mut stmt =
        conn.prepare("SELECT id, name, color, created_at FROM tags ORDER BY name ASC")?;

    let tags = stmt.query_map([], |row| {
        Ok(Tag {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            color: row.get(2)?,
            created_at: row.get(3)?,
        })
    })?;

    tags.collect()
}

/// Add a tag to a note
pub fn add_to_note(conn: &Connection, note_id: i64, tag_id: i64) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
        params![note_id, tag_id],
    )?;

    Ok(())
}

/// Remove a tag from a note
pub fn remove_from_note(conn: &Connection, note_id: i64, tag_id: i64) -> Result<()> {
    conn.execute(
        "DELETE FROM note_tags WHERE note_id = ?1 AND tag_id = ?2",
        params![note_id, tag_id],
    )?;

    Ok(())
}

/// Add a tag to a task
pub fn add_to_task(conn: &Connection, task_id: i64, tag_id: i64) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO task_tags (task_id, tag_id) VALUES (?1, ?2)",
        params![task_id, tag_id],
    )?;

    Ok(())
}

/// Remove a tag from a task
pub fn remove_from_task(conn: &Connection, task_id: i64, tag_id: i64) -> Result<()> {
    conn.execute(
        "DELETE FROM task_tags WHERE task_id = ?1 AND tag_id = ?2",
        params![task_id, tag_id],
    )?;

    Ok(())
}

/// Get tags for a note
pub fn get_note_tags(conn: &Connection, note_id: i64) -> Result<Vec<Tag>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.color, t.created_at
         FROM tags t
         JOIN note_tags nt ON t.id = nt.tag_id
         WHERE nt.note_id = ?1
         ORDER BY t.name ASC",
    )?;

    let tags = stmt.query_map(params![note_id], |row| {
        Ok(Tag {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            color: row.get(2)?,
            created_at: row.get(3)?,
        })
    })?;

    tags.collect()
}

/// Get tags for a task
pub fn get_task_tags(conn: &Connection, task_id: i64) -> Result<Vec<Tag>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.color, t.created_at
         FROM tags t
         JOIN task_tags tt ON t.id = tt.tag_id
         WHERE tt.task_id = ?1
         ORDER BY t.name ASC",
    )?;

    let tags = stmt.query_map(params![task_id], |row| {
        Ok(Tag {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            color: row.get(2)?,
            created_at: row.get(3)?,
        })
    })?;

    tags.collect()
}

/// Count total tags
pub fn count(conn: &Connection) -> Result<i64> {
    conn.query_row("SELECT COUNT(*) FROM tags", [], |row| row.get(0))
}
