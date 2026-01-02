# Focuson MVP - Requirements Summary

**Date**: 2026-01-02  
**Phase**: Requirements Analysis (Complete)  
**Status**: ✅ Ready for Architecture Phase

---

## Quick Stats

- **User Stories**: 30 total
  - Critical: 15
  - High: 8
  - Medium: 6
  - Low: 1
- **Estimated Effort**: 150 days (single developer)
- **Epics**: 6 (Meeting Intelligence, AI Assistance, PKM, AI Infrastructure, Integration, Performance)

---

## What is Focuson?

**Focuson** is a local-first, AI-powered meeting intelligence application for macOS that combines:
- **Real-time meeting transcription** with speaker identification
- **AI-driven contextual suggestions** from your personal knowledge base
- **Personal knowledge management (PKM)** with semantic search
- **Privacy-first architecture** (all processing on-device)

**Target User**: Individual professionals using M1 MacBook Air (8GB RAM) with macOS 15.x+

---

## MVP Core Features

### 1. Real-Time Meeting Intelligence
- ✅ Capture system audio + microphone simultaneously
- ✅ Transcribe speech with <500ms latency (FluidAudio + Parakeet-TDT)
- ✅ Identify speakers automatically (2-10 participants)
- ✅ Detect voice activity to optimize processing

### 2. Floating Meeting HUD (Always-On-Top Window)
- ✅ Meeting controls (Start/Stop, Privacy Mode, Timer)
- ✅ Live transcription feed (scrollable, speaker-labeled, clickable)
- ✅ AI suggestion panel (3-5 cards, updated every 15-30s)
- ✅ AI chat panel (private queries during meeting)
- ✅ Smart follow-up generator (post-meeting summary/tasks)

### 3. AI-Powered Assistance
- ✅ Contextual suggestions from PKM (>80% relevance)
- ✅ Action item detection (auto-extract tasks)
- ✅ Question detection (identify and track questions)
- ✅ Meeting summarization (structured summary with key topics, decisions, action items)

### 4. Personal Knowledge Management (PKM)
- ✅ Store meetings, notes (Markdown), documents
- ✅ Full-text search (SQLite FTS5) + semantic search (Memori/RAG)
- ✅ Tags, categories, backlinks (bidirectional connections)
- ✅ Obsidian vault integration (read-only)

### 5. Privacy & Security
- ✅ Local-first (all processing on-device)
- ✅ Optional encryption (SQLCipher + AES-256)
- ✅ No telemetry or cloud by default
- ✅ Explicit consent workflow for recording

---

## Technology Stack

| Component | Technology |
|-----------|------------|
| **Frontend** | Tauri + Svelte + TypeScript |
| **Backend** | Rust (Tauri core) |
| **Native Bridge** | Swift (MacHelper for FluidAudio) |
| **Database** | SQLite with FTS5 (+ optional SQLCipher) |
| **ASR** | FluidAudio (Parakeet-TDT model, 8-bit quantized) |
| **LLM** | LM Studio / Ollama (Qwen 4B, 4-bit quantized) |
| **Memory** | Memori (vector-based RAG) |
| **Platform** | macOS 15.x+ (Apple Silicon M1+) |

---

## Performance Targets (Revised)

| Metric | Target | Feasibility |
|--------|--------|-------------|
| Transcription latency | <400ms | ✅ Achievable with Core ML |
| AI suggestion generation | <2s | ✅ Achievable with 4-bit Qwen 4B |
| Search response | <200ms | ✅ Easily achievable |
| Memory usage | <1.8GB | ⚠️ Requires quantization |
| CPU usage (average) | <55% | ✅ Realistic |
| Sustained performance | 60+ min | ⚠️ Thermal management needed |

---

## Critical Implementation Requirements

### Must Implement: Performance Optimizations (4-6 weeks)
1. ✅ **Model quantization**: 4-bit LLM, 8-bit ASR
2. ✅ **Sequential inference**: Never run ASR + LLM simultaneously
3. ✅ **Core ML conversion**: Offload to Neural Engine
4. ✅ **Memory budget enforcement**: Hard limits per component
5. ✅ **Thermal management**: Adaptive workload reduction
6. ✅ **Audio pipeline optimization**: Zero-copy buffers, SIMD
7. ✅ **Adaptive quality scaling**: Reduce quality under pressure
8. ✅ **Database write batching**: Batch SQLite writes

### Must Implement: Security (30-40 days)
1. ✅ **Explicit consent workflow**: Legal requirement for recording
2. ✅ **Strong key derivation**: Argon2id (not plain passphrase)
3. ✅ **Secure local LLM API**: Unix domain sockets
4. ✅ **Secure deletion**: Overwrite files (3 passes)
5. ✅ **Harden Swift-Rust FFI**: Validate pointers, bounds checking
6. ✅ **Partial sandboxing**: Limit damage if compromised
7. ✅ **Rate limiting**: Prevent resource exhaustion
8. ✅ **Biometric authentication**: Touch ID/Face ID for encryption keys

