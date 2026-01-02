# Requirements Specification: Focuson

**Version**: 1.0  
**Date**: 2026-01-02  
**Phase**: Requirements Analysis  
**Target Platform**: macOS 15.x+ (Apple Silicon M1+)

---

## Executive Summary

**Focuson** is a local-first, AI-powered productivity application for macOS that combines real-time meeting intelligence, personal knowledge management (PKM), and sophisticated task management. The MVP focuses on meeting assistance with real-time transcription, AI-driven contextual suggestions, and searchable knowledge archives.

**Core Value Proposition**: Transform meetings into actionable intelligence by capturing, transcribing, and intelligently analyzing conversations in real-time, while building a searchable personal knowledge base.

---

## Project Scope

### MVP Phase 1: Meeting Intelligence & PKM Core
Focus on delivering a robust meeting assistance system with AI-powered insights and knowledge management foundation.

### Future Phases (Post-MVP)
- Phase 2: OmniFocus-style task management
- Phase 3: Habit tracking and analytics
- Phase 4: Advanced perspectives and custom workflows

---

## Functional Requirements

### FR-1: Real-Time Audio Capture
**Priority**: Critical (MVP)  
**Description**: Capture both system audio (meeting participants) and microphone audio (user) simultaneously during meetings.

**Requirements**:
- Dual audio stream capture (system + microphone)
- Use macOS ScreenCaptureKit API for system audio
- Support standard audio input devices for microphone
- Audio quality: 16kHz+ sample rate, mono/stereo
- Buffer management to prevent audio dropouts
- Privacy mode toggle to pause recording

**Technical Constraints**:
- Requires macOS 15.x+ permissions
- Must handle permission denials gracefully
- No cloud transmission (local processing only)

**Rationale**: Foundation for all meeting intelligence features; must be reliable and low-latency.

---

### FR-2: Real-Time Speech Transcription
**Priority**: Critical (MVP)  
**Description**: Convert live audio to text with <500ms latency using local ASR models.

**Requirements**:
- Real-time transcription with <500ms end-to-end latency
- Use FluidAudio framework for ASR (Nvidia Parakeet-TDT model preferred)
- Support continuous speech recognition (no manual segmentation)
- Handle multiple speakers in single audio stream
- Display transcription in real-time in Floating HUD
- Store complete transcripts in PKM database
- Support punctuation and capitalization
- Handle background noise and audio quality variations

**Performance Targets**:
- Latency: <500ms from speech to displayed text
- Accuracy: >90% word error rate (WER) for clear audio
- CPU/GPU usage: <30% on M1 MacBook Air with 8GB RAM

**Rationale**: Core feature enabling all downstream AI analysis and meeting intelligence.

---

### FR-3: Speaker Diarization & Identification
**Priority**: Critical (MVP)  
**Description**: Automatically identify and label different speakers in meeting transcripts.

**Requirements**:
- Real-time speaker diarization using FluidAudio
- Support both online (streaming) and offline (post-processing) modes
- Label speakers as "Speaker 1", "Speaker 2", etc. initially
- Allow manual speaker name assignment (persistent across meetings)
- Speaker embedding extraction for voice recognition
- Display speaker labels in transcription feed
- Store speaker metadata with transcripts

**Technical Approach**:
- Use FluidAudio's speaker diarization capabilities
- Maintain speaker embedding database for recognition
- Support 2-10 speakers per meeting

**Rationale**: Essential for accountability and context in multi-person meetings.

---

### FR-4: Voice Activity Detection (VAD)
**Priority**: High (MVP)  
**Description**: Detect when speech is occurring to optimize processing and reduce noise.

**Requirements**:
- Real-time VAD using FluidAudio
- Distinguish speech from silence/noise
- Trigger transcription only during speech segments
- Reduce unnecessary processing during silence
- Visual indicator in HUD when speech detected

**Performance**:
- Detection latency: <100ms
- False positive rate: <5%

**Rationale**: Improves performance and accuracy by focusing processing on actual speech.

