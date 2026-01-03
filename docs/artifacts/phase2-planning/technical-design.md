# Technical Design - FocusOn

**Version**: 1.0  
**Date**: 2026-01-04  
**Status**: Draft

---

## Overview

This document provides detailed technical specifications for the FocusOn application, an AI-powered meeting intelligence and personal knowledge management system for macOS.

**One-Line Requirement**: *"Knowledge workers need intelligent meeting assistance with integrated task management to capture insights and maintain productivity without manual note-taking."*

---

## System Requirements

### Functional Requirements

| ID | Requirement | Priority | Complexity |
|----|-------------|----------|------------|
| **FR-1** | Real-time meeting transcription (<2s latency) | Must Have | High |
| **FR-2** | Speaker diarization (identify who said what) | Must Have | High |
| **FR-3** | AI-generated meeting summaries | Must Have | Medium |
| **FR-4** | Floating meeting HUD (always-on-top) | Should Have | Medium |
| **FR-5** | Personal knowledge management (notes, search) | Must Have | Medium |
| **FR-6** | Obsidian vault integration (bidirectional sync) | Must Have | Medium |
| **FR-7** | Local AI assistant (contextual chat) | Must Have | Medium |
| **FR-8** | Task management (simplified OmniFocus-style) | Must Have | Low |

### Non-Functional Requirements

| ID | Requirement | Target | Measurement |
|----|-------------|--------|-------------|
| **NFR-1** | Performance - Transcription latency | <2s (P95) | Real-time monitoring |
| **NFR-2** | Performance - Search response time | <200ms | Database query timing |
| **NFR-3** | Performance - Memory usage | <2GB during meetings | System monitoring |
| **NFR-4** | Performance - Startup time | <3s | Application launch timing |
| **NFR-5** | Reliability - Uptime | >99% during meetings | Error tracking |
| **NFR-6** | Security - Data encryption | AES-256 | Security audit |
| **NFR-7** | Usability - Permission completion | >80% success rate | User analytics |

---

## Component Design

### 1. Frontend Components (TypeScript)

#### Main Window Interface

```typescript
interface MainWindowState {
  // Navigation
  activeView: 'notes' | 'tasks' | 'meetings' | 'chat';
  sidebarVisible: boolean;
  
  // PKM State
  notes: Note[];
  selectedNote: Note | null;
  searchQuery: string;
  searchResults: SearchResult[];
  
  // Task State
  tasks: Task[];
  perspectives: Perspective[];
  activePerspective: string;
  
  // Meeting State
  meetings: Meeting[];
  activeMeeting: Meeting | null;
  
  // AI State
  chatHistory: ChatMessage[];
  aiSuggestions: Suggestion[];
}

interface Note {
  id: string;
  title: string;
  content: string;
  filePath: string;
  tags: string[];
  links: NoteLink[];
  createdAt: Date;
  updatedAt: Date;
}

interface Task {
  id: string;
  title: string;
  description?: string;
  status: 'inbox' | 'next' | 'waiting' | 'someday' | 'done';
  priority: 'high' | 'medium' | 'low';
  dueDate?: Date;
  deferDate?: Date;
  projectId?: string;
  tags: string[];
  createdAt: Date;
}

interface Meeting {
  id: string;
  title: string;
  startTime: Date;
  endTime?: Date;
  transcriptions: Transcription[];
  speakers: Speaker[];
  summary?: string;
  actionItems: ActionItem[];
}
```

#### Floating HUD Interface

```typescript
interface FloatingHUDState {
  // Display Mode
  mode: 'compact' | 'expanded' | 'hidden';
  position: { x: number; y: number };
  autoHide: boolean;
  
  // Meeting Data
  isRecording: boolean;
  currentTranscription: string;
  speakers: Speaker[];
  activeSpeaker: string | null;
  
  // AI Suggestions
  suggestions: AISuggestion[];
  showSuggestions: boolean;
  
  // Controls
  recordingControls: {
    canStart: boolean;
    canStop: boolean;
    canPause: boolean;
  };
}

interface AISuggestion {
  id: string;
  type: 'action_item' | 'follow_up' | 'clarification' | 'summary';
  text: string;
  confidence: number;
  timestamp: Date;
}
```

### 2. Rust Backend Design

#### Core Engine Architecture

```rust
use std::sync::Arc;
use tokio::sync::RwLock;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

pub struct CoreEngine {
    pub meeting_manager: Arc<MeetingManager>,
    pub note_manager: Arc<NoteManager>,
    pub task_manager: Arc<TaskManager>,
    pub ai_manager: Arc<AIManager>,
    pub search_engine: Arc<SearchEngine>,
    pub obsidian_watcher: Arc<ObsidianWatcher>,
    pub database: Arc<RwLock<Database>>,
}

impl CoreEngine {
    pub async fn new(config: AppConfig) -> Result<Self, FocusOnError> {
        let database = Arc::new(RwLock::new(Database::new(&config.database_path).await?));
        
        Ok(Self {
            meeting_manager: Arc::new(MeetingManager::new(database.clone())),
            note_manager: Arc::new(NoteManager::new(database.clone())),
            task_manager: Arc::new(TaskManager::new(database.clone())),
            ai_manager: Arc::new(AIManager::new(config.llm_config)),
            search_engine: Arc::new(SearchEngine::new(database.clone())),
            obsidian_watcher: Arc::new(ObsidianWatcher::new(config.obsidian_path)),
            database,
        })
    }
}
```

