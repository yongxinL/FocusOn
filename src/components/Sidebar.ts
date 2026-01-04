/**
 * Sidebar component
 * 
 * Provides navigation between different sections of the application.
 */

export interface SidebarSection {
  id: string;
  label: string;
  icon: string;
}

export const SIDEBAR_SECTIONS: SidebarSection[] = [
  { id: "notes", label: "Notes", icon: "📝" },
  { id: "tasks", label: "Tasks", icon: "✓" },
  { id: "meetings", label: "Meetings", icon: "🎤" },
  { id: "settings", label: "Settings", icon: "⚙️" },
];

/**
 * Create the sidebar HTML element
 */
export function createSidebar(): HTMLElement {
  const sidebar = document.createElement("aside");
  sidebar.id = "sidebar";
  sidebar.className = "sidebar";

  const nav = document.createElement("nav");
  nav.className = "sidebar-nav";

  SIDEBAR_SECTIONS.forEach((section) => {
    const button = document.createElement("button");
    button.className = "sidebar-button";
    button.dataset.section = section.id;
    button.innerHTML = `<span class="icon">${section.icon}</span><span class="label">${section.label}</span>`;
    nav.appendChild(button);
  });

  sidebar.appendChild(nav);
  return sidebar;
}

/**
 * Set the active sidebar section
 */
export function setActiveSidebarSection(sectionId: string): void {
  // Remove active class from all buttons
  document.querySelectorAll(".sidebar-button").forEach((button) => {
    button.classList.remove("active");
  });

  // Add active class to the selected button
  const activeButton = document.querySelector(
    `.sidebar-button[data-section="${sectionId}"]`
  );
  if (activeButton) {
    activeButton.classList.add("active");
  }
}
