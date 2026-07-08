<script lang="ts">
  /// Root component: GNOME-style header bar with view switcher + active view.
  ///
  /// The window is undecorated and transparent (see tauri.conf.json), so this
  /// component draws its own rounded "window frame":
  /// - `.app` paints the background with a CSS border-radius.
  /// - The header carries `data-tauri-drag-region` so the user can move the
  ///   window (double-click toggles maximize, handled natively by Tauri).
  /// - Rounded corners are disabled while the window is maximized.
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import TabBar from "./lib/components/shared/TabBar.svelte";
  import WindowControls from "./lib/components/shared/WindowControls.svelte";
  import WindowResizeHandles from "./lib/components/shared/WindowResizeHandles.svelte";
  import ThemeToggle from "./lib/components/shared/ThemeToggle.svelte";
  import Stopwatch from "./lib/components/Stopwatch.svelte";
  import Timer from "./lib/components/Timer.svelte";

  const tabs = [
    { id: "stopwatch", label: "Stopwatch" },
    { id: "timer", label: "Timer" },
  ] as const;

  type TabId = (typeof tabs)[number]["id"];

  /** Currently active view. */
  let active = $state<TabId>("stopwatch");

  /** Whether the window is maximized (square corners while true). */
  let maximized = $state(false);

  const appWindow = getCurrentWindow();

  // Track the maximized state to toggle the rounded corners.
  $effect(() => {
    let unlisten: UnlistenFn | undefined;
    let disposed = false;

    appWindow.isMaximized().then((value) => (maximized = value));
    appWindow
      .onResized(async () => {
        maximized = await appWindow.isMaximized();
      })
      .then((fn) => {
        if (disposed) fn();
        else unlisten = fn;
      });

    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  // Tell the backend when the window is hidden/minimized so the emitter
  // threads skip pushing ticks (timekeeping continues; the UI resyncs on
  // the first tick after the window becomes visible again).
  $effect(() => {
    const onVisibilityChange = () => {
      invoke("set_ui_visible", {
        visible: document.visibilityState === "visible",
      });
    };
    document.addEventListener("visibilitychange", onVisibilityChange);
    return () => document.removeEventListener("visibilitychange", onVisibilityChange);
  });
</script>

<div class="app" class:maximized>
  {#if !maximized}
    <WindowResizeHandles />
  {/if}

  <header class="header-bar" data-tauri-drag-region>
    <div class="theme-area">
      <ThemeToggle />
    </div>
    <TabBar {tabs} {active} onselect={(id) => (active = id as TabId)} />
    <div class="controls-area">
      <WindowControls />
    </div>
  </header>

  <main class="content">
    {#if active === "stopwatch"}
      <Stopwatch />
    {:else}
      <Timer />
    {/if}
  </main>
</div>

<style>
  /* The window itself is transparent: this element IS the visible window,
     so its border-radius produces the rounded corners. */
  .app {
    position: relative; /* Anchor for the absolute resize handles. */
    display: flex;
    flex-direction: column;
    height: 100vh;
    background: var(--window-bg);
    border-radius: 12px;
    box-shadow: inset 0 0 0 1px var(--window-outline);
    overflow: hidden;
  }

  /* Square corners while maximized, like native GNOME windows. */
  .app.maximized {
    border-radius: 0;
    box-shadow: none;
  }

  .header-bar {
    position: relative;
    display: flex;
    justify-content: center;
    align-items: center;
    padding: 8px 12px;
    background: var(--headerbar-bg);
    border-bottom: 1px solid var(--border-color);
  }

  .controls-area {
    position: absolute;
    right: 10px;
    top: 50%;
    transform: translateY(-50%);
  }

  .theme-area {
    position: absolute;
    left: 10px;
    top: 50%;
    transform: translateY(-50%);
  }

  .content {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: auto;
  }
</style>
