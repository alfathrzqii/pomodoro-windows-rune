# Pomodoro for Windows (Rune)

[![Build Windows Pomodoro](https://github.com/alfathrzqii/pomodoro-windows-rune/actions/workflows/build-windows.yml/badge.svg)](https://github.com/alfathrzqii/pomodoro-windows-rune/actions/workflows/build-windows.yml)
[![Release](https://img.shields.io/github/v/release/alfathrzqii/pomodoro-windows-rune?include_prereleases&label=release)](https://github.com/alfathrzqii/pomodoro-windows-rune/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A native, GPU-rendered desktop Pomodoro timer for Windows written in Rust using [Rune](https://github.com/anomalyco/rune) — zero Electron, zero WebView2, single portable executable.

## Features

- **Three Pomodoro Phases:** Switch seamlessly between **Focus** (25 min), **Short Break** (5 min), and **Long Break** (15 min) with calm phase-specific color accents and automatic 4-session cycle tracking.
- **Smooth Native Motion:** Circular progress ring (`ProgressCircle`) paired with tabular rolling odometer digits (`RollingText`) driven by Rune's analytic springs.
- **Zero-Drift, Zero-Idle-Work Timer:** Uses a monotonic `std::time::Instant` background worker that only wakes the UI when the displayed second changes—zero redraws while paused or idle.
- **Built-in Settings Panel:** Adjust Focus, Short Break, Long Break durations, long-break interval, auto-start breaks/focus toggles, and **System / Light / Dark** appearance without leaving the window.
- **Native Windows Binary:** Compiled with `windows_subsystem = "windows"` so it launches cleanly as a desktop app without a background console window.

## Download (Windows x64)

1. Open the [**Releases**](https://github.com/alfathrzqii/pomodoro-windows-rune/releases) page.
2. Download `pomodoro-windows-rune.exe` (standalone binary) or `pomodoro-windows-rune-x86_64.zip` (compressed portable archive).
3. Double-click `pomodoro-windows-rune.exe` to run—no installer or WebView runtime required.

> **Note:** Because this beta binary is not code-signed yet, Windows SmartScreen may show a prompt on first launch. Click **More info → Run anyway** if you trust the build, or compile it yourself from source below.

## Build from Source

### Prerequisites

- [Rust](https://rustup.rs/) `1.99.1` (auto-selected via `rust-toolchain.toml`)
- Visual Studio C++ Build Tools (`x86_64-pc-windows-msvc`)

### Commands

```powershell
# Run in release mode
cargo run --release

# Run unit tests and headless Rune UI tests
cargo test

# Render headless UI snapshots (no display server required)
cargo run -- --snap pomodoro-default.png
cargo run -- --snap pomodoro-running.png --scene running
cargo run -- --snap pomodoro-settings.png --scene settings
cargo run -- --snap pomodoro-light.png --scene light
```

## Project Structure

```text
pomodoro-windows-rune/
├── .github/workflows/build-windows.yml   # Windows CI test, build, and release workflow
├── src/
│   ├── main.rs                           # Windows entry point, scenes, and background ticker
│   ├── model.rs                          # Pure Pomodoro state machine + unit tests
│   └── ui.rs                             # Rune + rune-kit views + headless UI tests
├── Cargo.toml
├── rust-toolchain.toml
└── LICENSE
```

## Built With

- [Rune](https://github.com/anomalyco/rune) — Native GPU-rendered Rust UI framework
- `rune-kit` — Themable UI component library for Rune

## License

Released under the [MIT License](LICENSE).
