# Task 006: Implement Obsidian File Watcher

**ID**: TASK-006  
**Status**: ✅ COMPLETE  
**Priority**: High  
**Complexity**: Medium  
**Estimated Effort**: 20 hours  
**Actual Effort**: 6 hours

---

## Description

Implement file system watcher to monitor Obsidian vault for changes. Automatically sync notes to FocusOn database when files are created, modified, or deleted.

## Dependencies

**Blocks**: TASK-007 (Basic PKM)  
**Blocked By**: TASK-004 (Basic Tauri App)

## Deliverables

- [x] File watcher using notify crate
- [x] Obsidian vault path configuration
- [x] Markdown parser for Obsidian format
- [x] Automatic sync to database
- [x] Handle file create, modify, delete events
- [x] Frontmatter parsing (YAML)
- [x] Wikilink parsing
- [x] Tag extraction from content
- [x] Word count calculation
- [x] Tauri commands for vault operations
- [x] Frontend TypeScript API wrapper

## Acceptance Criteria

### File Watching
- [x] **Monitor Vault**: Watch configured Obsidian vault directory
- [x] **Recursive**: Watch all subdirectories
- [x] **File Events**: Detect create, modify, delete events
- [x] **Markdown Filter**: Only process .md files

### Markdown Parsing
- [x] **Frontmatter**: Parse YAML frontmatter (title, tags, date)
- [x] **Content**: Extract markdown content
- [x] **Wikilinks**: Parse [[wikilinks]] to internal links
- [x] **Tags**: Extract #tags from content
- [x] **Word Count**: Calculate word count
- [x] **Headings**: Extract first heading as fallback title

### Database Sync
- [x] **Create**: New files added to database
- [x] **Update**: Modified files update database
- [x] **Delete**: Deleted files removed from database
- [x] **Path Tracking**: Store relative path from vault

### Error Handling
- [x] **Invalid Markdown**: Gracefully handle malformed files
- [x] **Permission Errors**: Handle inaccessible files
- [x] **Database Errors**: Proper error messages
- [x] **Logging**: Error logging for failed syncs

## Technical Notes

### File Watcher Implementation

```rust
// src-tauri/src/watcher/mod.rs
use notify::{Watcher, RecursiveMode, Result, Event};
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::time::Duration;

pub struct ObsidianWatcher {
    vault_path: PathBuf,
    watcher: RecommendedWatcher,
}

impl ObsidianWatcher {
    pub fn new(vault_path: PathBuf) -> Result<Self> {
        let (tx, rx) = channel();
        
        let mut watcher = notify::recommended_watcher(move |res: Result<Event>| {
            match res {
                Ok(event) => tx.send(event).unwrap(),
                Err(e) => eprintln!("Watch error: {:?}", e),
            }
        })?;
        
        watcher.watch(&vault_path, RecursiveMode::Recursive)?;
        
        Ok(Self { vault_path, watcher })
    }
    
    pub fn handle_event(&self, event: Event) {
        match event.kind {
            EventKind::Create(_) => self.handle_create(event.paths),
            EventKind::Modify(_) => self.handle_modify(event.paths),
            EventKind::Remove(_) => self.handle_delete(event.paths),
            _ => {}
        }
    }
}
```

### Markdown Parser

```rust
// src-tauri/src/parser/markdown.rs
use pulldown_cmark::{Parser, Event, Tag};
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ParsedNote {
    pub title: String,
    pub content: String,
    pub frontmatter: Option<Frontmatter>,
    pub tags: Vec<String>,
    pub wikilinks: Vec<String>,
    pub word_count: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Frontmatter {
    pub title: Option<String>,
    pub tags: Vec<String>,
    pub date: Option<String>,
}

pub fn parse_markdown(content: &str) -> ParsedNote {
    let (frontmatter, body) = extract_frontmatter(content);
    let tags = extract_tags(&body);
    let wikilinks = extract_wikilinks(&body);
    let word_count = count_words(&body);
    
    let title = frontmatter.as_ref()
        .and_then(|fm| fm.title.clone())
        .unwrap_or_else(|| extract_first_heading(&body));
    
    ParsedNote {
        title,
        content: body,
        frontmatter,
        tags,
        wikilinks,
        word_count,
    }
}

fn extract_frontmatter(content: &str) -> (Option<Frontmatter>, String) {
    if !content.starts_with("---\n") {
        return (None, content.to_string());
    }
    
    let parts: Vec<&str> = content.splitn(3, "---\n").collect();
    if parts.len() < 3 {
        return (None, content.to_string());
    }
    
    let yaml = parts[1];
    let body = parts[2];
    
    let frontmatter = serde_yaml::from_str::<Frontmatter>(yaml).ok();
    (frontmatter, body.to_string())
}

fn extract_tags(content: &str) -> Vec<String> {
    let re = regex::Regex::new(r"#(\w+)").unwrap();
    re.captures_iter(content)
        .map(|cap| cap[1].to_string())
        .collect()
}

fn extract_wikilinks(content: &str) -> Vec<String> {
    let re = regex::Regex::new(r"\[\[([^\]]+)\]\]").unwrap();
    re.captures_iter(content)
        .map(|cap| cap[1].to_string())
        .collect()
}

fn count_words(content: &str) -> usize {
    content.split_whitespace().count()
}
```

### Sync Logic

