# Specialist Recommendations - FocusOn

**Date**: 2026-01-04  
**Project**: FocusOn - AI-Powered Meeting Intelligence & PKM

---

## Overview

This document consolidates recommendations from UX, Security, and Performance specialists consulted during Phase 1 requirements gathering.

---

## UX Specialist Recommendations

### Critical Issues & Solutions

#### 1. Staged Permission Onboarding
**Problem**: macOS requires both microphone AND screen recording permissions - users often confused by dual permission requests.

**Solution**:
```
Step 1: Welcome screen explaining value proposition
Step 2: "Let's test your microphone" → Request mic permission
Step 3: "Say something" → Show live transcription demo
Step 4: "Now let's capture meeting audio" → Request screen recording
Step 5: Success confirmation with feature overview
```

**Impact**: Higher permission grant rate, reduced confusion  
**WCAG**: 3.3.2 Labels or Instructions (Level A)

---

#### 2. Adaptive Floating HUD
**Problem**: Fixed HUD may obstruct or overwhelm during meetings.

**Solution**:
- **Compact Mode**: Show only speaker + latest sentence (2 lines max)
- **Expanded Mode**: Full transcript view (user toggles with click)
- **Auto-hide**: Fade to 20% opacity after 10 seconds of inactivity
- **Smart Positioning**: Avoid screen edges, remember per-app positions
- **Click-through**: Option to make HUD non-interactive (passes clicks through)

**Example**:
```
Compact:  "John: Let's discuss the Q4 budget..."
Expanded: [Full scrollable transcript + action buttons]
```

**Impact**: Reduces cognitive load while maintaining utility

---

#### 3. Clear Transcription States
**Problem**: Volatile vs confirmed text creates uncertainty.

**Solution**:
```css
.transcript-volatile {
    opacity: 0.5;
    font-style: italic;
    color: #666;
}

.transcript-confirmed {
    opacity: 1.0;
    font-style: normal;
    color: #000;
}

.transcript-low-confidence {
    text-decoration: underline dotted;
}
```

**Visual Hierarchy**:
- Volatile text: 50% opacity, italic, gray
- Confirmed text: 100% opacity, normal weight, black
- Low confidence: Dotted underline
- Transition: Smooth fade animation

**Impact**: Users understand transcription reliability  
**WCAG**: 1.4.1 Use of Color (Level A) - not color-only coding

---

#### 4. Post-Meeting Speaker Renaming
**Problem**: Mid-meeting speaker renaming interrupts flow.

**Solution**:
- **During meeting**: Auto-label as Speaker 1, Speaker 2, etc.
- **Visual distinction**: Use avatars/colors, not just text
- **After meeting**: "Would you like to name the speakers from this meeting?"
- **Quick rename**: Right-click speaker tag for instant rename
- **Voice recognition**: Auto-suggest names from previous meetings

**Example**:
```
During:  Speaker 1 (🔵), Speaker 2 (🟢), Speaker 3 (🟡)
After:   "Rename speakers: Speaker 1 → [John], Speaker 2 → [Sarah]"
```

**Impact**: Maintains meeting focus while enabling organization

---

#### 5. Smart Quick Capture
**Problem**: Global shortcut may activate inappropriately.

**Solution**:
- **Context Detection**: Disable during presentations/screen sharing
- **App Blacklist**: User-configurable apps where shortcut is disabled
- **Visual Feedback**: Subtle animation showing capture window appearance
- **Escape Handling**: ESC key immediately closes without saving
- **Confirmation**: Optional "Task captured" notification

**Settings**:
```
Disable quick capture when using:
☑ Keynote
☑ PowerPoint
☑ Screen Sharing
☐ Zoom (custom)
```

**Impact**: Reduces accidental activations  
**WCAG**: 2.1.2 No Keyboard Trap (Level A)

---

#### 6. Accessibility for Real-time Content
**Problem**: Screen readers overwhelmed by constant transcription updates.

