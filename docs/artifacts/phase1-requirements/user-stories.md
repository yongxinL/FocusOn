# User Stories: Focuson MVP

**Version**: 1.0  
**Date**: 2026-01-02  
**Phase**: Requirements Analysis

---

## Epic 1: Real-Time Meeting Intelligence

### Story 1.1: Capture Meeting Audio
**As a** professional attending a meeting  
**I want to** capture both my voice and other participants' audio in real-time  
**So that** I can focus on the conversation without worrying about taking notes

**Priority**: Critical  
**Complexity**: High  
**Estimated Effort**: 5 days

**Acceptance Criteria:**
- [ ] System captures microphone audio (user's voice) continuously
- [ ] System captures system audio (other participants) via ScreenCaptureKit
- [ ] Both audio streams are synchronized with <50ms drift
- [ ] Audio quality is 16kHz+ sample rate, suitable for transcription
- [ ] Recording can be started/stopped via HUD control
- [ ] Privacy mode instantly pauses all audio capture
- [ ] Visual indicator shows when recording is active (red dot)
- [ ] No audio dropouts or buffer overruns during 2+ hour meetings
- [ ] Graceful handling if microphone/system audio permission denied
- [ ] Audio buffers are efficiently managed (<100MB RAM for 1-hour meeting)

**Dependencies**: macOS permissions (microphone, screen recording)

**Technical Notes**:
- Use ScreenCaptureKit for system audio (macOS 15.x+)
- Use AVFoundation for microphone input
- Implement circular buffer for audio streaming
- Handle permission requests on first launch

---

### Story 1.2: Real-Time Speech Transcription
**As a** meeting participant  
**I want to** see live transcription of the conversation with minimal delay  
**So that** I can follow along and reference what was said

**Priority**: Critical  
**Complexity**: High  
**Estimated Effort**: 8 days

**Acceptance Criteria:**
- [ ] Transcription appears in HUD within 500ms of speech (95th percentile)
- [ ] Transcription is accurate (>90% word accuracy for clear audio)
- [ ] Punctuation and capitalization are automatically added
- [ ] Transcription continues smoothly for 2+ hour meetings
- [ ] Handles multiple speakers in single audio stream
- [ ] Background noise doesn't cause excessive errors
- [ ] Transcription feed auto-scrolls as new text appears
- [ ] User can manually scroll and auto-scroll resumes at bottom
- [ ] Each transcription segment includes timestamp
- [ ] Transcription is saved to database in real-time (no data loss on crash)
- [ ] CPU usage stays <30% on M1 MacBook Air during transcription
- [ ] Memory usage <1.5GB during active transcription

**Dependencies**: 
- Story 1.1 (audio capture)
- FluidAudio integration
- Parakeet-TDT model downloaded

**Technical Notes**:
- Use FluidAudio framework for ASR
- Implement streaming transcription (not batch)
- Use VAD to optimize processing
- Store transcripts incrementally in SQLite

---

### Story 1.3: Identify Speakers Automatically
**As a** meeting participant  
**I want to** see who is speaking in the transcription  
**So that** I can attribute statements to the correct person

**Priority**: Critical  
**Complexity**: High  
**Estimated Effort**: 6 days

**Acceptance Criteria:**
- [ ] System automatically detects speaker changes in real-time
- [ ] Each speaker is labeled (e.g., "Speaker 1", "Speaker 2")
- [ ] Speaker labels are consistent throughout the meeting
- [ ] Supports 2-10 speakers per meeting
- [ ] User can manually assign names to speaker labels
- [ ] Speaker names persist across meetings (voice recognition)
- [ ] Speaker labels are color-coded in transcription feed
- [ ] Speaker change detection has <5% error rate
- [ ] Speaker embeddings are stored for future recognition
- [ ] User can correct misidentified speakers (re-label segments)

**Dependencies**: 
- Story 1.2 (transcription)
- FluidAudio speaker diarization

**Technical Notes**:
- Use FluidAudio online diarization for real-time
- Store speaker embeddings in database
- Implement speaker matching algorithm
- Allow manual override and corrections

---

### Story 1.4: Floating Meeting HUD
**As a** meeting participant  
**I want to** access meeting tools in an always-on-top window  
**So that** I can use meeting features without switching away from my video call

**Priority**: Critical  
**Complexity**: Medium  
**Estimated Effort**: 7 days

**Acceptance Criteria:**
- [ ] HUD window floats above all other windows (always-on-top)
- [ ] HUD is draggable to any screen position
- [ ] HUD is resizable (min 300x400px, max 800x1200px)
- [ ] HUD position and size persist across sessions
- [ ] HUD has collapsible sections (transcription, suggestions, chat)
- [ ] HUD has minimal mode (slim bar) and expanded mode
- [ ] Keyboard shortcut (Cmd+Shift+M) shows/hides HUD
- [ ] HUD has semi-transparent background option (adjustable opacity)
- [ ] HUD supports dark and light mode (follows system preference)
- [ ] HUD is keyboard-navigable (tab through controls)
- [ ] HUD doesn't block critical screen areas (smart positioning)
- [ ] HUD animations are smooth (60 FPS, <16ms frame time)

**Dependencies**: None (foundational UI)

**Technical Notes**:
- Use Tauri window management APIs
- Implement custom window controls
- Store preferences in local storage
- Ensure accessibility (VoiceOver compatible)

---

### Story 1.5: Meeting Control Strip
**As a** meeting participant  
**I want to** control recording and transcription from the HUD  
**So that** I can manage meeting capture without leaving my workflow

**Priority**: High  
**Complexity**: Low  
**Estimated Effort**: 2 days

**Acceptance Criteria:**
- [ ] Control strip shows Start/Stop recording button
- [ ] Control strip shows transcription on/off toggle
- [ ] Control strip shows Privacy Mode button (pauses all capture)
- [ ] Control strip shows meeting timer (elapsed time)
- [ ] Control strip shows visual recording indicator (red dot when active)
- [ ] All controls are keyboard-accessible
- [ ] Controls have tooltips explaining their function
- [ ] Recording state persists if app crashes (can resume)
- [ ] Privacy mode instantly stops all audio capture and processing
- [ ] Stopping recording triggers summarization workflow

**Dependencies**: 
- Story 1.1 (audio capture)
- Story 1.4 (HUD window)

**Technical Notes**:
- Implement state machine for recording states
- Use Tauri IPC for control commands
- Visual feedback for all state changes

---

### Story 1.6: Live Transcription Feed Display
**As a** meeting participant  
**I want to** view the live transcription in a scrollable feed  
**So that** I can read what was said and reference earlier parts of the conversation

**Priority**: Critical  
**Complexity**: Medium  
**Estimated Effort**: 4 days

**Acceptance Criteria:**
- [ ] Transcription feed displays in real-time as speech occurs
- [ ] Each utterance shows speaker label, timestamp, and text
- [ ] Feed auto-scrolls to show latest transcription
- [ ] User can manually scroll up to read earlier content
- [ ] Auto-scroll resumes when user scrolls to bottom
- [ ] Speakers are color-coded for easy identification
- [ ] Font size is adjustable (small, medium, large)
- [ ] Feed supports search within current meeting transcript
- [ ] User can click text block to create task or note instantly
- [ ] Feed shows "Listening..." indicator when waiting for speech
- [ ] Feed handles long utterances gracefully (word wrap, no overflow)
- [ ] Feed is performant with 2+ hours of transcription (virtual scrolling)

**Dependencies**: 
- Story 1.2 (transcription)
- Story 1.3 (speaker identification)
- Story 1.4 (HUD window)

**Technical Notes**:
- Implement virtual scrolling for performance
- Use efficient text rendering
- Store transcript in memory for current session
- Persist to database incrementally

---

## Epic 2: AI-Powered Meeting Assistance

### Story 2.1: Contextual AI Suggestions
**As a** meeting participant  
**I want to** receive relevant suggestions based on the conversation  
**So that** I can contribute more effectively and recall relevant information

**Priority**: Critical  
**Complexity**: High  
**Estimated Effort**: 10 days

**Acceptance Criteria:**
- [ ] AI analyzes transcription and generates suggestions every 15-30 seconds
- [ ] Suggestions include: related documents, data points, questions to ask, battlecards
- [ ] Maximum 3-5 suggestions displayed at once (most relevant first)
- [ ] Each suggestion shows confidence score or relevance indicator
- [ ] Suggestions are updated based on conversation flow
- [ ] User can dismiss individual suggestions
- [ ] User can copy suggestion to clipboard with one click
- [ ] User can open related document from suggestion
- [ ] Suggestions cite source (which PKM document)
- [ ] Suggestion generation doesn't block UI (<2 seconds)
- [ ] Suggestions are >80% relevant (based on user feedback)
- [ ] User can provide feedback (thumbs up/down) on suggestions
- [ ] Suggestion frequency is configurable (15s, 30s, 60s, manual)

**Dependencies**: 
- Story 1.2 (transcription)
- Story 3.1 (PKM system)
- Story 4.1 (local LLM integration)
- Story 4.2 (Memori integration)

**Technical Notes**:
- Use sliding window of last 2-5 minutes of conversation
- Semantic search against PKM using Memori
- LLM generates suggestions based on context
- Implement relevance ranking algorithm
- Cache suggestions to reduce redundant processing

---

### Story 2.2: AI Chat Panel
**As a** meeting participant  
**I want to** ask the AI questions privately during the meeting  
**So that** I can get quick answers without interrupting the conversation

**Priority**: High  
**Complexity**: Medium  
**Estimated Effort**: 5 days

**Acceptance Criteria:**
- [ ] Chat panel is accessible in HUD (collapsible section)
- [ ] User can type questions in natural language
- [ ] AI responds within 5 seconds
- [ ] AI cites sources from PKM when relevant
- [ ] Chat history is preserved for current meeting
- [ ] Chat is private (not recorded in transcript)
- [ ] User can ask follow-up questions (conversational)
- [ ] Quick prompts available: "Summarize last 5 minutes", "What was the action item?"
- [ ] Chat supports markdown formatting in responses
- [ ] User can copy AI responses to clipboard
- [ ] Chat is keyboard-navigable (Enter to send, Shift+Enter for newline)
- [ ] Chat shows "AI is thinking..." indicator during processing

**Dependencies**: 
- Story 1.4 (HUD window)
- Story 4.1 (local LLM integration)
- Story 4.2 (Memori integration)

**Technical Notes**:
- Use streaming LLM responses for better UX
- Implement conversation context management
- Store chat history in memory (not persisted)
- Use Memori for context retrieval

---

### Story 2.3: Action Item Detection
**As a** meeting participant  
**I want to** automatically detect action items from the conversation  
**So that** I don't miss commitments and can track follow-ups

**Priority**: High  
**Complexity**: Medium  
**Estimated Effort**: 6 days

**Acceptance Criteria:**
- [ ] System detects commitment phrases in real-time ("I will...", "We should...", etc.)
- [ ] Detected action items appear in HUD as suggestions
- [ ] Each action item shows: description, potential assignee, context
- [ ] User can confirm, edit, or dismiss detected action items
- [ ] Confirmed action items are saved to PKM (linked to meeting)
- [ ] Action items include timestamp and speaker who committed
- [ ] System extracts due dates if mentioned ("by Friday", "next week")
- [ ] Action item detection has >85% precision (few false positives)
- [ ] User can manually create action items from any transcript segment
- [ ] Action items are included in meeting summary

**Dependencies**: 
- Story 1.2 (transcription)
- Story 1.3 (speaker identification)
- Story 4.1 (local LLM integration)

**Technical Notes**:
- Use LLM with prompt engineering for detection
- Implement rule-based fallback for common patterns
- Store action items in database with meeting reference
- Future: integrate with task management (Phase 2)

---

### Story 2.4: Question Detection
**As a** meeting participant  
**I want to** be notified when questions are asked  
**So that** I can ensure they are answered and track open questions

**Priority**: Medium  
**Complexity**: Low  
**Estimated Effort**: 3 days

**Acceptance Criteria:**
- [ ] System detects questions in transcription (interrogative words, question marks)
- [ ] Detected questions are highlighted in transcription feed
- [ ] Visual indicator appears when question detected
- [ ] AI suggests potential answers from PKM
- [ ] User can mark questions as answered/unanswered
- [ ] Unanswered questions are included in meeting summary
- [ ] System classifies question types (information, clarification, decision)
- [ ] User can manually flag any statement as a question

**Dependencies**: 
- Story 1.2 (transcription)
- Story 4.1 (local LLM integration)

**Technical Notes**:
- Use regex + LLM for question detection
- Implement question classification
- Track question state (asked, answered, open)

---

### Story 2.5: Meeting Summarization
**As a** meeting participant  
**I want to** receive a structured summary after the meeting ends  
**So that** I can quickly review what was discussed and share with others

**Priority**: Critical  
**Complexity**: Medium  
**Estimated Effort**: 6 days

**Acceptance Criteria:**
- [ ] Summary is automatically generated when recording stops
- [ ] Summary includes: meeting metadata, executive summary, key topics, questions, action items, decisions, next steps
- [ ] Summary generation completes within 30 seconds for 1-hour meeting
- [ ] User can regenerate summary with different prompts
- [ ] Summary is editable before saving
- [ ] Summary is saved to PKM database
- [ ] Summary includes full transcript with timestamps
- [ ] Summary is searchable (full-text and semantic)
- [ ] User can export summary (Markdown, PDF)
- [ ] Summary links to related PKM documents
- [ ] Summary includes speaker list and talk time

**Dependencies**: 
- Story 1.2 (transcription)
- Story 1.3 (speaker identification)
- Story 2.3 (action item detection)
- Story 2.4 (question detection)
- Story 4.1 (local LLM integration)

**Technical Notes**:
- Use LLM with structured prompt for summarization
- Implement template system for summary format
- Store summary as separate document in PKM
- Link summary to original transcript

---

### Story 2.6: Smart Follow-Up Generator
**As a** meeting participant  
**I want to** draft follow-up emails and task lists automatically  
**So that** I can quickly communicate outcomes and next steps

**Priority**: Medium  
**Complexity**: Medium  
**Estimated Effort**: 4 days

**Acceptance Criteria:**
- [ ] Follow-up generator appears after meeting summary is created
- [ ] Generates draft email with: greeting, summary, action items, next steps, closing
- [ ] Email is personalized based on participants
- [ ] User can edit draft before sending (copy to clipboard)
- [ ] Generates task list with dependencies mapped
- [ ] User can save tasks to PKM (future: to task manager)
- [ ] Follow-up content is based on meeting summary
- [ ] User can choose tone (formal, casual, brief, detailed)
- [ ] Generated content is saved with meeting record

**Dependencies**: 
- Story 2.5 (meeting summarization)
- Story 4.1 (local LLM integration)

**Technical Notes**:
- Use LLM with email/task generation prompts
- Implement template system for different tones
- Store generated content in PKM

---

## Epic 3: Personal Knowledge Management (PKM)

### Story 3.1: PKM Core System
**As a** user  
**I want to** store and organize all my meeting records, notes, and documents in one place  
**So that** I can easily find and reference information later

**Priority**: Critical  
**Complexity**: High  
**Estimated Effort**: 8 days

**Acceptance Criteria:**
- [ ] PKM stores meeting records (audio, transcripts, summaries)
- [ ] PKM stores notes (Markdown-formatted)
- [ ] PKM stores documents (imported files, links)
- [ ] All content is stored in local SQLite database
- [ ] Content is organized by type, date, tags, categories
- [ ] User can create, read, update, delete (CRUD) all content
- [ ] User can bulk operations (tag, delete, export multiple items)
- [ ] Database is backed up automatically every 24 hours
- [ ] Database supports full-text search (SQLite FTS5)
- [ ] Database supports recursive queries for relationships (CTEs)
- [ ] Database is encrypted (optional, user-provided passphrase)
- [ ] Database location: `~/Library/Application Support/Focuson/focuson.db`

**Dependencies**: None (foundational)

**Technical Notes**:
- Design normalized database schema
- Implement migration system for schema updates
- Use SQLite FTS5 for full-text search
- Use SQLCipher for optional encryption
- Implement backup rotation (keep last 7 backups)

---

### Story 3.2: Full-Text Search
**As a** user  
**I want to** search all my content by keywords  
**So that** I can quickly find specific information

**Priority**: Critical  
**Complexity**: Medium  
**Estimated Effort**: 4 days

**Acceptance Criteria:**
- [ ] Search box is prominently displayed in main window
- [ ] Search returns results within 200ms for 1000+ items
- [ ] Search supports Boolean operators (AND, OR, NOT)
- [ ] Search supports phrase search ("exact phrase")
- [ ] Search supports wildcards (meet*, *ing)
- [ ] Search results are ranked by relevance
- [ ] Search results show snippet with highlighted terms
- [ ] Search results include metadata (date, type, tags)
- [ ] User can filter results by type, date range, tags
- [ ] Search supports keyboard shortcuts (Cmd+F)
- [ ] Search history is saved (recent searches)

**Dependencies**: 
- Story 3.1 (PKM core)

**Technical Notes**:
- Use SQLite FTS5 for full-text indexing
- Implement BM25 ranking algorithm
- Generate snippets with context
- Cache search results for performance

---

### Story 3.3: Semantic Search
**As a** user  
**I want to** search by meaning, not just keywords  
**So that** I can find conceptually related information

**Priority**: High  
**Complexity**: High  
**Estimated Effort**: 7 days

**Acceptance Criteria:**
- [ ] User can perform semantic search using natural language queries
- [ ] Semantic search returns conceptually similar results
- [ ] Semantic search completes within 500ms
- [ ] Results are ranked by semantic similarity
- [ ] User can toggle between full-text and semantic search
- [ ] Semantic search uses vector embeddings (Memori)
- [ ] Embeddings are generated for all PKM content
- [ ] Embeddings are updated when content changes
- [ ] Semantic search works offline (no internet required)

**Dependencies**: 
- Story 3.1 (PKM core)
- Story 4.2 (Memori integration)

**Technical Notes**:
- Use Memori for vector storage and retrieval
- Generate embeddings using local model
- Implement cosine similarity ranking
- Store embeddings in SQLite or separate vector DB

---

### Story 3.4: Tags and Categories
**As a** user  
**I want to** organize content with tags and categories  
**So that** I can group related items and filter by topic

**Priority**: Medium  
**Complexity**: Low  
**Estimated Effort**: 3 days

**Acceptance Criteria:**
- [ ] User can create hierarchical tags (parent/child)
- [ ] User can assign multiple tags to any item
- [ ] User can create custom categories
- [ ] Tags and categories are displayed in sidebar
- [ ] Clicking tag/category filters content
- [ ] User can rename, merge, delete tags
- [ ] System suggests tags based on content (auto-tagging)
- [ ] Tags support autocomplete when typing
- [ ] Tag usage count is displayed
- [ ] Unused tags can be bulk-deleted

**Dependencies**: 
- Story 3.1 (PKM core)

**Technical Notes**:
- Implement many-to-many relationship for tags
- Use LLM for auto-tagging suggestions
- Store tag hierarchy in database

---

### Story 3.5: Backlinks (Bidirectional Connections)
**As a** user  
**I want to** see connections between related items  
**So that** I can navigate my knowledge graph

**Priority**: Medium  
**Complexity**: Medium  
**Estimated Effort**: 5 days

**Acceptance Criteria:**
- [ ] User can create links between any two items
- [ ] Links are bidirectional (show in both items)
- [ ] Backlinks are displayed in item detail view
- [ ] User can navigate via backlinks (click to open)
- [ ] System auto-detects potential links (similar content)
- [ ] User can confirm or dismiss suggested links
- [ ] Links can have types (related, references, contradicts)
- [ ] Orphaned items (no links) are highlighted
- [ ] User can bulk-link items

**Dependencies**: 
- Story 3.1 (PKM core)

**Technical Notes**:
- Implement graph data structure in SQLite
- Use recursive CTEs for graph queries
- Use semantic similarity for link suggestions
- Future: visual graph view (post-MVP)

---

### Story 3.6: Preview Panel
**As a** user  
**I want to** quickly preview items without opening them fully  
**So that** I can browse content efficiently

**Priority**: Low  
**Complexity**: Low  
**Estimated Effort**: 2 days

**Acceptance Criteria:**
- [ ] Hovering over item shows preview tooltip
- [ ] Preview shows: title, snippet, metadata, tags
- [ ] Preview appears within 200ms
- [ ] Preview supports markdown rendering
- [ ] User can click to open full view
- [ ] Preview is keyboard-accessible (Tab + Space)
- [ ] Preview shows related items (backlinks)

**Dependencies**: 
- Story 3.1 (PKM core)

**Technical Notes**:
- Implement tooltip component
- Lazy-load preview content
- Cache previews for performance

---

## Epic 4: AI Infrastructure

### Story 4.1: Local LLM Integration
**As a** user  
**I want to** use AI features without internet  
**So that** my data stays private and I can work offline

**Priority**: Critical  
**Complexity**: High  
**Estimated Effort**: 6 days

**Acceptance Criteria:**
- [ ] System auto-detects LM Studio or Ollama running locally
- [ ] System connects to LLM via HTTP API
- [ ] User can configure LLM endpoint in settings
- [ ] System supports multiple models (Qwen, Llama, Gemma)
- [ ] User can select preferred model in settings
- [ ] System falls back between LM Studio and Ollama
- [ ] System shows LLM status (connected, disconnected, error)
- [ ] System handles LLM unavailability gracefully (error messages)
- [ ] System retries failed requests with exponential backoff
- [ ] System uses streaming responses for better UX
- [ ] System caches prompts to reduce redundant calls
- [ ] System configures temperature, max tokens, context window

**Dependencies**: None (foundational)

**Technical Notes**:
- Implement HTTP client for LM Studio/Ollama APIs
- Use OpenAI-compatible API format
- Implement retry logic and error handling
- Store LLM settings in local config
- Monitor LLM performance and latency

---

### Story 4.2: Memori Integration (AI Memory)
**As a** user  
**I want to** have AI remember context across conversations  
**So that** I get more relevant and personalized responses

**Priority**: Critical  
**Complexity**: High  
**Estimated Effort**: 8 days

**Acceptance Criteria:**
- [ ] Memori is integrated for vector-based memory storage
- [ ] All PKM content is embedded and stored in Memori
- [ ] Embeddings are generated using local model (no internet)
- [ ] Embeddings are updated when content changes
- [ ] AI queries retrieve relevant context from Memori
- [ ] Context retrieval completes within 500ms
- [ ] Retrieved context is ranked by relevance
- [ ] User can configure context window size (number of items)
- [ ] Memory supports episodic (events) and semantic (facts) types
- [ ] Old/irrelevant memories can be pruned (configurable retention)
- [ ] Memory storage is local (SQLite or separate DB)

**Dependencies**: 
- Story 3.1 (PKM core)
- Story 4.1 (local LLM integration)

**Technical Notes**:
- Integrate Memori Rust crate
- Use local embedding model (e.g., all-MiniLM-L6-v2)
- Store vectors in SQLite with vector extension or separate DB
- Implement RAG (Retrieval-Augmented Generation) pipeline
- Optimize embedding generation for performance

---

### Story 4.3: FluidAudio Integration (Swift-Tauri Bridge)
**As a** developer  
**I want to** integrate FluidAudio into Tauri  
**So that** I can use best-in-class ASR on macOS

**Priority**: Critical  
**Complexity**: High  
**Estimated Effort**: 10 days

**Acceptance Criteria:**
- [ ] MacHelper Swift module is created
- [ ] FluidAudio framework is integrated into MacHelper
- [ ] MacHelper exposes ASR, diarization, VAD APIs to Tauri via IPC
- [ ] Audio data is efficiently transferred between Swift and Rust
- [ ] Memory is properly managed across language boundaries
- [ ] Parakeet-TDT model is downloaded on first run
- [ ] Models are stored locally (~500MB-2GB)
- [ ] FluidAudio APIs are callable from Tauri frontend (TypeScript)
- [ ] Error handling works across Swift-Rust boundary
- [ ] Performance is acceptable (<500ms transcription latency)
- [ ] Memory usage is reasonable (<1GB for FluidAudio)

**Dependencies**: None (foundational)

**Technical Notes**:
- Create Tauri plugin for Swift bridge
- Use Tauri IPC for communication
- Implement efficient audio buffer transfer (shared memory?)
- Handle Swift exceptions in Rust
- Test thoroughly for memory leaks
- Document API for frontend developers

---

## Epic 5: Integration & Usability

### Story 5.1: Obsidian Vault Integration
**As a** user  
**I want to** access my Obsidian notes in Focuson  
**So that** I can leverage my existing knowledge base

**Priority**: Medium  
**Complexity**: Medium  
**Estimated Effort**: 5 days

**Acceptance Criteria:**
- [ ] User can configure Obsidian vault path in settings
- [ ] System reads all Markdown files from vault
- [ ] System parses Obsidian-specific syntax (wikilinks, tags, frontmatter)
- [ ] Obsidian notes appear in PKM alongside Focuson content
- [ ] System watches vault for changes (file system monitoring)
- [ ] Changes in Obsidian are reflected in Focuson within 5 seconds
- [ ] System respects `.obsidian` folder (doesn't modify)
- [ ] System preserves Obsidian formatting when displaying
- [ ] User can search Obsidian notes via Focuson search
- [ ] System handles large vaults (1000+ notes) efficiently
- [ ] System operates in read-only mode by default
- [ ] Optional: Write meeting notes to vault (configurable path)

**Dependencies**: 
- Story 3.1 (PKM core)

**Technical Notes**:
- Use file system watcher (e.g., notify crate)
- Implement Obsidian Markdown parser
- Handle wikilinks, tags, frontmatter, embeds
- Index Obsidian content in SQLite
- Avoid modifying Obsidian files (read-only)

---

### Story 5.2: Accessibility (WCAG 2.1 AA)
**As a** user with disabilities  
**I want to** use Focuson with assistive technologies  
**So that** I can be productive regardless of my abilities

**Priority**: High  
**Complexity**: Medium  
**Estimated Effort**: 6 days

**Acceptance Criteria:**
- [ ] All UI elements are keyboard-navigable (Tab, Arrow keys)
- [ ] Focus indicators are clearly visible (2px outline)
- [ ] Screen reader (VoiceOver) announces all elements correctly
- [ ] Color contrast meets WCAG AA standards (4.5:1 minimum)
- [ ] Text is resizable up to 200% without loss of functionality
- [ ] No flashing content (seizure risk)
- [ ] Form inputs have associated labels
- [ ] Error messages are announced by screen reader
- [ ] Keyboard shortcuts don't conflict with system shortcuts
- [ ] User can customize keyboard shortcuts
- [ ] Tooltips and help text are accessible
- [ ] ARIA attributes are correctly applied

**Dependencies**: All UI stories

**Technical Notes**:
- Test with VoiceOver on macOS
- Use semantic HTML elements
- Apply ARIA roles and properties
- Conduct accessibility audit
- Follow WCAG 2.1 AA guidelines

---

### Story 5.3: Onboarding & Setup
**As a** new user  
**I want to** be guided through initial setup  
**So that** I can start using Focuson quickly

**Priority**: Medium  
**Complexity**: Low  
**Estimated Effort**: 3 days

**Acceptance Criteria:**
- [ ] First launch shows welcome screen
- [ ] Setup wizard guides through: permissions, LLM setup, Obsidian vault (optional)
- [ ] System checks for LM Studio/Ollama and guides installation if missing
- [ ] System requests microphone and screen recording permissions
- [ ] System downloads required models (Parakeet-TDT, embeddings)
- [ ] System shows progress during model download
- [ ] User can skip optional steps (Obsidian integration)
- [ ] Setup wizard is dismissible (can complete later)
- [ ] Tutorial overlay highlights key features after setup
- [ ] User can replay tutorial from Help menu

**Dependencies**: All foundational stories

**Technical Notes**:
- Implement multi-step wizard component
- Store setup completion state
- Provide clear instructions and links
- Handle setup errors gracefully

---

### Story 5.4: Settings & Preferences
**As a** user  
**I want to** customize Focuson to my preferences  
**So that** it works the way I want

**Priority**: Medium  
**Complexity**: Low  
**Estimated Effort**: 3 days

**Acceptance Criteria:**
- [ ] Settings panel is accessible from main window
- [ ] Settings include: LLM endpoint, model selection, Obsidian vault path, audio devices, keyboard shortcuts, appearance (dark/light), transcription language, suggestion frequency, backup location, encryption passphrase
- [ ] Settings are saved immediately (no "Save" button needed)
- [ ] Settings are validated (e.g., valid file paths)
- [ ] User can reset to defaults
- [ ] Settings are stored in local config file
- [ ] Settings are backed up with database

**Dependencies**: All feature stories

**Technical Notes**:
- Use Tauri config storage
- Implement settings validation
- Provide sensible defaults
- Document all settings

---

## Epic 6: Performance & Reliability

### Story 6.1: Performance Optimization
**As a** user  
**I want to** Focuson to be fast and responsive  
**So that** it doesn't slow down my workflow

**Priority**: High  
**Complexity**: High  
**Estimated Effort**: 8 days

**Acceptance Criteria:**
- [ ] Transcription latency <500ms (95th percentile)
- [ ] AI suggestion generation <2 seconds
- [ ] Search results <200ms for 1000+ items
- [ ] UI frame rate 60 FPS (no jank)
- [ ] Memory usage <2GB during active meeting
- [ ] CPU usage <30% average on M1 MacBook Air
- [ ] Startup time <3 seconds cold start
- [ ] Database queries <100ms for complex queries
- [ ] No memory leaks (stable memory over time)
- [ ] Efficient audio buffer management
- [ ] Lazy loading for large content lists
- [ ] Virtual scrolling for long transcripts

**Dependencies**: All feature stories

**Technical Notes**:
- Profile with Instruments (Xcode)
- Optimize database queries (indexes, query plans)
- Use Web Workers for heavy processing
- Implement caching strategies
- Optimize audio pipeline
- Monitor performance metrics

---

### Story 6.2: Error Handling & Recovery
**As a** user  
**I want to** Focuson to handle errors gracefully  
**So that** I don't lose data or get stuck

**Priority**: High  
**Complexity**: Medium  
**Estimated Effort**: 4 days

**Acceptance Criteria:**
- [ ] No crashes during 2+ hour meetings (99.9% reliability)
- [ ] Data is saved incrementally (no loss on crash)
- [ ] System auto-restarts failed components
- [ ] Clear error messages explain what went wrong
- [ ] User can report errors (local logs)
- [ ] System recovers from LLM unavailability
- [ ] System recovers from audio device disconnection
- [ ] System handles disk full gracefully
- [ ] System handles permission revocation
- [ ] Automatic backups prevent data loss

**Dependencies**: All feature stories

**Technical Notes**:
- Implement comprehensive error handling
- Use try-catch blocks appropriately
- Log errors with context
- Implement auto-recovery mechanisms
- Test failure scenarios

---

### Story 6.3: Security & Privacy
**As a** user  
**I want to** my data to be secure and private  
**So that** I can trust Focuson with sensitive information

**Priority**: Critical  
**Complexity**: Medium  
**Estimated Effort**: 5 days

**Acceptance Criteria:**
- [ ] All data processing is local (no cloud by default)
- [ ] No telemetry or analytics sent to external servers
- [ ] Database encryption is available (optional, user-enabled)
- [ ] Audio recordings are encrypted (AES-256)
- [ ] Encryption passphrase is stored in macOS Keychain
- [ ] Application is code-signed with Apple Developer ID
- [ ] Application requests minimum necessary permissions
- [ ] User can review and revoke permissions
- [ ] No PII is collected without explicit consent
- [ ] Security audit is conducted before release

**Dependencies**: All feature stories

**Technical Notes**:
- Use SQLCipher for database encryption
- Use CryptoKit for audio encryption
- Store keys in macOS Keychain
- Follow Apple security best practices
- Document security architecture

---

## Summary

**Total Stories**: 30  
**Critical Priority**: 15  
**High Priority**: 8  
**Medium Priority**: 6  
**Low Priority**: 1

**Estimated Total Effort**: ~150 days (single developer)

**MVP Epics**:
1. Real-Time Meeting Intelligence (6 stories, ~32 days)
2. AI-Powered Meeting Assistance (6 stories, ~35 days)
3. Personal Knowledge Management (6 stories, ~29 days)
4. AI Infrastructure (3 stories, ~24 days)
5. Integration & Usability (4 stories, ~17 days)
6. Performance & Reliability (3 stories, ~17 days)

**Critical Path**:
1. FluidAudio Integration (Story 4.3)
2. Audio Capture (Story 1.1)
3. Real-Time Transcription (Story 1.2)
4. Speaker Diarization (Story 1.3)
5. Floating HUD (Story 1.4)
6. PKM Core (Story 3.1)
7. Local LLM Integration (Story 4.1)
8. Memori Integration (Story 4.2)
9. Contextual AI Suggestions (Story 2.1)
10. Meeting Summarization (Story 2.5)

---

**End of User Stories**