### Must Implement: UX Improvements (2-3 weeks)
1. ✅ **Smart positioning**: Auto-position HUD to avoid obstruction
2. ✅ **Redesign minimal mode**: Clear affordances for collapse/expand
3. ✅ **Fix focus management**: Keyboard navigation across windows
4. ✅ **Tab-based UI**: Replace collapsible sections with tabs
5. ✅ **Remove transparency**: Ensure WCAG contrast compliance
6. ✅ **Auto-scroll controls**: Prevent motion sensitivity issues
7. ✅ **VoiceOver support**: Screen reader compatibility

---

## Key Risks & Mitigation

### High-Risk Areas

**R-1: Real-Time Performance on 8GB RAM**
- **Risk**: Concurrent AI processing may exceed memory limits
- **Mitigation**: Model quantization, sequential inference, memory budget enforcement

**R-2: FluidAudio-Tauri Integration**
- **Risk**: Swift-Rust FFI may be complex and error-prone
- **Mitigation**: Prototype early, use safe FFI patterns, allocate extra time

**R-3: Legal Compliance (Recording Consent)**
- **Risk**: Recording without consent violates laws in many jurisdictions
- **Mitigation**: Implement explicit consent workflow, consult legal counsel

**R-4: AI Suggestion Relevance**
- **Risk**: AI suggestions may be irrelevant or distracting (<80% accuracy)
- **Mitigation**: Iterative prompt engineering, user feedback, configurable frequency

**R-5: Thermal Throttling on M1 Air**
- **Risk**: Sustained load causes performance degradation
- **Mitigation**: Thermal monitoring, adaptive workload reduction

---

## Success Criteria (MVP v1.0)

### Functional
- ✅ Real-time transcription with <500ms latency
- ✅ Speaker identification for 2-10 participants
- ✅ AI suggestions with >80% relevance
- ✅ Automatic meeting summarization
- ✅ Searchable PKM (full-text + semantic)
- ✅ Floating HUD with all core features
- ✅ Obsidian vault integration

### Performance
- ✅ Transcription latency: <500ms (95th percentile)
- ✅ Search results: <200ms for 1000+ items
- ✅ Memory usage: <2GB during active meeting
- ✅ No crashes during 2+ hour meetings

### User
- ✅ 5+ beta users successfully use for 10+ meetings
- ✅ Positive feedback on AI suggestion relevance
- ✅ Time savings vs. manual note-taking
- ✅ Passes VoiceOver navigation test

### Technical
- ✅ 80%+ test coverage for core features
- ✅ Clean architecture ready for Phase 2
- ✅ Documentation complete for all APIs
- ✅ Successful integration of FluidAudio + Memori + LLM

---

## Out of Scope (Post-MVP)

### Phase 2: Task Management
- OmniFocus-style task hierarchy
- Custom perspectives
- Defer/due date logic
- Review workflows
- Quick entry
- Focus mode

### Phase 3: Habit Tracking
- Habit creation and scheduling
- Streak counters and visualizations
- Statistics and trends

### Phase 4: Advanced Features
- OCR for screen content
- Sentiment and engagement analysis
- Live coaching
- Advanced calendar integration
- Cloud sync (optional)
- Mobile companion app

---

## Next Steps

### For Architect Phase (Week 1-3)

**Week 1: System Architecture**
1. Design high-level system architecture
2. Design Swift-Tauri bridge (FFI interface)
3. Design database schema (tables, indexes, FTS5)

**Week 2: Component Design**
4. Design AI pipeline architecture (inference scheduler)
5. Design Floating HUD architecture (window management, state)
6. Design security architecture (encryption, consent, session)

**Week 3: Technical Specifications**
7. Create detailed technical specifications (APIs, data models)
8. Create implementation plan (sprints, milestones)
9. Prototype critical paths (FluidAudio, transcription, HUD)

---

## Key Documents

### Requirements Phase Artifacts
- **Requirements Specification**: `docs/artifacts/phase1-requirements/requirements-spec.md`
  - 16 functional requirements (FR-1 through FR-16)
  - 7 non-functional requirements (NFR-1 through NFR-7)
  - Technical constraints, assumptions, success criteria

- **User Stories**: `docs/artifacts/phase1-requirements/user-stories.md`
  - 30 detailed user stories with acceptance criteria
  - 6 epics with priority and complexity ratings

- **Handoff Document**: `docs/artifacts/handoffs/requirements-to-architect.md`
  - Comprehensive handoff to architect phase
  - Critical requirements summary
  - Architectural considerations
  - Questions to resolve

### Specialist Assessments
- **UX Assessment**: 12 recommendations for Floating HUD design
- **Security Assessment**: 16 security recommendations (5 critical, 4 high-priority)
- **Performance Assessment**: 8 optimization strategies for 8GB RAM

---

## Contact

**Requirements Phase**: Complete ✅  
**Next Phase**: Architecture & Planning  
**Recommended**: Start with `opencode --agent architect --mode new`

**Questions?** Refer to handoff document or consult Requirements Agent for clarifications.

---

**End of Requirements Summary**