#### Meeting Manager

```rust
pub struct MeetingManager {
    database: Arc<RwLock<Database>>,
    active_meeting: Arc<RwLock<Option<Meeting>>>,
    audio_processor: Arc<AudioProcessor>,
}

impl MeetingManager {
    pub async fn start_meeting(&self, title: String) -> Result<MeetingId, FocusOnError> {
        let meeting = Meeting::new(title);
        
        // Store in database
        {
            let db = self.database.write().await;
            db.insert_meeting(&meeting).await?;
        }
        
        // Start audio processing
        self.audio_processor.start_recording(meeting.id.clone()).await?;
        
        // Update active meeting
        {
            let mut active = self.active_meeting.write().await;
            *active = Some(meeting.clone());
        }
        
        Ok(meeting.id)
    }
    
    pub async fn process_transcription(&self, transcription: TranscriptionChunk) -> Result<(), FocusOnError> {
        // Store transcription
        {
            let db = self.database.write().await;
            db.insert_transcription(&transcription).await?;
        }
        
        // Emit real-time event to frontend
        self.emit_transcription_event(transcription).await?;
        
        // Process for AI suggestions
        self.generate_ai_suggestions(&transcription).await?;
        
        Ok(())
    }
    
    pub async fn end_meeting(&self, meeting_id: MeetingId) -> Result<MeetingSummary, FocusOnError> {
        // Stop audio processing
        self.audio_processor.stop_recording().await?;
        
        // Generate meeting summary
        let summary = self.generate_meeting_summary(meeting_id.clone()).await?;
        
        // Update database
        {
            let db = self.database.write().await;
            db.update_meeting_summary(meeting_id, &summary).await?;
        }
        
        // Clear active meeting
        {
            let mut active = self.active_meeting.write().await;
            *active = None;
        }
        
        Ok(summary)
    }
}
```

#### Note Manager

```rust
pub struct NoteManager {
    database: Arc<RwLock<Database>>,
    markdown_parser: MarkdownParser,
}

impl NoteManager {
    pub async fn create_note(&self, title: String, content: String) -> Result<Note, FocusOnError> {
        let note = Note {
            id: Uuid::new_v4().to_string(),
            title,
            content: content.clone(),
            file_path: None,
            tags: self.extract_tags(&content),
            links: self.extract_links(&content),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        
        {
            let db = self.database.write().await;
            db.insert_note(&note).await?;
        }
        
        Ok(note)
    }
    
    pub async fn update_note(&self, id: String, content: String) -> Result<Note, FocusOnError> {
        let mut note = self.get_note(id).await?;
        note.content = content.clone();
        note.tags = self.extract_tags(&content);
        note.links = self.extract_links(&content);
        note.updated_at = Utc::now();
        
        {
            let db = self.database.write().await;
            db.update_note(&note).await?;
        }
        
        Ok(note)
    }
    
    fn extract_tags(&self, content: &str) -> Vec<String> {
        // Extract #tags from markdown content
        let tag_regex = regex::Regex::new(r"#(\w+)").unwrap();
        tag_regex.captures_iter(content)
            .map(|cap| cap[1].to_string())
            .collect()
    }
    
    fn extract_links(&self, content: &str) -> Vec<NoteLink> {
        // Extract [[wiki-links]] from markdown content
        let link_regex = regex::Regex::new(r"\[\[([^\]]+)\]\]").unwrap();
        link_regex.captures_iter(content)
            .map(|cap| NoteLink {
                target: cap[1].to_string(),
                link_type: LinkType::WikiLink,
            })
            .collect()
    }
}
```

#### AI Manager

```rust
pub struct AIManager {
    llm_client: LLMClient,
    rag_engine: RAGEngine,
}

impl AIManager {
    pub async fn chat(&self, message: String, context: Vec<String>) -> Result<String, FocusOnError> {
        // Retrieve relevant context using RAG
        let relevant_docs = self.rag_engine.retrieve_context(&message, 5).await?;
        
        // Build chat request
        let chat_request = ChatRequest {
            model: "qwen3:4b".to_string(),
            messages: vec![
                ChatMessage {
                    role: "system".to_string(),
                    content: self.build_system_prompt(&relevant_docs),
                },
                ChatMessage {
                    role: "user".to_string(),
                    content: message,
                },
            ],
            stream: false,
            temperature: 0.7,
        };
        
        // Send to LLM
        let response = self.llm_client.chat_completion(chat_request).await?;
        
        Ok(response.choices[0].message.content.clone())
    }
    
    pub async fn generate_meeting_summary(&self, transcriptions: Vec<Transcription>) -> Result<MeetingSummary, FocusOnError> {
        let combined_text = transcriptions.iter()
            .map(|t| format!("{}: {}", t.speaker, t.text))
            .collect::<Vec<_>>()
            .join("\n");
        
        let prompt = format!(
            "Analyze this meeting transcript and provide:\n\
             1. Key topics discussed\n\
             2. Decisions made\n\
             3. Action items\n\
             4. Follow-up questions\n\n\
             Transcript:\n{}",
            combined_text
        );
        
        let summary_text = self.chat(prompt, vec![]).await?;
        
        Ok(MeetingSummary {
            key_topics: self.extract_topics(&summary_text),
            decisions: self.extract_decisions(&summary_text),
            action_items: self.extract_action_items(&summary_text),
            follow_ups: self.extract_follow_ups(&summary_text),
        })
    }
}
```