---

### FR-5: Floating Meeting HUD (Always-On-Top Window)
**Priority**: Critical (MVP)  
**Description**: A compact, always-on-top overlay window providing real-time meeting assistance without disrupting workflow.

**Requirements**:

#### 5.1 Window Behavior
- Always-on-top overlay (floats above all windows)
- Draggable and resizable
- Collapsible/expandable sections
- Minimal mode (slim bar) and expanded mode
- Persist position/size across sessions
- Semi-transparent background option
- Keyboard shortcut to show/hide (Cmd+Shift+M)

#### 5.2 Meeting Control Strip
- Manual recording toggle (Start/Stop)
- Transcription on/off switch
- Privacy mode button (pause all recording/processing)
- Meeting timer display
- Visual recording indicator (red dot)

#### 5.3 Live Transcription Feed
- Real-time scrolling text display
- Speaker identification labels
- Timestamps for each utterance
- Click text block to create task/note instantly
- Search within current transcript
- Auto-scroll with manual override
- Font size adjustment
- Color-coded speakers

#### 5.4 AI Suggestion Panel ("Teleprompter")
- Dynamic suggestion cards updated every 15-30 seconds
- Suggestion types:
  - Related documents from PKM
  - Relevant data points to mention
  - Questions to ask
  - Counter-arguments or battlecards
- Swipeable/dismissible cards
- "Use this" button to copy to clipboard
- Source attribution (which PKM document)

#### 5.5 Persistent AI Chat Panel
- Side-channel chat interface
- Ask AI questions during meeting (private, not recorded)
- Query PKM knowledge base
- Get real-time clarifications
- Chat history for current meeting
- Quick prompts: "Summarize last 5 minutes", "What was the action item?"

#### 5.6 Smart Follow-Up Generator (Post-Meeting)
- Appears automatically when recording stops
- Auto-generated meeting summary
- Extracted action items with suggested assignees
- Draft follow-up email
- Task dependency mapping
- One-click save to PKM
- Edit before saving

**UX Constraints**:
- Must not obstruct critical screen areas
- Keyboard-navigable (accessibility)
- Support dark/light mode
- Smooth animations (<16ms frame time)

**Rationale**: Central interface for meeting intelligence; must be unobtrusive yet immediately accessible.

---

### FR-6: Contextual AI Suggestions
**Priority**: Critical (MVP)  
**Description**: Provide intelligent, context-aware suggestions during meetings based on conversation content and PKM knowledge.

**Requirements**:

#### 6.1 Suggestion Generation
- Analyze transcription in real-time
- Update suggestions every 15-30 seconds
- Relevance threshold: 80%+ accuracy
- Suggestion types:
  - **Related Documents**: PKM items matching current topic
  - **Data Points**: Statistics, facts, quotes from knowledge base
  - **Questions**: Suggested questions to ask based on context
  - **Battlecards**: Counter-arguments, talking points
  - **Action Items**: Detected commitments or tasks

#### 6.2 Context Analysis
- Extract key topics from recent conversation (last 2-5 minutes)
- Identify questions being asked
- Detect commitment phrases ("I'll...", "We should...", "Let's...")
- Recognize sentiment shifts
- Track discussion flow

#### 6.3 Knowledge Retrieval
- Semantic search against PKM using Memori/RAG
- Full-text search using SQLite FTS5
- Rank results by relevance
- Include metadata (tags, dates, related items)

#### 6.4 Suggestion Display
- Maximum 3-5 suggestions visible at once
- Priority ranking (most relevant first)
- Confidence score indicator
- Quick actions: Copy, Open Document, Create Task, Dismiss

**Performance**:
- Suggestion generation: <2 seconds
- Relevance accuracy: >80%
- No UI blocking during generation

**Rationale**: Core differentiator; transforms passive recording into active meeting assistance.

---

### FR-7: AI Action Item Detection
**Priority**: High (MVP)  
**Description**: Automatically identify and extract action items from meeting conversations.

