// Prevents an additional console window on Windows in release builds.
// DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Desktop entry point: delegates to the shared library crate.
fn main() {
    tauri_clocks_lib::run()
}
