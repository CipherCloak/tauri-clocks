/// Runes-based reactive store for the stopwatch.
///
/// The backend is the single source of truth for time: this store never
/// measures time itself (no `setInterval`/`setTimeout`). It only:
///   1. Listens to `stopwatch://tick` events pushed by the Rust emitter thread.
///   2. Invokes Tauri commands for user actions (start / pause / reset).
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { StopwatchTick } from "../types";

/** Event channel name — must match `STOPWATCH_TICK_EVENT` in `stopwatch.rs`. */
const TICK_EVENT = "stopwatch://tick";

class StopwatchStore {
  /** Elapsed time in milliseconds, updated by backend events (10 Hz). */
  elapsedMs = $state(0);
  /** Whether the stopwatch is currently running. */
  running = $state(false);

  /**
   * Subscribes to backend ticks and syncs the initial state.
   * Returns the unlisten function; call it when the owning component unmounts.
   */
  async init(): Promise<UnlistenFn> {
    const unlisten = await listen<StopwatchTick>(TICK_EVENT, (event) => {
      this.apply(event.payload);
    });
    // Pull the current state once, so the UI is correct even if the
    // stopwatch was already running before this component mounted.
    this.apply(await invoke<StopwatchTick>("get_stopwatch_state"));
    return unlisten;
  }

  /** Applies a backend snapshot to the reactive state. */
  private apply(tick: StopwatchTick): void {
    this.elapsedMs = tick.elapsed_ms;
    this.running = tick.running;
  }

  /** Starts or resumes the stopwatch. */
  start(): Promise<void> {
    return invoke("start_stopwatch");
  }

  /** Pauses the stopwatch, keeping the elapsed time. */
  pause(): Promise<void> {
    return invoke("pause_stopwatch");
  }

  /** Stops the stopwatch and resets it to zero. */
  reset(): Promise<void> {
    return invoke("reset_stopwatch");
  }
}

/** Singleton store instance shared across the app. */
export const stopwatch = new StopwatchStore();
