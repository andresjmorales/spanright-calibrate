/**
 * App theme: follows the system unless the user picks light or dark in Settings.
 * The colors are `light-dark()` pairs in App.css, so all this has to do is force
 * a side with `data-theme`. Kept in localStorage so it applies before the first
 * paint. The calibration overlay has its own colors and ignores this.
 */
import { setWindowTheme } from "./hooks/useTauriCommands";

export type Theme = "system" | "light" | "dark";

const KEY = "spanright-calibrate:theme";

export function savedTheme(): Theme {
  try {
    const v = localStorage.getItem(KEY);
    return v === "light" || v === "dark" ? v : "system";
  } catch {
    return "system";
  }
}

function showTheme(theme: Theme): void {
  if (theme === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = theme;
  // Title bar and native dialogs.
  setWindowTheme(theme).catch((e) => console.warn("Could not set the window theme", e));
}

/** Call once at startup. The window already follows the system by itself. */
export function initTheme(): void {
  const theme = savedTheme();
  if (theme !== "system") showTheme(theme);
}

export function changeTheme(theme: Theme): void {
  if (theme === savedTheme()) return;
  try {
    if (theme === "system") localStorage.removeItem(KEY);
    else localStorage.setItem(KEY, theme);
  } catch (e) {
    console.warn("Could not save the theme", e);
  }
  showTheme(theme);
}
