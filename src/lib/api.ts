/**
 * API wrapper for Tauri commands
 * 
 * This module provides TypeScript interfaces and functions for calling
 * Tauri commands from the frontend. It provides type safety and a clean API.
 */

import { invoke } from "@tauri-apps/api/core";

/**
 * Application settings interface
 */
export interface AppSettings {
  alwaysOnTop: boolean;
  startMinimized: boolean;
  theme: string;
  notificationsEnabled: boolean;
}

/**
 * System information interface
 */
export interface SystemInfo {
  os: string;
  arch: string;
}

/**
 * Get the application version
 */
export async function getAppVersion(): Promise<string> {
  return await invoke<string>("get_app_version");
}

/**
 * Get the application name
 */
export async function getAppName(): Promise<string> {
  return await invoke<string>("get_app_name");
}

/**
 * Ping the backend to test connectivity
 */
export async function ping(): Promise<string> {
  return await invoke<string>("ping");
}

/**
 * Get system information
 */
export async function getSystemInfo(): Promise<SystemInfo> {
  return await invoke<SystemInfo>("get_system_info");
}

/**
 * Get current application settings
 */
export async function getSettings(): Promise<AppSettings> {
  const settings = await invoke<any>("get_settings");
  // Convert snake_case from Rust to camelCase for TypeScript
  return {
    alwaysOnTop: settings.always_on_top,
    startMinimized: settings.start_minimized,
    theme: settings.theme,
    notificationsEnabled: settings.notifications_enabled,
  };
}

/**
 * Update all application settings
 */
export async function updateSettings(settings: AppSettings): Promise<void> {
  // Convert camelCase to snake_case for Rust
  const rustSettings = {
    always_on_top: settings.alwaysOnTop,
    start_minimized: settings.startMinimized,
    theme: settings.theme,
    notifications_enabled: settings.notificationsEnabled,
  };
  await invoke("update_settings", { settings: rustSettings });
}

/**
 * Update a single setting
 */
export async function updateSetting(key: string, value: any): Promise<void> {
  await invoke("update_setting", { key, value });
}

/**
 * Reset settings to defaults
 */
export async function resetSettings(): Promise<void> {
  await invoke("reset_settings");
}

// ============================================================================
// Database - Note Interfaces and Functions
// ============================================================================

/**
 * Note interface
 */
export interface Note {
  id?: number;
  title: string;
  content: string;
  sourcePath?: string;
  createdAt: number;
  updatedAt: number;
  lastAccessed?: number;
  isFavorite: boolean;
  wordCount: number;
}

/**
 * Create a new note
 */
export async function createNote(title: string, content: string): Promise<number> {
  return await invoke<number>("create_note", { title, content });
}

/**
 * Get a note by ID
 */
export async function getNote(id: number): Promise<Note> {
  const note = await invoke<any>("get_note", { id });
  return convertNote(note);
}

/**
 * Update an existing note
 */
export async function updateNote(
  id: number,
  title: string,
  content: string
): Promise<void> {
  await invoke("update_note", { id, title, content });
}

/**
 * Delete a note by ID
 */
export async function deleteNote(id: number): Promise<void> {
  await invoke("delete_note", { id });
}

/**
 * List all notes
 */
export async function listNotes(): Promise<Note[]> {
  const notes = await invoke<any[]>("list_notes");
  return notes.map(convertNote);
}

/**
 * Search notes by query
 */
export async function searchNotes(query: string): Promise<Note[]> {
  const notes = await invoke<any[]>("search_notes", { query });
  return notes.map(convertNote);
}

/**
 * Toggle favorite status of a note
 */
export async function toggleNoteFavorite(id: number): Promise<void> {
  await invoke("toggle_note_favorite", { id });
}

/**
 * Update last accessed timestamp for a note
 */
export async function updateNoteLastAccessed(id: number): Promise<void> {
  await invoke("update_note_last_accessed", { id });
}

// ============================================================================
// Database - Task Interfaces and Functions
// ============================================================================

/**
 * Task interface
 */
export interface Task {
  id?: number;
  title: string;
  description?: string;
  status: string;
  priority: string;
  dueDate?: number;
  createdAt: number;
  updatedAt: number;
  completedAt?: number;
  noteId?: number;
}

/**
 * Create a new task
 */
export async function createTask(title: string): Promise<number> {
  return await invoke<number>("create_task", { title });
}

/**
 * Get a task by ID
 */
export async function getTask(id: number): Promise<Task> {
  const task = await invoke<any>("get_task", { id });
  return convertTask(task);
}

/**
 * Update an existing task
 */
export async function updateTask(
  id: number,
  title: string,
  description: string | undefined,
  status: string,
  priority: string,
  dueDate: number | undefined
): Promise<void> {
  await invoke("update_task", {
    id,
    title,
    description,
    status,
    priority,
    due_date: dueDate,
  });
}

/**
 * Delete a task by ID
 */
export async function deleteTask(id: number): Promise<void> {
  await invoke("delete_task", { id });
}

/**
 * List all tasks
 */
export async function listTasks(): Promise<Task[]> {
  const tasks = await invoke<any[]>("list_tasks");
  return tasks.map(convertTask);
}

/**
 * List tasks by status
 */
export async function listTasksByStatus(status: string): Promise<Task[]> {
  const tasks = await invoke<any[]>("list_tasks_by_status", { status });
  return tasks.map(convertTask);
}

