/// File watcher module for monitoring Obsidian vault changes
use notify::{Event, EventKind, RecursiveMode, Result as NotifyResult, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::sync::Mutex;

/// File system event for vault changes
#[derive(Debug, Clone)]
pub enum VaultEvent {
    Create(PathBuf),
    Modify(PathBuf),
    Delete(PathBuf),
}

/// Obsidian vault watcher
pub struct ObsidianWatcher {
    vault_path: PathBuf,
    #[allow(dead_code)]
    event_tx: Sender<VaultEvent>,
    event_rx: Arc<Mutex<Receiver<VaultEvent>>>,
    _watcher: Arc<Mutex<Option<notify::RecommendedWatcher>>>,
}

impl ObsidianWatcher {
    /// Create a new watcher for the given vault path
    pub fn new(vault_path: PathBuf) -> NotifyResult<Self> {
        let (tx, rx) = channel();
        let event_tx = tx.clone();

        // Create watcher
        let mut watcher = notify::recommended_watcher(move |res: NotifyResult<Event>| {
            match res {
                Ok(event) => {
                    // Filter and debounce events
                    match event.kind {
                        EventKind::Create(_) => {
                            for path in event.paths {
                                if is_markdown_file(&path) {
                                    let _ = tx.send(VaultEvent::Create(path));
                                }
                            }
                        }
                        EventKind::Modify(_) => {
                            for path in event.paths {
                                if is_markdown_file(&path) {
                                    let _ = tx.send(VaultEvent::Modify(path));
                                }
                            }
                        }
                        EventKind::Remove(_) => {
                            for path in event.paths {
                                if is_markdown_file(&path) {
                                    let _ = tx.send(VaultEvent::Delete(path));
                                }
                            }
                        }
                        _ => {}
                    }
                }
                Err(e) => eprintln!("Watcher error: {:?}", e),
            }
        })?;

        // Watch vault directory recursively
        watcher.watch(&vault_path, RecursiveMode::Recursive)?;

        Ok(Self {
            vault_path,
            event_tx,
            event_rx: Arc::new(Mutex::new(rx)),
            _watcher: Arc::new(Mutex::new(Some(watcher))),
        })
    }

    /// Get the next event from the watcher (blocking)
    pub fn next_event(&self) -> Option<VaultEvent> {
        self.event_rx.lock().ok()?.recv().ok()
    }

    /// Try to get the next event without blocking
    pub fn try_next_event(&self) -> Option<VaultEvent> {
        self.event_rx.lock().ok()?.try_recv().ok()
    }

    /// Get vault path
    pub fn vault_path(&self) -> &Path {
        &self.vault_path
    }
}

/// Check if a file is a markdown file
fn is_markdown_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext == "md")
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_markdown_file() {
        assert!(is_markdown_file(Path::new("test.md")));
        assert!(!is_markdown_file(Path::new("test.txt")));
        assert!(!is_markdown_file(Path::new("test")));
    }
}
