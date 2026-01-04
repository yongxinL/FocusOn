/// Data models for FocusOn database
use serde::{Deserialize, Serialize};

/// Represents a note in the database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: Option<i64>,
    pub title: String,
    pub content: String,
    pub source_path: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_accessed: Option<i64>,
    pub is_favorite: bool,
    pub word_count: i32,
}

impl Note {
    /// Create a new note with current timestamp
    pub fn new(title: String, content: String) -> Self {
        let now = chrono::Utc::now().timestamp();
        let word_count = content.split_whitespace().count() as i32;

        Self {
            id: None,
            title,
            content,
            source_path: None,
            created_at: now,
            updated_at: now,
            last_accessed: None,
            is_favorite: false,
            word_count,
        }
    }

    /// Update word count based on content
    pub fn update_word_count(&mut self) {
        self.word_count = self.content.split_whitespace().count() as i32;
    }
}

/// Represents a task in the database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: Option<i64>,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    pub priority: String,
    pub due_date: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
    pub completed_at: Option<i64>,
    pub note_id: Option<i64>,
}

impl Task {
    /// Create a new task with current timestamp
    pub fn new(title: String) -> Self {
        let now = chrono::Utc::now().timestamp();

        Self {
            id: None,
            title,
            description: None,
            status: "todo".to_string(),
            priority: "medium".to_string(),
            due_date: None,
            created_at: now,
            updated_at: now,
            completed_at: None,
            note_id: None,
        }
    }

    /// Mark task as completed
    pub fn complete(&mut self) {
        self.status = "done".to_string();
        self.completed_at = Some(chrono::Utc::now().timestamp());
        self.updated_at = chrono::Utc::now().timestamp();
    }
}

/// Represents a tag in the database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: Option<i64>,
    pub name: String,
    pub color: String,
    pub created_at: i64,
}

impl Tag {
    /// Create a new tag with current timestamp
    pub fn new(name: String, color: Option<String>) -> Self {
        Self {
            id: None,
            name,
            color: color.unwrap_or_else(|| "#808080".to_string()),
            created_at: chrono::Utc::now().timestamp(),
        }
    }
}

/// Search result containing a note and relevance score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub note: Note,
    pub rank: f64,
}
