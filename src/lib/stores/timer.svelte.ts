/// Runes-based reactive store for the countdown timer.
///
/// Mirrors the backend state (`timer.rs`). The backend is the single source
/// of truth: this store never counts down by itself — it only reacts to
/// `timer://tick` events and invokes commands for user actions.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { TimerTick } from "../types";
// Alarm sound: Ogg Vorbis pre-encoded as base64, embedded at COMPILE TIME
// by Vite's `?raw` import — no file I/O or network request at runtime.
// Imported straight from the project root so updating `audio.ogg.base64`
// is picked up by the next build (no intermediate copy to keep in sync).
import alarmBase64 from "../../../audio.ogg.base64?raw";

/** Event channel name — must match `TIMER_TICK_EVENT` in `timer.rs`. */
const TICK_EVENT = "timer://tick";

/** Embedded alarm sound as raw Ogg Vorbis bytes (decoded from base64). */
function alarmBytes(): ArrayBuffer {
  const binary = atob(alarmBase64.replace(/\s+/g, ""));
  return Uint8Array.from(binary, (char) => char.charCodeAt(0)).buffer;
}

class TimerStore {
  /** Remaining time in milliseconds, updated by backend events (5 Hz). */
  remainingMs = $state(0);
  /** Total configured duration in milliseconds (0 = not configured). */
  durationMs = $state(0);
  /** Whether the countdown is currently running. */
  running = $state(false);
  /** True once the countdown reached zero (cleared by reset). */
  finished = $state(false);

  /** True when no countdown is configured (the duration picker is shown). */
  readonly idle = $derived(this.durationMs === 0);

  /** Whether the audio alert plays when the countdown finishes. */
  soundEnabled = $state(true);

  // Alarm playback uses the Web Audio API instead of an HTMLAudioElement:
  // `AudioBufferSourceNode.loop` repeats the decoded PCM sample-accurately,
  // with none of the gap/click artifacts media elements produce on loop.
  #audioCtx: AudioContext | null = null;
  #alarmBuffer: AudioBuffer | null = null;
  #alarmSource: AudioBufferSourceNode | null = null;

  /**
   * Subscribes to backend ticks and syncs the initial state.
   * Returns the unlisten function; call it when the owning component unmounts.
   */
  async init(): Promise<UnlistenFn> {
    const unlisten = await listen<TimerTick>(TICK_EVENT, (event) => {
      this.apply(event.payload);
    });
    this.apply(await invoke<TimerTick>("get_timer_state"));
    return unlisten;
  }

  /** Applies a backend snapshot to the reactive state. */
  private apply(tick: TimerTick): void {
    // The alarm rings while `finished` is set and stops the moment the user
    // resets the timer (the backend clears the flag).
    if (tick.finished && !this.finished) this.startAlarm();
    else if (!tick.finished && this.finished) this.stopAlarm();

    this.remainingMs = tick.remaining_ms;
    this.durationMs = tick.duration_ms;
    this.running = tick.running;
    this.finished = tick.finished;
  }

  /** Starts the gapless looping alarm sound (no-op if sound is disabled). */
  private async startAlarm(): Promise<void> {
    if (!this.soundEnabled) return;
    try {
      this.#audioCtx ??= new AudioContext();
      // Autoplay policies may leave a freshly created context suspended.
      if (this.#audioCtx.state === "suspended") {
        await this.#audioCtx.resume();
      }
      // Decode the embedded Ogg Vorbis once, then reuse the PCM buffer.
      this.#alarmBuffer ??= await this.#audioCtx.decodeAudioData(alarmBytes());

      this.stopAlarm(); // Never stack two sources.
      const source = this.#audioCtx.createBufferSource();
      source.buffer = this.#alarmBuffer;
      source.loop = true; // Sample-accurate loop: no boundary click.
      source.connect(this.#audioCtx.destination);
      source.start();
      this.#alarmSource = source;
    } catch (error) {
      console.error("alarm playback failed:", error);
    }
  }

  /** Stops the alarm. A fresh source is created on the next ring. */
  private stopAlarm(): void {
    if (this.#alarmSource) {
      this.#alarmSource.stop();
      this.#alarmSource.disconnect();
      this.#alarmSource = null;
    }
  }

  /** Configures and starts a new countdown. */
  start(durationMs: number): Promise<void> {
    return invoke("start_timer", { durationMs });
  }

  /** Pauses the running countdown. */
  pause(): Promise<void> {
    return invoke("pause_timer");
  }

  /** Resumes a paused countdown. */
  resume(): Promise<void> {
    return invoke("resume_timer");
  }

  /** Stops and clears the timer (back to the duration picker). */
  reset(): Promise<void> {
    return invoke("reset_timer");
  }

  /**
   * Enables/disables the audio alert. Disabling while the alarm is
   * ringing silences it immediately.
   */
  setSoundEnabled(enabled: boolean): void {
    this.soundEnabled = enabled;
    if (!enabled) this.stopAlarm();
  }
}

/** Singleton store instance shared across the app. */
export const timer = new TimerStore();
