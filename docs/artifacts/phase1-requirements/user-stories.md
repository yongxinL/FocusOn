# FocusOn - User Stories

**Version**: 1.0  
**Date**: 2026-01-04  
**Project**: FocusOn - AI-Powered Meeting Intelligence & PKM

---

## Story Format

Each user story follows this format:
- **As a** [user type]
- **I want** [goal]
- **So that** [benefit]

**Priority**: High / Medium / Low  
**Complexity**: High / Medium / Low  
**Estimated Effort**: Hours

---

## Epic 1: Meeting Intelligence

### US-1.1: Record Meeting Audio
**Priority**: High  
**Complexity**: High  
**Effort**: 40 hours

**As a** knowledge worker  
**I want** to record system audio and my microphone during meetings  
**So that** I can capture the entire conversation without manual note-taking

**Acceptance Criteria**:
- [ ] I can start recording with one click or keyboard shortcut
- [ ] System captures audio from any application (Zoom, Teams, Meet, etc.)
- [ ] My microphone is recorded separately for speaker identification
- [ ] A recording indicator shows when active
- [ ] I can stop recording at any time
- [ ] Recording is saved automatically with timestamp
- [ ] macOS prompts me for necessary permissions (microphone, screen recording)
- [ ] I receive clear instructions if permissions are denied

**Technical Notes**:
- Use ScreenCaptureKit for system audio
- Use AVFoundation for microphone
- Swift implementation (Tauri plugin)
- Store recordings in ~/Library/Application Support/FocusOn/recordings/

---

### US-1.2: See Real-Time Transcription
**Priority**: High  
**Complexity**: Medium  
**Effort**: 30 hours

**As a** meeting participant  
**I want** to see speech transcribed to text in real-time  
**So that** I can follow along and catch anything I missed

**Acceptance Criteria**:
- [ ] Transcription appears within 2 seconds of speech
- [ ] Text updates incrementally (streaming)
- [ ] Unconfirmed text is visually distinct (e.g., gray/italic)
- [ ] Confirmed text is displayed normally
- [ ] Transcription is >90% accurate for clear English speech
- [ ] Works completely offline (no internet required)
- [ ] I can scroll through transcript while recording continues

**Technical Notes**:
- FluidAudio StreamingAsrManager
- Display volatile vs. confirmed states
- Auto-scroll to latest (with manual scroll override)

---

### US-1.3: Identify Different Speakers
**Priority**: High  
**Complexity**: Medium  
**Effort**: 25 hours

**As a** meeting participant  
**I want** the system to identify and label different speakers  
**So that** I know who said what in the transcript

**Acceptance Criteria**:
- [ ] System automatically detects when speaker changes
- [ ] Each speaker is labeled (Speaker 1, Speaker 2, etc.)
- [ ] I can rename speakers (e.g., "John", "Sarah")
- [ ] Speaker labels persist across meetings
- [ ] System recognizes speakers from previous meetings
- [ ] Handles 2-10 speakers effectively
- [ ] Speaker identification is >80% accurate

**Technical Notes**:
- FluidAudio DiarizerManager
- Store speaker embeddings in SQLite
- UI: Click speaker label to rename

---

### US-1.4: Get Meeting Summary
**Priority**: High  
**Complexity**: Medium  
**Effort**: 20 hours

**As a** meeting participant  
**I want** an AI-generated summary after the meeting  
**So that** I can quickly review key points without reading the entire transcript

**Acceptance Criteria**:
- [ ] Summary is generated automatically when meeting ends
- [ ] Summary includes: key topics, decisions, action items, participants
- [ ] Summary is formatted in markdown
- [ ] I can regenerate the summary if I'm not satisfied
- [ ] I can edit the summary manually
- [ ] Summary is saved to my knowledge base
- [ ] Summary is also saved to Obsidian vault (if configured)
- [ ] Generation takes <30 seconds for a 1-hour meeting

**Technical Notes**:
- Use LM Studio or Ollama API
- Model: Qwen3 4B or 8B
- Prompt template for structured output
- Save to SQLite and Obsidian

---

### US-1.5: Extract Action Items Automatically
**Priority**: Medium  
**Complexity**: Medium  
**Effort**: 20 hours

