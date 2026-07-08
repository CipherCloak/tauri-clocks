//! High-precision stopwatch backed by a dedicated OS thread.
//!
//! # Design
//!
//! - Time is measured with [`std::time::Instant`] (a **monotonic** clock), so the
//!   reported elapsed time is immune to system clock adjustments (NTP, DST, manual
//!   changes) and never goes backwards.
//! - A single background "emitter" thread pushes [`StopwatchTick`] events to the
//!   frontend every [`TICK_INTERVAL`] **only while the stopwatch is running**.
//! - While the stopwatch is paused or reset, the emitter thread blocks on a
//!   [`Condvar`], costing **zero CPU**.
//! - The elapsed value is *not* incremented tick by tick (that would accumulate
//!   drift). Instead it is always recomputed as `accumulated + (now - started_at)`,
//!   so precision is that of the OS monotonic clock regardless of emit cadence.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Condvar, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

/// Event channel used to push stopwatch updates to the frontend.
///
/// Frontend usage: `listen("stopwatch://tick", (event) => { ... })`.
pub const STOPWATCH_TICK_EVENT: &str = "stopwatch://tick";

/// How often the backend pushes updates to the frontend (10 Hz).
///
/// Tuned for minimal CPU: the centisecond digits update 10 times per second
/// (they are unreadable at any rate) while seconds stay accurate. Precision is
/// unaffected: elapsed time is always recomputed from the monotonic clock,
/// never accumulated tick by tick.
const TICK_INTERVAL: Duration = Duration::from_millis(100);

/// Payload emitted to the frontend on every tick and after each state transition.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct StopwatchTick {
    /// Total elapsed time in milliseconds.
    pub elapsed_ms: u64,
    /// Whether the stopwatch is currently running.
    pub running: bool,
}

/// Internal stopwatch data, always accessed under the [`Mutex`] in [`StopwatchState`].
#[derive(Debug, Default)]
struct StopwatchCore {
    /// Instant at which the current run segment started (`None` while paused/reset).
    started_at: Option<Instant>,
    /// Time accumulated from previously completed run segments.
    accumulated: Duration,
}

impl StopwatchCore {
    /// Returns `true` while a run segment is in progress.
    fn is_running(&self) -> bool {
        self.started_at.is_some()
    }

    /// Total elapsed time: completed segments + the in-progress segment (if any).
    fn elapsed(&self) -> Duration {
        match self.started_at {
            Some(started_at) => self.accumulated + started_at.elapsed(),
            None => self.accumulated,
        }
    }

    /// Builds the event payload for the current state.
    fn snapshot(&self) -> StopwatchTick {
        StopwatchTick {
            elapsed_ms: self.elapsed().as_millis() as u64,
            running: self.is_running(),
        }
    }
}

/// Thread-safe stopwatch state registered with Tauri via `app.manage(...)`.
///
/// The `(Mutex, Condvar)` pair is shared between the Tauri commands (which mutate
/// the state) and the emitter thread (which sleeps on the condvar while idle).
pub struct StopwatchState {
    inner: Arc<(Mutex<StopwatchCore>, Condvar)>,
}

impl StopwatchState {
    /// Creates a fresh, paused stopwatch at 0 ms.
    pub fn new() -> Self {
        Self {
            inner: Arc::new((Mutex::new(StopwatchCore::default()), Condvar::new())),
        }
    }

    /// Spawns the background emitter thread.
    ///
    /// The thread lives for the whole application lifetime:
    /// - **Idle**: blocks on the condvar (0% CPU) until `start_stopwatch` notifies it.
    /// - **Running**: emits [`STOPWATCH_TICK_EVENT`] every [`TICK_INTERVAL`],
    ///   skipping the emit while `ui_visible` is false (window minimized) to
    ///   spare the webview IPC/render work. Timekeeping is unaffected.
    pub fn spawn_emitter(&self, app: AppHandle, ui_visible: Arc<AtomicBool>) {
        let shared = Arc::clone(&self.inner);

        thread::Builder::new()
            .name("stopwatch-emitter".into())
            .spawn(move || {
                let (lock, condvar) = &*shared;
                loop {
                    // Take a snapshot under the lock; sleep while not running.
                    let snapshot = {
                        let mut core = lock.lock().expect("stopwatch mutex poisoned");
                        while !core.is_running() {
                            core = condvar.wait(core).expect("stopwatch mutex poisoned");
                        }
                        core.snapshot()
                    }; // Lock is released here, before emitting.

                    // Skip the IPC + render work while the window is hidden;
                    // the frontend resyncs on the first tick after restore.
                    // If emitting fails the app is shutting down: exit the thread.
                    if ui_visible.load(Ordering::Relaxed)
                        && app.emit(STOPWATCH_TICK_EVENT, snapshot).is_err()
                    {
                        break;
                    }

                    thread::sleep(TICK_INTERVAL);
                }
            })
            .expect("failed to spawn stopwatch emitter thread");
    }

    /// Runs `f` with exclusive access to the core, then returns a fresh snapshot.
    fn mutate(&self, f: impl FnOnce(&mut StopwatchCore)) -> StopwatchTick {
        let (lock, condvar) = &*self.inner;
        let mut core = lock.lock().expect("stopwatch mutex poisoned");
        f(&mut core);
        // Wake the emitter thread in case the stopwatch just started running.
        condvar.notify_all();
        core.snapshot()
    }
}

impl Default for StopwatchState {
    fn default() -> Self {
        Self::new()
    }
}

// ─────────────────────────────── Tauri commands ───────────────────────────────

/// Starts (or resumes) the stopwatch. No-op if it is already running.
///
/// Frontend usage: `invoke("start_stopwatch")`.
#[tauri::command]
pub fn start_stopwatch(state: State<'_, StopwatchState>) {
    state.mutate(|core| {
        if !core.is_running() {
            core.started_at = Some(Instant::now());
        }
    });
}

/// Pauses the stopwatch, folding the in-progress segment into the accumulated
/// total. Emits a final tick so the UI freezes on the exact pause value.
///
/// Frontend usage: `invoke("pause_stopwatch")`.
#[tauri::command]
pub fn pause_stopwatch(app: AppHandle, state: State<'_, StopwatchState>) {
    let snapshot = state.mutate(|core| {
        if let Some(started_at) = core.started_at.take() {
            core.accumulated += started_at.elapsed();
        }
    });
    // The emitter is now asleep, so push the final value ourselves.
    let _ = app.emit(STOPWATCH_TICK_EVENT, snapshot);
}

/// Stops the stopwatch and resets the elapsed time to zero.
/// Emits a tick so the UI immediately shows 00:00.000.
///
/// Frontend usage: `invoke("reset_stopwatch")`.
#[tauri::command]
pub fn reset_stopwatch(app: AppHandle, state: State<'_, StopwatchState>) {
    let snapshot = state.mutate(|core| {
        core.started_at = None;
        core.accumulated = Duration::ZERO;
    });
    let _ = app.emit(STOPWATCH_TICK_EVENT, snapshot);
}

/// Returns the current stopwatch state without mutating it.
///
/// Called by the frontend on mount to sync the UI with the backend
/// (e.g. after a page reload while the stopwatch keeps running).
#[tauri::command]
pub fn get_stopwatch_state(state: State<'_, StopwatchState>) -> StopwatchTick {
    let (lock, _) = &*state.inner;
    lock.lock().expect("stopwatch mutex poisoned").snapshot()
}
