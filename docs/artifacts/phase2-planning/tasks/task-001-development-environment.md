# Task 001: Set Up Development Environment

**ID**: TASK-001  
**Status**: Not Started  
**Priority**: High  
**Complexity**: Low  
**Estimated Effort**: 8 hours  
**Actual Effort**: [Once complete]

---

## Description

Set up the complete development environment for FocusOn, including all required tools, SDKs, and dependencies for Tauri + Rust + Swift development on macOS.

## Dependencies

**Blocks**: None (starting task)  
**Blocked By**: None

## Deliverables

- [ ] Xcode installed with Command Line Tools
- [ ] Rust toolchain installed (latest stable)
- [ ] Node.js 20+ LTS installed
- [ ] pnpm package manager installed
- [ ] Tauri CLI installed and working
- [ ] LM Studio or Ollama installed
- [ ] Qwen3 4B model downloaded
- [ ] Development workspace configured
- [ ] All tools verified working together

## Acceptance Criteria

### Environment Setup
- [ ] **Xcode 15+** installed from App Store
- [ ] **Xcode Command Line Tools** installed (`xcode-select --install`)
- [ ] **Rust 1.92+** installed via rustup (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
- [ ] **Node.js 20+ LTS** installed (recommend using nvm)
- [ ] **pnpm** installed (`npm install -g pnpm`)
- [ ] **Tauri CLI** installed (`cargo install tauri-cli`)

### LLM Setup
- [ ] **LM Studio** downloaded and installed from https://lmstudio.ai
- [ ] **Qwen3 4B Q4_0** model downloaded in LM Studio
- [ ] LM Studio server can start on localhost:1234
- [ ] Test API call successful: `curl http://localhost:1234/v1/models`

### Workspace Configuration
- [ ] **FocusOn project** cloned/initialized
- [ ] **Tauri project** initialized (`tauri init`)
- [ ] **Basic "Hello World"** app builds and runs (`tauri dev`)
- [ ] **Git repository** initialized with proper .gitignore
- [ ] **IDE/Editor** configured (VS Code recommended with Rust + Tauri extensions)

### Verification Tests
- [ ] `rustc --version` shows 1.92+
- [ ] `node --version` shows 20+
- [ ] `pnpm --version` works
- [ ] `tauri --version` shows 2.9+
- [ ] `tauri dev` launches a basic window
- [ ] LM Studio API responds to test requests

## Technical Notes

### Installation Order
1. **Xcode first** - Required for Swift compilation and iOS simulator
2. **Command Line Tools** - Needed for Rust compilation
3. **Rust via rustup** - Ensures latest stable with proper toolchain management
4. **Node.js via nvm** - Allows easy version switching
5. **pnpm** - Faster than npm, better for monorepos
6. **Tauri CLI** - Latest version for Tauri v2 support

### Recommended VS Code Extensions
```json
{
  "recommendations": [
    "rust-lang.rust-analyzer",
    "tauri-apps.tauri-vscode",
    "bradlc.vscode-tailwindcss",
    "ms-vscode.vscode-typescript-next",
    "ms-vscode.vscode-json"
  ]
}
```

### macOS Permissions Setup
During this task, also prepare for future permission requests:
- **System Preferences > Security & Privacy > Privacy**
- Note locations for Microphone and Screen Recording permissions
- Understand that these will be requested when app first runs

### LM Studio Configuration
```json
// Recommended LM Studio settings
{
  "server": {
    "port": 1234,
    "cors": true,
    "verbose": true
  },
  "inference": {
    "gpu_layers": -1,
    "context_length": 4096,
    "temperature": 0.7
  }
}
```

## Troubleshooting

### Common Issues

**Rust installation fails**:
```bash
# If rustup fails, try manual installation
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
rustup update
```

**Tauri CLI compilation errors**:
```bash
# Ensure Xcode Command Line Tools are installed
xcode-select --install
sudo xcode-select --switch /Applications/Xcode.app/Contents/Developer
```

**pnpm not found after installation**:
```bash
# Add to shell profile (.zshrc or .bash_profile)
export PATH="$HOME/.local/share/pnpm:$PATH"
```

**LM Studio model download slow**:
- Use wired internet connection if possible
- Download during off-peak hours
- Consider using Ollama as alternative: `ollama pull qwen:4b`

## Resources

### Documentation
- **Rust Installation**: https://rustup.rs/
- **Tauri Prerequisites**: https://v2.tauri.app/start/prerequisites/
- **LM Studio Setup**: https://lmstudio.ai/docs/welcome
- **Node.js via nvm**: https://github.com/nvm-sh/nvm

### Verification Commands
```bash
# Verify all tools installed correctly
rustc --version          # Should show 1.92+
cargo --version          # Should show 1.92+
node --version           # Should show v20+
pnpm --version           # Should show 8+
tauri --version          # Should show 2.9+
xcode-select -p          # Should show Xcode path

# Test Tauri
tauri init --name test-app --window-title "Test"
cd test-app
tauri dev                # Should open a window

# Test LM Studio API
curl -X POST http://localhost:1234/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{"model":"qwen3","messages":[{"role":"user","content":"Hello"}]}'
```

## Blockers

**Potential blockers and solutions**:

1. **Xcode download slow** (large file)
   - **Solution**: Start download early, use App Store
   - **Workaround**: Install Command Line Tools only initially

2. **Corporate firewall blocks downloads**
   - **Solution**: Use personal network or request IT assistance
   - **Workaround**: Download on personal device, transfer files

3. **Insufficient disk space** (Xcode ~15GB, models ~4GB)
   - **Solution**: Free up space, use external drive for models
   - **Workaround**: Use Ollama instead of LM Studio (smaller footprint)

4. **Apple Silicon compatibility issues**
   - **Solution**: All tools now support Apple Silicon natively
   - **Workaround**: Use Rosetta 2 if needed (`arch -x86_64 command`)

## Completion Checklist

Before marking this task complete:

- [ ] All deliverables checked off
- [ ] All acceptance criteria met
- [ ] Verification tests pass
- [ ] Development workspace documented
- [ ] Next task (002: Rust Learning) can begin
- [ ] No blockers remaining

## Time Tracking

**Estimated**: 8 hours  
**Breakdown**:
- Xcode + Command Line Tools: 2 hours (download + install)
- Rust + Tauri setup: 2 hours
- Node.js + pnpm setup: 1 hour
- LM Studio + model download: 2 hours
- Testing and verification: 1 hour

**Actual**: [To be filled during implementation]

## Notes

[Space for implementation notes, issues encountered, lessons learned]

---

**Task Status**: ⏳ **NOT STARTED**  
**Next Task**: [002: Rust Learning](task-002-rust-learning.md)  
**Created**: 2026-01-04  
**Last Updated**: 2026-01-04