**As a** meeting participant  
**I want** action items automatically detected and extracted  
**So that** I don't forget commitments made during the meeting

**Acceptance Criteria**:
- [ ] System detects commitment phrases ("I will...", "Let's...", "We need to...")
- [ ] Each action item shows: description, assignee (if mentioned), deadline (if mentioned)
- [ ] Action items are added to my task list
- [ ] I can review and confirm/edit/delete detected items
- [ ] Action items are highlighted in the transcript
- [ ] Each item has a confidence score
- [ ] I can manually add action items if system misses any

**Technical Notes**:
- LLM with structured output (JSON)
- Parse into task objects
- Link to meeting via meeting_id

---

### US-1.6: Use Floating Meeting HUD
**Priority**: Medium  
**Complexity**: High  
**Effort**: 35 hours

**As a** meeting participant  
**I want** a floating window that shows transcription and AI suggestions  
**So that** I can see relevant information without switching away from the meeting

**Acceptance Criteria**:
- [ ] Window floats above all other applications
- [ ] Window is semi-transparent and doesn't obstruct the meeting
- [ ] I can resize and move the window
- [ ] Real-time transcription is displayed
- [ ] AI suggestions appear based on conversation context
- [ ] I can quickly create tasks or notes from the HUD
- [ ] I can hide/show the HUD with a keyboard shortcut
- [ ] Window position is remembered between sessions
- [ ] HUD is minimal and unobtrusive

**Technical Notes**:
- Tauri multi-window API
- NSWindow.level = .floating (macOS)
- Transparent titlebar
- IPC for real-time updates

---

## Epic 2: Personal Knowledge Management

### US-2.1: Create and Edit Notes
**Priority**: High  
**Complexity**: Low  
**Effort**: 15 hours

**As a** knowledge worker  
**I want** to create and edit notes in markdown  
**So that** I can capture ideas and information in a structured format

**Acceptance Criteria**:
- [ ] I can create a new note with a title
- [ ] I can write content in markdown format
- [ ] I can see a live preview of the rendered markdown
- [ ] I can edit existing notes
- [ ] I can delete notes (with confirmation)
- [ ] Notes auto-save (no manual save button)
- [ ] I can add tags to notes
- [ ] I can link notes together using [[wiki-style links]]

**Technical Notes**:
- SQLite: notes table
- pulldown-cmark for markdown parsing
- Auto-save: debounced (save after 2 seconds of inactivity)

---

### US-2.2: Search All My Content
**Priority**: High  
**Complexity**: Medium  
**Effort**: 20 hours

**As a** knowledge worker  
**I want** to search across all my notes, meetings, and tasks  
**So that** I can quickly find information when I need it

**Acceptance Criteria**:
- [ ] I can search with a global keyboard shortcut
- [ ] Search results appear instantly (<200ms)
- [ ] Results show context snippets
- [ ] I can filter by type (notes, meetings, tasks)
- [ ] I can filter by date range
- [ ] I can filter by tags
- [ ] Search handles typos (fuzzy matching)
- [ ] Results are ranked by relevance
- [ ] I can navigate results with keyboard

**Technical Notes**:
- SQLite FTS5 for full-text search
- BM25 ranking algorithm
- Debounced search input (300ms)

---

### US-2.3: Integrate with Obsidian
**Priority**: High  
**Complexity**: Medium  
**Effort**: 25 hours

**As an** Obsidian user  
**I want** FocusOn to read and write to my Obsidian vault  
**So that** I can use both apps seamlessly without manual syncing

**Acceptance Criteria**:
- [ ] I can select my Obsidian vault directory
- [ ] FocusOn reads all existing notes on startup
- [ ] New notes I create in FocusOn appear in Obsidian
- [ ] Changes I make in Obsidian appear in FocusOn
- [ ] Obsidian frontmatter (YAML) is preserved
- [ ] Obsidian links [[note]] and tags #tag work correctly
- [ ] File renames and deletions are synced
- [ ] If both apps edit the same file, I'm warned about conflicts

**Technical Notes**:
- notify-rs for file system watching
- pulldown-cmark-frontmatter for YAML parsing
- Last-write-wins conflict resolution
- FSEvents (macOS) for change detection

---

### US-2.4: Visualize Knowledge Graph
**Priority**: Medium  
**Complexity**: Medium  
**Effort**: 30 hours

