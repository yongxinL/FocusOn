/**
 * Settings panel component
 * 
 * Provides UI for managing application settings.
 */

import { AppSettings, getSettings, updateSettings, resetSettings } from "../lib/api";

export interface SettingsPanelConfig {
  onSettingsChanged?: (settings: AppSettings) => void;
}

/**
 * Create the settings panel HTML element
 */
export function createSettingsPanel(
  config: SettingsPanelConfig = {}
): HTMLElement {
  const panel = document.createElement("div");
  panel.className = "settings-panel";
  panel.id = "settings-panel";

  // Settings form
  const form = document.createElement("form");
  form.className = "settings-form";

  // Always on top setting
  const alwaysOnTopGroup = createSettingGroup(
    "always-on-top",
    "Always on Top",
    "checkbox"
  );
  form.appendChild(alwaysOnTopGroup);

  // Start minimized setting
  const startMinimizedGroup = createSettingGroup(
    "start-minimized",
    "Start Minimized",
    "checkbox"
  );
  form.appendChild(startMinimizedGroup);

  // Theme setting
  const themeGroup = createSettingGroup("theme", "Theme", "select", [
    { value: "light", label: "Light" },
    { value: "dark", label: "Dark" },
  ]);
  form.appendChild(themeGroup);

  // Notifications setting
  const notificationsGroup = createSettingGroup(
    "notifications-enabled",
    "Enable Notifications",
    "checkbox"
  );
  form.appendChild(notificationsGroup);

  // Buttons
  const buttonGroup = document.createElement("div");
  buttonGroup.className = "settings-buttons";

  const saveButton = document.createElement("button");
  saveButton.type = "button";
  saveButton.className = "button button-primary";
  saveButton.textContent = "Save";
  saveButton.addEventListener("click", () => handleSaveSettings(config));

  const resetButton = document.createElement("button");
  resetButton.type = "button";
  resetButton.className = "button button-secondary";
  resetButton.textContent = "Reset to Defaults";
  resetButton.addEventListener("click", () => handleResetSettings(config));

  buttonGroup.appendChild(saveButton);
  buttonGroup.appendChild(resetButton);

  form.appendChild(buttonGroup);
  panel.appendChild(form);

  // Load current settings
  loadSettingsIntoForm();

  return panel;
}

/**
 * Create a settings form group
 */
function createSettingGroup(
  id: string,
  label: string,
  type: "checkbox" | "select",
  options?: Array<{ value: string; label: string }>
): HTMLElement {
  const group = document.createElement("div");
  group.className = "setting-group";

  const labelElement = document.createElement("label");
  labelElement.htmlFor = id;
  labelElement.className = "setting-label";
  labelElement.textContent = label;

  let input: HTMLElement;

  if (type === "checkbox") {
    input = document.createElement("input");
    (input as HTMLInputElement).type = "checkbox";
    (input as HTMLInputElement).id = id;
    (input as HTMLInputElement).className = "setting-input";
  } else if (type === "select") {
    input = document.createElement("select");
    (input as HTMLSelectElement).id = id;
    (input as HTMLSelectElement).className = "setting-input";

    if (options) {
      options.forEach((option) => {
        const optionElement = document.createElement("option");
        optionElement.value = option.value;
        optionElement.textContent = option.label;
        (input as HTMLSelectElement).appendChild(optionElement);
      });
    }
  } else {
    input = document.createElement("input");
    (input as HTMLInputElement).type = type;
    (input as HTMLInputElement).id = id;
    (input as HTMLInputElement).className = "setting-input";
  }

  group.appendChild(labelElement);
  group.appendChild(input);

  return group;
}

/**
 * Load current settings into the form
 */
async function loadSettingsIntoForm(): Promise<void> {
  try {
    const settings = await getSettings();

    const alwaysOnTopInput = document.getElementById(
      "always-on-top"
    ) as HTMLInputElement;
    if (alwaysOnTopInput) {
      alwaysOnTopInput.checked = settings.alwaysOnTop;
    }

    const startMinimizedInput = document.getElementById(
      "start-minimized"
    ) as HTMLInputElement;
    if (startMinimizedInput) {
      startMinimizedInput.checked = settings.startMinimized;
    }

    const themeSelect = document.getElementById("theme") as HTMLSelectElement;
    if (themeSelect) {
      themeSelect.value = settings.theme;
    }

    const notificationsInput = document.getElementById(
      "notifications-enabled"
    ) as HTMLInputElement;
    if (notificationsInput) {
      notificationsInput.checked = settings.notificationsEnabled;
    }
  } catch (error) {
    console.error("Failed to load settings:", error);
  }
}

/**
 * Handle saving settings
 */
async function handleSaveSettings(
  config: SettingsPanelConfig
): Promise<void> {
  try {
    const alwaysOnTopInput = document.getElementById(
      "always-on-top"
    ) as HTMLInputElement;
    const startMinimizedInput = document.getElementById(
      "start-minimized"
    ) as HTMLInputElement;
    const themeSelect = document.getElementById("theme") as HTMLSelectElement;
    const notificationsInput = document.getElementById(
      "notifications-enabled"
    ) as HTMLInputElement;

    const settings: AppSettings = {
      alwaysOnTop: alwaysOnTopInput?.checked ?? false,
      startMinimized: startMinimizedInput?.checked ?? false,
      theme: themeSelect?.value ?? "light",
      notificationsEnabled: notificationsInput?.checked ?? true,
    };

    await updateSettings(settings);

    if (config.onSettingsChanged) {
      config.onSettingsChanged(settings);
    }

    alert("Settings saved successfully!");
  } catch (error) {
    console.error("Failed to save settings:", error);
    alert("Failed to save settings");
  }
}

/**
 * Handle resetting settings to defaults
 */
async function handleResetSettings(
  config: SettingsPanelConfig
): Promise<void> {
  if (!confirm("Are you sure you want to reset all settings to defaults?")) {
    return;
  }

  try {
    await resetSettings();
    await loadSettingsIntoForm();

    if (config.onSettingsChanged) {
      const settings = await getSettings();
      config.onSettingsChanged(settings);
    }

    alert("Settings reset to defaults!");
  } catch (error) {
    console.error("Failed to reset settings:", error);
    alert("Failed to reset settings");
  }
}