### 3. Swift Audio Plugin Design

#### Plugin Entry Point

```swift
import Tauri
import FluidAudio
import AVFoundation
import ScreenCaptureKit

@objc(AudioPlugin)
class AudioPlugin: NSObject, Plugin {
    private var audioManager: AudioManager?
    
    func initialize(with manager: PluginManager) {
        audioManager = AudioManager()
        
        manager.registerCommand("start_recording", handler: startRecording)
        manager.registerCommand("stop_recording", handler: stopRecording)
        manager.registerCommand("get_audio_devices", handler: getAudioDevices)
        manager.registerCommand("set_audio_device", handler: setAudioDevice)
    }
    
    @objc func startRecording(_ invoke: Invoke) {
        Task {
            do {
                let sessionId = try await audioManager?.startRecording()
                invoke.resolve(["sessionId": sessionId ?? ""])
            } catch {
                invoke.reject(error.localizedDescription)
            }
        }
    }
    
    @objc func stopRecording(_ invoke: Invoke) {
        Task {
            do {
                try await audioManager?.stopRecording()
                invoke.resolve()
            } catch {
                invoke.reject(error.localizedDescription)
            }
        }
    }
}
```

#### Audio Manager Implementation

```swift
class AudioManager {
    private let fluidAudio: FluidAudioEngine
    private let captureEngine: AudioCaptureEngine
    private var recordingSession: RecordingSession?
    
    init() {
        self.fluidAudio = FluidAudioEngine()
        self.captureEngine = AudioCaptureEngine()
    }
    
    func startRecording() async throws -> String {
        // Request permissions
        try await requestPermissions()
        
        // Initialize FluidAudio models
        try await fluidAudio.loadModels()
        
        // Start audio capture
        let session = try await captureEngine.startCapture()
        self.recordingSession = session
        
        // Start processing pipeline
        try await startProcessingPipeline(session: session)
        
        return session.id
    }
    
    private func startProcessingPipeline(session: RecordingSession) async throws {
        // Create processing pipeline
        let audioStream = captureEngine.audioStream
        
        // Process audio chunks
        for await audioChunk in audioStream {
            // Transcribe audio
            let transcription = try await fluidAudio.transcribe(audioChunk)
            
            // Identify speakers
            let speakers = try await fluidAudio.diarize(audioChunk)
            
            // Send to Rust backend
            try await sendTranscriptionToRust(transcription, speakers: speakers)
        }
    }
    
    private func sendTranscriptionToRust(_ transcription: TranscriptionResult, speakers: [SpeakerSegment]) async throws {
        let transcriptionData = TranscriptionChunk(
            text: transcription.text,
            confidence: transcription.confidence,
            timestamp: transcription.timestamp,
            speakers: speakers.map { SpeakerInfo(id: $0.speakerId, confidence: $0.confidence) }
        )
        
        // Send via Tauri event
        try await TauriEvent.emit("transcription_chunk", data: transcriptionData)
    }
}
```

#### FluidAudio Integration

```swift
import FluidAudio

class FluidAudioEngine {
    private var asrModel: ASRModel?
    private var diarizationModel: DiarizationModel?
    private var vadModel: VADModel?
    
    func loadModels() async throws {
        // Load quantized models for memory efficiency
        asrModel = try await ASRModel.load(
            .whisperTiny,
            quantization: .q4_0,
            device: .neuralEngine
        )
        
        diarizationModel = try await DiarizationModel.load(
            .pyannote,
            quantization: .q4_0,
            device: .neuralEngine
        )
        
        vadModel = try await VADModel.load(.silero)
    }
    
    func transcribe(_ audioChunk: AudioChunk) async throws -> TranscriptionResult {
        guard let model = asrModel else {
            throw AudioError.modelNotLoaded
        }
        
        // Check if audio contains speech
        let hasVoice = try await vadModel?.detectVoice(audioChunk) ?? true
        guard hasVoice else {
            return TranscriptionResult.empty
        }
        
        // Transcribe audio
        let result = try await model.transcribe(
            audioChunk,
            options: TranscriptionOptions(
                streaming: true,
                language: .english,
                temperature: 0.0
            )
        )
        
        return TranscriptionResult(
            text: result.text,
            confidence: result.confidence,
            timestamp: audioChunk.timestamp,
            language: result.language
        )
    }
    
    func diarize(_ audioChunk: AudioChunk) async throws -> [SpeakerSegment] {
        guard let model = diarizationModel else {
            throw AudioError.modelNotLoaded
        }
        
        let segments = try await model.diarize(
            audioChunk,
            options: DiarizationOptions(
                minSpeakers: 1,
                maxSpeakers: 10,
                threshold: 0.5
            )
        )
        
        return segments.map { segment in
            SpeakerSegment(
                speakerId: segment.speakerId,
                startTime: segment.startTime,
                endTime: segment.endTime,
                confidence: segment.confidence
            )
        }
    }
}
```

