# Building Tauri Clocks

Build instructions for all supported platforms. The project has two halves:

- **Frontend**: Svelte 5 + Vite (Node.js).
- **Backend**: Rust + Tauri v2 (Cargo).

`npm run tauri build` drives both: it builds the frontend, compiles the Rust
backend in release mode, and produces the platform installers.

## Prerequisites

| Tool    | Minimum version | Notes                                   |
|---------|-----------------|-----------------------------------------|
| Rust    | 1.77.2          | `rustc` + `cargo` (rustup recommended)  |
| Node.js | 20              | includes `npm`                          |

## Install dependencies

### Linux (Ubuntu / Debian / Mint)

```bash
# System libraries required by Tauri v2 (WebKitGTK webview + GTK)
sudo apt update
sudo apt install -y \
  build-essential \
  curl \
  wget \
  file \
  pkg-config \
  libssl-dev \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev \
  librsvg2-dev

# Rust toolchain — either from apt (if it meets the minimum version)...
sudo apt install -y cargo

# ...or via rustup (recommended, always up to date)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Node.js >= 20 (skip if already installed)
sudo apt install -y nodejs npm
```

> Building `.rpm` packages on a Debian-based distro (and vice versa) works out
> of the box — the Tauri bundler does not depend on `rpmbuild`/`dpkg`.

### Windows

1. Install [Rust](https://rustup.rs/) (MSVC toolchain).
2. Install [Node.js ≥ 20](https://nodejs.org/).
3. Install **Microsoft Visual Studio Build Tools** with the
   "Desktop development with C++" workload.
4. **WebView2** runtime is preinstalled on Windows 10/11; nothing else needed.

### macOS

```bash
xcode-select --install                 # Command Line Tools (clang, git)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # Rust
brew install node                      # Node.js >= 20
```

## Compiling from source

```bash
# 1. Install frontend dependencies (first time only)
npm install

# 2a. Development mode: hot-reload frontend + debug backend
npm run tauri dev

# 2b. Release mode: optimized binary + installers
npm run tauri build
```

Run every command from the **project root** (not from `src-tauri/`).

## Build artifacts (release)

| Artifact         | Path                                              |
|------------------|---------------------------------------------------|
| Executable       | `src-tauri/target/release/tauri-clocks`           |
| Debian package   | `src-tauri/target/release/bundle/deb/*.deb`       |
| RPM package      | `src-tauri/target/release/bundle/rpm/*.rpm`       |

Bundle targets are configured in `src-tauri/tauri.conf.json` (`bundle.targets`).
On Windows the same command produces `.msi`/`.exe` installers; on macOS,
`.app`/`.dmg` (set `targets` to `"all"` or list the ones you need).

## Size and performance notes

The release profile in `src-tauri/Cargo.toml` is tuned for a minimal binary
(~3.3 MB on Linux x86_64):

```toml
[profile.release]
codegen-units = 1 # Better optimization at the cost of compile time
lto = true        # Full link-time optimization across crates
opt-level = "z"   # Optimize aggressively for binary size
panic = "abort"   # Smaller binary: no unwinding machinery
strip = true      # Strip debug symbols
```

- Dependency crates compile **in parallel** (Cargo uses all CPU cores by
  default; override with `CARGO_BUILD_JOBS=<n>`). The final LTO/link stage is
  single-threaded by design — that is what enables whole-program optimization.
- The first build compiles ~400 crates and takes a few minutes; incremental
  rebuilds only recompile the project crate (seconds).

## Troubleshooting

- **`npm run tauri dev` fails with `ENOENT: package.json`** — run the command
  from the project root, not from `src-tauri/`.
- **Linker errors mentioning `webkit2gtk` or `gtk`** — the system libraries
  above are missing; re-run the `apt install` step and check
  `pkg-config --exists webkit2gtk-4.1 && echo OK`.
- **Blank window in dev mode** — the Vite dev server did not start; make sure
  port `1420` is free (`build.devUrl` in `tauri.conf.json`).
