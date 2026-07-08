//! Countdown timer backed by a dedicated OS thread.
//!
//! Same architecture as the stopwatch (see `stopwatch.rs`):
//! - Monotonic timing with [`std::time::Instant`] — the remaining time is always
//!   recomputed from the segment start, never decremented tick by tick.
//! - The emitter thread sleeps on a [`Condvar`] while idle (zero CPU).
//! - When the countdown reaches zero the `finished` flag is set; the frontend
//!   reacts by looping the alarm sound and blinking the ring until reset.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Condvar, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

/// Event channel used to push timer updates to the frontend.
///
/// Frontend usage: `listen("timer://tick", (event) => { ... })`.
pub const TIMER_TICK_EVENT: &str = "timer://tick";

/// How often the backend pushes updates to the frontend (5 Hz).
///
/// The timer view only renders whole seconds plus a slow-moving progress
/// ring, so each second rollover lands within 200 ms of the true instant —
/// imperceptible — at minimal render cost. Precision is unaffected: remaining
/// time is always recomputed from the monotonic clock.
const TICK_INTERVAL: Duration = Duration::from_millis(200);

/// Payload emitted to the frontend on every tick and after each state transition.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct TimerTick {
    /// Remaining time in milliseconds.
    pub remaining_ms: u64,
    /// Total configured duration in milliseconds (0 = timer not configured).
    pub duration_ms: u64,
    /// Whether the countdown is currently running.
    pub running: bool,
    /// `true` once the countdown reached zero (cleared by `reset_timer`).
    pub finished: bool,
}

/// Internal timer data, always accessed under the [`Mutex`] in [`TimerState`].
#[derive(Debug, Default)]
struct TimerCore {
    /// Total configured duration.
    duration: Duration,
    /// Remaining time as of the last start/pause transition.
    remaining_base: Duration,
    /// Instant at which the current run segment started (`None` while paused).
    started_at: Option<Instant>,
    /// Set when the countdown reached zero.
    finished: bool,
}

impl TimerCore {
    /// Returns `true` while the countdown is in progress.
    fn is_running(&self) -> bool {
        self.started_at.is_some()
    }

    /// Remaining time right now (saturates at zero).
    fn remaining(&self) -> Duration {
        match self.started_at {
            Some(started_at) => self.remaining_base.saturating_sub(started_at.elapsed()),
            None => self.remaining_base,
        }
    }

    /// Builds the event payload for the current state.
    fn snapshot(&self) -> TimerTick {
        TimerTick {
            remaining_ms: self.remaining().as_millis() as u64,
            duration_ms: self.duration.as_millis() as u64,
            running: self.is_running(),
            finished: self.finished,
        }
    }
}

/// Thread-safe timer state registered with Tauri via `app.manage(...)`.
pub struct TimerState {
    inner: Arc<(Mutex<TimerCore>, Condvar)>,
}

impl TimerState {
    /// Creates an idle, unconfigured timer.
    pub fn new() -> Self {
        Self {
            inner: Arc::new((Mutex::new(TimerCore::default()), Condvar::new())),
        }
    }

