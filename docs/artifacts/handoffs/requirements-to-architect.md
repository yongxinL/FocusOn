# Phase Handoff: Requirements → Architecture

**From**: Requirements Analysis Phase  
**To**: Planning & Architecture Phase  
**Date**: 2026-01-02  
**Project**: Focuson MVP

---

## Executive Summary

Requirements analysis is complete for **Focuson**, a local-first, AI-powered meeting intelligence application for macOS. The MVP focuses on real-time meeting transcription, AI-driven contextual suggestions, and personal knowledge management (PKM). 

**Scope**: 30 user stories across 6 epics, estimated 150 days single-developer effort.

**Key Challenges Identified**:
1. **Performance**: Real-time AI pipeline on 8GB RAM M1 MacBook Air (achievable with optimization)
2. **Security**: Privacy-first architecture requires encryption, consent workflows, and secure key management
3. **UX**: Floating HUD design needs refinement to avoid screen obstruction and accessibility issues
4. **Integration**: Swift-Tauri bridge for FluidAudio requires careful FFI design

---

## Key Artifacts

### Requirements Documentation
- **Requirements Specification**: `docs/artifacts/phase1-requirements/requirements-spec.md`
  - 16 functional requirements (FR-1 through FR-16)
  - 7 non-functional requirements (NFR-1 through NFR-7)
  - Technical constraints, assumptions, success criteria
  
- **User Stories**: `docs/artifacts/phase1-requirements/user-stories.md`
  - 30 detailed user stories with acceptance criteria
  - 6 epics: Meeting Intelligence, AI Assistance, PKM, AI Infrastructure, Integration, Performance
  - Priority and complexity ratings for each story

### Specialist Consultations
- **UX Assessment**: Floating HUD design validated with 12 recommendations
- **Security Assessment**: Privacy architecture reviewed with 16 security recommendations
- **Performance Assessment**: 8GB RAM feasibility confirmed with 8 optimization strategies

---

## Critical Requirements Summary

### MVP Must-Have Features (Phase 1 Focus)

#### 1. Real-Time Meeting Intelligence
- **Audio Capture** (FR-1): Dual-stream (system + microphone) via ScreenCaptureKit + AVFoundation
- **Speech Transcription** (FR-2): <500ms latency using FluidAudio (Parakeet-TDT model)
- **Speaker Diarization** (FR-3): Real-time speaker identification for 2-10 participants
- **Voice Activity Detection** (FR-4): Optimize processing by detecting speech vs. silence

#### 2. Floating Meeting HUD (FR-5)
- **Always-on-top overlay window** with draggable/resizable interface
- **5 key sections**:
  1. Meeting Control Strip (Start/Stop, Privacy Mode, Timer)
  2. Live Transcription Feed (scrollable, speaker-labeled, clickable)
  3. AI Suggestion Panel (3-5 cards, updated every 15-30s)
  4. Persistent AI Chat Panel (private queries during meeting)
  5. Smart Follow-Up Generator (post-meeting summary/tasks)

#### 3. AI-Powered Assistance
- **Contextual Suggestions** (FR-6): Real-time suggestions from PKM (>80% relevance)
- **Action Item Detection** (FR-7): Auto-extract tasks from conversation
- **Question Detection** (FR-8): Identify and track questions
- **Meeting Summarization** (FR-9): Structured summary with key topics, decisions, action items

#### 4. Personal Knowledge Management (FR-10)
- **Content Types**: Meeting records, notes (Markdown), documents
- **Search**: Full-text (SQLite FTS5) + semantic (Memori/RAG)
- **Organization**: Tags, categories, backlinks (bidirectional connections)
- **Performance**: <200ms search for 1000+ items

#### 5. AI Infrastructure
- **Local LLM Integration** (FR-13): LM Studio/Ollama with Qwen 4B/8B models
- **Memori Integration** (FR-11): Vector-based memory for context retrieval
- **FluidAudio Integration** (FR-14): Swift-Tauri bridge for ASR/diarization/VAD

#### 6. Data Storage (FR-15)
- **SQLite database**: Single file, FTS5 for search, recursive CTEs for graph queries
- **Encryption**: Optional SQLCipher (database) + AES-256 (audio files)
- **Location**: `~/Library/Application Support/Focuson/`