**Solution**:
```html
<!-- Confirmed text only for screen readers -->
<div aria-live="polite" aria-label="Meeting transcript">
    <!-- Only confirmed text announced -->
</div>

<!-- Volatile text not announced -->
<div aria-live="off">
    <!-- Volatile text visible but not announced -->
</div>
```

**Strategy**:
- Use `aria-live="polite"` for confirmed text only
- Batch updates every 5 seconds for screen readers
- Keyboard shortcut to read latest sentence
- Don't move focus during transcription updates

**Impact**: Makes real-time transcription accessible to blind users  
**WCAG**: 4.1.3 Status Messages (Level AA)

---

#### 7. Window Management Best Practices
**Problem**: Multiple windows create confusion and focus issues.

**Solution**:
```swift
// HUD window configuration
hudWindow.level = .floating
hudWindow.hidesOnDeactivate = false
hudWindow.canBecomeKey = false  // Doesn't steal focus
hudWindow.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
```

**Behavior**:
- HUD always belongs to main window
- Clicking HUD doesn't steal focus from meeting app
- Both windows minimize/restore together
- Show as single app in Mission Control

**Impact**: Maintains meeting app focus while providing HUD utility

---

#### 8. Multi-modal Status Indicators
**Problem**: Users can't easily verify system state.

**Solution**:
```
✅ Recording (green dot + "Recording" + VoiceOver announcement)
⚠️ No Microphone (yellow triangle + "Microphone access needed" + action button)
❌ LLM Disconnected (red X + "AI assistant offline" + troubleshooting link)
```

**Requirements**:
- Color + icon + text for all states
- Status hierarchy: Recording > Transcribing > Processing > Ready
- Clear actions for each error state
- Accessibility: Status announced to screen readers

**Impact**: Users always understand system state  
**WCAG**: 1.4.1 Use of Color + 4.1.3 Status Messages

---

### Testing Recommendations

1. **Accessibility Audit**: Test with VoiceOver, keyboard-only navigation
2. **Permission Flow Testing**: Test with fresh macOS user accounts
3. **Multi-monitor Setup**: Verify HUD behavior across displays
4. **Performance Testing**: Ensure UI responsiveness during heavy transcription

---

## Security Specialist Recommendations

### Critical Security Issues

#### 1. Data Encryption (CRITICAL)
**Problem**: Meeting recordings contain confidential information.

**Solution**:
```rust
// Use SQLCipher for database encryption
let conn = Connection::open_with_flags(
    db_path,
    OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
)?;
conn.execute("PRAGMA key = ?", params![encryption_key])?;

// Encrypt audio files with AES-256
use aes_gcm::{Aes256Gcm, Key, Nonce};
let cipher = Aes256Gcm::new(Key::from_slice(&key));
let encrypted = cipher.encrypt(Nonce::from_slice(&nonce), audio_data)?;
```

**Key Storage**:
```swift
// Store encryption key in macOS Keychain
let keychain = Keychain(service: "com.focuson.encryption")
keychain["database_key"] = encryption_key
```

**Impact**: Protects data if device is compromised  
**Effort**: 1-2 weeks implementation

---

#### 2. Scoped Audio Permissions (CRITICAL)
**Problem**: System-wide capture violates privacy expectations.

**Solution**:
- Request only microphone permission initially
- Use ScreenCaptureKit selectively (specific apps only)
- Implement audio source selection UI
- Clear user consent for each capture session

**UI**:
```
Select audio sources to capture:
☑ Microphone
☑ Zoom
☑ Microsoft Teams
☐ All system audio (not recommended)
```

**Impact**: Reduces privacy invasion, improves user trust  
**Effort**: 3-5 days implementation

---

#### 3. Secure API Key Storage (CRITICAL)
**Problem**: Exposed API keys enable unauthorized LLM usage.

**Solution**:
```swift
// Store in Keychain (not config file)
let keychain = Keychain(service: "com.focuson.apikeys")
keychain["llm_api_key"] = apiKey

// Retrieve securely
if let apiKey = keychain["llm_api_key"] {
    // Use API key
}
```

