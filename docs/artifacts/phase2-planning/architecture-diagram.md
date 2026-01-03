# System Architecture - FocusOn

**Version**: 1.0  
**Date**: 2026-01-04  
**Status**: Draft

---

## High-Level Architecture

```mermaid
graph TB
    subgraph "Frontend Layer (TypeScript)"
        MW[Main Window<br/>PKM + Tasks + Notes]
        HUD[Floating HUD<br/>Meeting Overlay]
        UI[UI Components<br/>Search, Chat, Forms]
    end
    
    subgraph "Tauri IPC Layer"
        IPC[Tauri Events<br/>Commands & Events]
    end
    
    subgraph "Rust Backend (Tauri Core)"
        API[API Layer<br/>Commands & Handlers]
        BL[Business Logic<br/>PKM, Tasks, AI]
        DB[Database Layer<br/>SQLite + FTS5]
        FS[File System<br/>Obsidian Watcher]
        LLM[LLM Client<br/>HTTP to Local Server]
    end
    
    subgraph "Swift Audio Plugin"
        AUDIO[Audio Manager<br/>FluidAudio Integration]
        CAP[Audio Capture<br/>ScreenCaptureKit + AVFoundation]
        ASR[Speech Recognition<br/>Real-time Transcription]
        DIAR[Speaker Diarization<br/>Who Said What]
    end
    
    subgraph "External Systems"
        OBS[Obsidian Vault<br/>Markdown Files]
        LMS[LM Studio<br/>Local LLM Server]
        OLL[Ollama<br/>Backup LLM Server]
        SYS[macOS System<br/>Audio + Permissions]
    end
    
    MW --> IPC
    HUD --> IPC
    UI --> IPC
    
    IPC --> API
    API --> BL
    BL --> DB
    BL --> FS
    BL --> LLM
    BL --> AUDIO
    
    AUDIO --> CAP
    AUDIO --> ASR
    AUDIO --> DIAR
    
    FS --> OBS
    LLM --> LMS
    LLM --> OLL
    CAP --> SYS
    
    classDef frontend fill:#e1f5fe
    classDef backend fill:#f3e5f5
    classDef swift fill:#fff3e0
    classDef external fill:#e8f5e8
    
    class MW,HUD,UI frontend
    class API,BL,DB,FS,LLM backend
    class AUDIO,CAP,ASR,DIAR swift
    class OBS,LMS,OLL,SYS external
```

---

## Component Architecture

### 1. Frontend Layer (TypeScript)

#### Main Window
```typescript
interface MainWindow {
  // Personal Knowledge Management
  notes: NoteManager;
  search: SearchInterface;
  knowledgeGraph: GraphVisualization;
  
  // Task Management
  tasks: TaskManager;
  perspectives: PerspectiveManager;
  quickCapture: QuickCaptureWidget;
  
  // AI Assistant
  chat: ChatInterface;
  aiSuggestions: SuggestionPanel;
}
```

#### Floating HUD
```typescript
interface FloatingHUD {
  // Meeting State
  transcription: TranscriptionDisplay;
  speakers: SpeakerList;
  status: MeetingStatus;
  
  // Controls
  recording: RecordingControls;
  suggestions: AISuggestions;
  quickActions: ActionButtons;
  
  // Layout
  mode: 'compact' | 'expanded';
  position: WindowPosition;
  autoHide: boolean;
}
```

### 2. Rust Backend (Tauri Core)

#### API Layer
```rust
// Tauri Commands
#[tauri::command]
async fn start_meeting_recording() -> Result<MeetingId, String>;

#[tauri::command]
async fn search_notes(query: String) -> Result<Vec<Note>, String>;

#[tauri::command]
async fn create_task(task: TaskInput) -> Result<Task, String>;

#[tauri::command]
async fn chat_with_ai(message: String, context: Vec<String>) -> Result<String, String>;
```