**As a** knowledge worker  
**I want** to see how my notes, meetings, and tasks are connected  
**So that** I can discover relationships and navigate my knowledge base visually

**Acceptance Criteria**:
- [ ] I can view a graph of all my content
- [ ] Nodes represent notes, meetings, and tasks
- [ ] Edges represent links, references, and tags
- [ ] I can click a node to open it
- [ ] I can filter the graph by type
- [ ] I can search within the graph
- [ ] I can zoom and pan the graph
- [ ] Connected nodes are highlighted when I hover over a node
- [ ] Graph layout is readable (not too cluttered)

**Technical Notes**:
- SQLite recursive CTEs for graph queries
- D3.js or Cytoscape.js for visualization
- Force-directed layout algorithm

---

## Epic 3: AI Assistant

### US-3.1: Chat with AI About My Content
**Priority**: High  
**Complexity**: Medium  
**Effort**: 25 hours

**As a** knowledge worker  
**I want** to chat with an AI that knows my notes and meetings  
**So that** I can ask questions and get answers based on my own knowledge base

**Acceptance Criteria**:
- [ ] I can open a chat interface
- [ ] AI has access to the current document I'm viewing
- [ ] I can ask questions about past meetings ("What did we decide about X?")
- [ ] I can ask the AI to find notes ("Find notes about Y")
- [ ] I can ask the AI to create tasks ("Remind me to...")
- [ ] Responses stream in token-by-token
- [ ] Chat history is saved per session
- [ ] I can clear the context to start fresh
- [ ] AI responses are relevant and accurate

**Technical Notes**:
- Context injection: include current document in system prompt
- RAG: search relevant notes before answering
- SQLite: chat_history table
- Max context: 8K tokens (Qwen3 4B)

---

### US-3.2: Connect to Local LLM
**Priority**: High  
**Complexity**: Medium  
**Effort**: 15 hours

**As a** privacy-conscious user  
**I want** to use a local LLM (not cloud-based)  
**So that** my data stays on my device

**Acceptance Criteria**:
- [ ] FocusOn connects to LM Studio (port 1234) or Ollama (port 11434)
- [ ] System auto-detects which server is running
- [ ] I can select which model to use (Qwen3 4B, Qwen3 VL 8B, etc.)
- [ ] If no server is detected, I see clear setup instructions
- [ ] Connection errors are handled gracefully
- [ ] I can see token usage and generation speed
- [ ] Streaming responses work smoothly

**Technical Notes**:
- OpenAI-compatible API (both servers)
- HTTP client: reqwest (Rust)
- Server-Sent Events (SSE) for streaming
- Config: ~/.focuson/config.json

---

### US-3.3: Get Contextual Suggestions During Meetings
**Priority**: Low  
**Complexity**: High  
**Effort**: 40 hours

**As a** meeting participant  
**I want** AI to suggest relevant information from my knowledge base during the meeting  
**So that** I can reference past decisions and context without searching manually

**Acceptance Criteria**:
- [ ] AI analyzes the real-time transcript
- [ ] Relevant notes and past meetings are suggested
- [ ] Suggestions appear in the floating HUD
- [ ] Suggestions update as the conversation progresses
- [ ] I can click a suggestion to view the full note
- [ ] Each suggestion has a confidence score
- [ ] I can disable suggestions (privacy mode)
- [ ] Suggestions don't slow down transcription

**Technical Notes**:
- Trigger: every 30 seconds or on topic change
- Semantic search: embed transcript chunk, search similar notes
- Embedding model: sentence-transformers (via Ollama)
- **Defer to Phase 2** if time-constrained

---

## Epic 4: Task Management

### US-4.1: Organize Tasks in Projects
**Priority**: Medium  
**Complexity**: Medium  
**Effort**: 25 hours

**As a** knowledge worker  
**I want** to organize tasks in a hierarchy (projects, groups, tasks, subtasks)  
**So that** I can structure my work and see the big picture

**Acceptance Criteria**:
- [ ] I can create projects with names and descriptions
- [ ] I can create action groups within projects
- [ ] I can create tasks within groups or projects
- [ ] I can create subtasks within tasks
- [ ] I can drag-and-drop to reorganize
- [ ] I can indent/outdent to change hierarchy
- [ ] I can collapse/expand groups
- [ ] I can archive completed projects

