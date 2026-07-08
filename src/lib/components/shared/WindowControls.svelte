<script lang="ts">
  /// GNOME-style window control buttons (minimize / close).
  /// Needed because the window runs without native decorations
  /// (`decorations: false` in tauri.conf.json).
  import { getCurrentWindow } from "@tauri-apps/api/window";

  const appWindow = getCurrentWindow();
</script>

<div class="window-controls">
  <button
    class="window-button"
    aria-label="Minimize"
    onclick={() => appWindow.minimize()}
  >
    <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
      <line x1="4" y1="11" x2="12" y2="11" stroke="currentColor" stroke-width="1.5" />
    </svg>
  </button>

  <button
    class="window-button"
    aria-label="Close"
    onclick={() => appWindow.close()}
  >
    <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
      <line x1="4.5" y1="4.5" x2="11.5" y2="11.5" stroke="currentColor" stroke-width="1.5" />
      <line x1="11.5" y1="4.5" x2="4.5" y2="11.5" stroke="currentColor" stroke-width="1.5" />
    </svg>
  </button>
</div>

<style>
  .window-controls {
    display: flex;
    gap: 8px;
  }

  /* Adwaita-like circular buttons. */
  .window-button {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border: none;
    border-radius: 50%;
    background: var(--button-bg);
    color: var(--fg-color);
    cursor: pointer;
    transition: background 120ms ease;
  }

  .window-button:hover {
    background: var(--button-hover-bg);
  }
</style>