#### Business Logic
```rust
pub struct CoreEngine {
    pub meeting_manager: MeetingManager,
    pub note_manager: NoteManager,
    pub task_manager: TaskManager,
    pub ai_manager: AIManager,
    pub search_engine: SearchEngine,
}

impl CoreEngine {
    pub async fn process_transcription(&self, audio_chunk: AudioChunk) -> Result<Transcription>;
    pub async fn generate_meeting_summary(&self, meeting_id: MeetingId) -> Result<Summary>;
    pub async fn sync_obsidian_vault(&self) -> Result<SyncStatus>;
}
```

#### Database Schema
```sql
-- Core entities
CREATE TABLE meetings (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    start_time DATETIME NOT NULL,
    end_time DATETIME,
    summary TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE transcriptions (
    id TEXT PRIMARY KEY,
    meeting_id TEXT REFERENCES meetings(id),
    speaker_id TEXT,
    text TEXT NOT NULL,
    timestamp REAL NOT NULL,
    confidence REAL
);

CREATE TABLE notes (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    file_path TEXT UNIQUE,
    tags TEXT, -- JSON array
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE tasks (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    status TEXT DEFAULT 'inbox',
    priority INTEGER DEFAULT 0,
    due_date DATETIME,
    defer_date DATETIME,
    project_id TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Full-text search
CREATE VIRTUAL TABLE notes_fts USING fts5(
    title, content, tags,
    content='notes',
    content_rowid='rowid'
);

-- Knowledge graph
CREATE TABLE note_links (
    source_note_id TEXT REFERENCES notes(id),
    target_note_id TEXT REFERENCES notes(id),
    link_type TEXT DEFAULT 'reference',
    PRIMARY KEY (source_note_id, target_note_id)
);
```

### 3. Swift Audio Plugin

#### Plugin Structure
```swift
// Tauri Plugin Entry Point
@objc class AudioPlugin: NSObject, Plugin {
    func initialize(with manager: PluginManager) {
        manager.registerCommand("start_recording", handler: startRecording)
        manager.registerCommand("stop_recording", handler: stopRecording)
        manager.registerCommand("get_transcription", handler: getTranscription)
    }
}

// Audio Manager
class AudioManager {
    private let fluidAudio: FluidAudioEngine
    private let captureEngine: AudioCaptureEngine
    private let transcriptionStream: TranscriptionStream
    
    func startMeetingRecording() async throws -> RecordingSession
    func processAudioChunk(_ chunk: AudioChunk) async -> TranscriptionResult
    func identifySpeakers(_ audio: AudioData) async -> [Speaker]
}
```

#### FluidAudio Integration
```swift
import FluidAudio

class FluidAudioEngine {
    private var asrModel: ASRModel?
    private var diarizationModel: DiarizationModel?
    
    func initialize() async throws {
        // Load quantized models for memory efficiency
        asrModel = try await ASRModel.load(.whisperTiny, quantization: .q4_0)
        diarizationModel = try await DiarizationModel.load(.pyannote, quantization: .q4_0)
    }
    
    func transcribe(audio: AudioBuffer) async -> TranscriptionResult {
        guard let model = asrModel else { throw AudioError.modelNotLoaded }
        return try await model.transcribe(audio, streaming: true)
    }
    
    func diarize(audio: AudioBuffer) async -> [SpeakerSegment] {
        guard let model = diarizationModel else { throw AudioError.modelNotLoaded }
        return try await model.diarize(audio)
    }
}
```

---

## Data Flow Architecture

### Meeting Recording Flow