---

## Database Design

### Schema Definition

```sql
-- Core entities
CREATE TABLE meetings (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    start_time DATETIME NOT NULL,
    end_time DATETIME,
    summary TEXT,
    key_topics TEXT, -- JSON array
    decisions TEXT,  -- JSON array
    action_items TEXT, -- JSON array
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE transcriptions (
    id TEXT PRIMARY KEY,
    meeting_id TEXT NOT NULL REFERENCES meetings(id) ON DELETE CASCADE,
    speaker_id TEXT,
    speaker_name TEXT,
    text TEXT NOT NULL,
    confidence REAL,
    start_timestamp REAL NOT NULL,
    end_timestamp REAL NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE speakers (
    id TEXT PRIMARY KEY,
    meeting_id TEXT NOT NULL REFERENCES meetings(id) ON DELETE CASCADE,
    name TEXT,
    embedding BLOB, -- Speaker embedding for identification
    confidence REAL,
    first_appearance REAL, -- Timestamp of first appearance
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE notes (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    file_path TEXT UNIQUE,
    tags TEXT, -- JSON array
    metadata TEXT, -- JSON object (frontmatter)
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE tasks (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    status TEXT DEFAULT 'inbox' CHECK (status IN ('inbox', 'next', 'waiting', 'someday', 'done')),
    priority TEXT DEFAULT 'medium' CHECK (priority IN ('high', 'medium', 'low')),
    due_date DATETIME,
    defer_date DATETIME,
    project_id TEXT,
    tags TEXT, -- JSON array
    metadata TEXT, -- JSON object
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    completed_at DATETIME
);

CREATE TABLE projects (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    status TEXT DEFAULT 'active' CHECK (status IN ('active', 'on_hold', 'completed', 'cancelled')),
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Knowledge graph
CREATE TABLE note_links (
    id TEXT PRIMARY KEY,
    source_note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    target_note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    link_type TEXT DEFAULT 'reference' CHECK (link_type IN ('reference', 'backlink', 'mention')),
    context TEXT, -- Surrounding text where link appears
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(source_note_id, target_note_id, link_type)
);

-- Meeting-note relationships
CREATE TABLE meeting_notes (
    meeting_id TEXT NOT NULL REFERENCES meetings(id) ON DELETE CASCADE,
    note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    relationship_type TEXT DEFAULT 'generated' CHECK (relationship_type IN ('generated', 'referenced', 'attached')),
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (meeting_id, note_id)
);

-- Full-text search
CREATE VIRTUAL TABLE notes_fts USING fts5(
    title, content, tags,
    content='notes',
    content_rowid='rowid'
);

CREATE VIRTUAL TABLE transcriptions_fts USING fts5(
    text, speaker_name,
    content='transcriptions',
    content_rowid='rowid'
);

-- Indexes for performance
CREATE INDEX idx_meetings_start_time ON meetings(start_time);
CREATE INDEX idx_transcriptions_meeting_timestamp ON transcriptions(meeting_id, start_timestamp);
CREATE INDEX idx_transcriptions_speaker ON transcriptions(speaker_id);
CREATE INDEX idx_notes_updated ON notes(updated_at);
CREATE INDEX idx_notes_file_path ON notes(file_path);
CREATE INDEX idx_tasks_status ON tasks(status);
CREATE INDEX idx_tasks_due_date ON tasks(due_date);
CREATE INDEX idx_note_links_source ON note_links(source_note_id);
CREATE INDEX idx_note_links_target ON note_links(target_note_id);

-- Triggers for FTS updates
CREATE TRIGGER notes_fts_insert AFTER INSERT ON notes BEGIN
    INSERT INTO notes_fts(rowid, title, content, tags) 
    VALUES (new.rowid, new.title, new.content, new.tags);
END;

CREATE TRIGGER notes_fts_update AFTER UPDATE ON notes BEGIN
    UPDATE notes_fts SET title = new.title, content = new.content, tags = new.tags 
    WHERE rowid = new.rowid;
END;

CREATE TRIGGER notes_fts_delete AFTER DELETE ON notes BEGIN
    DELETE FROM notes_fts WHERE rowid = old.rowid;
END;

CREATE TRIGGER transcriptions_fts_insert AFTER INSERT ON transcriptions BEGIN
    INSERT INTO transcriptions_fts(rowid, text, speaker_name) 
    VALUES (new.rowid, new.text, new.speaker_name);
END;
```