**Impact**: Prevents key theft from configuration files  
**Effort**: 2-4 hours implementation

---

#### 4. Biometric Data Handling (HIGH)
**Problem**: Voice patterns may qualify as biometric identifiers under GDPR/CCPA.

**Solution**:
- Explicit consent for speaker identification
- Option to disable speaker embedding entirely
- Automatic deletion after configurable period (30/90/365 days)
- Hash embeddings instead of storing raw vectors

**Consent UI**:
```
Speaker Identification uses voice patterns to recognize speakers.
This may be considered biometric data under privacy laws.

☐ Enable speaker identification
☐ Store speaker embeddings for future meetings
☐ Auto-delete embeddings after: [90 days ▼]
```

**Impact**: Reduces regulatory compliance risk  
**Effort**: 1-2 days implementation

---

#### 5. Data Retention Controls (HIGH)
**Problem**: Indefinite storage increases privacy risk.

**Solution**:
```rust
// Configurable auto-deletion
struct RetentionPolicy {
    recordings: Duration::from_days(90),
    transcripts: Duration::from_days(365),
    speaker_embeddings: Duration::from_days(90),
}

// Secure deletion (overwrite file blocks)
fn secure_delete(path: &Path) -> Result<()> {
    let file = OpenOptions::new().write(true).open(path)?;
    let size = file.metadata()?.len();
    
    // Overwrite with random data
    let mut rng = rand::thread_rng();
    let random_data: Vec<u8> = (0..size).map(|_| rng.gen()).collect();
    file.write_all(&random_data)?;
    
    // Delete file
    fs::remove_file(path)?;
    Ok(())
}
```

**Impact**: Minimizes data exposure window  
**Effort**: 2-3 days implementation

---

#### 6. Secure Obsidian Integration (HIGH)
**Problem**: Direct file system access bypasses application security boundaries.

**Solution**:
```rust
// Use macOS file picker for vault selection
let vault_path = tauri::api::dialog::FileDialogBuilder::new()
    .set_directory(home_dir)
    .pick_folder();

// Validate file paths to prevent directory traversal
fn validate_path(base: &Path, target: &Path) -> Result<()> {
    let canonical_base = base.canonicalize()?;
    let canonical_target = target.canonicalize()?;
    
    if !canonical_target.starts_with(canonical_base) {
        return Err(Error::InvalidPath);
    }
    Ok(())
}
```

**Impact**: Reduces file system attack surface  
**Effort**: 1-2 days implementation

---

#### 7. Code Signing (MEDIUM)
**Problem**: Required for macOS Gatekeeper, user trust.

**Solution**:
1. Apple Developer Program membership ($99/year)
2. Sign with Developer ID certificate
3. Notarize for distribution outside App Store
4. Implement automatic signing in build process

```bash
# Sign application
codesign --deep --force --verify --verbose \
    --sign "Developer ID Application: Your Name" \
    --options runtime \
    FocusOn.app

# Notarize
xcrun notarytool submit FocusOn.dmg \
    --apple-id your@email.com \
    --team-id TEAMID \
    --password app-specific-password
```

**Impact**: Enables secure distribution  
**Effort**: 2-3 days setup

---

### Privacy Best Practices

**Data Minimization**:
- Only capture audio during active meetings
- Compress/downsample recordings when possible
- Delete raw audio after transcription (optional)

**User Control**:
- Granular privacy settings
- Clear data usage explanations
- Easy data export/deletion
- Opt-in for all sensitive features

**Transparency**:
- Privacy policy explaining data handling
- In-app privacy dashboard
- Clear permission request explanations

---

### Compliance Considerations

**GDPR (if EU users)**:
- Speaker embeddings likely qualify as biometric data
- Requires explicit consent and data processing justification
- Right to deletion must be implemented
- Data portability required

**CCPA (if California users)**:
- Personal information disclosure requirements
- Right to delete personal information
- Opt-out mechanisms for data processing

---

