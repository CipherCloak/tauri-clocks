# Alarm Audio

The timer alarm sound is **embedded into the application at compile time** —
there is no audio file on disk at runtime. The build reads a single source
file at the project root:

```
audio.ogg.base64
```

Any audio you want to use as the alarm **must first be converted to Ogg
Vorbis and then base64-encoded into that file**. The next build picks it up
automatically.

## How it is wired

1. `src/lib/stores/timer.svelte.ts` imports `audio.ogg.base64` as a raw
   string via Vite's `?raw` import, so the base64 text is inlined into the
   JavaScript bundle at build time.
2. When the countdown finishes, the base64 is decoded to bytes and fed to the
   **Web Audio API** (`decodeAudioData` once, then an `AudioBufferSourceNode`
   with `loop = true`), which loops the clip sample-accurately — no gap or
   click at the loop boundary.

## Replacing the alarm sound

### 1. Convert your audio to Ogg Vorbis

Any source format works (`.mp3`, `.wav`, `.flac`, ...). Convert with `ffmpeg`:

```bash
ffmpeg -i my-alarm.wav -c:a libvorbis -q:a 3 audio.ogg
```

Recommendations:

- **Keep it short** (a 1–3 s beep/chime): it loops until the user presses
  **Reset**, and every byte lands in the app bundle.
- **Make it loop-friendly**: start and end near silence (or use a seamless
  loop) so the repetition sounds continuous.
- Mono and a modest sample rate (e.g. 16–44.1 kHz) keep the file small.

### 2. Encode it to base64

```bash
base64 audio.ogg > audio.ogg.base64
```

Line breaks in the output are fine — the app strips all whitespace before
decoding.

### 3. Verify the file (optional but recommended)

```bash
base64 -d audio.ogg.base64 | file -
# expected: Ogg data, Vorbis audio, ...
```

### 4. Rebuild

```bash
npm run tauri build   # or `npm run tauri dev` during development
```

## Constraints

- **Format**: Ogg Vorbis only. The `data` is decoded by the platform webview
  (WebKitGTK on Linux, WebView2 on Windows, WKWebView on macOS); Ogg Vorbis
  is the tested, portable choice for this project.
- **File name and location**: exactly `audio.ogg.base64` at the project root.
  The import path is hardcoded in `src/lib/stores/timer.svelte.ts`.
- **Content**: base64 text only (standard alphabet, with or without line
  breaks) — do not commit the binary `.ogg` itself.