/**
 * List tasks by priority
 */
export async function listTasksByPriority(priority: string): Promise<Task[]> {
  const tasks = await invoke<any[]>("list_tasks_by_priority", { priority });
  return tasks.map(convertTask);
}

// ============================================================================
// Database - Tag Interfaces and Functions
// ============================================================================

/**
 * Tag interface
 */
export interface Tag {
  id?: number;
  name: string;
  color: string;
  createdAt: number;
}

/**
 * Create a new tag
 */
export async function createTag(name: string, color?: string): Promise<number> {
  return await invoke<number>("create_tag", { name, color });
}

/**
 * Get a tag by ID
 */
export async function getTag(id: number): Promise<Tag> {
  const tag = await invoke<any>("get_tag", { id });
  return convertTag(tag);
}

/**
 * Update an existing tag
 */
export async function updateTag(id: number, name: string, color: string): Promise<void> {
  await invoke("update_tag", { id, name, color });
}

/**
 * Delete a tag by ID
 */
export async function deleteTag(id: number): Promise<void> {
  await invoke("delete_tag", { id });
}

/**
 * List all tags
 */
export async function listTags(): Promise<Tag[]> {
  const tags = await invoke<any[]>("list_tags");
  return tags.map(convertTag);
}

/**
 * Add a tag to a note
 */
export async function addTagToNote(noteId: number, tagId: number): Promise<void> {
  await invoke("add_tag_to_note", { note_id: noteId, tag_id: tagId });
}

/**
 * Remove a tag from a note
 */
export async function removeTagFromNote(noteId: number, tagId: number): Promise<void> {
  await invoke("remove_tag_from_note", { note_id: noteId, tag_id: tagId });
}

/**
 * Get tags for a note
 */
export async function getNoteTags(noteId: number): Promise<Tag[]> {
  const tags = await invoke<any[]>("get_note_tags", { note_id: noteId });
  return tags.map(convertTag);
}

// ============================================================================
// Database - Statistics
// ============================================================================

/**
 * Database statistics interface
 */
export interface DatabaseStats {
  notesCount: number;
  tasksCount: number;
  tagsCount: number;
  todoCount: number;
  inProgressCount: number;
  doneCount: number;
}

/**
 * Get database statistics
 */
export async function getDatabaseStats(): Promise<DatabaseStats> {
  const stats = await invoke<any>("get_database_stats");
  return {
    notesCount: stats.notes_count,
    tasksCount: stats.tasks_count,
    tagsCount: stats.tags_count,
    todoCount: stats.todo_count,
    inProgressCount: stats.in_progress_count,
    doneCount: stats.done_count,
  };
}

// ============================================================================
// Helper Functions for Case Conversion
// ============================================================================

/**
 * Convert snake_case Note from Rust to camelCase for TypeScript
 */
function convertNote(note: any): Note {
  return {
    id: note.id,
    title: note.title,
    content: note.content,
    sourcePath: note.source_path,
    createdAt: note.created_at,
    updatedAt: note.updated_at,
    lastAccessed: note.last_accessed,
    isFavorite: note.is_favorite,
    wordCount: note.word_count,
  };
}

/**
 * Convert snake_case Task from Rust to camelCase for TypeScript
 */
function convertTask(task: any): Task {
  return {
    id: task.id,
    title: task.title,
    description: task.description,
    status: task.status,
    priority: task.priority,
    dueDate: task.due_date,
    createdAt: task.created_at,
    updatedAt: task.updated_at,
    completedAt: task.completed_at,
    noteId: task.note_id,
  };
}

/**
 * Convert snake_case Tag from Rust to camelCase for TypeScript
 */
function convertTag(tag: any): Tag {
  return {
    id: tag.id,
    name: tag.name,
    color: tag.color,
    createdAt: tag.created_at,
  };
}

// ============================================================================
// Vault - Obsidian Integration
// ============================================================================

/**
 * Vault statistics interface
 */
export interface VaultStats {
  vaultPath: string;
  fileCount: number;
  syncedCount: number;
  unsyncedCount: number;
}

/**
 * Set the Obsidian vault path
 */
export async function setVaultPath(path: string): Promise<void> {
  await invoke("set_vault_path", { path });
}

/**
 * Get the current vault path
 */
export async function getVaultPath(): Promise<string | null> {
  return await invoke<string | null>("get_vault_path");
}

/**
 * Sync entire vault with database
 */
export async function syncVault(vaultPath: string): Promise<number> {
  return await invoke<number>("sync_vault", { vault_path: vaultPath });
}

/**
 * Sync a single file
 */
export async function syncFile(vaultPath: string, filePath: string): Promise<number> {
  return await invoke<number>("sync_file", { vault_path: vaultPath, file_path: filePath });
}

/**
 * Delete a file from vault
 */
export async function deleteFileFromVault(vaultPath: string, filePath: string): Promise<void> {
  await invoke("delete_file_from_vault", { vault_path: vaultPath, file_path: filePath });
}

/**
 * Get vault statistics
 */
export async function getVaultStats(vaultPath: string): Promise<VaultStats> {
  const stats = await invoke<any>("get_vault_stats", { vault_path: vaultPath });
  return {
    vaultPath: stats.vault_path,
    fileCount: stats.file_count,
    syncedCount: stats.synced_count,
    unsyncedCount: stats.unsynced_count,
  };
}