## Performance Specialist Recommendations

### Critical Performance Issues

#### 1. Memory Architecture Redesign (CRITICAL)
**Problem**: Qwen3 4B requires ~3GB VRAM, exceeding 2GB total budget.

**Solution**:
```rust
// Use model quantization and memory mapping
let model_config = ModelConfig {
    quantization: Quantization::Q4_0,  // 4-bit quantization
    memory_map: true,                  // mmap model weights
    context_size: 4096,               // Reduce from 8K default
    n_threads: 4,                     // Parallel inference
};
```

**Impact**: Reduces model memory to ~1.2GB, leaves 800MB for application  
**Effort**: 2-3 hours (model configuration)

---

#### 2. Async Audio Pipeline (CRITICAL)
**Problem**: Swift→Rust→TypeScript chain may introduce latency spikes.

**Solution**:
```rust
// Rust: Non-blocking audio processing
tokio::spawn(async move {
    while let Some(audio_chunk) = audio_receiver.recv().await {
        let transcript = transcribe_async(audio_chunk).await;
        app_handle.emit_all("transcription", transcript)?;
    }
});

// TypeScript: Handle events
import { listen } from '@tauri-apps/api/event';

listen('transcription', (event) => {
    updateTranscript(event.payload);
});
```

**Impact**: Maintains <2s latency, prevents UI blocking  
**Effort**: 4-6 hours

---

#### 3. Database Connection Pooling (CRITICAL)
**Problem**: Single SQLite connection will bottleneck under concurrent load.

**Solution**:
```rust
use r2d2_sqlite::SqliteConnectionManager;

let manager = SqliteConnectionManager::file("focuson.db");
let pool = r2d2::Pool::builder()
    .max_size(4)  // 1 write, 3 read connections
    .build(manager)?;

// Use pool for queries
let conn = pool.get()?;
conn.execute("INSERT INTO ...", params![])?;
```

**Impact**: 3-4x improvement in concurrent query performance  
**Effort**: 3-4 hours

---

#### 4. Circular Audio Buffers (HIGH)
**Problem**: Accumulating full meeting transcript consumes unbounded memory.

**Solution**:
```rust
use std::collections::VecDeque;

struct AudioBuffer {
    segments: VecDeque<TranscriptSegment>,
    max_duration: Duration,
    current_duration: Duration,
}

impl AudioBuffer {
    fn push(&mut self, segment: TranscriptSegment) {
        self.segments.push_back(segment);
        self.current_duration += segment.duration;
        
        // Keep only last 10 minutes in memory
        while self.current_duration > self.max_duration {
            if let Some(old) = self.segments.pop_front() {
                self.current_duration -= old.duration;
                // Persist to database
                self.persist(old);
            }
        }
    }
}
```

**Impact**: Constant memory usage regardless of meeting length  
**Effort**: 2-3 hours

---

#### 5. Optimized File Watching (HIGH)
**Problem**: Watching 1000s of files generates excessive events.

**Solution**:
```rust
use notify::{Watcher, RecursiveMode, Config};
use std::time::Duration;

let mut watcher = notify::recommended_watcher(move |res| {
    debouncer.send(res).unwrap();
})?;

// Configure with debouncing and filtering
watcher.configure(Config::default()
    .with_poll_interval(Duration::from_secs(2))
    .with_compare_contents(true))?;

// Ignore patterns
let ignore_patterns = vec![
    ".obsidian/",
    ".git/",
    ".DS_Store",
    "*.tmp",
];
```

**Impact**: 80% reduction in file system events  
**Effort**: 2-3 hours

---

#### 6. LLM Streaming Inference (HIGH)
**Problem**: 30-second summary generation blocks user interaction.

**Solution**:
```typescript
// Show progress during summary generation
async function generateSummary(transcript: string) {
    const summaryStream = await invoke('generate_summary_stream', { transcript });
    
    let progress = 0;
    let summary = '';
    
    for await (const chunk of summaryStream) {
        progress = chunk.progress;
        summary += chunk.text;
        
        updateProgressBar(progress);
        appendSummaryText(chunk.text);
    }
    
    return summary;
}
```

