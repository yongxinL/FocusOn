use crate::db::{models::*, notes, tags, tasks, Database};
/// Database-related Tauri commands
use tauri::State;

// ============================================================================
// Note Commands
// ============================================================================

/// Create a new note
#[tauri::command]
pub fn create_note(db: State<Database>, title: String, content: String) -> Result<i64, String> {
    let note = Note::new(title, content);
    let conn = db.connection();
    notes::create(&conn, &note).map_err(|e| format!("Failed to create note: {}", e))
}

/// Get a note by ID
#[tauri::command]
pub fn get_note(db: State<Database>, id: i64) -> Result<Note, String> {
    let conn = db.connection();
    notes::read(&conn, id).map_err(|e| format!("Failed to get note: {}", e))
}

/// Update an existing note
#[tauri::command]
pub fn update_note(
    db: State<Database>,
    id: i64,
    title: String,
    content: String,
) -> Result<(), String> {
    let conn = db.connection();
    let mut note = notes::read(&conn, id).map_err(|e| format!("Failed to get note: {}", e))?;

    note.title = title;
    note.content = content;
    note.update_word_count();

    notes::update(&conn, &note).map_err(|e| format!("Failed to update note: {}", e))
}

/// Delete a note by ID
#[tauri::command]
pub fn delete_note(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.connection();
    notes::delete(&conn, id).map_err(|e| format!("Failed to delete note: {}", e))
}

/// List all notes
#[tauri::command]
pub fn list_notes(db: State<Database>) -> Result<Vec<Note>, String> {
    let conn = db.connection();
    notes::list_all(&conn).map_err(|e| format!("Failed to list notes: {}", e))
}

/// Search notes by query
#[tauri::command]
pub fn search_notes(db: State<Database>, query: String) -> Result<Vec<Note>, String> {
    let conn = db.connection();
    notes::search(&conn, &query).map_err(|e| format!("Failed to search notes: {}", e))
}

/// Toggle favorite status of a note
#[tauri::command]
pub fn toggle_note_favorite(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.connection();
    notes::toggle_favorite(&conn, id).map_err(|e| format!("Failed to toggle favorite: {}", e))
}

/// Update last accessed timestamp for a note
#[tauri::command]
pub fn update_note_last_accessed(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.connection();
    notes::update_last_accessed(&conn, id)
        .map_err(|e| format!("Failed to update last accessed: {}", e))
}

// ============================================================================
// Task Commands
// ============================================================================

/// Create a new task
#[tauri::command]
pub fn create_task(db: State<Database>, title: String) -> Result<i64, String> {
    let task = Task::new(title);
    let conn = db.connection();
    tasks::create(&conn, &task).map_err(|e| format!("Failed to create task: {}", e))
}

/// Get a task by ID
#[tauri::command]
pub fn get_task(db: State<Database>, id: i64) -> Result<Task, String> {
    let conn = db.connection();
    tasks::read(&conn, id).map_err(|e| format!("Failed to get task: {}", e))
}

/// Update an existing task
#[tauri::command]
pub fn update_task(
    db: State<Database>,
    id: i64,
    title: String,
    description: Option<String>,
    status: String,
    priority: String,
    due_date: Option<i64>,
) -> Result<(), String> {
    let conn = db.connection();
    let mut task = tasks::read(&conn, id).map_err(|e| format!("Failed to get task: {}", e))?;

    task.title = title;
    task.description = description;
    task.status = status;
    task.priority = priority;
    task.due_date = due_date;

    tasks::update(&conn, &task).map_err(|e| format!("Failed to update task: {}", e))
}

/// Delete a task by ID
#[tauri::command]
pub fn delete_task(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.connection();
    tasks::delete(&conn, id).map_err(|e| format!("Failed to delete task: {}", e))
}

/// List all tasks
#[tauri::command]
pub fn list_tasks(db: State<Database>) -> Result<Vec<Task>, String> {
    let conn = db.connection();
    tasks::list_all(&conn).map_err(|e| format!("Failed to list tasks: {}", e))
}

/// List tasks by status
#[tauri::command]
pub fn list_tasks_by_status(db: State<Database>, status: String) -> Result<Vec<Task>, String> {
    let conn = db.connection();
    tasks::list_by_status(&conn, &status)
        .map_err(|e| format!("Failed to list tasks by status: {}", e))
}

/// List tasks by priority
#[tauri::command]
pub fn list_tasks_by_priority(db: State<Database>, priority: String) -> Result<Vec<Task>, String> {
    let conn = db.connection();
    tasks::list_by_priority(&conn, &priority)
        .map_err(|e| format!("Failed to list tasks by priority: {}", e))
}

// ============================================================================
// Tag Commands
// ============================================================================

/// Create a new tag
#[tauri::command]
pub fn create_tag(db: State<Database>, name: String, color: Option<String>) -> Result<i64, String> {
    let tag = Tag::new(name, color);
    let conn = db.connection();
    tags::create(&conn, &tag).map_err(|e| format!("Failed to create tag: {}", e))
}

/// Get a tag by ID
#[tauri::command]
pub fn get_tag(db: State<Database>, id: i64) -> Result<Tag, String> {
    let conn = db.connection();
    tags::read(&conn, id).map_err(|e| format!("Failed to get tag: {}", e))
}

/// Update an existing tag
#[tauri::command]
pub fn update_tag(db: State<Database>, id: i64, name: String, color: String) -> Result<(), String> {
    let tag = Tag {
        id: Some(id),
        name,
        color,
        created_at: chrono::Utc::now().timestamp(),
    };

    let conn = db.connection();
    tags::update(&conn, &tag).map_err(|e| format!("Failed to update tag: {}", e))
}

/// Delete a tag by ID
#[tauri::command]
pub fn delete_tag(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.connection();
    tags::delete(&conn, id).map_err(|e| format!("Failed to delete tag: {}", e))
}

/// List all tags
#[tauri::command]
pub fn list_tags(db: State<Database>) -> Result<Vec<Tag>, String> {
    let conn = db.connection();
    tags::list_all(&conn).map_err(|e| format!("Failed to list tags: {}", e))
}

/// Add a tag to a note
#[tauri::command]
pub fn add_tag_to_note(db: State<Database>, note_id: i64, tag_id: i64) -> Result<(), String> {
    let conn = db.connection();
    tags::add_to_note(&conn, note_id, tag_id)
        .map_err(|e| format!("Failed to add tag to note: {}", e))
}

/// Remove a tag from a note
#[tauri::command]
pub fn remove_tag_from_note(db: State<Database>, note_id: i64, tag_id: i64) -> Result<(), String> {
    let conn = db.connection();
    tags::remove_from_note(&conn, note_id, tag_id)
        .map_err(|e| format!("Failed to remove tag from note: {}", e))
}

/// Get tags for a note
#[tauri::command]
pub fn get_note_tags(db: State<Database>, note_id: i64) -> Result<Vec<Tag>, String> {
    let conn = db.connection();
    tags::get_note_tags(&conn, note_id).map_err(|e| format!("Failed to get note tags: {}", e))
}

/// Get database statistics
#[tauri::command]
pub fn get_database_stats(db: State<Database>) -> Result<crate::db::DatabaseStats, String> {
    db.get_stats()
        .map_err(|e| format!("Failed to get database stats: {}", e))
}
