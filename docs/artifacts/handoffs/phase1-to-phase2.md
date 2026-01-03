# Phase Handoff: Requirements → Planning & Architecture

**Handoff Date**: 2026-01-04  
**From**: Phase 1 (Requirements Analysis)  
**To**: Phase 2 (Planning & Architecture)  
**Project**: FocusOn - AI-Powered Meeting Intelligence & PKM  
**Status**: Ready for Phase 2

---

## Summary

Phase 1 requirements analysis is **complete**. We have gathered comprehensive requirements for FocusOn, a macOS-native application that combines intelligent meeting assistance with personal knowledge management. The project is ambitious but achievable with the right approach, leveraging FluidAudio for audio processing, local LLMs for AI features, and Obsidian integration for PKM.

**Key Accomplishments**:
- ✅ Detailed requirements specification (FR-1 through FR-6)
- ✅ Skill assessment (junior developer, part-time, 5 hrs/week)
- ✅ Technology stack verification (Tauri v2, FluidAudio, Ollama/LM Studio)
- ✅ User stories with acceptance criteria (20 stories, prioritized)
- ✅ Specialist consultations (UX, Security, Performance)
- ✅ Risk assessment and mitigation strategies
- ✅ Realistic timeline estimate (12-18 months for MVP)

---

## Key Artifacts

### Requirements Documents
1. **requirements-spec.md** v1.0 (DRAFT)
   - Location: `docs/artifacts/phase1-requirements/requirements-spec.md`
   - 6 functional requirement categories (FR-1 to FR-6)
   - 5 non-functional requirement categories (NFR-1 to NFR-5)
   - Technical constraints, dependencies, assumptions
   - Out of scope items clearly defined

2. **requirements-summary.md** v1.0
   - Location: `docs/artifacts/phase1-requirements/requirements-summary.md`
   - Executive summary with one-line requirement (north star)
   - Core features, technical highlights, success metrics
   - Timeline estimate and deferred features

3. **user-stories.md** v1.0
   - Location: `docs/artifacts/phase1-requirements/user-stories.md`
   - 20 user stories across 5 epics
   - Acceptance criteria for each story
   - Priority and complexity ratings
   - Estimated effort (total: ~390 hours)

4. **skill-assessment.md** v1.0
   - Location: `docs/artifacts/phase1-requirements/skill-assessment.md`
   - Team profile (junior, solo, part-time)
   - Technology familiarity matrix
   - Learning budget (140-205 hours)
   - Risk assessment and recommendations

5. **specialist-recommendations.md** v1.0
   - Location: `docs/artifacts/phase1-requirements/specialist-recommendations.md`
   - UX recommendations (8 critical issues)
   - Security recommendations (7 critical issues)
   - Performance recommendations (7 critical issues)
   - Implementation priorities

---

## One-Line Requirement (North Star)

**"Knowledge workers need intelligent meeting assistance with integrated task management to capture insights and maintain productivity without manual note-taking."**

This statement guides all technical decisions and serves as the project's north star.

---

## Core Features (Phase 1 MVP)

### Must-Have Features
1. ✅ **Meeting Intelligence**
   - Real-time transcription (<2s latency) with FluidAudio
   - Speaker diarization (identify who said what)
   - AI-generated summaries (key topics, decisions, action items)
   - System-wide audio capture (ScreenCaptureKit)
   - Action item detection (automatic task creation)

2. ✅ **Personal Knowledge Management**
   - Markdown notes (create, edit, search)
   - Obsidian integration (bidirectional sync)
   - Full-text search (SQLite FTS5, <200ms)
   - Knowledge graph (visualize connections)
   - File watching (auto-sync with Obsidian vault)

3. ✅ **AI Assistant**
   - Local LLM integration (LM Studio or Ollama)
   - Contextual chat (AI knows your notes and meetings)
   - Qwen3 4-8B models (fast, accurate, privacy-focused)
   - Streaming responses (token-by-token generation)

4. ✅ **Task Management (Simplified)**
   - Quick capture (global keyboard shortcut)
   - Task hierarchy (projects, groups, tasks, subtasks)
   - Rich metadata (due dates, defer dates, tags, priority)
   - Custom perspectives (saved filtered views)

### Should-Have Features (if time permits)
5. ⚠️ **Floating Meeting HUD**
   - Always-on-top overlay window
   - Real-time transcription display
   - AI suggestions (battlecards)
   - Quick action buttons

6. ⚠️ **Advanced Features**
   - Knowledge graph visualization
   - Calendar integration (read-only)
   - Habit tracking (basic)

---

## Technology Stack (Verified Latest Versions)

