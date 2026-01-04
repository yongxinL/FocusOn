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
