/// Tauri build script: generates the context (config, assets, capabilities)
/// that `tauri::generate_context!()` embeds into the binary at compile time.
fn main() {
    tauri_build::build()
}
