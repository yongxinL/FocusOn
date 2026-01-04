use crate::db::models::Task;
/// Task CRUD operations
use rusqlite::{params, Connection, Result};

/// Create a new task in the database
pub fn create(conn: &Connection, task: &Task) -> Result<i64> {
    let now = chrono::Utc::now().timestamp();

    conn.execute(
        "INSERT INTO tasks (title, description, status, priority, due_date, created_at, updated_at, note_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            task.title,
            task.description,
            task.status,
            task.priority,
            task.due_date,
            now,
            now,
            task.note_id
        ],
    )?;

    Ok(conn.last_insert_rowid())
}

/// Read a task by ID
pub fn read(conn: &Connection, id: i64) -> Result<Task> {
    conn.query_row(
        "SELECT id, title, description, status, priority, due_date, created_at, updated_at, completed_at, note_id
         FROM tasks WHERE id = ?1",
        params![id],
        |row| {
            Ok(Task {
                id: Some(row.get(0)?),
                title: row.get(1)?,
                description: row.get(2)?,
                status: row.get(3)?,
                priority: row.get(4)?,
                due_date: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
                completed_at: row.get(8)?,
                note_id: row.get(9)?,
            })
        },
    )
}

/// Update an existing task
pub fn update(conn: &Connection, task: &Task) -> Result<()> {
    let now = chrono::Utc::now().timestamp();

    conn.execute(
        "UPDATE tasks SET title = ?1, description = ?2, status = ?3, priority = ?4, 
         due_date = ?5, updated_at = ?6, completed_at = ?7, note_id = ?8
         WHERE id = ?9",
        params![
            task.title,
            task.description,
            task.status,
            task.priority,
            task.due_date,
            now,
            task.completed_at,
            task.note_id,
            task.id
        ],
    )?;

    Ok(())
}

/// Delete a task by ID
pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
    Ok(())
}

/// List all tasks ordered by due_date
pub fn list_all(conn: &Connection) -> Result<Vec<Task>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, status, priority, due_date, created_at, updated_at, completed_at, note_id
         FROM tasks ORDER BY due_date ASC, created_at DESC",
    )?;

    let tasks = stmt.query_map([], |row| {
        Ok(Task {
            id: Some(row.get(0)?),
            title: row.get(1)?,
            description: row.get(2)?,
            status: row.get(3)?,
            priority: row.get(4)?,
            due_date: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
            completed_at: row.get(8)?,
            note_id: row.get(9)?,
        })
    })?;

    tasks.collect()
}

/// List tasks by status
pub fn list_by_status(conn: &Connection, status: &str) -> Result<Vec<Task>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, status, priority, due_date, created_at, updated_at, completed_at, note_id
         FROM tasks WHERE status = ?1 ORDER BY due_date ASC, created_at DESC",
    )?;

    let tasks = stmt.query_map(params![status], |row| {
        Ok(Task {
            id: Some(row.get(0)?),
            title: row.get(1)?,
            description: row.get(2)?,
            status: row.get(3)?,
            priority: row.get(4)?,
            due_date: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
            completed_at: row.get(8)?,
            note_id: row.get(9)?,
        })
    })?;

    tasks.collect()
}

/// List tasks by priority
pub fn list_by_priority(conn: &Connection, priority: &str) -> Result<Vec<Task>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, status, priority, due_date, created_at, updated_at, completed_at, note_id
         FROM tasks WHERE priority = ?1 ORDER BY due_date ASC, created_at DESC",
    )?;

    let tasks = stmt.query_map(params![priority], |row| {
        Ok(Task {
            id: Some(row.get(0)?),
            title: row.get(1)?,
            description: row.get(2)?,
            status: row.get(3)?,
            priority: row.get(4)?,
            due_date: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
            completed_at: row.get(8)?,
            note_id: row.get(9)?,
        })
    })?;

    tasks.collect()
}

/// Get tasks by tag ID
pub fn get_by_tag(conn: &Connection, tag_id: i64) -> Result<Vec<Task>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.title, t.description, t.status, t.priority, t.due_date, t.created_at, t.updated_at, t.completed_at, t.note_id
         FROM tasks t
         JOIN task_tags tt ON t.id = tt.task_id
         WHERE tt.tag_id = ?1
         ORDER BY t.due_date ASC, t.created_at DESC",
    )?;

    let tasks = stmt.query_map(params![tag_id], |row| {
        Ok(Task {
            id: Some(row.get(0)?),
            title: row.get(1)?,
            description: row.get(2)?,
            status: row.get(3)?,
            priority: row.get(4)?,
            due_date: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
            completed_at: row.get(8)?,
            note_id: row.get(9)?,
        })
    })?;

    tasks.collect()
}

/// Count total tasks
pub fn count(conn: &Connection) -> Result<i64> {
    conn.query_row("SELECT COUNT(*) FROM tasks", [], |row| row.get(0))
}

/// Count tasks by status
pub fn count_by_status(conn: &Connection, status: &str) -> Result<i64> {
    conn.query_row(
        "SELECT COUNT(*) FROM tasks WHERE status = ?1",
        params![status],
        |row| row.get(0),
    )
}
