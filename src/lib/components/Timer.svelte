<script lang="ts">
  /// Timer view: duration picker → backend-driven countdown with progress ring.
  /// When the countdown hits zero the BACKEND fires the native notification;
  /// this component only renders state.
  import { timer } from "../stores/timer.svelte";
  import ControlButton from "./shared/ControlButton.svelte";
  import type { UnlistenFn } from "@tauri-apps/api/event";

  // Duration picker inputs, kept as zero-padded strings ("00") because
  // number inputs cannot display leading zeros.
  let hours = $state("00");
  let minutes = $state("00");
  let seconds = $state("00");

  /** Parses a picker field, clamping into [0, max]. */
  const toUnit = (value: string, max: number): number =>
    Math.min(max, parseInt(value.replace(/\D/g, ""), 10) || 0);

  /** Picker total in milliseconds (always computed from clamped values). */
  const pickedMs = $derived(
    (toUnit(hours, 99) * 3600 + toUnit(minutes, 59) * 60 + toUnit(seconds, 59)) * 1000,
  );

  /** Re-formats every picker field as a clamped, zero-padded value. */
  function normalizePicker(): void {
    hours = pad(toUnit(hours, 99));
    minutes = pad(toUnit(minutes, 59));
    seconds = pad(toUnit(seconds, 59));
  }

  /** Increments/decrements a picker field, wrapping around its range. */
  function step(unit: "hours" | "minutes" | "seconds", delta: number): void {
    const max = unit === "hours" ? 99 : 59;
    const apply = (value: string): string =>
      pad((toUnit(value, max) + delta + max + 1) % (max + 1));
    if (unit === "hours") hours = apply(hours);
    else if (unit === "minutes") minutes = apply(minutes);
    else seconds = apply(seconds);
  }

  /** Quick Start presets: clicking one starts the countdown immediately. */
  const PRESETS = [
    { label: "1 m", ms: 1 * 60_000 },
    { label: "2 m", ms: 2 * 60_000 },
    { label: "3 m", ms: 3 * 60_000 },
    { label: "4 m", ms: 4 * 60_000 },
    { label: "15 m", ms: 15 * 60_000 },
    { label: "30 m", ms: 30 * 60_000 },
    { label: "45 m", ms: 45 * 60_000 },
    { label: "1 h", ms: 60 * 60_000 },
  ] as const;

  // Subscribe to backend events while this view is mounted.
  $effect(() => {
    let unlisten: UnlistenFn | undefined;
    let disposed = false;

    timer.init().then((fn) => {
      if (disposed) fn();
      else unlisten = fn;
    });

    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  /** Zero-pads a number to two digits. */
  const pad = (n: number): string => String(n).padStart(2, "0");

  // Remaining time, rounded UP so "00:00" only shows when truly finished.
  const totalSeconds = $derived(Math.ceil(timer.remainingMs / 1000));
  const remHours = $derived(Math.floor(totalSeconds / 3600));
  const remMinutes = $derived(Math.floor(totalSeconds / 60) % 60);
  const remSeconds = $derived(totalSeconds % 60);

  // Progress ring geometry (SVG circle).
  const RADIUS = 120;
  const CIRCUMFERENCE = 2 * Math.PI * RADIUS;
  /** Fraction of time remaining, 0..1. */
  const progress = $derived(
    timer.durationMs > 0 ? timer.remainingMs / timer.durationMs : 0,
  );
  /** Arc offset: empties as time passes; full (blinking) circle when finished. */
  const dashOffset = $derived(timer.finished ? 0 : CIRCUMFERENCE * (1 - progress));

  /** Starts the countdown with ENTER while the picker is shown. */
  function onkeydown(event: KeyboardEvent): void {
    if (event.key === "Enter" && timer.idle && pickedMs > 0) {
      event.preventDefault();
      timer.start(pickedMs);
    }
  }
</script>

<svelte:window {onkeydown} />

<section class="timer">
  {#if timer.idle}
    <!-- Quick Start presets -->
    <section class="group">
      <h3>Quick Start</h3>
      <div class="presets">
        {#each PRESETS as preset (preset.label)}
          <button class="preset" onclick={() => timer.start(preset.ms)}>
            {preset.label}
          </button>
        {/each}
      </div>
    </section>

    <!-- Duration picker with +/- steppers -->
    <section class="group">
      <h3>Set Timer</h3>
      <div class="picker" aria-label="Timer duration">
        <div class="unit">
          <button class="step" aria-label="Increase hours" onclick={() => step("hours", 1)}>+</button>
          <input
            type="text"
            inputmode="numeric"
            maxlength="2"
            aria-label="Hours"
            bind:value={hours}
            onchange={normalizePicker}
            onfocus={(event) => event.currentTarget.select()}
          />
          <button class="step" aria-label="Decrease hours" onclick={() => step("hours", -1)}>&minus;</button>
        </div>
        <span class="colon">:</span>
        <div class="unit">
          <button class="step" aria-label="Increase minutes" onclick={() => step("minutes", 1)}>+</button>
          <input
            type="text"
            inputmode="numeric"
            maxlength="2"
            aria-label="Minutes"
            bind:value={minutes}
            onchange={normalizePicker}
            onfocus={(event) => event.currentTarget.select()}
          />
          <button class="step" aria-label="Decrease minutes" onclick={() => step("minutes", -1)}>&minus;</button>
        </div>
        <span class="colon">:</span>
        <div class="unit">
          <button class="step" aria-label="Increase seconds" onclick={() => step("seconds", 1)}>+</button>
          <input
            type="text"
            inputmode="numeric"
            maxlength="2"
            aria-label="Seconds"
            bind:value={seconds}
            onchange={normalizePicker}
            onfocus={(event) => event.currentTarget.select()}
          />
          <button class="step" aria-label="Decrease seconds" onclick={() => step("seconds", -1)}>&minus;</button>
        </div>
      </div>
    </section>

    <div class="controls">
      <ControlButton
        variant="suggested"
        disabled={pickedMs === 0}
        onclick={() => timer.start(pickedMs)}
      >
        Start
      </ControlButton>
    </div>
  {:else}
    <!-- Countdown display with progress ring -->
    <div class="ring-wrap" class:finished={timer.finished}>
      <svg class="ring" viewBox="0 0 280 280" role="img" aria-label="Time remaining">
        <circle class="track" cx="140" cy="140" r={RADIUS} />
        <circle
          class="fill"
          cx="140"
          cy="140"
          r={RADIUS}
          stroke-dasharray={CIRCUMFERENCE}
          stroke-dashoffset={dashOffset}
        />
      </svg>
      <div class="readout">
        {#if remHours > 0}{remHours}:{/if}{pad(remMinutes)}:{pad(remSeconds)}
      </div>
    </div>

    <div class="controls">
      {#if timer.running}
        <ControlButton variant="neutral" onclick={() => timer.pause()}>
          Pause
        </ControlButton>
      {:else if !timer.finished}
        <ControlButton variant="suggested" onclick={() => timer.resume()}>
          Resume
        </ControlButton>
      {/if}

      <ControlButton variant="destructive" onclick={() => timer.reset()}>
        Reset
      </ControlButton>
    </div>
  {/if}

  <!-- Audio alert preference (also silences a ringing alarm when unchecked). -->
  <label class="sound-option">
    <input
      type="checkbox"
      checked={timer.soundEnabled}
      onchange={(event) => timer.setSoundEnabled(event.currentTarget.checked)}
    />
    Audio alert
  </label>
</section>

<style>
  .timer {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: clamp(20px, 5vh, 40px);
    padding: 24px;
  }

  /* ── Section groups (Quick Start / Set Timer) ── */
  .group {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 14px;
  }

  .group h3 {
    font-size: 0.95rem;
    font-weight: 700;
    color: var(--fg-color);
  }

  /* ── Quick Start presets ── */
  .presets {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 10px;
  }

  .preset {
    border: none;
    border-radius: 10px;
    background: var(--button-bg);
    color: var(--fg-color);
    font: inherit;
    font-size: 0.9rem;
    font-weight: 600;
    padding: 10px 18px;
    cursor: pointer;
    transition: background 120ms ease;
  }

  .preset:hover {
    background: var(--button-hover-bg);
  }

  /* ── Duration picker with steppers ── */
  .picker {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .unit {
    display: flex;
    flex-direction: column;
    gap: 6px;
    width: clamp(72px, 18vw, 104px);
  }

  .step {
    border: none;
    border-radius: 10px;
    background: var(--button-bg);
    color: var(--fg-color);
    font-size: 1.1rem;
    font-weight: 600;
    line-height: 1;
    padding: 9px 0;
    cursor: pointer;
    transition: background 120ms ease;
  }

  .step:hover {
    background: var(--button-hover-bg);
  }

  .unit input {
    width: 100%;
    border: none;
    border-radius: 10px;
    background: var(--tab-bg);
    color: var(--fg-color);
    font-size: clamp(2rem, 8vw, 3rem);
    font-weight: 300;
    font-variant-numeric: tabular-nums;
    text-align: center;
    padding: 6px 0;
    outline: none;
  }

  .unit input:focus {
    outline: 2px solid var(--accent-color);
    outline-offset: -2px;
  }

  .colon {
    color: var(--dim-color);
    font-size: 1.6rem;
    font-weight: 600;
  }

  /* ── Countdown ring ── */
  .ring-wrap {
    position: relative;
    width: min(60vw, 280px);
    aspect-ratio: 1;
  }

  .ring {
    width: 100%;
    height: 100%;
    /* Start the progress arc at 12 o'clock. */
    transform: rotate(-90deg);
  }

  .track,
  .fill {
    fill: none;
    stroke-width: 8;
  }

  .track {
    stroke: var(--tab-bg);
  }

  .fill {
    stroke: var(--accent-color);
    stroke-linecap: round;
  }

  .finished .fill {
    stroke: var(--destructive-color);
  }

  /* Once the countdown hits zero, the ring blinks until the user presses
     Reset (which clears the `finished` flag in the backend). */
  .finished .ring {
    animation: blink 1s ease-in-out infinite;
  }

  @keyframes blink {
    50% {
      opacity: 0.15;
    }
  }

  .readout {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: clamp(2rem, 9vw, 3.5rem);
    font-weight: 300;
    font-variant-numeric: tabular-nums;
    user-select: none;
  }

  .controls {
    display: flex;
    gap: 16px;
    flex-wrap: wrap;
    justify-content: center;
  }

  .sound-option {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--dim-color);
    font-size: 0.9rem;
    cursor: pointer;
    user-select: none;
  }

  .sound-option input {
    width: 16px;
    height: 16px;
    accent-color: var(--accent-color);
    cursor: pointer;
  }
</style>