**Requirements**:
- Detect commitment phrases in real-time:
  - "I will...", "I'll...", "Let me..."
  - "We should...", "We need to..."
  - "Can you...", "Could you..."
  - "Action item:", "TODO:", "Follow up on..."
- Extract task details:
  - Task description
  - Assignee (if mentioned)
  - Due date (if mentioned)
  - Context/reason
- Display detected action items in HUD
- Allow user to confirm/edit/dismiss
- Auto-populate to task database (future phase)
- Link action items to meeting transcript

**Accuracy Target**: >85% precision (few false positives)

**Rationale**: Automates tedious post-meeting task extraction.

---

### FR-8: Question Detection
**Priority**: Medium (MVP)  
**Description**: Automatically identify when questions are asked to trigger appropriate responses.

**Requirements**:
- Detect question patterns:
  - Interrogative words (who, what, when, where, why, how)
  - Question marks in transcription
  - Rising intonation (if detectable)
- Classify question types:
  - Information request
  - Clarification
  - Decision request
  - Rhetorical
- Trigger actions:
  - Search PKM for relevant answers
  - Display "Answer this" prompt in AI panel
  - Log unanswered questions for follow-up
- Visual indicator when question detected

**Rationale**: Helps user respond effectively and tracks open questions.

---

### FR-9: Meeting Summarization
**Priority**: Critical (MVP)  
**Description**: Generate structured, comprehensive meeting summaries automatically after recording ends.

**Requirements**:

#### 9.1 Summary Components
- **Meeting Metadata**:
  - Date, time, duration
  - Participants (speaker list)
  - Meeting title (auto-generated or manual)
- **Executive Summary**: 2-3 sentence overview
- **Key Topics Discussed**: Bullet list of main themes
- **Questions Raised**: List of questions asked (answered/unanswered)
- **Action Items**: Extracted tasks with assignees
- **Decisions Made**: Key decisions or conclusions
- **Next Steps**: Follow-up actions
- **Full Transcript**: Complete conversation with timestamps

#### 9.2 Generation Process
- Trigger automatically when recording stops
- Use local LLM (Qwen 4B/8B via LM Studio/Ollama)
- Generation time: <30 seconds for 1-hour meeting
- Allow regeneration with different prompts
- Editable before saving

#### 9.3 Storage & Linking
- Save to PKM database
- Link to related tasks/projects (future)
- Tag with topics
- Create backlinks to referenced documents
- Full-text searchable

**Rationale**: Transforms raw transcripts into actionable, searchable knowledge.

---

### FR-10: Personal Knowledge Management (PKM) System
**Priority**: Critical (MVP)  
**Description**: Centralized, searchable library for all meeting recordings, transcripts, notes, and documents.

**Requirements**:

#### 10.1 Content Types
- **Meeting Records**:
  - Audio recordings (optional, encrypted)
  - Transcripts
  - Summaries
  - Action items
  - Participants
- **Notes**:
  - Markdown-formatted notes
  - Rich text support
  - Code blocks, tables, lists
  - Embedded images/files
- **Documents**:
  - Imported files (PDF, DOCX, TXT, etc.)
  - OCR-extracted text (future)
  - External links
- **Tags & Categories**:
  - Hierarchical tags
  - Custom categories
  - Auto-tagging based on content

#### 10.2 Search Capabilities
- **Full-Text Search** (SQLite FTS5):
  - Search across all content
  - Boolean operators (AND, OR, NOT)
  - Phrase search
  - Wildcard support
- **Semantic Search** (Memori/RAG):
  - Vector-based similarity search
  - Natural language queries
  - Conceptual matching
- **Filters**:
  - By date range
  - By content type
  - By tags/categories
  - By participants
- **Search Results**:
  - Ranked by relevance
  - Snippet preview
  - Highlight matching terms
  - Quick preview panel

#### 10.3 Organization
- **Backlinks**: Bidirectional connections between items
- **Collections**: Manual groupings
- **Timeline View**: Chronological browsing
- **Graph View**: Visual knowledge graph (future)