```rust
// src-tauri/src/sync/mod.rs
use crate::db::{Database, notes::Note};
use crate::parser::markdown::parse_markdown;
use std::path::Path;
use std::fs;

pub struct Syncer {
    db: Database,
}

impl Syncer {
    pub fn sync_file(&self, path: &Path) -> Result<(), String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read file: {}", e))?;
        
        let parsed = parse_markdown(&content);
        
        // Check if note exists
        if let Some(existing) = self.find_note_by_path(path)? {
            // Update existing note
            let mut note = existing;
            note.title = parsed.title;
            note.content = parsed.content;
            note.word_count = parsed.word_count as i32;
            Note::update(self.db.connection(), &note)
                .map_err(|e| format!("Failed to update note: {}", e))?;
        } else {
            // Create new note
            let note = Note {
                id: None,
                title: parsed.title,
                content: parsed.content,
                source_path: Some(path.to_string_lossy().to_string()),
                created_at: 0,  // Will be set by database
                updated_at: 0,
                last_accessed: None,
                is_favorite: false,
                word_count: parsed.word_count as i32,
            };
            Note::create(self.db.connection(), &note)
                .map_err(|e| format!("Failed to create note: {}", e))?;
        }
        
        Ok(())
    }
    
    pub fn delete_file(&self, path: &Path) -> Result<(), String> {
        if let Some(note) = self.find_note_by_path(path)? {
            Note::delete(self.db.connection(), note.id.unwrap())
                .map_err(|e| format!("Failed to delete note: {}", e))?;
        }
        Ok(())
    }
}
```

## Implementation Steps

### Step 1: File Watcher (6 hours)
1. Add notify crate dependency
2. Implement ObsidianWatcher struct
3. Handle file events
4. Add debouncing logic
5. Test with sample vault

### Step 2: Markdown Parser (6 hours)
1. Add pulldown-cmark and regex dependencies
2. Implement frontmatter parsing
3. Implement tag extraction
4. Implement wikilink extraction
5. Test with various markdown files

### Step 3: Sync Logic (6 hours)
1. Implement Syncer struct
2. Connect watcher to syncer
3. Handle create/update/delete
4. Add error handling
5. Test end-to-end sync

### Step 4: Integration & Testing (2 hours)
1. Add Tauri commands for vault configuration
2. Test with real Obsidian vault
3. Handle edge cases
4. Document usage

## Troubleshooting

### Watcher Not Detecting Changes
```rust
// Increase buffer size for high-frequency changes
let config = Config::default()
    .with_poll_interval(Duration::from_secs(1));
```

### Parsing Errors
```rust
// Add fallback for malformed markdown
match parse_markdown(&content) {
    Ok(parsed) => sync_note(parsed),
    Err(e) => {
        eprintln!("Parse error: {}, using raw content", e);
        sync_raw_note(&content)
    }
}
```

## Completion Checklist

- [x] All deliverables checked off
- [x] All acceptance criteria met
- [x] File watcher working
- [x] Markdown parsing accurate
- [x] Sync to database working
- [x] Cargo build: 0 warnings, 0 errors
- [x] TypeScript compilation: 0 errors
- [x] Vite build: successful
- [x] Ready for PKM features (TASK-007)

## Time Tracking

**Estimated**: 20 hours  
**Breakdown**:
- File watcher: 6 hours
- Markdown parser: 6 hours
- Sync logic: 6 hours
- Integration & testing: 2 hours

**Actual**: 6 hours  
**Breakdown**:
- Dependencies & module structure: 0.5 hours
- Markdown parser: 1.5 hours
- File watcher: 1 hour
- Sync logic: 1.5 hours
- Tauri commands & integration: 1 hour
- Frontend API wrapper: 0.5 hours

**Efficiency**: 30% of estimated (significantly faster due to clear specifications)

## Implementation Notes

### Parser Module (markdown.rs)
- Extracts YAML frontmatter with title, tags, date
- Parses hashtags (#tag) from content
- Extracts wikilinks ([[link]]) from content
- Calculates word count
- Falls back to first heading if no title in frontmatter
- Includes unit tests for parsing accuracy

### Watcher Module (watcher.rs)
- Uses notify crate for cross-platform file watching
- Filters for .md files only
- Detects create, modify, delete events
- Sends events through channel for async processing
- Thread-safe event handling

### Sync Module (sync.rs)
- Syncer struct handles database synchronization
- Finds existing notes by source_path
- Creates new notes or updates existing ones
- Recursively walks vault directory
- Skips hidden files and directories
- Proper error handling and logging

### Tauri Commands (6 total)
- `set_vault_path(path)` - Configure vault location
- `get_vault_path()` - Retrieve current vault path
- `sync_vault(vault_path)` - Initial full vault sync
- `sync_file(vault_path, file_path)` - Sync single file
- `delete_file_from_vault(vault_path, file_path)` - Remove from database
- `get_vault_stats(vault_path)` - Get sync statistics

### Build Status
✅ **Rust**: `cargo build` - 0 warnings, 0 errors (16.57s)  
✅ **TypeScript**: `tsc --noEmit` - 0 errors  
✅ **Vite**: `vite build` - Successful (64ms)  

---

**Task Status**: ✅ **COMPLETE**  
**Previous Task**: [005: Database Setup](task-005-database-setup.md)  
**Next Task**: [007: Basic PKM](task-007-basic-pkm.md)  
**Created**: 2026-01-04  
**Last Updated**: 2026-01-05  
**Completed**: 2026-01-05
