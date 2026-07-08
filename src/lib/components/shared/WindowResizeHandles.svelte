<script lang="ts">
  /// Invisible edge/corner hit zones that make an undecorated window
  /// resizable with a plain mouse drag.
  ///
  /// Without native decorations, Linux window managers offer no resize
  /// borders (only WM shortcuts like Super+RightClick). These handles call
  /// Tauri's `startResizeDragging`, which hands the drag over to the OS so
  /// resizing behaves exactly like a decorated window.
  import { getCurrentWindow, type ResizeDirection } from "@tauri-apps/api/window";

  const appWindow = getCurrentWindow();

  /** One entry per edge/corner: CSS class + OS resize direction. */
  const zones: { class: string; dir: ResizeDirection }[] = [
    { class: "n", dir: "North" },
    { class: "s", dir: "South" },
    { class: "e", dir: "East" },
    { class: "w", dir: "West" },
    { class: "ne", dir: "NorthEast" },
    { class: "nw", dir: "NorthWest" },
    { class: "se", dir: "SouthEast" },
    { class: "sw", dir: "SouthWest" },
  ];

  /** Starts an OS-managed resize drag (left mouse button only). */
  function onmousedown(event: MouseEvent, dir: ResizeDirection): void {
    if (event.button !== 0) return;
    event.preventDefault();
    appWindow.startResizeDragging(dir);
  }
</script>

{#each zones as zone (zone.class)}
  <div
    class="handle {zone.class}"
    role="presentation"
    onmousedown={(event) => onmousedown(event, zone.dir)}
  ></div>
{/each}

<style>
  .handle {
    position: absolute;
    z-index: 100; /* Above the header bar so edges always win. */
  }

  /* Edges (corners are left free for the corner handles). */
  .n { top: 0; left: 12px; right: 12px; height: 6px; cursor: n-resize; }
  .s { bottom: 0; left: 12px; right: 12px; height: 6px; cursor: s-resize; }
  .e { right: 0; top: 12px; bottom: 12px; width: 6px; cursor: e-resize; }
  .w { left: 0; top: 12px; bottom: 12px; width: 6px; cursor: w-resize; }

  /* Corners: larger hit zones for comfortable diagonal resizing. */
  .ne { top: 0; right: 0; width: 12px; height: 12px; cursor: ne-resize; }
  .nw { top: 0; left: 0; width: 12px; height: 12px; cursor: nw-resize; }
  .se { bottom: 0; right: 0; width: 12px; height: 12px; cursor: se-resize; }
  .sw { bottom: 0; left: 0; width: 12px; height: 12px; cursor: sw-resize; }
</style>
