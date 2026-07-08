<script lang="ts">
  /// Stopwatch view: reacts to backend ticks, never measures time itself.
  import { stopwatch } from "../stores/stopwatch.svelte";
  import TimeDisplay from "./shared/TimeDisplay.svelte";
  import ControlButton from "./shared/ControlButton.svelte";
  import type { UnlistenFn } from "@tauri-apps/api/event";

  // Subscribe to backend events while this view is mounted.
  $effect(() => {
    let unlisten: UnlistenFn | undefined;
    let disposed = false;

    stopwatch.init().then((fn) => {
      // Handle the race where the effect is torn down before init resolves.
      if (disposed) fn();
      else unlisten = fn;
    });

    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  /** True when the stopwatch is paused with time on the clock. */
  const paused = $derived(!stopwatch.running && stopwatch.elapsedMs > 0);
</script>

<section class="stopwatch">
  <TimeDisplay elapsedMs={stopwatch.elapsedMs} />

  <div class="controls">
    {#if stopwatch.running}
      <ControlButton variant="neutral" onclick={() => stopwatch.pause()}>
        Pause
      </ControlButton>
    {:else}
      <ControlButton variant="suggested" onclick={() => stopwatch.start()}>
        {paused ? "Resume" : "Start"}
      </ControlButton>
    {/if}

    <ControlButton
      variant="destructive"
      disabled={stopwatch.elapsedMs === 0}
      onclick={() => stopwatch.reset()}
    >
      Reset
    </ControlButton>
  </div>
</section>

<style>
  .stopwatch {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: clamp(24px, 8vh, 64px);
    padding: 24px;
  }

  .controls {
    display: flex;
    gap: 16px;
    flex-wrap: wrap;
    justify-content: center;
  }
</style>
