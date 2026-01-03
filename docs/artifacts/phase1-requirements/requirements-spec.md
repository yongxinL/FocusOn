# FocusOn - Requirements Specification

**Version**: 1.0 (DRAFT)  
**Date**: 2026-01-04  
**Project**: FocusOn - AI-Powered Meeting Intelligence & Personal Knowledge Management  
**Target Platform**: macOS 15+ (Apple Silicon only)  
**Development Model**: Solo, Part-time (5 hrs/week)

---

## Document Control

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0 | 2026-01-04 | Requirements Analyst | Initial draft |

---

## Table of Contents

1. [Executive Summary](#executive-summary)
2. [Project Vision](#project-vision)
3. [Functional Requirements](#functional-requirements)
4. [Non-Functional Requirements](#non-functional-requirements)
5. [Technical Constraints](#technical-constraints)
6. [Dependencies](#dependencies)
7. [Assumptions](#assumptions)
8. [Out of Scope](#out-of-scope)

---

## Executive Summary

**FocusOn** is a macOS-native application that combines intelligent meeting assistance with personal knowledge management. It captures, transcribes, and analyzes meetings in real-time while maintaining a structured knowledge base integrated with Obsidian.

**Key Differentiators**:
- **Real-time meeting intelligence** with speaker diarization
- **Local-first AI** (privacy-focused, no cloud required)
- **Obsidian integration** (seamless PKM workflow)
- **Floating meeting HUD** (contextual assistance during calls)
- **Advanced task management** (OmniFocus-inspired)

**Target User**: Knowledge workers, consultants, researchers who attend frequent meetings and need sophisticated note-taking and task management.

---

## Project Vision

### One-Line Requirement (North Star)

**"Knowledge workers need intelligent meeting assistance with integrated task management to capture insights and maintain productivity without manual note-taking."**

### Problem Statement

Current meeting tools require users to:
- Manually take notes during meetings (distracts from conversation)
- Transcribe action items after meetings (time-consuming)
- Context-switch between meeting notes and task management
- Search through scattered notes to find information
- Rely on cloud services (privacy concerns)

### Solution

FocusOn provides:
- **Automatic transcription** with speaker identification
- **AI-powered summaries** and action item extraction
- **Unified workspace** for meetings, tasks, and knowledge
- **Local processing** for privacy and offline capability
- **Obsidian integration** for existing workflows

---

## Functional Requirements

### FR-1: Meeting Intelligence

#### FR-1.1: Audio Capture
**Priority**: High  
**Complexity**: High

**Description**: Capture system-wide audio (all applications) and microphone input simultaneously during meetings.

**Acceptance Criteria**:
- [ ] System can capture audio from any application (Zoom, Teams, Meet, etc.)
- [ ] Microphone audio captured separately for speaker identification
- [ ] Audio quality: 16kHz mono minimum, 44.1kHz stereo preferred
- [ ] User can start/stop recording via UI or keyboard shortcut
- [ ] Recording indicator visible when active
- [ ] Audio saved to encrypted file (optional encryption)
- [ ] macOS permissions (microphone, screen recording) properly requested

**Technical Notes**:
- Use macOS ScreenCaptureKit API for system audio
- Use AVFoundation for microphone input
- Requires Swift implementation (Tauri plugin)
- Reference: VoiceInk, hyprnote implementations

---

#### FR-1.2: Real-Time Transcription
**Priority**: High  
**Complexity**: Medium

**Description**: Transcribe audio to text in real-time with low latency (<2 seconds).

**Acceptance Criteria**:
- [ ] Transcription appears within 2 seconds of speech
- [ ] Supports streaming (incremental updates)
- [ ] Displays "volatile" (unconfirmed) and "confirmed" text states
- [ ] Accuracy: >90% for clear English speech
- [ ] Handles multiple speakers
- [ ] Works completely offline (no internet required)
- [ ] Confidence scores displayed for each segment

**Technical Notes**:
- Use FluidAudio StreamingAsrManager
- Model: Parakeet-TDT or similar (via FluidAudio)
- Swift implementation with Rust bridge
- Stream transcription events to frontend via Tauri events

---

#### FR-1.3: Speaker Diarization
**Priority**: High  
**Complexity**: Medium

**Description**: Identify and label different speakers in the conversation.

**Acceptance Criteria**:
- [ ] Automatically detects speaker changes
- [ ] Labels speakers (Speaker 1, Speaker 2, etc.)
- [ ] User can rename speakers (e.g., "John", "Sarah")
- [ ] Speaker labels persist across meetings
- [ ] Diarization Error Rate (DER) <20%
- [ ] Works in real-time (not just post-processing)
- [ ] Handles 2-10 speakers effectively

**Technical Notes**:
- Use FluidAudio DiarizerManager
- 5-second audio chunks with 3-second skip (FluidAudio recommendation)
- Store speaker embeddings for future recognition
- SQLite table: speakers (id, name, embedding_vector)

---

#### FR-1.4: Meeting Summaries
**Priority**: High  
**Complexity**: Medium

**Description**: Generate structured meeting summaries using local LLM.

**Acceptance Criteria**:
- [ ] Summary generated automatically after meeting ends
- [ ] Includes: key topics, decisions, action items, participants
- [ ] Formatted in markdown
- [ ] User can regenerate or edit summary
- [ ] Summary saved to database and Obsidian vault
- [ ] Generation time: <30 seconds for 1-hour meeting
- [ ] Uses local LLM (no cloud API calls)

**Technical Notes**:
- Use LM Studio or Ollama API
- Model: Qwen3 4B or Qwen3 VL 8B
- Prompt engineering for structured output
- Template: "Summarize this meeting transcript: [transcript]"
- Store in SQLite: meeting_summaries table

---

#### FR-1.5: Action Item Detection
**Priority**: Medium  
**Complexity**: Medium

**Description**: Automatically detect and extract action items from meeting transcripts.

**Acceptance Criteria**:
- [ ] Detects commitment phrases ("I will...", "Let's...", "We need to...")
- [ ] Extracts: action description, assignee (if mentioned), deadline (if mentioned)
- [ ] Creates tasks in task management system
- [ ] User can confirm/edit/delete detected action items
- [ ] Highlights action items in transcript
- [ ] Confidence score for each detected item

**Technical Notes**:
- Use LLM with structured output (JSON)
- Prompt: "Extract action items from: [transcript]"
- Parse JSON response into task objects
- Store in tasks table with meeting_id reference

---

#### FR-1.6: Floating Meeting HUD
**Priority**: Medium  
**Complexity**: High

**Description**: Display a floating, always-on-top window during meetings with real-time transcription and AI suggestions.

**Acceptance Criteria**:
- [ ] Window floats above all other applications
- [ ] Transparent/semi-transparent background
- [ ] Resizable and draggable
- [ ] Shows real-time transcription feed
- [ ] Displays AI suggestions (battlecards, relevant notes)
- [ ] Quick action buttons (create task, save note)
- [ ] Minimal UI (doesn't obstruct meeting view)
- [ ] Can be hidden/shown with keyboard shortcut
- [ ] Persists window position across sessions

**Technical Notes**:
- Tauri WebviewWindow with custom window level
- macOS: NSWindow.level = .floating
- Use Tauri multi-window API
- Transparent titlebar style
- IPC events for real-time updates

---

### FR-2: Personal Knowledge Management (PKM)

#### FR-2.1: Note Management
**Priority**: High  
**Complexity**: Low

**Description**: Create, edit, search, and organize notes in markdown format.

**Acceptance Criteria**:
- [ ] Create new notes with title and content
- [ ] Edit notes with markdown editor
- [ ] Delete notes (with confirmation)
- [ ] Full-text search across all notes
- [ ] Tag notes with multiple tags
- [ ] Link notes together (wiki-style [[links]])
- [ ] Preview markdown rendering
- [ ] Auto-save (no manual save required)

**Technical Notes**:
- Store notes in SQLite: notes table (id, title, content, created_at, updated_at)
- Use pulldown-cmark for markdown parsing
- Full-text search: SQLite FTS5 extension
- Tags: many-to-many relationship (notes_tags table)

---

#### FR-2.2: Obsidian Vault Integration
**Priority**: High  
**Complexity**: Medium

**Description**: Read and write directly to Obsidian vault, with bidirectional sync.

**Acceptance Criteria**:
- [ ] User can select Obsidian vault directory
- [ ] FocusOn reads existing Obsidian notes on startup
- [ ] New notes created in FocusOn appear in Obsidian
- [ ] Changes in Obsidian reflected in FocusOn (file watching)
- [ ] Supports Obsidian frontmatter (YAML)
- [ ] Preserves Obsidian links [[note]] and tags #tag
- [ ] Handles file renames and deletions
- [ ] Conflict resolution (if both apps edit same file)

**Technical Notes**:
- Use notify-rs for file system watching
- Parse frontmatter with pulldown-cmark-frontmatter
- Store vault path in config: ~/.focuson/config.json
- Index notes on startup: scan vault directory
- Watch for changes: FSEvents (macOS)
- Sync strategy: last-write-wins (simple conflict resolution)

---

#### FR-2.3: Knowledge Graph
**Priority**: Medium  
**Complexity**: Medium

**Description**: Visualize relationships between notes, meetings, and tasks.

**Acceptance Criteria**:
- [ ] Graph view showing connected notes
- [ ] Nodes: notes, meetings, tasks
- [ ] Edges: links, references, tags
- [ ] Interactive (click node to open)
- [ ] Filter by type (notes only, meetings only, etc.)
- [ ] Search within graph
- [ ] Zoom and pan
- [ ] Highlight connected nodes on hover

**Technical Notes**:
- SQLite recursive CTEs for graph queries
- Schema: links table (source_id, target_id, link_type)
- Frontend: D3.js or Cytoscape.js for visualization
- Query: `WITH RECURSIVE ...` for connected components

---

#### FR-2.4: Search & Discovery
**Priority**: High  
**Complexity**: Medium

**Description**: Powerful search across all content (notes, meetings, tasks).

**Acceptance Criteria**:
- [ ] Full-text search with ranking
- [ ] Filter by type (note, meeting, task)
- [ ] Filter by date range
- [ ] Filter by tags
- [ ] Search within meeting transcripts
- [ ] Fuzzy matching (typo tolerance)
- [ ] Search results show context (snippet)
- [ ] Keyboard-driven (quick search shortcut)

**Technical Notes**:
- SQLite FTS5 for full-text search
- Ranking: BM25 algorithm (FTS5 default)
- Virtual table: search_index
- Trigger: auto-update index on content changes
- Frontend: Instant search (debounced, <100ms)

---

### FR-3: AI Assistant

#### FR-3.1: Local LLM Integration
**Priority**: High  
**Complexity**: Medium

**Description**: Integrate with local LLM server (LM Studio or Ollama) for AI features.

**Acceptance Criteria**:
- [ ] Connect to LM Studio (port 1234) or Ollama (port 11434)
- [ ] Auto-detect which server is running
- [ ] Support streaming responses
- [ ] Display thinking process (for reasoning models)
- [ ] Handle connection errors gracefully
- [ ] Allow user to select model (Qwen3 4B, Qwen3 VL 8B, etc.)
- [ ] Show token usage and generation speed

**Technical Notes**:
- OpenAI-compatible API (both LM Studio and Ollama)
- HTTP client: reqwest (Rust)
- Streaming: Server-Sent Events (SSE)
- Config: ~/.focuson/config.json (server_url, model_name)
- Fallback: if no server detected, show setup instructions

---

#### FR-3.2: Contextual AI Chat
**Priority**: High  
**Complexity**: Medium

**Description**: Chat with AI assistant that has context of current note, meeting, or task.

**Acceptance Criteria**:
- [ ] Chat interface (sidebar or modal)
- [ ] AI has access to current document context
- [ ] Can query past meetings ("What did we decide about X?")
- [ ] Can query notes ("Find notes about Y")
- [ ] Can create tasks ("Remind me to...")
- [ ] Streaming responses (token-by-token)
- [ ] Chat history persisted per session
- [ ] Clear context button

**Technical Notes**:
- Context injection: include current document in system prompt
- RAG (Retrieval-Augmented Generation): search relevant notes before answering
- SQLite: chat_history table (session_id, role, content, timestamp)
- Max context: 8K tokens (for Qwen3 4B)

---

#### FR-3.3: AI Suggestions (Battlecards)
**Priority**: Low  
**Complexity**: High

**Description**: During meetings, AI suggests relevant information from knowledge base.

**Acceptance Criteria**:
- [ ] Analyzes real-time transcript
- [ ] Searches knowledge base for relevant notes
- [ ] Displays suggestions in floating HUD
- [ ] Suggestions update as conversation progresses
- [ ] User can click suggestion to view full note
- [ ] Confidence score for each suggestion
- [ ] Can be disabled (privacy mode)

**Technical Notes**:
- Trigger: every 30 seconds or on topic change
- Semantic search: embed transcript chunk, search similar notes
- Embedding model: sentence-transformers (via Ollama)
- Display: card UI in floating HUD
- **Defer to Phase 2** if time-constrained (complex feature)

---

### FR-4: Task Management (Simplified OmniFocus)

#### FR-4.1: Task Hierarchy
**Priority**: Medium  
**Complexity**: Medium

**Description**: Organize tasks in projects with hierarchy (Project → Action Group → Task → Subtask).

**Acceptance Criteria**:
- [ ] Create projects with name and description
- [ ] Create action groups within projects
- [ ] Create tasks within action groups or projects
- [ ] Create subtasks within tasks
- [ ] Drag-and-drop to reorganize
- [ ] Indent/outdent to change hierarchy
- [ ] Collapse/expand groups
- [ ] Archive completed projects

**Technical Notes**:
- SQLite: tasks table with parent_id (self-referencing)
- Tree structure: adjacency list model
- Queries: recursive CTEs for subtree
- UI: Nested list component (TypeScript)

---

#### FR-4.2: Task Attributes
**Priority**: Medium  
**Complexity**: Low

**Description**: Tasks have rich metadata (due date, defer date, tags, priority, etc.).

**Acceptance Criteria**:
- [ ] Due date (when task must be finished)
- [ ] Defer date (when task becomes actionable)
- [ ] Tags (multiple, e.g., @home, @work, @urgent)
- [ ] Priority (high, medium, low)
- [ ] Status (not started, in progress, completed, cancelled)
- [ ] Estimated duration
- [ ] Notes (markdown)
- [ ] Attachments (file links)

**Technical Notes**:
- SQLite: tasks table with columns for each attribute
- Tags: many-to-many (tasks_tags table)
- Date handling: store as ISO 8601 strings
- Defer logic: hide tasks where defer_date > today

---

#### FR-4.3: Perspectives (Custom Views)
**Priority**: Medium  
**Complexity**: Medium

**Description**: Create saved custom views with filters (like OmniFocus perspectives).

**Acceptance Criteria**:
- [ ] Built-in perspectives: Inbox, Today, Upcoming, Flagged
- [ ] Create custom perspectives with filters
- [ ] Filter by: project, tag, due date, defer date, status, priority
- [ ] Combine filters with AND/OR logic
- [ ] Save perspective with name
- [ ] Quick switch between perspectives (keyboard shortcut)
- [ ] Perspective shows task count

**Technical Notes**:
- SQLite: perspectives table (id, name, filter_json)
- Filter JSON: `{"tags": ["@work"], "due_before": "2026-01-10"}`
- Dynamic SQL generation from filter JSON
- UI: Sidebar with perspective list

---

#### FR-4.4: Inbox (Quick Capture)
**Priority**: High  
**Complexity**: Low

**Description**: Quick capture for tasks and ideas without interrupting workflow.

**Acceptance Criteria**:
- [ ] Global keyboard shortcut to open quick capture
- [ ] Floating input field (always on top)
- [ ] Type task and press Enter to save
- [ ] Task goes to Inbox (default project)
- [ ] Can add tags inline (e.g., "Buy milk @shopping")
- [ ] Can add due date inline (e.g., "Call John tomorrow")
- [ ] Natural language parsing for dates
- [ ] Closes automatically after capture

**Technical Notes**:
- Tauri window: small, frameless, always-on-top
- Global shortcut: Cmd+Shift+Space (configurable)
- NLP: simple regex for @tags and date keywords
- Date parsing: "today", "tomorrow", "next week", "Jan 15"

---

### FR-5: Calendar Integration

#### FR-5.1: Calendar Sync
**Priority**: Low  
**Complexity**: High

**Description**: Integrate with macOS Calendar to show events alongside tasks.

**Acceptance Criteria**:
- [ ] Read-only access to macOS Calendar
- [ ] Display calendar events in Forecast view
- [ ] Show events for today, this week, next week
- [ ] Color-code by calendar
- [ ] Click event to see details
- [ ] No write access (read-only)

**Technical Notes**:
- macOS EventKit framework (Swift)
- Request calendar permissions
- Fetch events: EKEventStore
- **Defer to Phase 2** (not critical for MVP)

---

### FR-6: Habit Tracking

#### FR-6.1: Habit Creation
**Priority**: Low  
**Complexity**: Medium

**Description**: Create and track habits with flexible frequencies.

**Acceptance Criteria**:
- [ ] Create habit with name and frequency (daily, weekly, custom)
- [ ] Set target (e.g., "3 times per week")
- [ ] Positive habits (things to do) and negative habits (things to avoid)
- [ ] Reminder notifications
- [ ] Habit categories (health, productivity, etc.)

**Technical Notes**:
- SQLite: habits table (id, name, frequency, target, type)
- Tracking: habit_logs table (habit_id, date, completed)
- **Defer to Phase 2** (not critical for MVP)

---

#### FR-6.2: Habit Tracking
**Priority**: Low  
**Complexity**: Low

**Description**: Mark habits as complete and visualize progress.

**Acceptance Criteria**:
- [ ] Check off habit for today
- [ ] View streak (consecutive days)
- [ ] View completion percentage
- [ ] Heatmap visualization (GitHub-style)
- [ ] Bar chart (weekly/monthly progress)
- [ ] Statistics (longest streak, total completions)

**Technical Notes**:
- UI: Calendar heatmap component
- Query: aggregate habit_logs by date
- **Defer to Phase 2** (not critical for MVP)

---

## Non-Functional Requirements

### NFR-1: Performance

#### NFR-1.1: Startup Time
- Application launches in <3 seconds (cold start)
- Vault indexing: <5 seconds for 1000 notes

#### NFR-1.2: Real-Time Responsiveness
- Transcription latency: <2 seconds
- UI interactions: <100ms response time
- Search results: <200ms for 10,000 notes

#### NFR-1.3: Resource Usage
- Memory: <500MB idle, <2GB during active meeting
- CPU: <20% idle, <80% during transcription
- Disk: <100MB app size, <1GB per hour of recording

---

### NFR-2: Privacy & Security

#### NFR-2.1: Local-First
- All processing happens on-device (no cloud required)
- Optional cloud sync (user-controlled)
- No telemetry or analytics without explicit consent

#### NFR-2.2: Data Encryption
- Optional encryption for meeting recordings (AES-256)
- Database encryption option (SQLCipher)
- Secure storage for API keys (macOS Keychain)

#### NFR-2.3: Permissions
- Request microphone permission (with explanation)
- Request screen recording permission (for system audio)
- Request calendar permission (if calendar integration enabled)
- Clear permission status indicators

---

### NFR-3: Usability

#### NFR-3.1: Accessibility
- Keyboard navigation for all features
- Screen reader support (VoiceOver)
- High contrast mode support
- Configurable font sizes

#### NFR-3.2: Documentation
- In-app onboarding tutorial
- Comprehensive user guide
- Keyboard shortcut reference
- Video tutorials (optional)

#### NFR-3.3: Error Handling
- Graceful degradation (if LLM server unavailable)
- Clear error messages (no technical jargon)
- Recovery suggestions
- Error logging for debugging

---

### NFR-4: Maintainability

#### NFR-4.1: Code Quality
- Comprehensive inline documentation
- Unit tests for critical functions (>70% coverage)
- Integration tests for key workflows
- Linting (Rust: clippy, TypeScript: ESLint)

#### NFR-4.2: Architecture
- Modular design (separation of concerns)
- Clear interfaces between layers
- Dependency injection for testability
- Event-driven architecture for real-time features

---

### NFR-5: Compatibility

#### NFR-5.1: Platform
- macOS 15+ (Sequoia and later)
- Apple Silicon only (M1, M2, M3, M4)
- No Intel support (simplifies development)

#### NFR-5.2: Obsidian
- Compatible with Obsidian vault structure
- Supports standard markdown syntax
- Preserves Obsidian-specific features (frontmatter, links, tags)
- No plugin dependencies

---

## Technical Constraints

### TC-1: Technology Stack

**Frontend**:
- Tauri v2 (latest stable)
- TypeScript 5.6+
- HTML/CSS (no framework initially, can add later)
- Vite 6.0+ (build tool)

**Backend (Rust)**:
- Rust 1.92+ (2021 edition)
- rusqlite (SQLite bindings)
- tokio (async runtime)
- serde (serialization)
- reqwest (HTTP client)
- notify (file system watcher)
- pulldown-cmark (markdown parser)

**Audio Layer (Swift)**:
- Swift 5.9+
- FluidAudio (ASR, diarization, VAD)
- AVFoundation (audio capture)
- ScreenCaptureKit (system audio)
- Core ML (ML model inference)

**AI/LLM**:
- LM Studio (preferred) or Ollama (fallback)
- Qwen3 4B or Qwen3 VL 8B models
- OpenAI-compatible API

**Database**:
- SQLite 3.40+
- FTS5 extension (full-text search)
- JSON1 extension (JSON support)
- Optional: SQLCipher (encryption)

---

### TC-2: Development Environment

**Required Tools**:
- macOS 15+ (development machine)
- Xcode 15+ (Swift compiler, macOS SDK)
- Rust toolchain (rustup)
- Node.js 20+ (for Tauri frontend)
- pnpm (package manager)
- LM Studio or Ollama (for testing)

**Recommended IDE**:
- VS Code with extensions:
  - rust-analyzer
  - Tauri
  - Swift (optional)
  - ESLint
  - Prettier

---

### TC-3: Deployment

**Distribution**:
- macOS .app bundle
- Code signing (Apple Developer account required)
- Notarization (for Gatekeeper)
- DMG installer (optional)

**Updates**:
- Manual updates initially
- Tauri updater plugin (future)

---

## Dependencies

### External Libraries

| Library | Version | Purpose | License |
|---------|---------|---------|---------|
| Tauri | v2 (latest) | Desktop framework | MIT/Apache-2.0 |
| FluidAudio | Latest | ASR, diarization | MIT |
| rusqlite | Latest | SQLite bindings | MIT |
| notify | Latest | File watching | CC0-1.0 |
| pulldown-cmark | Latest | Markdown parsing | MIT |
| reqwest | Latest | HTTP client | MIT/Apache-2.0 |
| tokio | Latest | Async runtime | MIT |
| serde | Latest | Serialization | MIT/Apache-2.0 |

### External Services

| Service | Purpose | Required? |
|---------|---------|-----------|
| LM Studio | Local LLM inference | Yes (or Ollama) |
| Ollama | Local LLM inference | Yes (or LM Studio) |
| Obsidian | Note-taking app | No (optional integration) |

---

## Assumptions

1. **User has Apple Silicon Mac** (M1 or later)
2. **User has macOS 15+** installed
3. **User has LM Studio or Ollama** installed and running
4. **User has downloaded Qwen3 model** (4B or 8B)
5. **User grants necessary permissions** (microphone, screen recording)
6. **User has Obsidian vault** (if using Obsidian integration)
7. **Meetings are in English** (initial version, can add languages later)
8. **Audio quality is reasonable** (not heavily compressed or noisy)
9. **User has ~10GB free disk space** (for models and recordings)
10. **User has basic technical literacy** (can install apps, grant permissions)

---

## Out of Scope (Phase 1)

The following features are **explicitly excluded** from Phase 1 MVP:

### Deferred to Phase 2
- ❌ **Mobile app** (iOS, iPadOS)
- ❌ **Cloud sync** (iCloud, Dropbox)
- ❌ **Team collaboration** (multi-user, sharing)
- ❌ **OCR screen capture** (extract text from screen)
- ❌ **Sentiment analysis** (emotion detection)
- ❌ **Live coaching** (real-time feedback during calls)
- ❌ **Advanced habit tracking** (heatmaps, statistics)
- ❌ **Calendar write access** (create events)
- ❌ **Email integration** (send follow-ups)
- ❌ **CRM integration** (Salesforce, HubSpot)
- ❌ **Video recording** (only audio)
- ❌ **Multi-language support** (only English initially)
- ❌ **Custom themes** (only default theme)
- ❌ **Plugin system** (no extensibility initially)
- ❌ **Web app** (desktop only)
- ❌ **Windows/Linux support** (macOS only)

### Never Planned
- ❌ **Cloud-based AI** (always local)
- ❌ **Subscription model** (one-time purchase or free)
- ❌ **Social features** (no social network integration)
- ❌ **Advertising** (no ads)

---

## Success Criteria

Phase 1 MVP is considered **successful** if:

1. ✅ User can record a meeting and get accurate transcription
2. ✅ Speaker diarization works with <20% error rate
3. ✅ AI generates useful meeting summaries
4. ✅ Obsidian integration works bidirectionally
5. ✅ Search finds relevant notes quickly (<200ms)
6. ✅ Local LLM integration works with Qwen3 models
7. ✅ Application is stable (no crashes during normal use)
8. ✅ User can complete core workflow without major friction
9. ✅ Performance meets NFR targets (startup <3s, transcription <2s latency)
10. ✅ Documentation is clear enough for self-service setup

---

## Risks & Mitigation

### High-Risk Items

1. **Swift-Rust Bridge Complexity**
   - **Risk**: FFI is complex, especially for streaming audio
   - **Mitigation**: Use Tauri plugin template, follow FluidAudio examples closely
   - **Contingency**: Simplify to file-based (record first, transcribe later)

2. **macOS Permissions**
   - **Risk**: Users may deny permissions, app won't work
   - **Mitigation**: Clear explanations, graceful degradation
   - **Contingency**: Provide manual setup guide

3. **Real-Time Performance**
   - **Risk**: Transcription may be too slow on older Macs
   - **Mitigation**: Target M1+ only, optimize audio pipeline
   - **Contingency**: Offer "fast mode" with lower accuracy

4. **Learning Curve (Junior Developer)**
   - **Risk**: Rust/Swift/Tauri learning takes longer than expected
   - **Mitigation**: Allocate 30% time for learning, use references heavily
   - **Contingency**: Defer advanced features (floating HUD, real-time suggestions)

### Medium-Risk Items

5. **LLM Quality**
   - **Risk**: Qwen3 4B may not be accurate enough for summaries
   - **Mitigation**: Test with multiple models, allow user to choose
   - **Contingency**: Recommend 8B model, provide prompt tuning guide

6. **Obsidian Sync Conflicts**
   - **Risk**: Simultaneous edits in both apps cause data loss
   - **Mitigation**: Last-write-wins, show conflict warnings
   - **Contingency**: Manual conflict resolution UI

---

## Glossary

- **ASR**: Automatic Speech Recognition (speech-to-text)
- **DER**: Diarization Error Rate (speaker identification accuracy)
- **FFI**: Foreign Function Interface (calling code across languages)
- **HUD**: Heads-Up Display (floating overlay window)
- **IPC**: Inter-Process Communication (Tauri frontend ↔ backend)
- **LLM**: Large Language Model (AI for text generation)
- **PKM**: Personal Knowledge Management
- **RAG**: Retrieval-Augmented Generation (LLM + search)
- **RTF**: Real-Time Factor (processing speed vs. audio duration)
- **VAD**: Voice Activity Detection (detect when speech occurs)

---

## Appendix A: Reference Applications

1. **hyprnote** - Meeting recording and transcription
2. **VoiceInk** - Voice-to-text for macOS
3. **free-cluely** - Meeting intelligence UI
4. **pluely** - Meeting assistant
5. **senko** - Speaker diarization with FluidAudio

---

## Appendix B: Technology Versions (Verified via Context7)

| Technology | Version | Verified Date |
|------------|---------|---------------|
| Tauri | v2 (latest stable) | 2026-01-04 |
| FluidAudio | Latest (actively maintained) | 2026-01-04 |
| Ollama | Latest (actively maintained) | 2026-01-04 |
| LM Studio | Latest (actively maintained) | 2026-01-04 |
| rusqlite | Latest | 2026-01-04 |
| GRDB.swift | v7.5.0 | 2026-01-04 |
| pulldown-cmark | Latest | 2026-01-04 |
| notify-rust | Latest | 2026-01-04 |

---

**End of Requirements Specification v1.0**
