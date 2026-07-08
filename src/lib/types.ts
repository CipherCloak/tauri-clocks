/// Shared TypeScript types mirroring the Rust event/command payloads.
/// Keep field names in sync with the `Serialize` structs in `src-tauri/src/`.

/** Payload of the `stopwatch://tick` event and `get_stopwatch_state` command. */
export interface StopwatchTick {
  /** Total elapsed time in milliseconds. */
  elapsed_ms: number;
  /** Whether the stopwatch is currently running. */
  running: boolean;
}

/** Payload of the `timer://tick` event and `get_timer_state` command. */
export interface TimerTick {
  /** Remaining time in milliseconds. */
  remaining_ms: number;
  /** Total configured duration in milliseconds (0 = timer not configured). */
  duration_ms: number;
  /** Whether the countdown is currently running. */
  running: boolean;
  /** True once the countdown reached zero (cleared by reset). */
  finished: boolean;
}