### Core Framework
- **Tauri**: v2 (latest stable)
  - Multi-window support ✅
  - Transparent titlebar (macOS) ✅
  - Floating overlay windows ✅
  - IPC events for real-time updates ✅

### Frontend
- **TypeScript**: 5.6+
- **HTML/CSS**: Vanilla (no framework initially)
- **Vite**: 6.0+ (build tool)

### Backend (Rust)
- **Rust**: 1.92+ (2021 edition)
- **rusqlite**: Latest (SQLite bindings)
- **tokio**: Latest (async runtime)
- **serde**: Latest (serialization)
- **reqwest**: Latest (HTTP client for LLM API)
- **notify**: Latest (file system watcher)
- **pulldown-cmark**: Latest (markdown parser)

### Audio Layer (Swift)
- **Swift**: 5.9+
- **FluidAudio**: Latest (ASR, diarization, VAD)
  - Real-time streaming ASR ✅
  - Speaker diarization (17.7% DER) ✅
  - Voice Activity Detection ✅
  - Low latency (~200ms RTF) ✅
- **AVFoundation**: Audio capture
- **ScreenCaptureKit**: System audio capture
- **Core ML**: ML model inference

### AI/LLM
- **LM Studio**: Latest (preferred)
- **Ollama**: Latest (fallback)
- **Qwen3**: 4B or 8B models
- **OpenAI-compatible API**: Both servers support

### Database
- **SQLite**: 3.40+
- **FTS5 extension**: Full-text search
- **JSON1 extension**: JSON support
- **SQLCipher** (optional): Encryption

---

## Important Context for Phase 2

### Team Profile
- **Experience Level**: Junior (0-2 years)
- **Team Size**: Solo developer
- **Availability**: Part-time (5 hours/week)
- **Timeline**: Flexible (12-18 months realistic for MVP)

### Technology Familiarity
- ✅ **SQLite/Database**: Expert (major advantage)
- ⚠️ **TypeScript**: Somewhat familiar
- ❌ **Rust/Tauri**: Unfamiliar (learning required)
- ❌ **Swift/macOS APIs**: Unfamiliar (learning required)
- ⚠️ **Audio/ML**: Somewhat familiar

### Learning Budget
- **Total learning time**: 140-205 hours (~30% of project)
- **Rust fundamentals**: 40-60 hours
- **Tauri framework**: 20-30 hours
- **Swift + bridging**: 30-40 hours
- **macOS APIs**: 20-30 hours
- **FluidAudio integration**: 15-20 hours

### Architecture Implications
Given junior level and unfamiliarity with key technologies:
- Use well-established patterns and libraries
- Avoid custom implementations where libraries exist
- Provide extensive inline documentation
- Include step-by-step setup guides
- Leverage SQLite expertise for data modeling
- Follow reference implementations closely

---

## Critical Decisions Made

### Decision #1: Technology Stack
**Decision**: Use Tauri v2 + Rust + Swift (FluidAudio) + TypeScript

**Rationale**:
- Tauri v2 provides multi-window support (floating HUD)
- FluidAudio handles complex audio processing (ASR, diarization)
- Rust provides performance and safety
- Swift required for macOS audio APIs
- TypeScript familiar to developer

**Alternatives Considered**:
- Electron: Rejected (too heavy, worse performance)
- Native Swift: Rejected (developer unfamiliar with Swift)
- Python: Rejected (no good desktop framework for macOS)

**Implications**:
- Learning curve for Rust and Swift
- Swift-Rust bridge required (Tauri plugin)
- macOS-only (no cross-platform)

---

### Decision #2: Local-First AI
**Decision**: Use local LLM (LM Studio or Ollama) with Qwen3 4-8B models

**Rationale**:
- Privacy-focused (no cloud required)
- Offline capability
- No API costs
- User controls data

**Alternatives Considered**:
- Cloud AI (OpenAI, Anthropic): Rejected (privacy concerns, costs)
- Larger models (13B+): Rejected (memory constraints)
- Smaller models (<4B): Rejected (accuracy concerns)

**Implications**:
- Requires user to install LM Studio or Ollama
- Requires user to download models (~3-5GB)
- Performance depends on user's hardware (M1+ required)

---

### Decision #3: Obsidian Integration
**Decision**: Direct file system access to Obsidian vault (read/write)

**Rationale**:
- Seamless integration with existing workflow
- No manual sync required
- Preserves Obsidian features (frontmatter, links, tags)

**Alternatives Considered**:
- Separate database with export: Rejected (manual sync burden)
- Obsidian plugin: Rejected (requires Obsidian to be running)

**Implications**:
- File system permissions required
- File watching for real-time sync
- Conflict resolution needed (last-write-wins)

---