---

## Performance Requirements (Critical)

### Targets (Revised After Performance Assessment)

| Metric | Original Target | Revised Target | Feasibility |
|--------|----------------|----------------|-------------|
| Transcription latency | <500ms | <400ms | ✅ Achievable with Core ML |
| AI suggestion generation | <2s | <2s | ✅ Achievable with 4-bit Qwen 4B |
| Search response | <200ms | <200ms | ✅ Easily achievable |
| UI responsiveness | 60 FPS | 60 FPS | ⚠️ Requires optimization |
| Memory usage | <2GB | <1.8GB | ⚠️ Requires quantization |
| CPU usage (average) | <30% | <55% | ✅ Realistic |
| CPU usage (peak) | - | <85% | ✅ During LLM inference |
| Sustained performance | - | 60+ min | ⚠️ Thermal management needed |

### Key Optimization Strategies (Must Implement)
1. **Model Quantization**: 4-bit LLM (Qwen 4B), 8-bit ASR (Parakeet-TDT)
2. **Sequential Inference**: Never run ASR + LLM simultaneously
3. **Core ML Conversion**: Offload to Neural Engine for 2-3x speedup
4. **Memory Budget Enforcement**: Hard limits per component
5. **Thermal Management**: Adaptive workload reduction when CPU temp >80°C
6. **Audio Pipeline Optimization**: Zero-copy buffers, SIMD acceleration
7. **Adaptive Quality Scaling**: Reduce quality under resource pressure
8. **Database Write Batching**: Batch SQLite writes to reduce I/O

**Estimated Optimization Effort**: 4-6 weeks

---

## Security Requirements (Critical)

### Must Implement Before MVP Release

#### Critical Security Issues (5 items)
1. **Explicit Consent Workflow** (C-1): Legal requirement for recording other participants
   - Pre-meeting consent screen
   - Audio announcement option
   - "Consent Obtained" checkbox
   - Store consent timestamp
   
2. **Strong Key Derivation** (C-2): Protect against brute-force attacks
   - Use Argon2id for key derivation (not plain passphrase)
   - 64MB memory, 3 iterations, 4 parallelism
   - Store salt with encrypted database
   
3. **Secure Local LLM API** (C-3): Prevent local privilege escalation
   - Use Unix domain sockets instead of TCP (recommended)
   - OR implement authentication tokens
   - OR use TLS with self-signed cert
   
4. **Secure Deletion** (C-4): Prevent forensic recovery
   - Overwrite files with random data (3 passes)
   - Then delete file
   
5. **Harden Swift-Rust FFI** (H-1): Prevent memory corruption
   - Validate all pointers and buffer bounds
   - Use safe FFI patterns
   - Test thoroughly for memory leaks

#### High-Priority Security Issues (4 items)
6. **Partial Sandboxing** (H-2): Limit damage if compromised
7. **Rate Limiting** (H-3): Prevent resource exhaustion
8. **Granular Obsidian Consent** (H-4): User controls vault access
9. **Biometric Authentication** (H-5): Protect encryption keys with Touch ID/Face ID

**Estimated Security Effort**: 30-40 days (critical + high-priority items)

---

## UX Requirements (Critical)

### Must Implement for Accessibility & Usability

#### Critical UX Issues (7 items)
1. **Smart Positioning System**: Auto-position HUD to avoid obstruction
   - Default: bottom-right corner
   - Auto-minimize during screen shares
   - Prefer secondary display if available
   
2. **Redesign Minimal Mode**: Clear affordances for collapse/expand
   - Minimal: 60px height × 300px width pill-shaped bar
   - Toggle: Double-click title bar, Cmd+Shift+M, hover chevron
   
3. **Fix Focus Management**: Keyboard navigation across windows
   - HUD is non-activating window by default
   - Cmd+Shift+M brings into focus
   - Esc returns focus to previous window
   - Clear tab order with 2px focus indicators
   
4. **Tab-Based UI**: Replace collapsible sections with tabs
   - Horizontal tabs: Transcription | Suggestions | Chat
   - Show one section at a time
   - Badge notifications on inactive tabs
   
