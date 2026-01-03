# FocusOn - Requirements Summary

**Version**: 1.0  
**Date**: 2026-01-04  
**Status**: DRAFT

---

## One-Line Requirement (North Star)

**"Knowledge workers need intelligent meeting assistance with integrated task management to capture insights and maintain productivity without manual note-taking."**

This statement guides all technical decisions and serves as the project's north star.

---

## Executive Summary

**FocusOn** is a macOS-native application that revolutionizes how knowledge workers handle meetings and personal knowledge management. By combining real-time AI-powered transcription, speaker identification, and intelligent summarization with a sophisticated personal knowledge management system, FocusOn eliminates the burden of manual note-taking while maintaining a structured, searchable knowledge base.

### Key Value Propositions

1. **Never Miss a Detail**: Automatic transcription with speaker identification captures every word
2. **Stay Focused**: Floating HUD provides context without switching apps
3. **Instant Insights**: AI-generated summaries and action items save hours of post-meeting work
4. **Privacy-First**: All processing happens locally on your Mac (no cloud required)
5. **Seamless Integration**: Works with your existing Obsidian workflow
6. **Intelligent Organization**: OmniFocus-inspired task management keeps you productive

---

## Target User

**Primary Persona**: Sarah, Senior Consultant
- Attends 5-10 meetings per week
- Uses Obsidian for personal knowledge management
- Values privacy and data ownership
- Needs to track action items across multiple projects
- Wants to reference past meeting decisions quickly
- Prefers local tools over cloud services

**Secondary Persona**: Alex, Solo Researcher
- Conducts interviews and research sessions
- Needs accurate transcription with speaker identification
- Builds knowledge graphs from research notes
- Uses AI to analyze and synthesize information
- Works offline frequently

---

## Core Features (Phase 1 MVP)

### 1. Meeting Intelligence
- ✅ **Real-time transcription** (<2s latency) with FluidAudio
- ✅ **Speaker diarization** (identify who said what)
- ✅ **AI-generated summaries** (key topics, decisions, action items)
- ✅ **Floating meeting HUD** (always-on-top overlay)
- ✅ **System-wide audio capture** (works with any meeting app)
- ✅ **Action item detection** (automatic task creation)

### 2. Personal Knowledge Management
- ✅ **Markdown notes** (create, edit, search)
- ✅ **Obsidian integration** (bidirectional sync)
- ✅ **Full-text search** (SQLite FTS5, <200ms)
- ✅ **Knowledge graph** (visualize connections)
- ✅ **Tags and links** (wiki-style [[links]])
- ✅ **File watching** (auto-sync with Obsidian vault)

### 3. AI Assistant
- ✅ **Local LLM integration** (LM Studio or Ollama)
- ✅ **Contextual chat** (AI knows your notes and meetings)
- ✅ **Qwen3 4-8B models** (fast, accurate, privacy-focused)
- ✅ **Streaming responses** (token-by-token generation)
- ✅ **RAG (Retrieval-Augmented Generation)** (search before answering)

### 4. Task Management (Simplified)
- ✅ **Quick capture** (global keyboard shortcut)
- ✅ **Task hierarchy** (projects, groups, tasks, subtasks)
- ✅ **Rich metadata** (due dates, defer dates, tags, priority)
- ✅ **Custom perspectives** (saved filtered views)
- ✅ **Inbox workflow** (capture first, organize later)

---

## Technical Highlights

### Architecture
```
┌─────────────────────────────────────────┐
│   Tauri Frontend (TypeScript/HTML)     │
│   - Main window (PKM, tasks, notes)    │
│   - Floating HUD (meeting overlay)     │
└──────────────┬──────────────────────────┘
               │ IPC (Tauri Events)
┌──────────────▼──────────────────────────┐
│   Rust Backend (Tauri Core)            │
│   - SQLite database (FTS5)             │
│   - Obsidian file watcher (notify-rs)  │
│   - LLM API client (reqwest)           │
│   - Markdown parser (pulldown-cmark)   │
└──────────────┬──────────────────────────┘
               │ Swift Plugin (FFI)
┌──────────────▼──────────────────────────┐
│   Swift Audio Layer (Tauri Plugin)     │
│   - FluidAudio (ASR, diarization, VAD) │
│   - ScreenCaptureKit (system audio)    │
│   - AVFoundation (microphone)          │
│   - Core ML (ML model inference)       │
└─────────────────────────────────────────┘
```

### Technology Stack (Verified Latest Versions)

| Component | Technology | Version | Purpose |
|-----------|-----------|---------|---------|
| **Framework** | Tauri | v2 (latest) | Desktop app framework |
| **Frontend** | TypeScript | 5.6+ | UI logic |
| **Backend** | Rust | 1.92+ | Core logic |
| **Audio** | FluidAudio | Latest | ASR, diarization |
| **Database** | SQLite | 3.40+ | Local storage |
| **LLM** | Ollama/LM Studio | Latest | AI inference |
| **Models** | Qwen3 | 4B/8B | Language models |
| **Markdown** | pulldown-cmark | Latest | Parsing |
| **File Watch** | notify-rs | Latest | Obsidian sync |

