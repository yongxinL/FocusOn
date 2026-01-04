# Task 004: Create Basic Tauri Application

**ID**: TASK-004  
**Status**: Not Started  
**Priority**: High  
**Complexity**: Medium  
**Estimated Effort**: 16 hours  
**Actual Effort**: [To be filled during implementation]

---

## Description

Create the foundational FocusOn Tauri application with basic UI, window management, and core architecture. Establish project structure, build system, and development workflow.

## Dependencies

**Blocks**: TASK-005 (Database Setup), TASK-006 (Obsidian Watcher), TASK-013 (Floating HUD)  
**Blocked By**: TASK-003 (Tauri Tutorial)

## Deliverables

- [ ] FocusOn Tauri project initialized
- [ ] Basic UI layout with navigation
- [ ] Main window and tray icon
- [ ] Settings panel (basic)
- [ ] App state management
- [ ] Development and build scripts
- [ ] Basic error handling

## Acceptance Criteria

### Project Structure
- [ ] **Clean Architecture**: Organized folder structure
- [ ] **Frontend**: TypeScript + Vite setup
- [ ] **Backend**: Rust modules organized
- [ ] **Configuration**: tauri.conf.json properly configured
- [ ] **Build System**: Dev and production builds working

### UI Components
- [ ] **Main Window**: 800x600px, resizable
- [ ] **Navigation**: Sidebar with sections (Notes, Tasks, Settings)
- [ ] **Header**: App title and controls
- [ ] **Content Area**: Placeholder for features
- [ ] **Settings Panel**: Basic preferences UI

### Window Management
- [ ] **Main Window**: Launches on app start
- [ ] **System Tray**: Icon with menu (Show/Hide, Quit)
- [ ] **Window State**: Remembers position and size
- [ ] **Always on Top**: Toggle option

### Core Functionality
- [ ] **App State**: Centralized state management
- [ ] **IPC Commands**: Basic commands working
- [ ] **Error Handling**: Graceful error display
- [ ] **Logging**: Console and file logging

## Technical Notes

### Project Structure

```
FocusOn/
├── src/                          # Frontend
│   ├── main.ts                   # Entry point
│   ├── styles.css                # Global styles
│   ├── components/               # UI components
│   │   ├── Sidebar.ts
│   │   ├── Header.ts
│   │   └── SettingsPanel.ts
│   └── lib/                      # Frontend utilities
│       ├── api.ts                # Tauri API wrapper
│       └── state.ts              # Frontend state
├── src-tauri/                    # Backend
│   ├── src/
│   │   ├── main.rs               # App entry
│   │   ├── lib.rs                # Command exports
│   │   ├── commands/             # Tauri commands
│   │   │   ├── mod.rs
│   │   │   ├── app.rs            # App commands
│   │   │   └── settings.rs       # Settings commands
│   │   ├── state/                # App state
│   │   │   ├── mod.rs
│   │   │   └── app_state.rs
│   │   └── utils/                # Utilities
│   │       ├── mod.rs
│   │       └── logger.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
└── vite.config.ts
```

### Core State Management

```rust
// src-tauri/src/state/app_state.rs
use std::sync::Mutex;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppSettings {
    pub always_on_top: bool,
    pub start_minimized: bool,
    pub theme: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            always_on_top: false,
            start_minimized: false,
            theme: "light".to_string(),
        }
    }
}

pub struct AppState {
    pub settings: Mutex<AppSettings>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            settings: Mutex::new(AppSettings::default()),
        }
    }
}
```

### Basic Commands

```rust
// src-tauri/src/commands/app.rs
use tauri::State;
use crate::state::AppState;

#[tauri::command]
pub fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Result<AppSettings, String> {
    let settings = state.settings.lock()
        .map_err(|e| format!("Failed to lock settings: {}", e))?;
    Ok(settings.clone())
}

#[tauri::command]
pub fn update_settings(
    state: State<AppState>,
    settings: AppSettings
) -> Result<(), String> {
    let mut current_settings = state.settings.lock()
        .map_err(|e| format!("Failed to lock settings: {}", e))?;
    *current_settings = settings;
    Ok(())
}
```

### Frontend API Wrapper

```typescript
// src/lib/api.ts
import { invoke } from '@tauri-apps/api/core';

export interface AppSettings {
  alwaysOnTop: boolean;
  startMinimized: boolean;
  theme: string;
}

export async function getAppVersion(): Promise<string> {
  return await invoke<string>('get_app_version');
}

export async function getSettings(): Promise<AppSettings> {
  return await invoke<AppSettings>('get_settings');
}

export async function updateSettings(settings: AppSettings): Promise<void> {
  await invoke('update_settings', { settings });
}
```

