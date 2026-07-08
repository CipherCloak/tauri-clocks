/// Runes-based theme manager (light / dark).
///
/// The active theme is applied as `data-theme` on `<html>`; all design tokens
/// in `styles/app.css` key off that attribute. The user's choice is persisted
/// in `localStorage`; on first run the OS preference is used as the default.

export type Theme = "light" | "dark";

/** localStorage key holding the persisted theme choice. */
const STORAGE_KEY = "tauri-clocks.theme";

class ThemeStore {
  /** Currently active theme. */
  current = $state<Theme>("light");

  /**
   * Resolves the initial theme (persisted choice, falling back to the OS
   * preference) and applies it. Call once before mounting the app to avoid
   * a flash of the wrong theme.
   */
  init(): void {
    const stored = localStorage.getItem(STORAGE_KEY);
    const system: Theme = window.matchMedia("(prefers-color-scheme: dark)").matches
      ? "dark"
      : "light";
    this.apply(stored === "light" || stored === "dark" ? stored : system);
  }

  /** Switches between light and dark. */
  toggle(): void {
    this.apply(this.current === "dark" ? "light" : "dark");
  }

  /** Applies and persists the given theme. */
  private apply(theme: Theme): void {
    this.current = theme;
    document.documentElement.dataset.theme = theme;
    localStorage.setItem(STORAGE_KEY, theme);
  }
}

/** Singleton store instance shared across the app. */
export const theme = new ThemeStore();