```mermaid
sequenceDiagram
    participant UI as Frontend UI
    participant API as Rust API
    participant Swift as Swift Plugin
    participant FA as FluidAudio
    participant DB as SQLite
    
    UI->>API: start_meeting_recording()
    API->>Swift: initialize_audio_capture()
    Swift->>FA: load_models()
    FA-->>Swift: models_ready
    Swift->>API: audio_system_ready
    API-->>UI: recording_started
    
    loop Real-time Processing
        Swift->>FA: process_audio_chunk()
        FA-->>Swift: transcription_result
        Swift->>API: transcription_event
        API->>DB: store_transcription()
        API->>UI: transcription_update
    end
    
    UI->>API: stop_recording()
    API->>Swift: finalize_recording()
    API->>API: generate_summary()
    API->>DB: store_meeting_summary()
    API-->>UI: meeting_complete
```

### Note Search Flow

```mermaid
sequenceDiagram
    participant UI as Search UI
    participant API as Rust API
    participant FTS as SQLite FTS5
    participant FS as File System
    participant OBS as Obsidian
    
    UI->>API: search_notes(query)
    API->>FTS: SELECT * FROM notes_fts WHERE notes_fts MATCH ?
    FTS-->>API: matching_note_ids
    API->>API: rank_results()
    API->>FS: check_file_modifications()
    FS->>OBS: stat_files()
    OBS-->>FS: file_stats
    FS-->>API: sync_status
    API-->>UI: search_results
```

### AI Chat Flow

```mermaid
sequenceDiagram
    participant UI as Chat UI
    participant API as Rust API
    participant RAG as RAG Engine
    participant LLM as LM Studio
    participant DB as SQLite
    
    UI->>API: chat_message(text, context)
    API->>RAG: retrieve_relevant_context(text)
    RAG->>DB: search_notes_and_meetings()
    DB-->>RAG: relevant_documents
    RAG-->>API: context_documents
    API->>LLM: POST /v1/chat/completions
    LLM-->>API: streaming_response
    API-->>UI: stream_ai_response
```

---

## Security Architecture

### Data Protection Layers

```mermaid
graph TB
    subgraph "Application Layer"
        APP[FocusOn App<br/>Code Signed + Notarized]
    end
    
    subgraph "Data Encryption"
        DB[SQLCipher Database<br/>AES-256 Encryption]
        FILES[Encrypted Audio Files<br/>AES-256 + Key Derivation]
        KEYS[macOS Keychain<br/>API Keys + Secrets]
    end
    
    subgraph "System Permissions"
        MIC[Microphone Access<br/>Scoped to App]
        SCREEN[Screen Recording<br/>Selective Capture]
        FS_PERM[File System Access<br/>Obsidian Vault Only]
    end
    
    subgraph "Network Security"
        LOCAL[Local-Only LLM<br/>No Cloud Communication]
        TLS[TLS 1.3<br/>Local API Calls]
    end
    
    APP --> DB
    APP --> FILES
    APP --> KEYS
    APP --> MIC
    APP --> SCREEN
    APP --> FS_PERM
    APP --> LOCAL
    LOCAL --> TLS
    
    classDef security fill:#ffebee
    class DB,FILES,KEYS,MIC,SCREEN,FS_PERM,LOCAL,TLS security
```

### Permission Flow

```mermaid
stateDiagram-v2
    [*] --> AppLaunch
    AppLaunch --> RequestMicrophone: First Run
    RequestMicrophone --> MicrophoneGranted: User Allows
    RequestMicrophone --> MicrophoneDeclined: User Denies
    
    MicrophoneGranted --> RequestScreenRecording: Meeting Start
    RequestScreenRecording --> FullyAuthorized: User Allows
    RequestScreenRecording --> PartialAccess: User Denies
    
    MicrophoneDeclined --> GracefulDegradation: Show Instructions
    PartialAccess --> MicrophoneOnly: Microphone Recording Only
    
    FullyAuthorized --> [*]
    MicrophoneOnly --> [*]
    GracefulDegradation --> [*]
```

---

## Performance Architecture

### Memory Management

