# FocusOn - Agent Development Guide

This guide provides essential information for AI coding agents working on the FocusOn Tauri application.

## Project Overview

**Stack**: Tauri v2 + Vite + TypeScript + Vanilla JS/CSS + Rust  
**Package Manager**: pnpm  
**Node Target**: ES2020  
**Rust Edition**: 2021  
**TypeScript**: ~5.6.2

## Build & Development Commands

```bash
# Install dependencies
pnpm install

# Development mode (hot reload)
pnpm dev

# Build TypeScript and create production bundle
pnpm build

# Preview production build
pnpm preview

# Tauri-specific commands
pnpm tauri dev          # Run Tauri app in dev mode
pnpm tauri build        # Build production Tauri app
pnpm tauri info         # Show Tauri environment info
```

### Rust Commands

```bash
cd src-tauri

# Build Rust code
cargo build

# Build release version
cargo build --release

# Run tests
cargo test

# Run specific test
cargo test test_name

# Run tests with output
cargo test -- --nocapture

# Check code without building
cargo check

# Format code
cargo fmt

# Lint with Clippy
cargo clippy
```

### Running Single Tests

**TypeScript/JavaScript**: No test framework configured yet. To add:
```bash
# Install Vitest (recommended for Vite projects)
pnpm add -D vitest

# Run all tests
pnpm test

# Run specific test file
pnpm test path/to/file.test.ts

# Run tests in watch mode
pnpm test --watch
```

**Rust**: Use cargo test with filter:
```bash
cargo test greet  # Runs tests matching "greet"
cargo test --test integration_test_name  # Run specific integration test
```

## Code Style Guidelines

### TypeScript/JavaScript

**Imports**:
- Use ES6 module syntax (`import`/`export`)
- Group imports: external packages first, then local modules
- Use named imports when possible
- Tauri API imports: `import { invoke } from "@tauri-apps/api/core"`

```typescript
// Good
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-opener";

// Local imports after external
import { myFunction } from "./utils";
```

**Formatting**:
- 2 spaces for indentation
- Semicolons required
- Double quotes for strings
- Trailing commas in multi-line objects/arrays

**Types**:
- Enable strict mode (already configured)
- Explicit types for function parameters and return values
- Use type annotations for variables when type isn't obvious
- Prefer `interface` for object shapes, `type` for unions/intersections
- Use `null` checks before DOM manipulation

```typescript
// Good
let greetInputEl: HTMLInputElement | null;
async function greet(): Promise<void> {
  if (greetMsgEl && greetInputEl) {
    greetMsgEl.textContent = await invoke("greet", {
      name: greetInputEl.value,
    });
  }
}

// Bad - missing null checks
greetMsgEl.textContent = await invoke("greet", { name: greetInputEl.value });
```

**Naming Conventions**:
- Variables/functions: `camelCase`
- Classes/Interfaces: `PascalCase`
- Constants: `UPPER_SNAKE_CASE`
- Private properties: prefix with `_` (optional)
- DOM element variables: suffix with `El` (e.g., `greetInputEl`)

**Error Handling**:
- Use try-catch for async operations
- Handle Tauri invoke errors gracefully
- Provide user-friendly error messages
- Log errors to console in development

```typescript
async function greet(): Promise<void> {
  try {
    const result = await invoke<string>("greet", { name: greetInputEl.value });
    greetMsgEl.textContent = result;
  } catch (error) {
    console.error("Failed to greet:", error);
    greetMsgEl.textContent = "Error: Could not greet";
  }
}
```

### Rust

**Formatting**:
- Use `cargo fmt` before committing
- 4 spaces for indentation (Rust standard)
- Follow Rust naming conventions (snake_case for functions/variables)

**Tauri Commands**:
- Use `#[tauri::command]` attribute for exposed functions
- Keep commands simple and focused
- Return `Result<T, String>` for operations that can fail
- Use `&str` for read-only string parameters

```rust
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// With error handling
#[tauri::command]
fn process_data(data: &str) -> Result<String, String> {
    if data.is_empty() {
        return Err("Data cannot be empty".to_string());
    }
    Ok(format!("Processed: {}", data))
}
```

**Error Handling**:
- Use `Result<T, E>` for fallible operations
- Use `expect()` only when panic is acceptable
- Prefer `?` operator for error propagation
- Provide descriptive error messages

**Linting**:
- Run `cargo clippy` before committing
- Address all warnings
- Use `#[allow(clippy::lint_name)]` sparingly with justification

## Project Structure

```
FocusOn/
├── src/                    # Frontend TypeScript/JS code
│   ├── main.ts            # Main entry point
│   ├── styles.css         # Global styles
│   └── assets/            # Static assets
├── src-tauri/             # Rust backend
│   ├── src/
│   │   ├── main.rs       # Rust entry point
│   │   └── lib.rs        # Tauri commands and logic
│   ├── Cargo.toml        # Rust dependencies
│   └── tauri.conf.json   # Tauri configuration
├── docs/                  # CodePilot documentation
└── index.html            # HTML entry point
```

## Development Workflow

1. **Frontend changes**: Edit files in `src/`, hot reload active with `pnpm dev`
2. **Backend changes**: Edit `src-tauri/src/`, requires restart of `pnpm tauri dev`
3. **Add Tauri command**: 
   - Define in `src-tauri/src/lib.rs` with `#[tauri::command]`
   - Register in `invoke_handler![]` macro
   - Call from frontend with `invoke("command_name", { args })`
4. **Testing**: Write tests alongside code, run frequently
5. **Before commit**: Run `cargo fmt`, `cargo clippy`, and `pnpm build`

## Common Patterns

**Tauri IPC (Inter-Process Communication)**:
```typescript
// Frontend
const result = await invoke<ReturnType>("command_name", { 
  paramName: value 
});
```

```rust
// Backend
#[tauri::command]
fn command_name(param_name: Type) -> ReturnType {
    // Implementation
}
```

**Async Operations**:
- Use `async/await` in TypeScript
- Use `async fn` in Rust for async Tauri commands
- Handle promises properly, don't leave them floating

## Notes

- Vite dev server runs on port 1420 (strict)
- HMR on port 1421
- Don't watch `src-tauri/` from Vite (already configured)
- Tauri v2 uses a different API structure than v1
- This is a vanilla TypeScript project (no framework like React/Vue)