### Data Access Layer

```rust
use rusqlite::{Connection, params, Result as SqlResult};
use r2d2::{Pool, PooledConnection};
use r2d2_sqlite::SqliteConnectionManager;

pub struct Database {
    pool: Pool<SqliteConnectionManager>,
}

impl Database {
    pub async fn new(database_path: &str) -> Result<Self, FocusOnError> {
        let manager = SqliteConnectionManager::file(database_path);
        let pool = Pool::new(manager)?;
        
        // Initialize schema
        let conn = pool.get()?;
        Self::initialize_schema(&conn)?;
        
        Ok(Self { pool })
    }
    
    pub async fn insert_meeting(&self, meeting: &Meeting) -> Result<(), FocusOnError> {
        let conn = self.pool.get()?;
        
        conn.execute(
            "INSERT INTO meetings (id, title, start_time) VALUES (?1, ?2, ?3)",
            params![meeting.id, meeting.title, meeting.start_time],
        )?;
        
        Ok(())
    }
    
    pub async fn insert_transcription(&self, transcription: &TranscriptionChunk) -> Result<(), FocusOnError> {
        let conn = self.pool.get()?;
        
        conn.execute(
            "INSERT INTO transcriptions (id, meeting_id, speaker_id, speaker_name, text, confidence, start_timestamp, end_timestamp) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                transcription.id,
                transcription.meeting_id,
                transcription.speaker_id,
                transcription.speaker_name,
                transcription.text,
                transcription.confidence,
                transcription.start_timestamp,
                transcription.end_timestamp
            ],
        )?;
        
        Ok(())
    }
    
    pub async fn search_notes(&self, query: &str, limit: usize) -> Result<Vec<Note>, FocusOnError> {
        let conn = self.pool.get()?;
        
        let mut stmt = conn.prepare(
            "SELECT n.id, n.title, n.content, n.file_path, n.tags, n.created_at, n.updated_at,
                    rank
             FROM notes n
             JOIN notes_fts fts ON n.rowid = fts.rowid
             WHERE notes_fts MATCH ?1
             ORDER BY rank
             LIMIT ?2"
        )?;
        
        let note_iter = stmt.query_map(params![query, limit], |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                content: row.get(2)?,
                file_path: row.get(3)?,
                tags: serde_json::from_str(row.get::<_, String>(4)?.as_str()).unwrap_or_default(),
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
                links: vec![], // Loaded separately if needed
            })
        })?;
        
        let mut notes = Vec::new();
        for note in note_iter {
            notes.push(note?);
        }
        
        Ok(notes)
    }
}
```

---

## API Specifications

### Tauri Commands

```rust
// Meeting Management
#[tauri::command]
async fn start_meeting(title: String, state: State<'_, CoreEngine>) -> Result<String, String> {
    let meeting_id = state.meeting_manager.start_meeting(title).await
        .map_err(|e| e.to_string())?;
    Ok(meeting_id)
}

#[tauri::command]
async fn stop_meeting(meeting_id: String, state: State<'_, CoreEngine>) -> Result<MeetingSummary, String> {
    let summary = state.meeting_manager.end_meeting(meeting_id).await
        .map_err(|e| e.to_string())?;
    Ok(summary)
}

#[tauri::command]
async fn get_meeting_transcription(meeting_id: String, state: State<'_, CoreEngine>) -> Result<Vec<Transcription>, String> {
    let transcriptions = state.meeting_manager.get_transcriptions(meeting_id).await
        .map_err(|e| e.to_string())?;
    Ok(transcriptions)
}

// Note Management
#[tauri::command]
async fn create_note(title: String, content: String, state: State<'_, CoreEngine>) -> Result<Note, String> {
    let note = state.note_manager.create_note(title, content).await
        .map_err(|e| e.to_string())?;
    Ok(note)
}

#[tauri::command]
async fn update_note(id: String, content: String, state: State<'_, CoreEngine>) -> Result<Note, String> {
    let note = state.note_manager.update_note(id, content).await
        .map_err(|e| e.to_string())?;
    Ok(note)
}

#[tauri::command]
async fn search_notes(query: String, limit: Option<usize>, state: State<'_, CoreEngine>) -> Result<Vec<Note>, String> {
    let results = state.search_engine.search_notes(&query, limit.unwrap_or(50)).await
        .map_err(|e| e.to_string())?;
    Ok(results)
}

// Task Management
#[tauri::command]
async fn create_task(title: String, description: Option<String>, state: State<'_, CoreEngine>) -> Result<Task, String> {
    let task = state.task_manager.create_task(title, description).await
        .map_err(|e| e.to_string())?;
    Ok(task)
}

#[tauri::command]
async fn update_task_status(id: String, status: String, state: State<'_, CoreEngine>) -> Result<Task, String> {
    let task = state.task_manager.update_status(id, status).await
        .map_err(|e| e.to_string())?;
    Ok(task)
}

#[tauri::command]
async fn get_tasks_by_perspective(perspective: String, state: State<'_, CoreEngine>) -> Result<Vec<Task>, String> {
    let tasks = state.task_manager.get_tasks_by_perspective(&perspective).await
        .map_err(|e| e.to_string())?;
    Ok(tasks)
}

// AI Assistant
#[tauri::command]
async fn chat_with_ai(message: String, context: Vec<String>, state: State<'_, CoreEngine>) -> Result<String, String> {
    let response = state.ai_manager.chat(message, context).await
        .map_err(|e| e.to_string())?;
    Ok(response)
}

#[tauri::command]
async fn generate_meeting_summary(meeting_id: String, state: State<'_, CoreEngine>) -> Result<MeetingSummary, String> {
    let summary = state.ai_manager.generate_meeting_summary_for_meeting(meeting_id).await
        .map_err(|e| e.to_string())?;
    Ok(summary)
}
```

