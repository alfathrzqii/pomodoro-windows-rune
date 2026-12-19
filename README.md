# Pomodoro for Windows (Rune)

[![Build Windows Pomodoro](https://github.com/alfathrzqii/pomodoro-windows-rune/actions/workflows/build-windows.yml/badge.svg)](https://github.com/alfathrzqii/pomodoro-windows-rune/actions/workflows/build-windows.yml)
[![Release](https://img.shields.io/github/v/release/alfathrzqii/pomodoro-windows-rune?include_prereleases&label=release)](https://github.com/alfathrzqii/pomodoro-windows-rune/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A native, GPU-rendered desktop Pomodoro timer for Windows written in Rust using [Rune](https://github.com/anomalyco/rune) — zero Electron, zero WebView2, single portable executable (~14.4 MB `.exe` / ~7.6 MB `.zip`).

<p align="center">
  <img src="docs/preview-dark.png" alt="Pomodoro Dark Mode" width="260" />
  <img src="docs/preview-light.png" alt="Pomodoro Light Mode" width="260" />
  <img src="docs/preview-settings.png" alt="Pomodoro Settings Panel" width="260" />
</p>

## Features

- **Three Pomodoro Phases:** Switch seamlessly between **Focus** (25 min), **Short Break** (5 min), and **Long Break** (15 min) with calm phase-specific color accents and automatic 4-session cycle tracking.
- **Smooth Native Motion:** Circular progress ring (`ProgressCircle`) paired with tabular rolling odometer digits (`RollingText`) driven by Rune's analytic springs.
- **Zero-Drift, Zero-Idle-Work Timer:** Uses a monotonic `std::time::Instant` background worker that only wakes the UI when the displayed second changes—zero redraws while paused or idle.
- **Native Windows Alerts & Taskbar Integration:** Delivers Windows toast notifications (`rune-notify`) with an optional sound toggle, live taskbar progress (`Busy` / `Paused`), completed session count badge, and window flash on phase completion.
- **Persistent Settings:** Automatically saves durations, long-break interval, auto-start toggles, notification sound, and theme preference to `%APPDATA%\pomodoro-windows-rune\settings.conf`.
- **Keyboard-First Control:** Full single-key shortcuts for starting, resetting, skipping, switching modes, and opening preferences.
- **Built-in Settings Panel:** Customize durations, cycle length, auto-start breaks/focus, notification sound, and **System / Light / Dark** appearance without leaving the window.
- **Lean Native Windows Binary:** Compiled with `windows_subsystem = "windows"`, embedded multi-resolution app icon (`assets/icon.ico`), and trimmed Rune features—no console window, no installer, and no WebView runtime required.

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `Space` | Start or pause timer |
| `R` | Reset current phase |
| `S` | Skip to next phase |
| `1` / `2` / `3` | Switch to Focus / Short Break / Long Break |
| `,` | Toggle Settings panel |
| `Esc` | Close Settings panel |

## Download (Windows x64)

1. Open the [**Releases**](https://github.com/alfathrzqii/pomodoro-windows-rune/releases) page.
2. Download `pomodoro-windows-rune.exe` (standalone binary) or `pomodoro-windows-rune-x86_64.zip` (compressed portable archive).
3. Double-click `pomodoro-windows-rune.exe` to run—no installer or WebView runtime required.

> **Note:** Because this binary is not code-signed yet, Windows SmartScreen may show a prompt on first launch. Click **More info → Run anyway** if you trust the build, or compile it yourself from source below.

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

# Render headless 2x UI snapshots (no display server required)
cargo run --features snapshot -- --snap docs/preview-dark.png --scene running --settle --scale 2
cargo run --features snapshot -- --snap docs/preview-light.png --scene light --settle --scale 2
cargo run --features snapshot -- --snap docs/preview-settings.png --scene settings --settle --scale 2
```

## Project Structure

```text
pomodoro-windows-rune/
├── .github/workflows/
│   ├── build-windows.yml        # Windows CI test & release build (code changes only)
│   ├── release-windows.yml      # Automated GitHub Release publishing on v* tags
│   └── screenshots.yml          # Manual Ubuntu headless 2x screenshot capture
├── assets/
│   └── icon.ico                 # Multi-resolution Windows app icon (16–256 px)
├── docs/
│   ├── preview-dark.png
│   ├── preview-light.png
│   └── preview-settings.png
├── src/
│   ├── main.rs                  # Entry point, shortcuts, notifications, taskbar, ticker
│   ├── model.rs                 # Pure Pomodoro state machine + unit tests
│   ├── storage.rs               # Zero-dependency settings persistence (%APPDATA%)
│   └── ui.rs                    # Rune + rune-kit views + headless UI tests
├── build.rs                     # Embeds Windows icon resource via winresource
├── Cargo.toml
├── rust-toolchain.toml
└── LICENSE
```

## Built With

- [Rune](https://github.com/anomalyco/rune) — Native GPU-rendered Rust UI framework
- `rune-kit` — Themable UI component library for Rune
- `rune-notify` — Native desktop toast notifications

## License

Released under the [MIT License](LICENSE).
