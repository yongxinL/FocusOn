/**
 * Header component
 * 
 * Displays the application title and controls.
 */

export interface HeaderConfig {
  title: string;
  showControls?: boolean;
}

/**
 * Create the header HTML element
 */
export function createHeader(config: HeaderConfig): HTMLElement {
  const header = document.createElement("header");
  header.className = "header";

  const title = document.createElement("h1");
  title.className = "header-title";
  title.textContent = config.title;
  header.appendChild(title);

  if (config.showControls !== false) {
    const controls = document.createElement("div");
    controls.className = "header-controls";
    controls.id = "header-controls";
    header.appendChild(controls);
  }

  return header;
}

/**
 * Add a control button to the header
 */
export function addHeaderControl(
  id: string,
  label: string,
  onClick: () => void
): void {
  const controls = document.getElementById("header-controls");
  if (!controls) return;

  const button = document.createElement("button");
  button.id = id;
  button.className = "header-button";
  button.textContent = label;
  button.addEventListener("click", onClick);

  controls.appendChild(button);
}

/**
 * Update the header title
 */
export function updateHeaderTitle(title: string): void {
  const titleElement = document.querySelector(".header-title");
  if (titleElement) {
    titleElement.textContent = title;
  }
}