### Tauri Events

```rust
// Real-time events emitted to frontend
pub enum TauriEvent {
    // Meeting events
    TranscriptionUpdate {
        meeting_id: String,
        transcription: TranscriptionChunk,
    },
    SpeakerIdentified {
        meeting_id: String,
        speaker: Speaker,
    },
    MeetingStarted {
        meeting_id: String,
    },
    MeetingEnded {
        meeting_id: String,
        summary: MeetingSummary,
    },
    
    // File system events
    NoteUpdated {
        note_id: String,
        note: Note,
    },
    NoteDeleted {
        note_id: String,
    },
    VaultSynced {
        sync_report: SyncReport,
    },
    
    // AI events
    AISuggestion {
        suggestion: AISuggestion,
    },
    ChatResponse {
        message: String,
        streaming: bool,
    },
    
    // System events
    PermissionRequired {
        permission_type: String,
        reason: String,
    },
    ErrorOccurred {
        error: String,
        recoverable: bool,
    },
}
```

---

## Security Design

### Data Encryption

```rust
use sqlcipher::Connection;
use aes_gcm::{Aes256Gcm, Key, Nonce};
use keyring::Entry;

pub struct SecurityManager {
    database_key: String,
    encryption_key: Aes256Gcm,
    keychain: Entry,
}

impl SecurityManager {
    pub fn new() -> Result<Self, SecurityError> {
        // Get or create database encryption key from macOS Keychain
        let keychain = Entry::new("FocusOn", "database_key")?;
        let database_key = match keychain.get_password() {
            Ok(key) => key,
            Err(_) => {
                let new_key = Self::generate_key();
                keychain.set_password(&new_key)?;
                new_key
            }
        };
        
        // Initialize AES encryption for audio files
        let encryption_key = Aes256Gcm::new(Key::from_slice(database_key.as_bytes()));
        
        Ok(Self {
            database_key,
            encryption_key,
            keychain,
        })
    }
    
    pub fn open_encrypted_database(&self, path: &str) -> Result<Connection, SecurityError> {
        let mut conn = Connection::open(path)?;
        conn.execute(&format!("PRAGMA key = '{}'", self.database_key), [])?;
        Ok(conn)
    }
    
    pub fn encrypt_audio_file(&self, data: &[u8]) -> Result<Vec<u8>, SecurityError> {
        let nonce = Nonce::from_slice(b"unique nonce"); // Use proper nonce generation
        let ciphertext = self.encryption_key.encrypt(nonce, data)
            .map_err(|_| SecurityError::EncryptionFailed)?;
        Ok(ciphertext)
    }
}
```

### Permission Management

```swift
class PermissionManager {
    enum Permission {
        case microphone
        case screenRecording
        case fileSystem(path: String)
    }
    
    func requestPermissions() async throws {
        // Request microphone permission first
        try await requestMicrophonePermission()
        
        // Then request screen recording permission
        try await requestScreenRecordingPermission()
    }
    
    private func requestMicrophonePermission() async throws {
        let status = AVCaptureDevice.authorizationStatus(for: .audio)
        
        switch status {
        case .authorized:
            return
        case .notDetermined:
            let granted = await AVCaptureDevice.requestAccess(for: .audio)
            if !granted {
                throw PermissionError.microphoneDenied
            }
        case .denied, .restricted:
            throw PermissionError.microphoneDenied
        @unknown default:
            throw PermissionError.unknown
        }
    }
    
    private func requestScreenRecordingPermission() async throws {
        let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: true)
        
        // Test if we can access screen content
        if content.applications.isEmpty {
            throw PermissionError.screenRecordingDenied
        }
    }
}
```

---

## Performance Optimization

### Memory Management