**Technical Notes**:
- SQLite: tasks table with parent_id (self-referencing)
- Recursive CTEs for subtree queries
- UI: Nested list component

---

### US-4.2: Set Task Attributes
**Priority**: Medium  
**Complexity**: Low  
**Effort**: 15 hours

**As a** task manager  
**I want** to add metadata to tasks (due date, tags, priority, etc.)  
**So that** I can filter and prioritize my work

**Acceptance Criteria**:
- [ ] I can set a due date (when task must be finished)
- [ ] I can set a defer date (when task becomes actionable)
- [ ] I can add multiple tags (e.g., @home, @work, @urgent)
- [ ] I can set priority (high, medium, low)
- [ ] I can set status (not started, in progress, completed, cancelled)
- [ ] I can estimate duration
- [ ] I can add notes (markdown)
- [ ] I can attach files (links)
- [ ] Tasks with defer dates in the future are hidden

**Technical Notes**:
- SQLite: tasks table with columns for each attribute
- Tags: many-to-many (tasks_tags table)
- Defer logic: WHERE defer_date <= CURRENT_DATE

---

### US-4.3: Create Custom Perspectives
**Priority**: Medium  
**Complexity**: Medium  
**Effort**: 20 hours

**As a** task manager  
**I want** to create saved custom views with filters  
**So that** I can focus on specific contexts (e.g., work tasks, urgent tasks)

**Acceptance Criteria**:
- [ ] Built-in perspectives are available: Inbox, Today, Upcoming, Flagged
- [ ] I can create custom perspectives
- [ ] I can filter by: project, tag, due date, defer date, status, priority
- [ ] I can combine filters with AND/OR logic
- [ ] I can save perspectives with names
- [ ] I can quickly switch between perspectives (keyboard shortcut)
- [ ] Each perspective shows task count
- [ ] Perspectives are saved and persist across sessions

**Technical Notes**:
- SQLite: perspectives table (id, name, filter_json)
- Dynamic SQL generation from filter JSON
- UI: Sidebar with perspective list

---

### US-4.4: Quick Capture Tasks
**Priority**: High  
**Complexity**: Low  
**Effort**: 15 hours

**As a** busy professional  
**I want** to quickly capture tasks without interrupting my workflow  
**So that** I don't lose ideas and can stay focused

**Acceptance Criteria**:
- [ ] I can open quick capture with a global keyboard shortcut
- [ ] A floating input field appears (always on top)
- [ ] I type the task and press Enter to save
- [ ] Task goes to Inbox by default
- [ ] I can add tags inline (e.g., "Buy milk @shopping")
- [ ] I can add due dates inline (e.g., "Call John tomorrow")
- [ ] Natural language parsing works for common date phrases
- [ ] Window closes automatically after capture
- [ ] I can configure the keyboard shortcut

**Technical Notes**:
- Tauri window: small, frameless, always-on-top
- Global shortcut: Cmd+Shift+Space (default)
- NLP: regex for @tags and date keywords
- Date parsing: "today", "tomorrow", "next week", "Jan 15"

---

## Epic 5: System & Settings

### US-5.1: Configure Application Settings
**Priority**: Medium  
**Complexity**: Low  
**Effort**: 10 hours

**As a** user  
**I want** to configure application settings  
**So that** I can customize FocusOn to my preferences

**Acceptance Criteria**:
- [ ] I can set Obsidian vault path
- [ ] I can configure LLM server (LM Studio or Ollama)
- [ ] I can select which model to use
- [ ] I can configure keyboard shortcuts
- [ ] I can enable/disable optional features (encryption, etc.)
- [ ] I can set default tags and projects
- [ ] I can configure notification preferences
- [ ] Settings are saved and persist across sessions

**Technical Notes**:
- Config file: ~/.focuson/config.json
- UI: Settings panel (modal or dedicated page)
- Validation: check vault path exists, LLM server reachable

---

### US-5.2: Manage Permissions
**Priority**: High  
**Complexity**: Low  
**Effort**: 10 hours

**As a** user  
**I want** clear guidance on required permissions  
**So that** I understand why they're needed and can grant them confidently

