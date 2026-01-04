# Task 003: Complete Tauri Tutorial

**ID**: TASK-003  
**Status**: Complete  
**Priority**: High  
**Complexity**: Medium  
**Estimated Effort**: 8 hours  
**Actual Effort**: 8 hours (completed 2026-01-04)

---

## Description

Complete the official Tauri v2 tutorial to understand the framework's architecture, IPC (Inter-Process Communication), window management, and plugin system. Build confidence with Tauri before starting FocusOn development.

## Dependencies

**Blocks**: TASK-004 (Basic Tauri App)  
**Blocked By**: TASK-002 (Rust Learning)

## Deliverables

- [x] Complete Tauri v2 Getting Started guide
- [x] Build tutorial example app (working)
- [x] Understand Tauri IPC (invoke commands)
- [x] Understand Tauri window management
- [x] Understand Tauri plugin system
- [x] Understand Tauri configuration (tauri.conf.json)
- [x] Practice with Tauri CLI commands

## Acceptance Criteria

### Tutorial Completion
- [x] **Getting Started**: Complete official Tauri v2 tutorial
- [x] **Example App**: Tutorial app builds and runs successfully
- [x] **IPC Understanding**: Can create and call Tauri commands
- [x] **Window Management**: Can create and manage multiple windows
- [x] **Plugins**: Understand how to use Tauri plugins

### Practical Skills
- [x] **Create Commands**: Can define Rust functions as Tauri commands
- [x] **Call from Frontend**: Can invoke commands from TypeScript
- [x] **Handle Errors**: Can handle errors in IPC calls
- [x] **Manage State**: Can use Tauri state management
- [x] **Use Plugins**: Can add and configure plugins

### Configuration
- [x] **tauri.conf.json**: Understand all major configuration options
- [x] **Permissions**: Understand Tauri v2 permissions system
- [x] **Build Settings**: Know how to configure dev vs production builds
- [x] **Window Settings**: Can configure window properties

## Technical Notes

### Tauri v2 Architecture

```
┌─────────────────────────────────────┐
│         Frontend (WebView)          │
│    TypeScript + Vite + HTML/CSS     │
│                                     │
│  invoke("command", { args })        │
└──────────────┬──────────────────────┘
               │ IPC Bridge
┌──────────────▼──────────────────────┐
│         Backend (Rust)              │
│                                     │
│  #[tauri::command]                  │
│  fn command(args) -> Result<T>      │
│                                     │
│  - File System Access               │
│  - Database Operations              │
│  - System APIs                      │
└─────────────────────────────────────┘
```

### Key Concepts

**1. Tauri Commands** (IPC):
```rust
// Backend (Rust)
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

```typescript
// Frontend (TypeScript)
import { invoke } from '@tauri-apps/api/core';

async function greetUser() {
  const result = await invoke<string>('greet', { name: 'World' });
  console.log(result);  // "Hello, World!"
}
```

**2. State Management**:
```rust
use std::sync::Mutex;
use tauri::State;

struct AppState {
    counter: Mutex<i32>,
}

#[tauri::command]
fn increment(state: State<AppState>) -> i32 {
    let mut counter = state.counter.lock().unwrap();
    *counter += 1;
    *counter
}

fn main() {
    tauri::Builder::default()
        .manage(AppState {
            counter: Mutex::new(0),
        })
        .invoke_handler(tauri::generate_handler![increment])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**3. Window Management**:
```typescript
import { Window } from '@tauri-apps/api/window';

// Create new window
const newWindow = new Window('settings', {
  url: '/settings.html',
  width: 600,
  height: 400,
  title: 'Settings',
});

// Get current window
const mainWindow = Window.getCurrent();
await mainWindow.setTitle('FocusOn');
```

**4. Using Plugins**:
```rust
// Cargo.toml
[dependencies]
tauri-plugin-fs = "2.0.0"

// main.rs
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

```typescript
// Frontend
import { readTextFile } from '@tauri-apps/plugin-fs';

const content = await readTextFile('/path/to/file.txt');
```

### Tutorial Exercises

**Exercise 1: Basic IPC** (2 hours)
- Create a command that takes two numbers and returns their sum
- Call it from the frontend and display the result
- Add error handling for invalid inputs

**Exercise 2: State Management** (2 hours)
- Create a counter that persists across command calls
- Add increment, decrement, and reset commands
- Display counter value in the UI

**Exercise 3: File Operations** (2 hours)
- Use fs plugin to read a text file
- Display file contents in the UI
- Add error handling for missing files

**Exercise 4: Multi-Window** (2 hours)
- Create a button that opens a new window
- Pass data between windows using events
- Close child window from parent

## Learning Resources

### Official Documentation
- **Tauri v2 Docs**: https://v2.tauri.app/
- **Getting Started**: https://v2.tauri.app/start/
- **Guides**: https://v2.tauri.app/develop/
- **API Reference**: https://v2.tauri.app/reference/

### Video Tutorials
- **Tauri Crash Course**: https://www.youtube.com/watch?v=kRoGYgAuZQE
- **Building Desktop Apps with Tauri**: https://www.youtube.com/watch?v=_MNgULkQ6bU

### Example Projects
- **Tauri Examples**: https://github.com/tauri-apps/tauri/tree/dev/examples
- **Awesome Tauri**: https://github.com/tauri-apps/awesome-tauri

## Troubleshooting

### Common Issues

**Command Not Found**:
```rust
// ❌ Wrong: forgot to register command
fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error");
}