### Platform Requirements
- **OS**: macOS 15+ (Sequoia and later)
- **Hardware**: Apple Silicon only (M1, M2, M3, M4)
- **Memory**: 2GB available during meetings
- **Disk**: 10GB free (models + recordings)
- **Permissions**: Microphone, Screen Recording

---

## Key Differentiators

### vs. Otter.ai / Fireflies.ai
- ✅ **Local-first** (no cloud, complete privacy)
- ✅ **Obsidian integration** (works with existing workflow)
- ✅ **Task management** (not just transcription)
- ✅ **Knowledge graph** (connect meetings to notes)

### vs. OmniFocus
- ✅ **Meeting intelligence** (automatic task creation)
- ✅ **AI assistant** (contextual help)
- ✅ **PKM integration** (notes + tasks together)

### vs. Obsidian
- ✅ **Meeting transcription** (automatic capture)
- ✅ **AI assistant** (built-in, local)
- ✅ **Task management** (sophisticated perspectives)

---

## Success Metrics

### Phase 1 MVP Success Criteria

**Functional**:
- [ ] Record and transcribe 1-hour meeting with >90% accuracy
- [ ] Speaker diarization with <20% error rate
- [ ] AI summary generated in <30 seconds
- [ ] Obsidian sync works bidirectionally without data loss
- [ ] Search finds relevant notes in <200ms (10K notes)
- [ ] Application stable (no crashes during normal use)

**Performance**:
- [ ] Startup time <3 seconds
- [ ] Transcription latency <2 seconds
- [ ] Memory usage <2GB during active meeting
- [ ] UI interactions <100ms response time

**Usability**:
- [ ] User can complete core workflow without documentation
- [ ] Permission flow has >80% completion rate
- [ ] Floating HUD doesn't obstruct meeting view
- [ ] Quick capture works reliably with global shortcut

---

## Development Constraints

### Team Profile
- **Experience**: Junior developer (0-2 years)
- **Team Size**: Solo
- **Availability**: Part-time (5 hours/week)
- **Timeline**: Flexible (12-18 months realistic)

### Technology Familiarity
- ✅ **SQLite/Database**: Expert (major advantage)
- ⚠️ **TypeScript**: Somewhat familiar
- ❌ **Rust/Tauri**: Unfamiliar (learning required)
- ❌ **Swift/macOS APIs**: Unfamiliar (learning required)
- ⚠️ **Audio/ML**: Somewhat familiar

### Learning Budget
- **Estimated learning time**: 140-205 hours (~30% of project)
- **Rust fundamentals**: 40-60 hours
- **Tauri framework**: 20-30 hours
- **Swift + bridging**: 30-40 hours
- **macOS APIs**: 20-30 hours
- **FluidAudio**: 15-20 hours

---

## Risks & Mitigation

### High-Risk Areas

1. **Swift-Rust Bridge** (High complexity)
   - **Mitigation**: Use Tauri plugin template, follow FluidAudio examples
   - **Contingency**: Simplify to file-based (record first, transcribe later)

2. **Memory Constraints** (2GB limit during meetings)
   - **Mitigation**: Use quantized models (Q4_0), circular audio buffers
   - **Contingency**: Recommend 8GB model, reduce context size

3. **Learning Curve** (Junior + unfamiliar technologies)
   - **Mitigation**: Allocate 30% time for learning, use reference apps
   - **Contingency**: Defer advanced features (floating HUD, real-time suggestions)

4. **Real-Time Performance** (<2s transcription latency)
   - **Mitigation**: FluidAudio optimized for low latency, async pipeline
   - **Contingency**: Offer "fast mode" with lower accuracy

### Medium-Risk Areas

5. **macOS Permissions** (Users may deny)
   - **Mitigation**: Clear explanations, staged onboarding
   - **Contingency**: Graceful degradation, manual setup guide

6. **Obsidian Sync Conflicts** (Simultaneous edits)
   - **Mitigation**: Last-write-wins, conflict warnings
   - **Contingency**: Manual conflict resolution UI

---

## Specialist Recommendations