5. **Remove Transparency**: Ensure WCAG contrast compliance
   - Solid background (light: #FFFFFF, dark: #1E1E1E)
   - No semi-transparent content areas
   
6. **Auto-Scroll Controls**: Prevent motion sensitivity issues
   - Pause auto-scroll when user scrolls up
   - "Paused - Click to resume" sticky footer
   - Respect `prefers-reduced-motion` system preference
   
7. **VoiceOver Support**: Screen reader compatibility
   - `aria-live` regions for transcription/suggestions
   - Descriptive `aria-label` for all buttons
   - Proper focus management announcements

**Estimated UX Effort**: 2-3 weeks

---

## Technical Architecture Considerations

### Technology Stack (Confirmed)
- **Frontend**: Tauri + Svelte + TypeScript
- **Backend**: Rust (Tauri core)
- **Native Bridge**: Swift (MacHelper for FluidAudio)
- **Database**: SQLite with FTS5 (+ optional SQLCipher)
- **ASR**: FluidAudio (Parakeet-TDT model)
- **LLM**: LM Studio / Ollama (Qwen 4B/8B, 4-bit quantized)
- **Memory**: Memori (vector-based RAG)

### Key Architectural Decisions Needed

#### 1. Swift-Tauri Bridge Design
**Challenge**: Integrate Swift framework (FluidAudio) into Rust/Tauri app

**Options**:
- **Option A**: Tauri plugin with Swift module (recommended)
- **Option B**: Separate Swift process with IPC
- **Option C**: C FFI bridge (Swift → C → Rust)

**Considerations**:
- Audio buffer transfer efficiency (shared memory?)
- Memory safety across language boundaries
- Error handling and propagation
- Performance overhead

**Recommendation**: Design detailed FFI interface with safety guarantees

---

#### 2. Inference Scheduling Architecture
**Challenge**: Concurrent ASR + LLM exceeds memory/Neural Engine capacity

**Required Design**:
- Priority-based task queue (ASR > LLM > Embeddings)
- Sequential execution (pause ASR during LLM inference)
- Backpressure handling (queue full scenarios)
- Graceful degradation under load

**Recommendation**: Design state machine for inference coordination

---

#### 3. Database Schema Design
**Challenge**: Support complex queries (search, graph, time-series)

**Required Tables**:
- `meetings`: metadata, participants, duration
- `transcripts`: text, timestamps, speakers (FTS5 virtual table)
- `summaries`: generated content, metadata
- `notes`: markdown content, tags
- `documents`: file references, extracted text
- `tags`: hierarchical structure
- `backlinks`: bidirectional relationships (graph)
- `embeddings`: vector data (or separate store)

**Considerations**:
- Indexing strategy for performance
- FTS5 configuration (tokenizer, ranking)
- Recursive CTEs for graph queries
- Migration strategy for schema updates

**Recommendation**: Design normalized schema with performance indexes

---

#### 4. Memory Management Strategy
**Challenge**: Stay within 2GB budget with multiple models

**Required Design**:
- Memory budget allocator (hard limits per component)
- Model memory mapping (LLM not in budget)
- Audio buffer ring buffers (fixed size)
- Transcript storage eviction policy (LRU cache)
- Embedding cache management

**Recommendation**: Design memory budget enforcement system

---

#### 5. Floating HUD Window Architecture
**Challenge**: Always-on-top window with complex UI

**Required Design**:
- Window management (position, size, persistence)
- Multi-section layout (tabs vs. collapsible)
- Real-time data streaming (transcription, suggestions)
- Keyboard navigation and focus management
- Accessibility (VoiceOver, ARIA)

**Recommendation**: Design component hierarchy and state management

---

#### 6. AI Pipeline Architecture
**Challenge**: Orchestrate multiple AI models with dependencies

**Required Components**:
- **Audio Capture**: ScreenCaptureKit + AVFoundation wrapper
- **VAD**: Voice activity detection (FluidAudio)
- **ASR**: Streaming transcription (FluidAudio)
- **Diarization**: Speaker identification (FluidAudio)
- **LLM Client**: HTTP API wrapper (LM Studio/Ollama)
- **Embedding Generator**: Vector embeddings (Memori)
- **Context Retriever**: RAG pipeline (Memori)

**Data Flow**:
```
Audio Capture → VAD → ASR → Transcription Display
                           ↓
                    Diarization → Speaker Labels
                           ↓
                    Transcript Storage → FTS5 Index
                           ↓
                    Embedding Generation → Vector Store
                           ↓
                    Context Retrieval → LLM → Suggestions
```

**Recommendation**: Design async pipeline with backpressure handling

---

#### 7. Encryption Architecture
**Challenge**: Secure data at rest without performance penalty

**Required Design**:
- Key derivation (Argon2id with salt)
- Key storage (macOS Keychain with biometric)
- Database encryption (SQLCipher)
- Audio file encryption (AES-256-GCM)
- Backup encryption (inherit from primary)
- Session timeout and auto-lock

**Recommendation**: Design key lifecycle and session management

---

## Out of Scope (Post-MVP)

The following features are **explicitly deferred** to future phases:

### Phase 2: Task Management
- OmniFocus-style task hierarchy (Project → Action Group → Task → Subtask)
- Custom perspectives (multi-dimensional filtering)
- Defer/due date logic
- Project types (sequential, parallel, single-action)
- Review workflows
- Quick entry (universal shortcut)
- Focus mode

### Phase 3: Habit Tracking
- Habit creation and scheduling
- Streak counters and progress visualizations
- Statistics and trends
- Negative habit tracking

### Phase 4: Advanced Features
- OCR for screen content
- Sentiment and engagement analysis
- Live coaching (real-time feedback)
- Advanced calendar integration (bidirectional sync)
- Cloud sync (optional)
- Mobile companion app
- Team collaboration features

### Technical Debt
- PostgreSQL support (SQLite sufficient for MVP)
- Graph visualization (backlinks exist, but no visual graph)
- Advanced export formats (beyond Markdown/JSON)
- Plugin system
- API for third-party integrations

---

## Risks & Mitigation Strategies

### High-Risk Areas

#### R-1: Real-Time Performance on 8GB RAM
**Risk**: Concurrent AI processing may exceed memory limits  
**Likelihood**: High  
**Impact**: Critical (app unusable)

**Mitigation**:
- Implement model quantization (4-bit LLM, 8-bit ASR)
- Sequential inference scheduling (never concurrent)
- Memory budget enforcement with hard limits
- Adaptive quality scaling under pressure
- Fallback: Require 16GB RAM as "recommended" spec

---

#### R-2: FluidAudio-Tauri Integration Complexity
**Risk**: Swift-Rust FFI may be complex and error-prone  
**Likelihood**: Medium  
**Impact**: High (blocks core feature)

**Mitigation**:
- Prototype integration early (spike in first week)
- Use established patterns (Tauri plugins, safe FFI)
- Allocate extra time for debugging (2x estimate)
- Fallback: Use alternative ASR (Whisper.cpp) if FluidAudio fails

---

#### R-3: AI Suggestion Relevance
**Risk**: AI suggestions may be irrelevant or distracting (<80% accuracy)  
**Likelihood**: Medium  
**Impact**: Medium (feature not useful)

**Mitigation**:
- Iterative prompt engineering with user feedback
- Configurable suggestion frequency (15s, 30s, 60s, manual)
- Allow users to disable suggestions
- Implement feedback mechanism (thumbs up/down)

---

#### R-4: macOS Permissions & Sandboxing
**Risk**: ScreenCaptureKit may conflict with App Sandbox  
**Likelihood**: Medium  
**Impact**: Medium (distribution limitations)

**Mitigation**:
- Research sandboxing exemptions early
- Distribute outside Mac App Store if necessary
- Clear user communication about permissions
- Provide troubleshooting guide for permission issues

---

#### R-5: Legal Compliance (Recording Consent)
**Risk**: Recording without consent violates laws in many jurisdictions  
**Likelihood**: High  
**Impact**: Critical (legal liability)

**Mitigation**:
- Implement explicit consent workflow (pre-meeting screen)
- Audio announcement option ("This meeting is being recorded")
- Store consent timestamp and method
- Clear privacy policy and user education
- Consult legal counsel before public release

---

### Medium-Risk Areas

#### R-6: Thermal Throttling on M1 Air
**Risk**: Sustained load causes performance degradation  
**Mitigation**: Thermal monitoring, adaptive workload reduction

#### R-7: Obsidian Compatibility
**Risk**: Obsidian updates may break parsing  
**Mitigation**: Use established Markdown parsers, test with multiple versions

#### R-8: LLM Availability
**Risk**: User may not have LM Studio/Ollama running  
**Mitigation**: Clear setup instructions, auto-detect, fallback to rule-based methods

---

## Success Criteria (MVP v1.0)

### Functional Success
- ✅ Real-time meeting transcription with <500ms latency
- ✅ Speaker identification for 2-10 participants
- ✅ AI-powered contextual suggestions during meetings (>80% relevance)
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

## Next Actions for Architect Phase

### Week 1: System Architecture Design
1. **Design high-level system architecture**
   - Component diagram (frontend, backend, native bridge, storage)
   - Data flow diagrams (audio pipeline, AI pipeline, UI updates)
   - Deployment architecture (single-process vs. multi-process)

2. **Design Swift-Tauri bridge**
   - FFI interface definition
   - Audio buffer transfer mechanism
   - Error handling strategy
   - Memory safety guarantees

3. **Design database schema**
   - Normalized tables with relationships
   - FTS5 configuration for search
   - Indexing strategy for performance
   - Migration system

### Week 2: Component Design
4. **Design AI pipeline architecture**
   - Inference scheduler (priority queue, backpressure)
   - Model loading and memory management
   - Context retrieval (RAG pipeline)
   - Suggestion generation workflow

5. **Design Floating HUD architecture**
   - Window management (Tauri APIs)
   - Component hierarchy (Svelte)
   - State management (stores, reactivity)
   - Accessibility implementation

6. **Design security architecture**
   - Encryption key lifecycle
   - Session management and timeouts
   - Consent workflow
   - Secure deletion mechanism

### Week 3: Technical Specifications
7. **Create detailed technical specifications**
   - API contracts (Rust, Swift, TypeScript)
   - Data models (database, in-memory)
   - Configuration management
   - Error handling patterns

8. **Create implementation plan**
   - Break down into sprints (2-week cycles)
   - Identify critical path (dependencies)
   - Allocate time for optimization and security
   - Define milestones and deliverables

9. **Prototype critical paths**
   - FluidAudio integration proof-of-concept
   - Real-time transcription pipeline
   - Floating HUD window management

---

## Important Notes for Architect

### Design Priorities
1. **Performance First**: Every architectural decision must consider 8GB RAM constraint
2. **Security by Design**: Encryption, consent, and privacy built-in from start
3. **Accessibility First**: WCAG 2.1 AA compliance in all UI components
4. **Modularity**: Clean separation for future feature additions (Phase 2+)

### Key Trade-offs to Consider
- **Model Size vs. Accuracy**: Smaller models (4-bit) for performance, accept accuracy trade-off
- **Real-time vs. Batch**: Prioritize real-time for transcription, batch for embeddings
- **Local vs. Cloud**: Local-first by default, optional cloud as fallback
- **Features vs. Performance**: Adaptive quality scaling to maintain performance

### Technical Debt to Avoid
- **Tight Coupling**: Keep FluidAudio, LLM, and Memori loosely coupled (easy to swap)
- **Hardcoded Paths**: Use configuration for all file paths, endpoints, models
- **Blocking Operations**: All I/O and inference must be async
- **Memory Leaks**: Careful management of audio buffers and model memory

### Documentation Requirements
- **Architecture Decision Records (ADRs)**: Document all major decisions with rationale
- **API Documentation**: Comprehensive docs for all public APIs
- **Deployment Guide**: Step-by-step setup for developers
- **Security Documentation**: Threat model, security controls, incident response

---

## Questions for Architect to Resolve

1. **Swift-Tauri Bridge**: What's the best approach for FFI? (Tauri plugin vs. separate process vs. C bridge)
2. **Inference Scheduling**: How to handle backpressure when LLM is slow? (queue, drop, wait)
3. **Database**: Should embeddings be in SQLite or separate vector DB? (performance vs. simplicity)
4. **Window Management**: Should HUD be separate process or same process as main window? (isolation vs. complexity)
5. **Model Storage**: Where to store downloaded models? (app bundle vs. user library vs. cache)
6. **Error Recovery**: How to handle FluidAudio crashes? (restart, fallback, notify user)
7. **Testing Strategy**: How to test real-time audio pipeline? (mocked audio, recorded samples, live testing)

---

## Resources & References

### Technical Documentation
- **FluidAudio**: https://github.com/FluidInference/FluidAudio
- **Tauri**: https://tauri.app/v1/guides/
- **Memori**: https://github.com/GibsonAI/memori
- **SQLite FTS5**: https://www.sqlite.org/fts5.html
- **SQLCipher**: https://www.zetetic.net/sqlcipher/

### Design Patterns
- **Reactive Architecture**: https://www.reactivemanifesto.org/
- **Event-Driven Architecture**: https://martinfowler.com/articles/201701-event-driven.html
- **Hexagonal Architecture**: https://alistair.cockburn.us/hexagonal-architecture/

### Security & Privacy
- **OWASP Mobile Security**: https://owasp.org/www-project-mobile-security/
- **Apple Platform Security**: https://support.apple.com/guide/security/welcome/web
- **GDPR Compliance**: https://gdpr-info.eu/

### Performance Optimization
- **Apple Performance Guidelines**: https://developer.apple.com/documentation/xcode/improving-your-app-s-performance
- **Rust Performance Book**: https://nnethercote.github.io/perf-book/
- **Core ML Optimization**: https://developer.apple.com/documentation/coreml/optimizing_core_ml_performance

---

## Handoff Checklist

- [x] Requirements specification complete and reviewed
- [x] User stories documented with acceptance criteria
- [x] Specialist consultations complete (UX, Security, Performance)
- [x] Technical constraints and assumptions documented
- [x] Success criteria defined
- [x] Risks identified with mitigation strategies
- [x] Out-of-scope features clearly defined
- [x] Next actions for architect phase outlined
- [x] Questions for architect documented

---

## Contact & Collaboration

**Requirements Phase Lead**: Requirements Agent  
**Next Phase Lead**: Architect Agent

**Handoff Meeting**: Recommended to discuss:
- Critical architectural decisions
- Performance optimization strategies
- Security implementation priorities
- UX design refinements

**Collaboration**: Architect may consult Requirements Agent for clarifications during design phase.

---

**End of Handoff Document**

---

## Appendix: Quick Reference

### Key Metrics
- **User Stories**: 30 total (15 critical, 8 high, 6 medium, 1 low)
- **Estimated Effort**: 150 days (single developer)
- **Performance Targets**: <500ms transcription, <2s suggestions, <2GB memory
- **Security Issues**: 5 critical, 4 high-priority (30-40 days effort)
- **UX Issues**: 7 critical (2-3 weeks effort)

### Technology Stack
- Frontend: Tauri + Svelte + TypeScript
- Backend: Rust
- Native: Swift (MacHelper)
- Database: SQLite + FTS5
- ASR: FluidAudio (Parakeet-TDT)
- LLM: LM Studio/Ollama (Qwen 4B/8B)
- Memory: Memori

### Critical Path
1. FluidAudio Integration
2. Audio Capture
3. Real-Time Transcription
4. Speaker Diarization
5. Floating HUD
6. PKM Core
7. Local LLM Integration
8. Memori Integration
9. Contextual AI Suggestions
10. Meeting Summarization

### Must-Implement Optimizations
1. Model quantization (4-bit LLM, 8-bit ASR)
2. Sequential inference scheduling
3. Core ML conversion
4. Memory budget enforcement
5. Thermal management
6. Audio pipeline optimization
7. Adaptive quality scaling
8. Database write batching

### Must-Implement Security
1. Explicit consent workflow
2. Strong key derivation (Argon2id)
3. Secure local LLM API (Unix sockets)
4. Secure deletion (overwrite)
5. Harden Swift-Rust FFI

### Must-Implement UX
1. Smart positioning system
2. Redesign minimal mode
3. Fix focus management
4. Tab-based UI
5. Remove transparency
6. Auto-scroll controls
7. VoiceOver support