**Acceptance Criteria**:
- [ ] On first launch, I see an onboarding screen explaining permissions
- [ ] Each permission has a clear explanation (why it's needed)
- [ ] I can grant permissions directly from the app (opens System Settings)
- [ ] Permission status is clearly indicated (granted, denied, not requested)
- [ ] If I deny a permission, I see what features won't work
- [ ] I can re-request permissions if I change my mind
- [ ] App doesn't crash if permissions are denied

**Technical Notes**:
- macOS: request microphone, screen recording permissions
- Use AVCaptureDevice.requestAccess (microphone)
- Use CGRequestScreenCaptureAccess (screen recording)
- UI: Permission status indicators

---

### US-5.3: View Application Status
**Priority**: Low  
**Complexity**: Low  
**Effort**: 5 hours

**As a** user  
**I want** to see the application's status (LLM connected, recording active, etc.)  
**So that** I know everything is working correctly

**Acceptance Criteria**:
- [ ] Status bar shows: LLM connection status, recording status, sync status
- [ ] Icons are color-coded (green = good, yellow = warning, red = error)
- [ ] I can click status icons for more details
- [ ] Errors show actionable messages (not just "Error")
- [ ] Status updates in real-time

**Technical Notes**:
- UI: Status bar component (bottom of window)
- Tauri events for status updates
- Icons: recording indicator, LLM connection, Obsidian sync

---

## Story Prioritization

### Must-Have (Phase 1 MVP)
1. US-1.1: Record Meeting Audio (High priority, foundational)
2. US-1.2: See Real-Time Transcription (High priority, core feature)
3. US-1.3: Identify Different Speakers (High priority, differentiator)
4. US-1.4: Get Meeting Summary (High priority, high value)
5. US-2.1: Create and Edit Notes (High priority, foundational)
6. US-2.2: Search All My Content (High priority, essential)
7. US-2.3: Integrate with Obsidian (High priority, key integration)
8. US-3.1: Chat with AI About My Content (High priority, core AI feature)
9. US-3.2: Connect to Local LLM (High priority, foundational)
10. US-4.4: Quick Capture Tasks (High priority, high value)
11. US-5.2: Manage Permissions (High priority, essential for macOS)

### Should-Have (Phase 1 if time permits)
12. US-1.5: Extract Action Items Automatically (Medium priority, high value)
13. US-1.6: Use Floating Meeting HUD (Medium priority, differentiator)
14. US-2.4: Visualize Knowledge Graph (Medium priority, nice-to-have)
15. US-4.1: Organize Tasks in Projects (Medium priority, task management)
16. US-4.2: Set Task Attributes (Medium priority, task management)
17. US-4.3: Create Custom Perspectives (Medium priority, power user feature)
18. US-5.1: Configure Application Settings (Medium priority, essential)

### Could-Have (Defer to Phase 2)
19. US-3.3: Get Contextual Suggestions During Meetings (Low priority, complex)
20. US-5.3: View Application Status (Low priority, polish)

---

## Estimated Total Effort

**Must-Have Stories**: ~245 hours  
**Should-Have Stories**: ~145 hours  
**Could-Have Stories**: ~45 hours

**Total Phase 1**: ~390 hours (at 5 hrs/week = 78 weeks = 18 months)

**Realistic MVP** (Must-Have only): ~245 hours (49 weeks = 12 months)

---

## Story Dependencies

```
US-3.2 (Connect to Local LLM)
  ├─> US-1.4 (Get Meeting Summary)
  ├─> US-1.5 (Extract Action Items)
  ├─> US-3.1 (Chat with AI)
  └─> US-3.3 (Contextual Suggestions)

US-1.1 (Record Meeting Audio)
  ├─> US-1.2 (Real-Time Transcription)
  └─> US-1.3 (Identify Speakers)

US-1.2 (Real-Time Transcription)
  ├─> US-1.4 (Meeting Summary)
  ├─> US-1.5 (Action Items)
  └─> US-1.6 (Floating HUD)

US-2.1 (Create and Edit Notes)
  ├─> US-2.2 (Search)
  ├─> US-2.3 (Obsidian Integration)
  └─> US-2.4 (Knowledge Graph)

US-4.2 (Task Attributes)
  └─> US-4.3 (Custom Perspectives)
```

---

**End of User Stories v1.0**
