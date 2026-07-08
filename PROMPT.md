## Role and goal

Act as an expert software developer specialized in **Rust**, **Tauri v2** and
**Svelte 5**. Build a GNOME Clocks–style desktop application with a
**Stopwatch** and a **Timer**, runnable on Windows, macOS and Linux.

## General constraints

- All code, comments, documentation, variable names and user-facing messages
  must be in **English**.
- Rust code must include documentation comments (`///`) usable as reference
  snippets.
- Produce GitHub-ready documentation: `README.md` (features, architecture,
  project structure, backend⇄frontend contract), `BUILD.md` (per-platform
  dependency installation and build steps) and `AUDIO.md` (how to replace the
  embedded alarm sound).

## Technology stack

- **Backend**: Rust + Tauri v2.
- **Frontend**: Svelte 5 using **Runes exclusively** (`$state`, `$derived`,
  `$effect`) for reactivity. Plain CSS with a clean, GNOME/Adwaita-inspired
  design (CSS custom properties as design tokens).
- **Absolute priority**: maximum performance, minimal RAM/CPU usage, smallest
  possible executable.

## Architecture and time handling

1. All time-critical logic (stopwatch and timer threads) lives in the **Rust
   backend**. One dedicated OS thread per feature ("emitter thread").
2. Time is measured with `std::time::Instant` (monotonic clock). Elapsed or
   remaining time is **always recomputed** from the segment start — never
   accumulated tick by tick — so emit cadence affects only refresh rate,
   never precision.
3. Shared state is managed with `tauri::State` guarded by
   `std::sync::Mutex` + `Condvar`. Emitter threads **sleep on the condvar
   while idle → zero CPU when the feature is unused**.
4. The frontend must **never** use `setInterval`/`setTimeout` to measure
   time: it only reacts to backend events and invokes commands
   (`#[tauri::command]`) for user actions.
5. Communication: Tauri events (`emit`/`listen`) for continuous updates;
   commands for actions. Each feature also exposes a `get_*_state` command so
   the UI can resync on mount.

## Performance requirements

- Emit rates matched to what each view renders: **10 Hz** for the stopwatch
  (centisecond display), **5 Hz** for the timer (whole seconds + slow
  progress ring).
- **Visibility gating**: the frontend reports `visibilitychange` to the
  backend (`set_ui_visible` command storing an `AtomicBool`); while the
  window is hidden/minimized, emitter threads keep counting but **skip
  emitting** (≈0% CPU minimized). Exception: the timer's `finished`
  transition is always emitted.
- Release profile tuned for size: `opt-level = "z"`, `lto = true`,
  `codegen-units = 1`, `panic = "abort"`, `strip = true` (~3.3 MB binary on
  Linux x86_64).
- Keep dependencies minimal. Do **not** use OS notification plugins — the
  finish alert is handled by the app itself (see Timer below).

## Window and UI

- Undecorated, transparent window (`decorations: false`, `transparent: true`;
  `macOSPrivateApi: true` + the `macos-private-api` Cargo feature for macOS).
  The visible "window" is a rounded (12 px) CSS container with a subtle 1 px
  outline; corners become square while maximized (track via `onResized` +
  `isMaximized`).
- Custom header bar with `data-tauri-drag-region` (drag to move, double-click
  to maximize), a centered view switcher (Stopwatch / Timer), a theme toggle
  on the left and minimize/close buttons on the right.
- **Resize handles**: 8 invisible edge/corner zones calling
  `startResizeDragging()` so the undecorated window resizes with a plain
  mouse drag on Linux.
- **Taskbar icon** (Linux/Windows, skipped on macOS with a `cfg` guard): set
  the window icon at startup from a PNG embedded with `include_bytes!`
  (requires the `image-png` Tauri feature).
- Required capabilities: `core:default`, `core:window:allow-start-dragging`,
  `core:window:allow-start-resize-dragging`, `core:window:allow-minimize`,
  `core:window:allow-close`, `core:window:allow-is-maximized`.
- Responsive layout (small floating window up to fullscreen); large time
  displays use `font-variant-numeric: tabular-nums` so digits don't shift.

## Theme management

- Light and dark themes as Adwaita-like CSS token sets, switched by a
  `data-theme` attribute on `<html>`.
- A runes-based theme store: OS preference (`prefers-color-scheme`) as the
  first-run default, user's choice persisted in `localStorage`, applied
  **before mount** to avoid a flash.
- Header toggle button using the `dark-light.png` icon rendered as a **CSS
  mask** painted with `currentColor`, so it stays visible in both themes.

## Features

### Stopwatch

- Commands: `start_stopwatch`, `pause_stopwatch`, `reset_stopwatch`,
  `get_stopwatch_state`. Event: `stopwatch://tick` with
  `{ elapsed_ms, running }`.
- Display `[H:]MM:SS.cc`; controls: Start/Resume, Pause, Reset (Reset
  disabled at zero). Pause/reset emit a final tick so the UI freezes on the
  exact value.

### Timer

- Commands: `start_timer(duration_ms)` (rejects zero), `pause_timer`,
  `resume_timer`, `reset_timer`, `get_timer_state`. Event: `timer://tick`
  with `{ remaining_ms, duration_ms, running, finished }`.
- Duration picker shown while idle: three zero-padded text fields
  (`00 : 00 : 00` — h ≤ 99, m/s ≤ 59, numeric input mode, select-on-focus),
  **ENTER starts the countdown**, Start disabled at zero duration.
- While running: SVG progress ring that empties clockwise + `H:MM:SS`
  readout (seconds rounded **up** so 00:00 appears only when truly done);
  Pause/Resume and Reset controls.
- On finish (all until the user presses **Reset**):
  - the ring turns red, draws full and **blinks** (CSS animation);
  - a **looping alarm sound** plays (see Audio) — controllable via an
    "Audio alert" checkbox, checked by default; unchecking silences a
    ringing alarm immediately;
  - the backend **restores and focuses the window** (`unminimize` + `show` +
    `set_focus`) so a minimized app surfaces itself.
- **No OS notifications** — the blinking ring, the alarm sound and the
  window restore are the entire alert mechanism.

### Alarm audio

- Ogg Vorbis, pre-encoded as base64 in `audio.ogg.base64` at the project
  root, **embedded at compile time** via Vite's `?raw` import (no runtime
  file I/O). Import it directly from the root file — no intermediate copies.
- Played with the **Web Audio API**: decode once (`decodeAudioData`), then an
  `AudioBufferSourceNode` with `loop = true` for a sample-accurate, gapless
  loop (an `HTMLAudioElement` clicks at every loop boundary — do not use it).
- The playback logic lives in the timer **store** (not the component) so the
  alarm keeps ringing when the user switches tabs.

## Frontend structure

- Runes-based singleton stores in `.svelte.ts` modules (`stopwatch`, `timer`,
  `theme`), mirroring backend payload types in a shared `types.ts`.
- Components subscribe in `$effect` and unlisten on teardown (handle the race
  where teardown happens before `listen()` resolves).
- Shared components: `TabBar`, `TimeDisplay`, `ControlButton` (Adwaita
  variants: suggested/destructive/neutral), `ThemeToggle`, `WindowControls`,
  `WindowResizeHandles`.

## Build and packaging

- Vite dev server on fixed port 1420; CSP
  `default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; media-src 'self' data:`.
- Bundling enabled for `deb` and `rpm` with the icon set
  (`32x32.png`, `128x128.png`, `icon.png`, `icon.ico`).
- Everything builds with `npm install` + `npm run tauri build`, run from the
  project root.