### System Tray Configuration

```rust
// src-tauri/src/main.rs
use tauri::{CustomMenuItem, SystemTray, SystemTrayMenu, SystemTrayEvent};
use tauri::Manager;

fn create_tray() -> SystemTray {
    let show = CustomMenuItem::new("show".to_string(), "Show");
    let hide = CustomMenuItem::new("hide".to_string(), "Hide");
    let quit = CustomMenuItem::new("quit".to_string(), "Quit");
    
    let tray_menu = SystemTrayMenu::new()
        .add_item(show)
        .add_item(hide)
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(quit);
    
    SystemTray::new().with_menu(tray_menu)
}

fn handle_tray_event(app: &tauri::AppHandle, event: SystemTrayEvent) {
    match event {
        SystemTrayEvent::MenuItemClick { id, .. } => {
            match id.as_str() {
                "show" => {
                    let window = app.get_window("main").unwrap();
                    window.show().unwrap();
                    window.set_focus().unwrap();
                }
                "hide" => {
                    let window = app.get_window("main").unwrap();
                    window.hide().unwrap();
                }
                "quit" => {
                    std::process::exit(0);
                }
                _ => {}
            }
        }
        _ => {}
    }
}
```

### Basic UI Layout

```html
<!-- index.html -->
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>FocusOn</title>
</head>
<body>
  <div id="app">
    <aside id="sidebar">
      <nav>
        <button data-section="notes">Notes</button>
        <button data-section="tasks">Tasks</button>
        <button data-section="settings">Settings</button>
      </nav>
    </aside>
    <main id="content">
      <header>
        <h1>FocusOn</h1>
        <div id="controls"></div>
      </header>
      <section id="main-content">
        <!-- Dynamic content -->
      </section>
    </main>
  </div>
  <script type="module" src="/src/main.ts"></script>
</body>
</html>
```

## Implementation Steps

### Step 1: Initialize Project (2 hours)
1. Verify Tauri project structure
2. Update tauri.conf.json with FocusOn settings
3. Configure package.json scripts
4. Set up TypeScript configuration

### Step 2: Backend Structure (4 hours)
1. Create module structure (commands, state, utils)
2. Implement AppState
3. Create basic commands (app.rs, settings.rs)
4. Set up logging

### Step 3: Frontend Structure (4 hours)
1. Create component files
2. Implement API wrapper
3. Build basic UI layout
4. Add navigation logic

### Step 4: Window Management (3 hours)
1. Configure main window
2. Implement system tray
3. Add window state persistence
4. Test show/hide functionality

### Step 5: Testing & Polish (3 hours)
1. Test all commands
2. Test window management
3. Fix bugs
4. Document code

## Troubleshooting

### Build Errors

**TypeScript Errors**:
```bash
# Clear cache and rebuild
rm -rf node_modules dist
pnpm install
pnpm build
```

**Rust Compilation Errors**:
```bash
# Clean and rebuild
cd src-tauri
cargo clean
cargo build
```

### Runtime Issues

**Window Not Showing**:
```rust
// Ensure window is configured in tauri.conf.json
{
  "windows": [{
    "label": "main",
    "visible": true,
    "width": 800,
    "height": 600
  }]
}
```

**Tray Icon Missing**:
```rust
// Check icon path in tauri.conf.json
{
  "systemTray": {
    "iconPath": "icons/icon.png"
  }
}
```

## Completion Checklist

Before marking this task complete:

- [ ] All deliverables checked off
- [ ] All acceptance criteria met
- [ ] App builds without errors
- [ ] App runs and displays correctly
- [ ] System tray working
- [ ] Settings can be changed and persisted
- [ ] Code documented
- [ ] Ready for database integration (TASK-005)

## Time Tracking

**Estimated**: 16 hours  
**Breakdown**:
- Project initialization: 2 hours
- Backend structure: 4 hours
- Frontend structure: 4 hours
- Window management: 3 hours
- Testing & polish: 3 hours

**Actual**: [To be filled during implementation]

## Notes

### Design Decisions
- **Vanilla TypeScript**: No framework (React/Vue) for simplicity
- **Modular Rust**: Organized by feature for scalability
- **State Management**: Centralized in Rust backend
- **UI**: Simple and functional, polish later

### Future Enhancements
- Add keyboard shortcuts
- Implement themes (dark/light)
- Add more window controls
- Improve error handling

---

**Task Status**: ⏳ **NOT STARTED**  
**Previous Task**: [003: Tauri Tutorial](task-003-tauri-tutorial.md)  
**Next Task**: [005: Database Setup](task-005-database-setup.md)  
**Created**: 2026-01-04  
**Last Updated**: 2026-01-04