```rust
use std::sync::Arc;
use tokio::sync::Semaphore;

pub struct MemoryManager {
    // Limit concurrent audio processing
    audio_semaphore: Arc<Semaphore>,
    
    // LRU cache for search results
    search_cache: Arc<RwLock<LruCache<String, Vec<Note>>>>,
    
    // Circular buffer for audio data
    audio_buffer: Arc<RwLock<CircularBuffer<AudioChunk>>>,
}

impl MemoryManager {
    pub fn new() -> Self {
        Self {
            audio_semaphore: Arc::new(Semaphore::new(2)), // Max 2 concurrent audio operations
            search_cache: Arc::new(RwLock::new(LruCache::new(100))),
            audio_buffer: Arc::new(RwLock::new(CircularBuffer::new(1024))), // 1024 chunks max
        }
    }
    
    pub async fn process_audio_with_backpressure(&self, chunk: AudioChunk) -> Result<(), FocusOnError> {
        // Acquire semaphore to limit concurrent processing
        let _permit = self.audio_semaphore.acquire().await?;
        
        // Add to circular buffer (automatically evicts old data)
        {
            let mut buffer = self.audio_buffer.write().await;
            buffer.push(chunk.clone());
        }
        
        // Process audio chunk
        self.process_audio_chunk(chunk).await
    }
}
```

### Database Optimization

```rust
use r2d2::{Pool, PooledConnection};
use r2d2_sqlite::SqliteConnectionManager;

pub struct OptimizedDatabase {
    read_pool: Pool<SqliteConnectionManager>,
    write_pool: Pool<SqliteConnectionManager>,
}

impl OptimizedDatabase {
    pub fn new(database_path: &str) -> Result<Self, FocusOnError> {
        // Separate pools for read and write operations
        let read_manager = SqliteConnectionManager::file(database_path)
            .with_init(|c| {
                // Optimize for read operations
                c.execute_batch("
                    PRAGMA journal_mode = WAL;
                    PRAGMA synchronous = NORMAL;
                    PRAGMA cache_size = 10000;
                    PRAGMA temp_store = MEMORY;
                ")?;
                Ok(())
            });
        
        let write_manager = SqliteConnectionManager::file(database_path)
            .with_init(|c| {
                // Optimize for write operations
                c.execute_batch("
                    PRAGMA journal_mode = WAL;
                    PRAGMA synchronous = NORMAL;
                    PRAGMA cache_size = 10000;
                ")?;
                Ok(())
            });
        
        Ok(Self {
            read_pool: Pool::builder().max_size(10).build(read_manager)?,
            write_pool: Pool::builder().max_size(5).build(write_manager)?,
        })
    }
    
    pub async fn batch_insert_transcriptions(&self, transcriptions: Vec<TranscriptionChunk>) -> Result<(), FocusOnError> {
        let conn = self.write_pool.get()?;
        
        // Use transaction for batch insert
        let tx = conn.transaction()?;
        
        {
            let mut stmt = tx.prepare(
                "INSERT INTO transcriptions (id, meeting_id, speaker_id, text, confidence, start_timestamp, end_timestamp) 
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"
            )?;
            
            for transcription in transcriptions {
                stmt.execute(params![
                    transcription.id,
                    transcription.meeting_id,
                    transcription.speaker_id,
                    transcription.text,
                    transcription.confidence,
                    transcription.start_timestamp,
                    transcription.end_timestamp
                ])?;
            }
        }
        
        tx.commit()?;
        Ok(())
    }
}
```

---

## Testing Strategy

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    
    #[tokio::test]
    async fn test_meeting_lifecycle() {
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        
        let engine = CoreEngine::new(AppConfig {
            database_path: db_path.to_str().unwrap().to_string(),
            ..Default::default()
        }).await.unwrap();
        
        // Start meeting
        let meeting_id = engine.meeting_manager
            .start_meeting("Test Meeting".to_string())
            .await
            .unwrap();
        
        // Add transcription
        let transcription = TranscriptionChunk {
            id: "test-trans-1".to_string(),
            meeting_id: meeting_id.clone(),
            speaker_id: Some("speaker-1".to_string()),
            text: "Hello, this is a test".to_string(),
            confidence: 0.95,
            start_timestamp: 0.0,
            end_timestamp: 2.0,
        };
        
        engine.meeting_manager
            .process_transcription(transcription)
            .await
            .unwrap();
        
        // End meeting
        let summary = engine.meeting_manager
            .end_meeting(meeting_id.clone())
            .await
            .unwrap();
        
        assert!(!summary.key_topics.is_empty());
    }
    
    #[tokio::test]
    async fn test_note_search() {
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        
        let engine = CoreEngine::new(AppConfig {
            database_path: db_path.to_str().unwrap().to_string(),
            ..Default::default()
        }).await.unwrap();
        
        // Create test notes
        engine.note_manager
            .create_note("Test Note".to_string(), "This is a test note about Rust programming".to_string())
            .await
            .unwrap();
        
        // Search notes
        let results = engine.search_engine
            .search_notes("Rust programming", 10)
            .await
            .unwrap();
        
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Test Note");
    }
}
```

### Integration Tests

```swift
import XCTest
@testable import AudioPlugin

class AudioPluginIntegrationTests: XCTestCase {
    var audioManager: AudioManager!
    
    override func setUp() {
        super.setUp()
        audioManager = AudioManager()
    }
    