```mermaid
graph TB
    subgraph "Memory Budget (2GB Total)"
        MODEL[LLM Model<br/>1.2GB<br/>Qwen3 4B Q4_0]
        APP[Application<br/>400MB<br/>Rust + UI]
        AUDIO[Audio Buffers<br/>200MB<br/>Circular Buffers]
        CACHE[Cache<br/>200MB<br/>Search + Files]
    end
    
    subgraph "Memory Optimization"
        QUANT[Model Quantization<br/>Q4_0 Format]
        CIRC[Circular Audio Buffers<br/>Fixed Size]
        LRU[LRU Cache<br/>Evict Old Data]
        POOL[Connection Pooling<br/>Reuse DB Connections]
    end
    
    MODEL --> QUANT
    AUDIO --> CIRC
    CACHE --> LRU
    APP --> POOL
    
    classDef memory fill:#e3f2fd
    class MODEL,APP,AUDIO,CACHE memory
    classDef optimization fill:#f1f8e9
    class QUANT,CIRC,LRU,POOL optimization
```

### Async Processing Pipeline

```mermaid
graph LR
    subgraph "Audio Pipeline"
        CAP[Audio Capture<br/>Real-time]
        BUF[Buffer Queue<br/>Non-blocking]
        ASR[ASR Processing<br/>Async]
        DIAR[Diarization<br/>Async]
    end
    
    subgraph "Data Pipeline"
        TRANS[Transcription<br/>Processing]
        DB_WRITE[Database Write<br/>Async]
        UI_UPDATE[UI Update<br/>Event Stream]
    end
    
    CAP --> BUF
    BUF --> ASR
    BUF --> DIAR
    ASR --> TRANS
    DIAR --> TRANS
    TRANS --> DB_WRITE
    TRANS --> UI_UPDATE
    
    classDef realtime fill:#ffecb3
    classDef async fill:#e8f5e8
    
    class CAP realtime
    class BUF,ASR,DIAR,TRANS,DB_WRITE,UI_UPDATE async
```

---

## Deployment Architecture

### Development Environment

```mermaid
graph TB
    subgraph "Development Machine"
        XCODE[Xcode<br/>Swift Compilation]
        RUST[Rust Toolchain<br/>cargo, rustc]
        NODE[Node.js + pnpm<br/>Frontend Build]
        TAURI[Tauri CLI<br/>App Bundling]
    end
    
    subgraph "Local Services"
        LMS[LM Studio<br/>Development LLM]
        OBS[Obsidian<br/>Test Vault]
    end
    
    subgraph "Build Output"
        APP[FocusOn.app<br/>macOS Bundle]
        DMG[FocusOn.dmg<br/>Installer]
    end
    
    XCODE --> APP
    RUST --> APP
    NODE --> APP
    TAURI --> APP
    APP --> DMG
    
    classDef dev fill:#e1f5fe
    classDef service fill:#f3e5f5
    classDef output fill:#e8f5e8
    
    class XCODE,RUST,NODE,TAURI dev
    class LMS,OBS service
    class APP,DMG output
```

### Production Distribution

```mermaid
graph TB
    subgraph "Code Signing"
        DEV_ID[Developer ID Certificate<br/>Apple Developer Account]
        NOTARY[Notarization<br/>Apple Notary Service]
    end
    
    subgraph "Distribution"
        GITHUB[GitHub Releases<br/>Direct Download]
        HOMEBREW[Homebrew Cask<br/>Package Manager]
    end
    
    subgraph "User Installation"
        DOWNLOAD[Download DMG<br/>User Action]
        INSTALL[Install App<br/>Drag to Applications]
        SETUP[First Run Setup<br/>Permissions + LLM]
    end
    
    DEV_ID --> NOTARY
    NOTARY --> GITHUB
    NOTARY --> HOMEBREW
    GITHUB --> DOWNLOAD
    HOMEBREW --> DOWNLOAD
    DOWNLOAD --> INSTALL
    INSTALL --> SETUP
    
    classDef signing fill:#ffebee
    classDef distribution fill:#e8f5e8
    classDef user fill:#fff3e0
    
    class DEV_ID,NOTARY signing
    class GITHUB,HOMEBREW distribution
    class DOWNLOAD,INSTALL,SETUP user
```