#### 10.4 Operations
- Create, read, update, delete (CRUD)
- Bulk operations (tag, delete, export)
- Import/export (Markdown, JSON)
- Duplicate detection
- Merge similar items

#### 10.5 Preview Panel
- Quick preview without opening full view
- Metadata display
- Related items
- Edit in place

**Performance**:
- Search results: <200ms for 1000+ items
- Smooth scrolling for large lists
- Lazy loading for content

**Rationale**: Foundation for AI context retrieval and long-term knowledge retention.

---

### FR-11: AI Memory System (Memori Integration)
**Priority**: Critical (MVP)  
**Description**: Vector-based long-term memory system enabling contextual AI conversations and knowledge retrieval.

**Requirements**:

#### 11.1 Memory Storage
- Vector embeddings for all PKM content
- Use Memori (https://github.com/GibsonAI/memori) for memory management
- Store embeddings locally (SQLite or separate vector DB)
- Update embeddings when content changes
- Prune old/irrelevant memories (configurable retention)

#### 11.2 Context Retrieval
- Retrieve relevant context for AI queries
- Rank by semantic similarity
- Include metadata (source, date, relevance score)
- Support multi-hop reasoning (follow backlinks)
- Configurable context window size

#### 11.3 Memory Types
- **Episodic**: Specific meeting events
- **Semantic**: Facts, concepts, relationships
- **Procedural**: Workflows, processes (future)

#### 11.4 AI Conversational Interface
- Natural language queries
- Context-aware responses
- Cite sources in responses
- Follow-up questions
- Conversation history

**Performance**:
- Embedding generation: <1s per document
- Context retrieval: <500ms
- Response generation: <5s

**Rationale**: Enables intelligent, context-aware AI assistance across all features.

---

### FR-12: Obsidian Vault Integration
**Priority**: Medium (MVP)  
**Description**: Direct file system access to Obsidian vaults for seamless knowledge integration.

**Requirements**:
- Read Obsidian vault files (Markdown)
- Parse Obsidian-specific syntax:
  - Wikilinks `[[note]]`
  - Tags `#tag`
  - Frontmatter (YAML)
  - Embeds `![[image.png]]`
- Display Obsidian notes in PKM
- Preserve Obsidian formatting
- Respect `.obsidian` folder (don't modify)
- Watch vault for changes (file system monitoring)
- Sync changes to PKM index
- Optional: Write meeting notes to vault (configurable path)

**Conflict Handling**:
- Read-only mode by default
- Warn if file modified externally
- Reload on external changes

**Rationale**: Leverage existing Obsidian workflows; avoid data silos.

---

### FR-13: Local LLM Integration
**Priority**: Critical (MVP)  
**Description**: Integrate local language models for AI features without internet dependency.

**Requirements**:

#### 13.1 LLM Providers
- **Primary**: LM Studio (HTTP API)
- **Secondary**: Ollama (HTTP API)
- Auto-detect running instances
- Fallback between providers
- User-configurable endpoint

#### 13.2 Supported Models
- Qwen 2.5 (4B, 8B parameters)
- Llama 3.2 (3B, 8B)
- Gemma 2 (2B, 9B)
- User can specify custom models

#### 13.3 Use Cases
- Meeting summarization
- Action item extraction
- Question answering
- Suggestion generation
- Follow-up email drafting

#### 13.4 Performance Optimization
- Prompt caching
- Streaming responses
- Batch processing where possible
- Configurable context window
- Temperature/sampling settings

#### 13.5 Error Handling
- Graceful degradation if LLM unavailable
- Retry logic with exponential backoff
- User notification of LLM status
- Fallback to rule-based methods

**Rationale**: Privacy-first AI; no data leaves device.

---

### FR-14: FluidAudio Integration (Swift-Tauri Bridge)
**Priority**: Critical (MVP)  
**Description**: Integrate FluidAudio Swift framework into Tauri application for ASR, diarization, and VAD.

**Requirements**:

#### 14.1 Swift-Tauri Bridge
- Create MacHelper Swift module
- Expose FluidAudio APIs to Tauri via IPC
- Handle audio data transfer efficiently
- Manage memory across language boundaries

#### 14.2 FluidAudio Features
- **ASR**: Automatic Speech Recognition
  - Parakeet-TDT model (preferred)
  - Streaming transcription
  - Real-time output
- **Speaker Diarization**:
  - Online (streaming) mode
  - Offline (batch) mode
  - Speaker embedding extraction
- **VAD**: Voice Activity Detection
  - Real-time speech detection
  - Silence trimming

#### 14.3 Model Management
- Download models on first run
- Store models locally (~500MB-2GB)
- Model update mechanism
- Fallback to smaller models if memory constrained

**Technical Challenges**:
- Swift-Rust FFI
- Audio buffer management
- Real-time performance
- Memory efficiency on 8GB RAM

**Rationale**: FluidAudio provides best-in-class local ASR for macOS.

---

### FR-15: Database & Storage Architecture
**Priority**: Critical (MVP)  
**Description**: Local-first database for all application data with efficient search and retrieval.

**Requirements**:

#### 15.1 Primary Database: SQLite
- Single database file for all data
- Schema versioning and migrations
- Full-Text Search (FTS5) for content
- Recursive CTEs for graph queries
- WAL mode for concurrency
- Regular backups (configurable)

#### 15.2 Data Models
- **Meetings**: metadata, participants, duration
- **Transcripts**: text, timestamps, speakers
- **Summaries**: generated content, metadata
- **Notes**: markdown content, tags
- **Documents**: file references, extracted text
- **Tags**: hierarchical structure
- **Backlinks**: bidirectional relationships
- **Embeddings**: vector data (or separate store)

#### 15.3 Storage Locations
- Database: `~/Library/Application Support/Focuson/focuson.db`
- Audio recordings: `~/Library/Application Support/Focuson/recordings/` (encrypted)
- Models: `~/Library/Application Support/Focuson/models/`
- Backups: `~/Library/Application Support/Focuson/backups/`

#### 15.4 Encryption
- Optional database encryption (SQLCipher)
- Audio file encryption (AES-256)
- User-provided passphrase
- Secure key storage (macOS Keychain)

#### 15.5 Performance
- Index all searchable fields
- Query optimization
- Connection pooling
- Lazy loading for large results

**Rationale**: SQLite sufficient for MVP scale (100 tasks, 10 projects, 20 meetings); local-first privacy.

---

### FR-16: macOS Calendar Integration
**Priority**: Low (Post-MVP)  
**Description**: Bidirectional sync with macOS Calendar for task/event integration.

**Requirements**:
- Read calendar events via EventKit
- Display events in Forecast view (future)
- Create calendar events from tasks
- Update events when tasks change
- Handle calendar permissions
- Support multiple calendars
- Conflict detection

**Rationale**: Holistic view of commitments; deferred to post-MVP.

---

## Non-Functional Requirements

### NFR-1: Performance
**Category**: Performance  
**Priority**: Critical

**Requirements**:
- **Transcription Latency**: <500ms end-to-end (audio → displayed text)
- **AI Suggestion Generation**: <2 seconds per update
- **Search Response**: <200ms for 1000+ items
- **UI Responsiveness**: <16ms frame time (60 FPS)
- **Memory Usage**: <2GB RAM during active meeting
- **CPU Usage**: <30% average on M1 MacBook Air
- **Startup Time**: <3 seconds cold start
- **Database Queries**: <100ms for complex queries

**Metrics**:
- Measure with Instruments (Xcode)
- Log performance metrics
- User-facing latency indicators

---

### NFR-2: Reliability
**Category**: Reliability  
**Priority**: Critical

**Requirements**:
- **Uptime**: No crashes during meetings (99.9% reliability)
- **Data Integrity**: No data loss on crashes
- **Audio Capture**: No dropouts or buffer overruns
- **Graceful Degradation**: Continue core functions if AI unavailable
- **Error Recovery**: Auto-restart failed components
- **Backup**: Automatic backups every 24 hours

**Testing**:
- Stress testing with long meetings (2+ hours)
- Memory leak detection
- Crash reporting (local logs)

---

### NFR-3: Security & Privacy
**Category**: Security  
**Priority**: Critical

**Requirements**:
- **Local-First**: All data processing on-device
- **No Telemetry**: No data sent to external servers (unless user opts in)
- **Encryption**: Optional database and audio encryption
- **Permissions**: Request minimum necessary macOS permissions
- **Secure Storage**: Use macOS Keychain for sensitive data
- **Code Signing**: Sign application with Apple Developer ID
- **Sandboxing**: Run in macOS sandbox (if feasible with audio capture)

**Compliance**:
- GDPR-compliant (user controls all data)
- No PII collection without consent

---

### NFR-4: Usability & Accessibility
**Category**: Usability  
**Priority**: High

**Requirements**:
- **WCAG 2.1 Level AA Compliance**:
  - Keyboard navigation for all features
  - Screen reader support (VoiceOver)
  - Sufficient color contrast (4.5:1 minimum)
  - Resizable text (up to 200%)
  - Focus indicators
- **Intuitive UI**:
  - Onboarding tutorial for first-time users
  - Contextual help tooltips
  - Keyboard shortcuts for common actions
  - Undo/redo support
- **Responsive Design**:
  - Support various screen sizes (13" to 27"+)
  - Adaptive layouts
  - Dark/light mode

**User Testing**:
- Conduct usability testing with 5+ users
- Accessibility audit with assistive technologies

---

### NFR-5: Maintainability
**Category**: Maintainability  
**Priority**: Medium

**Requirements**:
- **Code Quality**:
  - Modular architecture
  - Clear separation of concerns
  - Comprehensive inline documentation
  - Type safety (TypeScript, Swift)
- **Testing**:
  - Unit tests (80%+ coverage)
  - Integration tests for critical paths
  - End-to-end tests for user workflows
- **Logging**:
  - Structured logging
  - Log levels (debug, info, warn, error)
  - Rotate logs to prevent disk bloat
- **Versioning**:
  - Semantic versioning (semver)
  - Database schema migrations
  - Backward compatibility for data

---

### NFR-6: Scalability
**Category**: Scalability  
**Priority**: Medium

**Requirements**:
- **Data Scale**:
  - Support 100+ tasks
  - Support 10+ projects
  - Support 20+ meetings (with full recordings)
  - Support 1000+ PKM items
- **Performance Degradation**:
  - Graceful performance degradation with large datasets
  - Pagination for large lists
  - Lazy loading for content
- **Future Growth**:
  - Architecture supports PostgreSQL migration
  - Modular design for feature additions

---

### NFR-7: Compatibility
**Category**: Compatibility  
**Priority**: High

**Requirements**:
- **macOS Versions**: macOS 15.x+ (Sequoia)
- **Hardware**: Apple Silicon M1+ (8GB RAM minimum)
- **File Formats**:
  - Import: Markdown, TXT, PDF (text extraction)
  - Export: Markdown, JSON, CSV
- **Obsidian**: Compatible with Obsidian vault structure
- **LLM Providers**: LM Studio, Ollama (HTTP APIs)

---

## Technical Constraints

### TC-1: Platform & Hardware
- **Target**: macOS 15.x+ only (Apple Silicon M1+)
- **Minimum RAM**: 8GB (shared with OS and other apps)
- **Storage**: ~5GB for app + models + data
- **GPU**: Apple Neural Engine for ML acceleration

### TC-2: Technology Stack
- **Frontend**: Tauri + Svelte + TypeScript
- **Backend**: Rust (Tauri core)
- **Native Bridge**: Swift (MacHelper for FluidAudio)
- **Database**: SQLite with FTS5
- **ASR**: FluidAudio (Parakeet-TDT model)
- **LLM**: LM Studio / Ollama (Qwen 4B/8B)
- **Memory**: Memori (vector-based RAG)

### TC-3: macOS APIs
- **Audio Capture**: ScreenCaptureKit (system audio) + AVFoundation (microphone)
- **Permissions**: Microphone, Screen Recording
- **Calendar**: EventKit (future)
- **Keychain**: Secure credential storage

### TC-4: Performance Constraints
- Real-time processing on 8GB RAM
- Concurrent audio capture + transcription + AI inference
- Must not block UI thread
- Efficient memory management (avoid leaks)

### TC-5: Privacy Constraints
- No cloud services by default
- All processing local
- Optional encrypted backups
- User controls all data

---

## Assumptions

1. **User has LM Studio or Ollama installed** and running with compatible model
2. **User grants necessary macOS permissions** (microphone, screen recording)
3. **Meetings are primarily in English** (ASR model trained on English)
4. **Audio quality is reasonable** (not extremely noisy environments)
5. **User has basic technical literacy** (can install apps, manage files)
6. **Internet available for initial setup** (download models, dependencies)
7. **Single user per installation** (no multi-user support in MVP)
8. **Meetings are 1:1 or small groups** (2-10 participants)

---

## Out of Scope (MVP)

The following features are explicitly **not included in MVP** and deferred to future phases:

### Phase 2: Task Management
- OmniFocus-style task hierarchy
- Custom perspectives
- Defer/due date logic
- Project types (sequential, parallel, single-action)
- Review workflows
- Quick entry
- Focus mode

### Phase 3: Habit Tracking
- Habit creation and scheduling
- Streak counters
- Progress visualizations (heatmaps, charts)
- Negative habit tracking
- Statistics and trends

### Phase 4: Advanced Features
- OCR for screen content
- Sentiment analysis
- Live coaching
- Advanced calendar integration
- Cloud sync (optional)
- Mobile companion app
- Team collaboration features

### Technical Debt
- PostgreSQL support (SQLite sufficient for MVP)
- Graph visualization (backlinks exist, but no visual graph)
- Advanced export formats
- Plugin system
- API for third-party integrations

---

## Success Criteria (MVP v1.0)

### Functional Success
- ✅ Real-time meeting transcription with <500ms latency
- ✅ Speaker identification for 2-10 participants
- ✅ AI-powered contextual suggestions during meetings
- ✅ Automatic meeting summarization
- ✅ Searchable PKM with full-text and semantic search
- ✅ Floating HUD with all core features
- ✅ Obsidian vault integration (read-only)

### Performance Success
- ✅ Transcription latency: <500ms (95th percentile)
- ✅ AI suggestions: >80% relevance (user feedback)
- ✅ Search results: <200ms for 1000+ items
- ✅ Memory usage: <2GB during active meeting
- ✅ No crashes during 2+ hour meetings

### User Success
- ✅ 5+ beta users successfully use for 10+ meetings
- ✅ Positive feedback on AI suggestion relevance
- ✅ Users report time savings vs. manual note-taking
- ✅ Accessibility: passes VoiceOver navigation test

### Technical Success
- ✅ 80%+ test coverage for core features
- ✅ Clean architecture ready for Phase 2 features
- ✅ Documentation complete for all APIs
- ✅ Successful integration of FluidAudio + Memori + LLM

---

## Risk Assessment

### High-Risk Areas

#### R-1: Real-Time Performance on 8GB RAM
**Risk**: Concurrent audio processing, transcription, and LLM inference may exceed memory limits.  
**Mitigation**:
- Use smaller models (Qwen 4B vs. 8B)
- Optimize memory usage (streaming, lazy loading)
- Implement memory pressure monitoring
- Graceful degradation (disable features if needed)

#### R-2: FluidAudio-Tauri Integration
**Risk**: Swift-Rust FFI may be complex and error-prone.  
**Mitigation**:
- Prototype integration early
- Use established patterns (Tauri plugins, IPC)
- Allocate extra time for debugging
- Fallback: Use alternative ASR if FluidAudio fails

#### R-3: AI Suggestion Relevance
**Risk**: AI suggestions may be irrelevant or distracting (<80% accuracy).  
**Mitigation**:
- Iterative prompt engineering
- User feedback mechanism
- Configurable suggestion frequency
- Allow users to disable suggestions

#### R-4: macOS Permissions & Sandboxing
**Risk**: ScreenCaptureKit may conflict with App Sandbox requirements.  
**Mitigation**:
- Research sandboxing exemptions
- Distribute outside Mac App Store if necessary
- Clear user communication about permissions

### Medium-Risk Areas

#### R-5: Obsidian Compatibility
**Risk**: Obsidian updates may break parsing logic.  
**Mitigation**:
- Use established Markdown parsers
- Test with multiple Obsidian versions
- Graceful handling of unknown syntax

#### R-6: LLM Availability
**Risk**: User may not have LM Studio/Ollama running.  
**Mitigation**:
- Clear setup instructions
- Auto-detect running instances
- Fallback to rule-based methods
- Helpful error messages

---

## Dependencies

### External Dependencies
1. **FluidAudio**: ASR, diarization, VAD (Swift framework)
2. **Memori**: Vector memory and RAG (Rust crate)
3. **LM Studio / Ollama**: Local LLM inference (external apps)
4. **Tauri**: Application framework (Rust + web frontend)
5. **SQLite**: Database (bundled)

### Internal Dependencies
1. **MacHelper**: Swift bridge for FluidAudio → Tauri
2. **Audio Capture Module**: ScreenCaptureKit + AVFoundation wrapper
3. **Transcription Pipeline**: Audio → FluidAudio → Text
4. **AI Engine**: LLM client + prompt management
5. **PKM Core**: Database + search + indexing
6. **UI Components**: Floating HUD + main window

---

## Acceptance Criteria Summary

### MVP Must-Have Features
- [x] Real-time audio capture (system + microphone)
- [x] Real-time transcription (<500ms latency)
- [x] Speaker diarization (2-10 speakers)
- [x] Floating Meeting HUD (always-on-top)
- [x] Live transcription feed with speaker labels
- [x] AI contextual suggestions (updated every 15-30s)
- [x] AI chat panel (query during meeting)
- [x] Action item detection
- [x] Question detection
- [x] Meeting summarization (post-meeting)
- [x] PKM system (meetings, notes, documents)
- [x] Full-text search (SQLite FTS5)
- [x] Semantic search (Memori/RAG)
- [x] Obsidian vault integration (read-only)
- [x] Local LLM integration (LM Studio/Ollama)
- [x] FluidAudio integration (Swift-Tauri bridge)
- [x] Encrypted storage (optional)
- [x] WCAG 2.1 AA accessibility

### Performance Criteria
- [x] Transcription latency: <500ms (95th percentile)
- [x] AI suggestion relevance: >80%
- [x] Search response: <200ms
- [x] Memory usage: <2GB during meeting
- [x] No crashes during 2+ hour meetings

### User Experience Criteria
- [x] Intuitive onboarding
- [x] Keyboard shortcuts for all actions
- [x] Dark/light mode support
- [x] Smooth animations (60 FPS)
- [x] Clear error messages

---

## Next Steps

1. **Specialist Consultations**:
   - @ux: Validate Floating HUD design and accessibility
   - @security: Review privacy architecture and encryption
   - @performance: Assess real-time processing feasibility on 8GB RAM

2. **Architecture Phase** (Phase 2):
   - Design system architecture
   - Define component boundaries
   - Plan Swift-Tauri bridge
   - Database schema design
   - AI pipeline architecture

3. **Prototype Critical Paths**:
   - FluidAudio integration proof-of-concept
   - Real-time transcription pipeline
   - Floating HUD window management

---

## Document History

| Version | Date       | Author | Changes                     |
|---------|------------|--------|-----------------------------|
| 1.0     | 2026-01-02 | Requirements Agent | Initial requirements specification |

---

**End of Requirements Specification**
