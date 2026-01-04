# Task 006: Implement Obsidian File Watcher

**ID**: TASK-006  
**Status**: Not Started  
**Priority**: High  
**Complexity**: Medium  
**Estimated Effort**: 20 hours  
**Actual Effort**: [To be filled during implementation]

---

## Description

Implement file system watcher to monitor Obsidian vault for changes. Automatically sync notes to FocusOn database when files are created, modified, or deleted.

## Dependencies

**Blocks**: TASK-007 (Basic PKM)  
**Blocked By**: TASK-004 (Basic Tauri App)

## Deliverables

- [ ] File watcher using notify crate
- [ ] Obsidian vault path configuration
- [ ] Markdown parser for Obsidian format
- [ ] Automatic sync to database
- [ ] Handle file create, modify, delete events
- [ ] Frontmatter parsing (YAML)
- [ ] Wikilink parsing
- [ ] Debouncing for rapid changes

## Acceptance Criteria

### File Watching
- [ ] **Monitor Vault**: Watch configured Obsidian vault directory
- [ ] **Recursive**: Watch all subdirectories
- [ ] **File Events**: Detect create, modify, delete, rename
- [ ] **Debouncing**: Handle rapid successive changes (500ms debounce)

### Markdown Parsing
- [ ] **Frontmatter**: Parse YAML frontmatter (title, tags, date)
- [ ] **Content**: Extract markdown content
- [ ] **Wikilinks**: Parse [[wikilinks]] to internal links
- [ ] **Tags**: Extract #tags from content
- [ ] **Word Count**: Calculate word count

### Database Sync
- [ ] **Create**: New files added to database
- [ ] **Update**: Modified files update database
- [ ] **Delete**: Deleted files removed from database
- [ ] **Conflict Resolution**: Handle concurrent changes

### Error Handling
- [ ] **Invalid Markdown**: Gracefully handle malformed files
- [ ] **Permission Errors**: Handle inaccessible files
- [ ] **Database Errors**: Retry on transient failures
- [ ] **Logging**: Log all sync operations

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

- [ ] All deliverables checked off
- [ ] All acceptance criteria met
- [ ] File watcher working
- [ ] Markdown parsing accurate
- [ ] Sync to database working
- [ ] Tested with real Obsidian vault
- [ ] Ready for PKM features (TASK-007)

## Time Tracking

**Estimated**: 20 hours  
**Breakdown**:
- File watcher: 6 hours
- Markdown parser: 6 hours
- Sync logic: 6 hours
- Integration & testing: 2 hours

**Actual**: [To be filled during implementation]

---

**Task Status**: ⏳ **NOT STARTED**  
**Previous Task**: [005: Database Setup](task-005-database-setup.md)  
**Next Task**: [007: Basic PKM](task-007-basic-pkm.md)  
**Created**: 2026-01-04  
**Last Updated**: 2026-01-04
