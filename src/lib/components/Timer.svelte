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
    <!-- Duration picker -->
    <div class="picker" aria-label="Timer duration">
      <label class="field">
        <input
          type="text"
          inputmode="numeric"
          maxlength="2"
          bind:value={hours}
          onchange={normalizePicker}
          onfocus={(event) => event.currentTarget.select()}
        />
        <span>h</span>
      </label>
      <span class="colon">:</span>
      <label class="field">
        <input
          type="text"
          inputmode="numeric"
          maxlength="2"
          bind:value={minutes}
          onchange={normalizePicker}
          onfocus={(event) => event.currentTarget.select()}
        />
        <span>m</span>
      </label>
      <span class="colon">:</span>
      <label class="field">
        <input
          type="text"
          inputmode="numeric"
          maxlength="2"
          bind:value={seconds}
          onchange={normalizePicker}
          onfocus={(event) => event.currentTarget.select()}
        />
        <span>s</span>
      </label>
    </div>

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
    gap: clamp(24px, 6vh, 48px);
    padding: 24px;
  }

  /* ── Duration picker ── */
  .picker {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .field {
    display: flex;
    align-items: baseline;
    gap: 6px;
  }

  .field input {
    width: 2.4ch;
    border: none;
    border-bottom: 2px solid var(--border-color);
    background: transparent;
    color: var(--fg-color);
    font-size: clamp(2.5rem, 10vw, 4rem);
    font-weight: 300;
    font-variant-numeric: tabular-nums;
    text-align: center;
    outline: none;
  }

  .field input:focus {
    border-bottom-color: var(--accent-color);
  }

  .field span,
  .colon {
    color: var(--dim-color);
    font-size: 1.2rem;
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
