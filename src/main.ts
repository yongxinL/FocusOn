/**
 * FocusOn - Main Application Entry Point
 * 
 * This is the main entry point for the FocusOn frontend application.
 * It initializes the UI, sets up event handlers, and manages the application state.
 */

import { getAppVersion, getAppName, ping } from "./lib/api";
import { createSidebar, setActiveSidebarSection } from "./components/Sidebar";
import { createHeader, updateHeaderTitle } from "./components/Header";
import { createSettingsPanel } from "./components/SettingsPanel";

// Current active section (used for tracking state)
let currentSection = "notes";

/**
 * Initialize the application
 */
async function initializeApp(): Promise<void> {
  try {
    // Get app info
    const appName = await getAppName();
    const appVersion = await getAppVersion();
    console.log(`${appName} v${appVersion} initialized`);

    // Test connectivity
    const pong = await ping();
    console.log(`Backend connectivity test: ${pong}`);

    // Build UI
    buildUI();

    // Set up event handlers
    setupEventHandlers();

    // Show initial section
    showSection("notes");
  } catch (error) {
    console.error("Failed to initialize app:", error);
    alert("Failed to initialize application");
  }
}

/**
 * Build the application UI
 */
function buildUI(): void {
  const app = document.getElementById("app");
  if (!app) return;

  // Clear existing content
  app.innerHTML = "";

  // Create sidebar
  const sidebar = createSidebar();
  app.appendChild(sidebar);

  // Create main content area
  const main = document.createElement("main");
  main.className = "main-content";

  // Create header
  const header = createHeader({ title: "FocusOn" });
  main.appendChild(header);

  // Create content area
  const content = document.createElement("section");
  content.id = "content-area";
  content.className = "content-area";
  main.appendChild(content);

  app.appendChild(main);
}

/**
 * Set up event handlers
 */
function setupEventHandlers(): void {
  // Sidebar navigation
  document.querySelectorAll(".sidebar-button").forEach((button) => {
    button.addEventListener("click", (e) => {
      const sectionId = (e.currentTarget as HTMLElement).dataset.section;
      if (sectionId) {
        showSection(sectionId);
      }
    });
  });
}

/**
 * Show a specific section
 */
function showSection(sectionId: string): void {
  currentSection = sectionId;
  console.log(`Showing section: ${currentSection}`);
  setActiveSidebarSection(sectionId);
  updateHeaderTitle(getSectionTitle(sectionId));

  const contentArea = document.getElementById("content-area");
  if (!contentArea) return;

  contentArea.innerHTML = "";

  switch (sectionId) {
    case "notes":
      contentArea.innerHTML = "<p>Notes section - Coming soon</p>";
      break;
    case "tasks":
      contentArea.innerHTML = "<p>Tasks section - Coming soon</p>";
      break;
    case "meetings":
      contentArea.innerHTML = "<p>Meetings section - Coming soon</p>";
      break;
    case "settings":
      const settingsPanel = createSettingsPanel({
        onSettingsChanged: (settings) => {
          console.log("Settings changed:", settings);
        },
      });
      contentArea.appendChild(settingsPanel);
      break;
    default:
      contentArea.innerHTML = "<p>Unknown section</p>";
  }
}

/**
 * Get the title for a section
 */
function getSectionTitle(sectionId: string): string {
  const titles: Record<string, string> = {
    notes: "Notes",
    tasks: "Tasks",
    meetings: "Meetings",
    settings: "Settings",
  };
  return titles[sectionId] || "FocusOn";
}

/**
 * Initialize app when DOM is ready
 */
window.addEventListener("DOMContentLoaded", () => {
  initializeApp();
});
