<script lang="ts">
  /// Large monospace time readout: `[H:]MM:SS.cc` (centiseconds).
  /// Pure presentational component — formatting is derived from `elapsedMs`.
  interface Props {
    /** Elapsed time in milliseconds. */
    elapsedMs: number;
  }

  let { elapsedMs }: Props = $props();

  /** Zero-pads a number to two digits. */
  const pad = (n: number): string => String(n).padStart(2, "0");

  const hours = $derived(Math.floor(elapsedMs / 3_600_000));
  const minutes = $derived(Math.floor(elapsedMs / 60_000) % 60);
  const seconds = $derived(Math.floor(elapsedMs / 1_000) % 60);
  const centis = $derived(Math.floor(elapsedMs / 10) % 100);
</script>

<div class="time-display" aria-live="off">
  {#if hours > 0}<span class="unit">{hours}</span><span class="sep">:</span>{/if}
  <span class="unit">{pad(minutes)}</span><span class="sep">:</span>
  <span class="unit">{pad(seconds)}</span>
  <span class="fraction">.{pad(centis)}</span>
</div>

<style>
  .time-display {
    font-size: clamp(3rem, 16vw, 6rem);
    font-weight: 300;
    /* Tabular figures keep the layout stable while digits change at 60 fps. */
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.02em;
    color: var(--fg-color);
    user-select: none;
  }

  .fraction {
    font-size: 0.5em;
    color: var(--dim-color);
  }

  .sep {
    color: var(--dim-color);
  }
</style>