### UX (User Experience)
- ✅ **Staged permission onboarding** (microphone first, then screen recording)
- ✅ **Adaptive floating HUD** (compact/expanded modes, auto-hide)
- ✅ **Clear transcription states** (volatile vs. confirmed text)
- ✅ **Post-meeting speaker renaming** (don't interrupt flow)
- ✅ **Smart quick capture** (context detection, app blacklist)
- ✅ **Accessibility** (VoiceOver, keyboard navigation, WCAG 2.1 AA)

### Security
- ✅ **Data encryption** (SQLCipher for database, AES-256 for recordings)
- ✅ **Scoped audio permissions** (selective app capture, not system-wide)
- ✅ **Secure API key storage** (macOS Keychain)
- ✅ **Biometric data handling** (speaker embeddings as sensitive data)
- ✅ **Data retention controls** (auto-deletion, manual purge)
- ✅ **Code signing** (Developer ID, notarization)

### Performance
- ✅ **Memory optimization** (quantized models, circular buffers)
- ✅ **Async audio pipeline** (non-blocking transcription)
- ✅ **Database connection pooling** (r2d2, separate read/write)
- ✅ **File watching optimization** (debounced, ignore patterns)
- ✅ **LLM streaming** (progressive inference, progress indication)
- ✅ **Monitoring** (performance metrics, profiling tools)

---

## Timeline Estimate

### Realistic Phase 1 MVP: 12-18 months (240-360 hours at 5hrs/week)

**Phase 0: Foundation** (Weeks 1-8, ~40 hours)
- Learn Rust basics
- Complete Tauri tutorial
- Set up development environment

**Phase 1A: Core Infrastructure** (Weeks 9-20, ~60 hours)
- Build basic Tauri app with SQLite
- Implement Obsidian file watcher
- Create simple PKM (notes, search)

**Phase 1B: Audio Integration** (Weeks 21-36, ~80 hours)
- Learn Swift basics
- Integrate FluidAudio
- Build Swift-Rust bridge
- Implement recording + transcription

**Phase 1C: AI & HUD** (Weeks 37-52, ~80 hours)
- Integrate LM Studio/Ollama
- Build floating HUD window
- Implement AI suggestions
- Polish and test

**Buffer** (Weeks 53-72, ~80 hours)
- Bug fixes
- Performance optimization
- Documentation
- User testing

---

## Deferred Features (Phase 2)

The following features are **explicitly excluded** from Phase 1 MVP:

- ❌ **Mobile app** (iOS, iPadOS)
- ❌ **Cloud sync** (iCloud, Dropbox)
- ❌ **Team collaboration** (multi-user, sharing)
- ❌ **OCR screen capture** (extract text from screen)
- ❌ **Sentiment analysis** (emotion detection)
- ❌ **Live coaching** (real-time feedback)
- ❌ **Advanced habit tracking** (heatmaps, statistics)
- ❌ **Calendar write access** (create events)
- ❌ **Email integration** (send follow-ups)
- ❌ **Multi-language support** (only English initially)

---

## Next Steps

### Immediate Actions

1. **Stakeholder Approval** ✅
   - Review this requirements summary
   - Confirm scope and timeline are acceptable
   - Approve moving to Phase 2 (Planning & Architecture)

2. **Environment Setup** (Week 1)
   - Install Xcode, Rust, Node.js, pnpm
   - Install LM Studio or Ollama
   - Download Qwen3 4B model
   - Set up development Mac

3. **Learning Path** (Weeks 1-8)
   - Complete Rust Book (chapters 1-10)
   - Complete Tauri tutorial
   - Build "Hello World" Tauri app
   - Experiment with FluidAudio examples

4. **Phase 2 Planning** (Weeks 9-10)
   - Detailed architecture design
   - Technology stack finalization
   - Database schema design
   - API design (Rust ↔ TypeScript)
   - Swift plugin architecture

---

## Resources

### Documentation
- **Tauri v2 Docs**: https://v2.tauri.app
- **FluidAudio**: https://github.com/FluidInference/FluidAudio
- **Rust Book**: https://doc.rust-lang.org/book/
- **SQLite FTS5**: https://www.sqlite.org/fts5.html
- **Ollama API**: https://github.com/ollama/ollama/blob/main/docs/api.md
- **LM Studio**: https://lmstudio.ai/docs

### Reference Applications
- **hyprnote**: https://github.com/fastrepl/hyprnote
- **VoiceInk**: https://github.com/Beingpax/VoiceInk
- **free-cluely**: https://github.com/Prat011/free-cluely
- **FluidAudio examples**: https://github.com/FluidInference/FluidAudio/tree/main/Examples

### Community
- **Tauri Discord**: https://discord.gg/tauri
- **Rust Forum**: https://users.rust-lang.org
- **FluidAudio Discussions**: https://github.com/FluidInference/FluidAudio/discussions

---

## Conclusion

FocusOn is an **ambitious but achievable** project that addresses a real need for knowledge workers. The combination of local AI, meeting intelligence, and personal knowledge management creates a unique value proposition.

**Key Success Factors**:
1. ✅ **FluidAudio** handles complex audio processing
2. ✅ **SQLite expertise** provides strong data foundation
3. ✅ **Flexible timeline** allows learning at own pace
4. ✅ **Good reference apps** provide implementation guidance
5. ✅ **Tauri v2 maturity** offers stable framework

**Realistic Expectations**:
- **12-18 months** for Phase 1 MVP (at 5 hrs/week)
- **30% time** allocated for learning new technologies
- **Defer advanced features** if timeline pressure increases
- **Focus on core value** (meeting transcription + PKM + AI)

**Confidence Level**: **Medium-High (70%)**
- High confidence in data layer (SQLite expertise)
- Medium confidence in audio layer (FluidAudio helps)
- Medium confidence in UI layer (TypeScript familiarity)
- Lower confidence in Swift bridging (learning required)

---

**Ready to proceed to Phase 2: Planning & Architecture!**

---

**Document Version**: 1.0 (DRAFT)  
**Next Review**: After stakeholder approval  
**Status**: Awaiting approval to lock specification