    func testAudioCaptureAndTranscription() async throws {
        // This test requires microphone permission
        guard await requestMicrophonePermission() else {
            throw XCTSkip("Microphone permission not granted")
        }
        
        // Start recording
        let sessionId = try await audioManager.startRecording()
        XCTAssertFalse(sessionId.isEmpty)
        
        // Wait for some audio processing
        try await Task.sleep(nanoseconds: 5_000_000_000) // 5 seconds
        
        // Stop recording
        try await audioManager.stopRecording()
        
        // Verify transcription was generated
        // (This would require mocking or actual audio input)
    }
    
    private func requestMicrophonePermission() async -> Bool {
        return await AVCaptureDevice.requestAccess(for: .audio)
    }
}
```

---

## Deployment Strategy

### Build Configuration

```toml
# Cargo.toml
[package]
name = "focuson"
version = "0.1.0"
edition = "2021"

[dependencies]
tauri = { version = "2.9", features = ["macos-private-api"] }
rusqlite = { version = "0.30", features = ["bundled", "sqlcipher"] }
tokio = { version = "1.0", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
reqwest = { version = "0.11", features = ["json", "stream"] }
notify = "6.0"
pulldown-cmark = "0.9"
r2d2 = "0.8"
r2d2_sqlite = "0.22"
uuid = { version = "1.0", features = ["v4"] }
chrono = { version = "0.4", features = ["serde"] }
regex = "1.0"
thiserror = "1.0"
anyhow = "1.0"

[build-dependencies]
tauri-build = { version = "2.1", features = [] }

[profile.release]
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

```json
// tauri.conf.json
{
  "build": {
    "removeUnusedCommands": true,
    "beforeDevCommand": "pnpm dev",
    "beforeBuildCommand": "pnpm build",
    "devPath": "http://localhost:1420",
    "distDir": "../dist"
  },
  "package": {
    "productName": "FocusOn",
    "version": "0.1.0"
  },
  "tauri": {
    "allowlist": {
      "all": false,
      "shell": {
        "all": false,
        "open": true
      },
      "fs": {
        "all": false,
        "readFile": true,
        "writeFile": true,
        "readDir": true,
        "createDir": true,
        "removeFile": true,
        "exists": true,
        "scope": ["$HOME/Documents/Obsidian/**"]
      }
    },
    "bundle": {
      "active": true,
      "targets": "all",
      "identifier": "com.focuson.app",
      "icon": [
        "icons/32x32.png",
        "icons/128x128.png",
        "icons/128x128@2x.png",
        "icons/icon.icns",
        "icons/icon.ico"
      ],
      "macOS": {
        "entitlements": "entitlements.plist",
        "signingIdentity": "Developer ID Application: Your Name (TEAM_ID)"
      }
    },
    "security": {
      "csp": null
    },
    "windows": [
      {
        "fullscreen": false,
        "resizable": true,
        "title": "FocusOn",
        "width": 1200,
        "height": 800,
        "minWidth": 800,
        "minHeight": 600
      }
    ]
  }
}
```

### macOS Entitlements

```xml
<!-- entitlements.plist -->
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>com.apple.security.microphone</key>
    <true/>
    <key>com.apple.security.device.camera</key>
    <true/>
    <key>com.apple.security.files.user-selected.read-write</key>
    <true/>
    <key>com.apple.security.network.client</key>
    <true/>
    <key>com.apple.security.cs.allow-jit</key>
    <true/>
    <key>com.apple.security.cs.allow-unsigned-executable-memory</key>
    <true/>
    <key>com.apple.security.cs.disable-library-validation</key>
    <true/>
</dict>
</plist>
```

---

## Risk Mitigation

### Technical Risks

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| Swift-Rust bridge complexity | Medium | High | Use Tauri plugin template, follow examples |
| Memory constraints (2GB limit) | Medium | High | Quantized models, circular buffers |
| Real-time performance issues | Low | Medium | FluidAudio optimization, async pipeline |
| macOS permission rejections | Medium | Medium | Clear explanations, graceful degradation |

### Implementation Risks

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| Learning curve too steep | Medium | High | Allocate 30% time for learning |
| Scope creep | High | Medium | Strict MVP definition, defer features |
| Third-party dependency issues | Low | Medium | Pin versions, have fallbacks |
| Performance targets not met | Low | High | Early prototyping, benchmarking |

---

## Success Criteria

### Phase 2 (Planning) Success
- [ ] Technical design approved by stakeholder
- [ ] Architecture validated for feasibility
- [ ] All component interfaces defined
- [ ] Database schema designed and validated
- [ ] Implementation plan created with realistic timeline
- [ ] Risk mitigation strategies defined

### Phase 3 (Implementation) Success
- [ ] Core infrastructure working (Tauri + SQLite)
- [ ] Audio capture and transcription functional
- [ ] Basic PKM features implemented
- [ ] AI integration working with local LLM
- [ ] Performance targets met (memory, latency)
- [ ] Security measures implemented

---

**Technical Design Status**: ✅ **READY FOR IMPLEMENTATION**

This technical design provides a comprehensive blueprint for implementing the FocusOn application, with detailed specifications for all major components and clear success criteria.