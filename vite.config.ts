import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

/// Vite configuration tuned for Tauri development.
/// See https://v2.tauri.app/start/frontend/vite/
export default defineConfig({
  plugins: [svelte()],

  // Prevent Vite from clearing the terminal and hiding Rust errors.
  clearScreen: false,

  server: {
    // Tauri expects a fixed port (matches `build.devUrl` in tauri.conf.json).
    port: 1420,
    strictPort: true,
    watch: {
      // Don't let the frontend watcher recurse into the Rust crate.
      ignored: ["**/src-tauri/**"],
    },
  },

  build: {
    // Tauri ships its own WebView; target reasonably modern engines.
    target: ["es2022", "chrome105", "safari13"],
    // Smaller, faster builds: no sourcemaps in production.
    sourcemap: false,
  },
});