### Decision #4: MVP Scope
**Decision**: Focus on meeting intelligence + PKM + AI assistant (defer advanced features)

**Rationale**:
- Core value proposition is meeting transcription + knowledge management
- Floating HUD is complex (defer if time-constrained)
- Task management simplified (not full OmniFocus clone)
- Habit tracking deferred to Phase 2

**Alternatives Considered**:
- Full feature set: Rejected (unrealistic for solo junior developer)
- Meeting-only: Rejected (not differentiated enough)

**Implications**:
- 12-18 months for MVP (realistic)
- Can add advanced features in Phase 2
- Focus on core workflow first

---

## Specialist Recommendations Summary

### UX (User Experience)
**Critical**:
1. ✅ Staged permission onboarding (microphone first, then screen recording)
2. ✅ Adaptive floating HUD (compact/expanded modes, auto-hide)
3. ✅ Clear transcription states (volatile vs. confirmed text)
4. ✅ Post-meeting speaker renaming (don't interrupt flow)
5. ✅ Smart quick capture (context detection, app blacklist)
6. ✅ Accessibility (VoiceOver, keyboard navigation, WCAG 2.1 AA)

**Key Insight**: Focus on progressive disclosure and accessibility from day one.

---

### Security
**Critical**:
1. ✅ Data encryption (SQLCipher for database, AES-256 for recordings)
2. ✅ Scoped audio permissions (selective app capture, not system-wide)
3. ✅ Secure API key storage (macOS Keychain)
4. ✅ Biometric data handling (speaker embeddings as sensitive data)
5. ✅ Data retention controls (auto-deletion, manual purge)
6. ✅ Code signing (Developer ID, notarization)

**Key Insight**: Encrypt sensitive data by default, scope permissions appropriately.

---

### Performance
**Critical**:
1. ✅ Memory optimization (quantized models Q4_0, circular buffers)
2. ✅ Async audio pipeline (non-blocking transcription)
3. ✅ Database connection pooling (r2d2, separate read/write)
4. ✅ File watching optimization (debounced, ignore patterns)
5. ✅ LLM streaming (progressive inference, progress indication)

**Key Insight**: Use quantized models (Q4_0) to fit in 2GB memory budget.

**Performance Targets**:
- Memory: <2GB during active meeting (1.2GB model + 800MB app)
- Transcription latency: <2 seconds (P95)
- Search: <200ms for 10K notes
- Startup: <3 seconds

---

## Risks & Mitigation

### High-Risk Areas

1. **Swift-Rust Bridge** (High complexity)
   - **Risk**: Complex FFI required for audio streaming
   - **Mitigation**: Use Tauri plugin template, follow FluidAudio examples
   - **Contingency**: Simplify to file-based (record first, transcribe later)

2. **Memory Constraints** (2GB limit during meetings)
   - **Risk**: Qwen3 4B requires ~3GB without optimization
   - **Mitigation**: Use quantized models (Q4_0), circular audio buffers
   - **Contingency**: Recommend 8GB model, reduce context size

3. **Learning Curve** (Junior + unfamiliar technologies)
   - **Risk**: Rust/Swift/Tauri learning takes longer than expected
   - **Mitigation**: Allocate 30% time for learning, use reference apps
   - **Contingency**: Defer advanced features (floating HUD, real-time suggestions)

4. **Real-Time Performance** (<2s transcription latency)
   - **Risk**: Audio pipeline may introduce latency spikes
   - **Mitigation**: FluidAudio optimized for low latency, async pipeline
   - **Contingency**: Offer "fast mode" with lower accuracy

---

## Next Actions for Architect (Phase 2)

### Immediate Tasks

1. **Review Requirements Documents**
   - Read requirements-spec.md thoroughly
   - Understand core features and constraints
   - Note skill level implications (junior developer)

2. **Design System Architecture**
   - Define component boundaries (Frontend, Rust Backend, Swift Audio Layer)
   - Design IPC communication (Tauri events)
   - Design Swift-Rust bridge (Tauri plugin)
   - Design database schema (SQLite with FTS5)
   - Design API contracts (Rust ↔ TypeScript, Swift ↔ Rust)

3. **Technology Stack Finalization**
   - Verify Tauri v2 multi-window capabilities
   - Confirm FluidAudio integration approach
   - Select SQLite libraries (rusqlite, GRDB.swift)
   - Choose markdown parser (pulldown-cmark)
   - Select file watcher (notify-rs)

4. **Create Technical Design Documents**
   - System architecture diagram
   - Component interaction diagrams
   - Database schema (ERD)
   - API specifications (OpenAPI/Swagger)
   - Sequence diagrams for key workflows

5. **Plan Implementation Phases**
   - Break down into milestones (Phase 1A, 1B, 1C)
   - Create individual task files (task-001, task-002, etc.)
   - Estimate effort for each task
   - Identify dependencies
   - Create Gantt chart (realistic timeline)

6. **Verify Technology Versions via MCP** (if enabled)
   - Check latest Tauri v2 version
   - Check latest FluidAudio version
   - Check latest Ollama/LM Studio versions
   - Document verified versions in technology-stack.md

7. **Design for Junior Developer**
   - Extensive inline documentation
   - Step-by-step setup guides
   - Code examples for each component
   - Learning resources for Rust, Swift, Tauri
   - Reference implementation links

8. **Validate Design Principles**
   - KISS (Keep It Simple, Stupid)
   - DRY (Don't Repeat Yourself)
   - SOLID principles
   - Use established patterns (no custom frameworks)

---

## Unresolved Items

### Questions for Phase 2 Planning

1. **Swift-Rust Bridge**: What's the best approach for Tauri plugin?
   - Use tauri-plugin-template?
   - FFI directly?
   - Separate process with IPC?

2. **Database Schema**: How to model knowledge graph efficiently?
   - Adjacency list?
   - Nested sets?
   - Closure table?

3. **Audio Pipeline**: How to handle audio streaming from Swift to Rust?
   - Shared memory?
   - IPC (sockets)?
   - Tauri events?

4. **LLM Integration**: How to handle streaming responses?
   - Server-Sent Events (SSE)?
   - WebSockets?
   - Polling?

5. **File Watching**: How to handle large Obsidian vaults (1000+ files)?
   - Debouncing strategy?
   - Batch processing?
   - Incremental indexing?

---

## Reference Materials

### Documentation
- **Tauri v2 Docs**: https://v2.tauri.app
- **FluidAudio**: https://github.com/FluidInference/FluidAudio
- **Rust Book**: https://doc.rust-lang.org/book/
- **SQLite FTS5**: https://www.sqlite.org/fts5.html
- **Ollama API**: https://github.com/ollama/ollama/blob/main/docs/api.md
- **LM Studio**: https://lmstudio.ai/docs

### Reference Applications
- **hyprnote**: https://github.com/fastrepl/hyprnote (meeting recording)
- **VoiceInk**: https://github.com/Beingpax/VoiceInk (macOS voice-to-text)
- **free-cluely**: https://github.com/Prat011/free-cluely (meeting intelligence UI)
- **pluely**: https://github.com/iamsrikanthnani/pluely (meeting assistant)
- **senko**: https://github.com/narcotic-sh/senko (speaker diarization with FluidAudio)

### Community
- **Tauri Discord**: https://discord.gg/tauri
- **Rust Forum**: https://users.rust-lang.org
- **FluidAudio Discussions**: https://github.com/FluidInference/FluidAudio/discussions

---

## Success Criteria for Phase 2

Phase 2 (Planning & Architecture) is considered **successful** if:

1. ✅ System architecture is clearly defined and documented
2. ✅ Component boundaries and interactions are specified
3. ✅ Database schema is designed and validated
4. ✅ API contracts are defined (Rust ↔ TypeScript, Swift ↔ Rust)
5. ✅ Technology stack is finalized with verified versions
6. ✅ Implementation plan is created with realistic milestones
7. ✅ Individual task files are created for Phase 3
8. ✅ Gantt chart shows realistic timeline (12-18 months)
9. ✅ Design principles are validated (KISS, DRY, SOLID)
10. ✅ Architect has high confidence in feasibility

---

## Handoff Checklist

- [x] Requirements specification complete (v1.0 DRAFT)
- [x] User stories created with acceptance criteria
- [x] Skill assessment complete
- [x] Technology stack verified (latest versions via Context7)
- [x] Specialist consultations complete (UX, Security, Performance)
- [x] Requirements summary created with one-line requirement
- [x] Risks identified and mitigation strategies defined
- [x] Timeline estimate provided (12-18 months)
- [x] Reference materials compiled
- [x] Handoff document created

---

## Approval Status

**Requirements Status**: DRAFT (awaiting stakeholder approval)

**Next Step**: User should review requirements-summary.md and approve before proceeding to Phase 2.

**To approve**:
```
User: "I approve the requirements. Proceed to Phase 2."
```

**To request changes**:
```
User: "I need to change [specific requirement]. Please update."
```

---

**Handoff Complete!**

Phase 1 (Requirements Analysis) is complete. Ready to proceed to Phase 2 (Planning & Architecture) upon stakeholder approval.

---

**Document Version**: 1.0  
**Date**: 2026-01-04  
**Status**: Ready for Phase 2