    /// Spawns the background emitter thread.
    ///
    /// - **Idle**: blocks on the condvar (0% CPU) until `start_timer` notifies it.
    /// - **Running**: emits [`TIMER_TICK_EVENT`] every [`TICK_INTERVAL`],
    ///   skipping the emit while `ui_visible` is false (window minimized).
    /// - **On zero**: stops the countdown and emits a final tick with the
    ///   `finished` flag set — ALWAYS, even while hidden, so the frontend
    ///   alarm rings with the window minimized.
    pub fn spawn_emitter(&self, app: AppHandle, ui_visible: Arc<AtomicBool>) {
        let shared = Arc::clone(&self.inner);

        thread::Builder::new()
            .name("timer-emitter".into())
            .spawn(move || {
                let (lock, condvar) = &*shared;
                loop {
                    // Take a snapshot under the lock; sleep while not running.
                    let (snapshot, just_finished) = {
                        let mut core = lock.lock().expect("timer mutex poisoned");
                        while !core.is_running() {
                            core = condvar.wait(core).expect("timer mutex poisoned");
                        }

                        // Countdown reached zero: transition to "finished".
                        if core.remaining().is_zero() {
                            core.started_at = None;
                            core.remaining_base = Duration::ZERO;
                            core.finished = true;
                            (core.snapshot(), true)
                        } else {
                            (core.snapshot(), false)
                        }
                    }; // Lock is released here, before emitting.

                    // Regular ticks are skipped while the window is hidden, but
                    // the `finished` transition is always pushed so the alarm
                    // rings even when minimized.
                    // If emitting fails the app is shutting down: exit the thread.
                    if (just_finished || ui_visible.load(Ordering::Relaxed))
                        && app.emit(TIMER_TICK_EVENT, snapshot).is_err()
                    {
                        break;
                    }

                    if just_finished {
                        // Bring the window back to the foreground (restoring
                        // it if minimized) so the finished timer is seen.
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                        continue; // Back to idle wait, skip the sleep.
                    }

                    thread::sleep(TICK_INTERVAL);
                }
            })
            .expect("failed to spawn timer emitter thread");
    }

    /// Runs `f` with exclusive access to the core, then returns a fresh snapshot.
    fn mutate(&self, f: impl FnOnce(&mut TimerCore)) -> TimerTick {
        let (lock, condvar) = &*self.inner;
        let mut core = lock.lock().expect("timer mutex poisoned");
        f(&mut core);
        // Wake the emitter thread in case the countdown just started running.
        condvar.notify_all();
        core.snapshot()
    }
}

impl Default for TimerState {
    fn default() -> Self {
        Self::new()
    }
}

// ─────────────────────────────── Tauri commands ───────────────────────────────

/// Configures and starts a new countdown of `duration_ms` milliseconds.
///
/// Frontend usage: `invoke("start_timer", { durationMs: 90_000 })`.
#[tauri::command]
pub fn start_timer(duration_ms: u64, state: State<'_, TimerState>) -> Result<(), String> {
    if duration_ms == 0 {
        return Err("Timer duration must be greater than zero".into());
    }
    state.mutate(|core| {
        core.duration = Duration::from_millis(duration_ms);
        core.remaining_base = core.duration;
        core.started_at = Some(Instant::now());
        core.finished = false;
    });
    Ok(())
}

/// Pauses the countdown, folding the in-progress segment into the remaining
/// base. Emits a final tick so the UI freezes on the exact pause value.
///
/// Frontend usage: `invoke("pause_timer")`.
#[tauri::command]
pub fn pause_timer(app: AppHandle, state: State<'_, TimerState>) {
    let snapshot = state.mutate(|core| {
        if let Some(started_at) = core.started_at.take() {
            core.remaining_base = core.remaining_base.saturating_sub(started_at.elapsed());
        }
    });
    // The emitter is now asleep, so push the final value ourselves.
    let _ = app.emit(TIMER_TICK_EVENT, snapshot);
}

/// Resumes a paused countdown. No-op if already running, finished, or idle.
///
/// Frontend usage: `invoke("resume_timer")`.
#[tauri::command]
pub fn resume_timer(state: State<'_, TimerState>) {
    state.mutate(|core| {
        if !core.is_running() && !core.finished && !core.remaining_base.is_zero() {
            core.started_at = Some(Instant::now());
        }
    });
}

/// Stops and clears the timer, returning it to the unconfigured state
/// (the frontend shows the duration picker again).
///
/// Frontend usage: `invoke("reset_timer")`.
#[tauri::command]
pub fn reset_timer(app: AppHandle, state: State<'_, TimerState>) {
    let snapshot = state.mutate(|core| {
        *core = TimerCore::default();
    });
    let _ = app.emit(TIMER_TICK_EVENT, snapshot);
}

/// Returns the current timer state without mutating it.
///
/// Called by the frontend on mount to sync the UI with the backend.
#[tauri::command]
pub fn get_timer_state(state: State<'_, TimerState>) -> TimerTick {
    let (lock, _) = &*state.inner;
    lock.lock().expect("timer mutex poisoned").snapshot()
}
