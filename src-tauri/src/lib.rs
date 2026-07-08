//! Tauri Clocks — application library entry point.
//!
//! Wires together the Tauri builder, managed state, and command handlers.
//! Each clock feature (stopwatch, timer) lives in its own module and owns
//! its state and background threads.

mod stopwatch;
mod timer;

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use stopwatch::StopwatchState;
use tauri::{Manager, State};
use timer::TimerState;

/// Shared flag: whether the window is currently visible.
///
/// While false (window minimized/hidden), the emitter threads keep counting
/// but skip pushing tick events, sparing the webview IPC and render work.
pub struct UiVisibility(Arc<AtomicBool>);

/// Updates the UI visibility flag. Called by the frontend on the webview's
/// `visibilitychange` events.
#[tauri::command]
fn set_ui_visible(visible: bool, state: State<'_, UiVisibility>) {
    state.0.store(visible, Ordering::Relaxed);
}

/// Builds and runs the Tauri application.
///
/// Called from `main.rs` on desktop (and from the mobile entry point if the
/// app is ever compiled for iOS/Android).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Undecorated windows don't inherit an icon on Linux/Windows, so
            // set it explicitly; it shows in the taskbar / panel window list.
            // Skipped on macOS: windows have no icons there (the Dock icon
            // comes from the app bundle) and `set_icon` is unsupported.
            #[cfg(not(target_os = "macos"))]
            if let Some(window) = app.get_webview_window("main") {
                // Embedded at compile time: no runtime file lookup needed.
                let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png"))?;
                let _ = window.set_icon(icon);
            }

            // Create each feature state and start its emitter thread before
            // registering it, so they are ready as soon as the webview loads.
            let ui_visible = Arc::new(AtomicBool::new(true));

            let stopwatch_state = StopwatchState::new();
            stopwatch_state.spawn_emitter(app.handle().clone(), Arc::clone(&ui_visible));
            app.manage(stopwatch_state);

            let timer_state = TimerState::new();
            timer_state.spawn_emitter(app.handle().clone(), Arc::clone(&ui_visible));
            app.manage(timer_state);

            app.manage(UiVisibility(ui_visible));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            stopwatch::start_stopwatch,
            stopwatch::pause_stopwatch,
            stopwatch::reset_stopwatch,
            stopwatch::get_stopwatch_state,
            timer::start_timer,
            timer::pause_timer,
            timer::resume_timer,
            timer::reset_timer,
            timer::get_timer_state,
            set_ui_visible,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