**Impact**: Perceived performance improvement, non-blocking UI  
**Effort**: 3-4 hours

---

#### 7. Database Query Optimization (MEDIUM)
**Problem**: Knowledge graph recursive CTEs may be slow with deep relationships.

**Solution**:
```sql
-- Limit recursion depth and cache results
WITH RECURSIVE graph_traverse(id, path, depth) AS (
    SELECT id, CAST(id AS TEXT), 0 
    FROM notes 
    WHERE id = ?
    
    UNION ALL
    
    SELECT l.target_id, path || ',' || l.target_id, depth + 1
    FROM links l 
    JOIN graph_traverse g ON l.source_id = g.id
    WHERE depth < 5  -- Limit depth to prevent runaway queries
    AND l.target_id NOT IN (
        SELECT value FROM json_each(g.path)  -- Prevent cycles
    )
)
SELECT * FROM graph_traverse;

-- Add indexes
CREATE INDEX idx_links_source ON links(source_id);
CREATE INDEX idx_links_target ON links(target_id);
```

**Impact**: Consistent query performance regardless of graph complexity  
**Effort**: 2 hours

---

### Performance Metrics

**Current Projections** (without optimizations):
- Memory: 3.5GB (model) + 500MB (app) = 4GB total 🔴
- Transcription Latency: 1.5-3s (depends on model size) ⚠️
- Search Performance: <50ms for 10K notes ✅
- Startup Time: 8-12s (model loading) 🔴

**After Optimizations**:
- Memory: 1.2GB (quantized model) + 800MB (app) = 2GB total ✅
- Transcription Latency: <2s consistently ✅
- Search Performance: <200ms for 10K notes ✅
- Startup Time: 3-4s (optimized model loading) ✅

---

### Benchmarking Approach

**Load Testing Scenarios**:
1. **Audio Pipeline Stress Test**: 2-hour meeting simulation
2. **Database Concurrency Test**: Transcription writes + file watching + searches
3. **Memory Pressure Test**: Run with 2GB constraint

**Key Metrics**:
- Transcription latency (P95 <2s)
- Memory usage (RSS during active meeting)
- Database query times (under concurrent load)
- CPU utilization (transcription + LLM inference)
- File I/O (FSEvents rate with large vaults)

**Tools**:
- **Instruments.app**: Memory leaks, CPU usage, file I/O
- **cargo flamegraph**: Rust performance profiling
- **SQLite EXPLAIN QUERY PLAN**: Database optimization
- **Activity Monitor**: System resource monitoring

---

## Implementation Priority

### Phase 1 (Must-Have)
1. ✅ Memory optimization (quantized models, circular buffers)
2. ✅ Async audio pipeline (non-blocking transcription)
3. ✅ Database connection pooling
4. ✅ Data encryption (SQLCipher, AES-256)
5. ✅ Staged permission onboarding
6. ✅ Adaptive floating HUD

### Phase 2 (Should-Have)
7. ✅ File watching optimization
8. ✅ LLM streaming inference
9. ✅ Secure API key storage
10. ✅ Clear transcription states
11. ✅ Smart quick capture
12. ✅ Accessibility enhancements

### Phase 3 (Nice-to-Have)
13. ✅ Biometric data handling
14. ✅ Data retention controls
15. ✅ Code signing
16. ✅ Performance monitoring

---

## Conclusion

These specialist recommendations provide a comprehensive roadmap for building FocusOn with best practices in UX, security, and performance. Prioritize the critical items first to establish a solid foundation, then add the should-have and nice-to-have features as time permits.

**Key Takeaways**:
- **UX**: Focus on accessibility and progressive disclosure
- **Security**: Encrypt sensitive data, scope permissions appropriately
- **Performance**: Optimize memory usage and async processing

---

**Document Version**: 1.0  
**Date**: 2026-01-04  
**Status**: Final