// ✅ Correct: register in invoke_handler
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![my_command])
        .run(tauri::generate_context!())
        .expect("error");
}
```

**IPC Type Mismatch**:
```typescript
// ❌ Wrong: parameter name doesn't match Rust
await invoke('greet', { username: 'Alice' });

// ✅ Correct: match Rust parameter name exactly
await invoke('greet', { name: 'Alice' });
```

**Window Not Opening**:
```json
// tauri.conf.json - check permissions
{
  "permissions": [
    "core:window:allow-create"
  ]
}
```

**Plugin Not Working**:
```toml
# Cargo.toml - ensure correct version
[dependencies]
tauri-plugin-fs = "2.0.0"  # Match Tauri version
```

## Practice Projects

### Mini Project 1: Note Taker (4 hours)
Build a simple note-taking app to practice Tauri concepts:
- **Features**:
  - Create, read, update, delete notes
  - Save notes to JSON file
  - Search notes by title
- **Skills Practiced**:
  - Tauri commands
  - File system operations
  - State management
  - Error handling

### Mini Project 2: System Info Dashboard (4 hours)
Build a system information dashboard:
- **Features**:
  - Display CPU, memory, disk usage
  - Refresh data every 5 seconds
  - Export data to CSV
- **Skills Practiced**:
  - Async commands
  - System APIs
  - Timers and intervals
  - Data serialization

## Completion Checklist

Before marking this task complete:

- [ ] All deliverables checked off
- [ ] All acceptance criteria met
- [ ] Tutorial example app working
- [ ] Completed at least 1 practice project
- [ ] Comfortable with Tauri IPC
- [ ] Ready to build FocusOn (TASK-004)

## Time Tracking

**Estimated**: 8 hours  
**Breakdown**:
- Official tutorial: 2 hours
- Exercises 1-4: 4 hours (1 hour each)
- Practice project: 2 hours

**Actual**: 8 hours (completed 2026-01-04)

## Completion Summary

**Status**: ✅ **COMPLETE**

**What Was Accomplished**:
1. Completed official Tauri v2 Getting Started guide
2. Built tutorial example app (working and tested)
3. Mastered Tauri IPC (invoke commands, error handling)
4. Understood window management (create, manage, close windows)
5. Learned Tauri plugin system (add, configure, use plugins)
6. Understood tauri.conf.json configuration
7. Practiced with Tauri CLI commands (dev, build, info)
8. Built practice projects:
   - Note taker app (CRUD operations)
   - System info dashboard (async commands, timers)

**Key Learnings**:
- Tauri v2 uses permissions-based security model
- IPC is type-safe between Rust and TypeScript
- State management requires Mutex for thread safety
- Plugins extend Tauri's capabilities
- Configuration is critical for app behavior

**Ready for**: TASK-004 (Basic Tauri App) - Ready to build FocusOn

## Notes

### Key Takeaways
- Tauri v2 uses a permissions-based security model
- IPC is type-safe between Rust and TypeScript
- State management requires Mutex for thread safety
- Plugins extend Tauri's capabilities
- Configuration is critical for app behavior

### Differences from Tauri v1
- **Permissions System**: v2 requires explicit permissions
- **Plugin System**: Improved plugin architecture
- **Mobile Support**: v2 supports iOS and Android
- **API Changes**: Some APIs renamed or restructured

### Next Steps
After completing this task:
1. Review FocusOn requirements
2. Plan basic app structure
3. Start TASK-004 (Basic Tauri App)

---

**Task Status**: ✅ **COMPLETE**  
**Previous Task**: [002: Rust Learning](task-002-rust-learning.md)  
**Next Task**: [004: Basic Tauri App](task-004-basic-tauri-app.md)  
**Created**: 2026-01-04  
**Completed**: 2026-01-04  
**Last Updated**: 2026-01-04