---

## Integration Points

### Obsidian Integration

```rust
pub struct ObsidianWatcher {
    watcher: RecommendedWatcher,
    vault_path: PathBuf,
    debouncer: Debouncer,
}

impl ObsidianWatcher {
    pub async fn sync_vault(&self) -> Result<SyncReport> {
        // 1. Scan for new/modified files
        let changes = self.detect_changes().await?;
        
        // 2. Parse markdown files
        for file in changes.modified {
            let content = self.parse_markdown(&file).await?;
            self.update_database(content).await?;
        }
        
        // 3. Update search index
        self.rebuild_search_index().await?;
        
        Ok(SyncReport { files_synced: changes.len() })
    }
}
```

### LLM Integration

```rust
pub struct LLMClient {
    client: reqwest::Client,
    base_url: String, // http://localhost:1234 (LM Studio) or http://localhost:11434 (Ollama)
}

impl LLMClient {
    pub async fn chat_completion(&self, request: ChatRequest) -> Result<ChatResponse> {
        let response = self.client
            .post(&format!("{}/v1/chat/completions", self.base_url))
            .json(&request)
            .send()
            .await?;
            
        Ok(response.json().await?)
    }
    
    pub async fn stream_completion(&self, request: ChatRequest) -> Result<impl Stream<Item = String>> {
        // Server-Sent Events streaming
        let response = self.client
            .post(&format!("{}/v1/chat/completions", self.base_url))
            .json(&ChatRequest { stream: true, ..request })
            .send()
            .await?;
            
        Ok(response.bytes_stream().map(|chunk| parse_sse_chunk(chunk)))
    }
}
```

---

## Error Handling & Recovery

### Error Propagation

```rust
#[derive(Debug, thiserror::Error)]
pub enum FocusOnError {
    #[error("Audio capture failed: {0}")]
    AudioCapture(#[from] AudioError),
    
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
    
    #[error("LLM communication failed: {0}")]
    LLM(#[from] reqwest::Error),
    
    #[error("File system error: {0}")]
    FileSystem(#[from] std::io::Error),
}

// Graceful degradation
impl FocusOnError {
    pub fn is_recoverable(&self) -> bool {
        match self {
            FocusOnError::AudioCapture(_) => false, // Need user intervention
            FocusOnError::Database(_) => false,     // Critical failure
            FocusOnError::LLM(_) => true,          // Can retry or fallback
            FocusOnError::FileSystem(_) => true,   // Can retry
        }
    }
}
```

---

## Architecture Validation

### Design Principles Compliance

✅ **KISS (Keep It Simple)**
- Clear separation of concerns
- Well-defined component boundaries
- Minimal custom abstractions

✅ **DRY (Don't Repeat Yourself)**
- Shared data models across layers
- Reusable UI components
- Common error handling patterns

✅ **SOLID Principles**
- Single Responsibility: Each component has one purpose
- Open/Closed: Plugin architecture for extensions
- Liskov Substitution: Interface-based design
- Interface Segregation: Focused APIs
- Dependency Inversion: Dependency injection patterns

### Scalability Considerations

- **Horizontal**: Plugin architecture allows feature additions
- **Vertical**: Async processing handles increased load
- **Data**: SQLite FTS5 scales to 100K+ notes efficiently
- **Memory**: Quantized models and circular buffers manage memory

---

## Next Steps

1. **Validate Architecture** with team and stakeholders
2. **Create detailed API specifications** for each component
3. **Design database schema** with proper indexes
4. **Plan Swift-Rust bridge** implementation
5. **Create implementation tasks** with dependencies

---

**Architecture Status**: ✅ **READY FOR REVIEW**

The architecture provides a solid foundation for the FocusOn application, balancing complexity with maintainability while meeting all functional requirements.