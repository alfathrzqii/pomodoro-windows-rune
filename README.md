# Pomodoro for Windows (Rune)

A native GPU-rendered desktop Pomodoro timer for Windows built in Rust with [Rune](https://github.com/anomalyco/rune).

## Features

- **Focus, Short Break, and Long Break modes** with distinct color accents (terracotta, sage green, slate blue) and automatic 4-session cycle tracking.
- **Circular progress ring + rolling odometer digits** (`ProgressCircle` + `RollingText`) powered by Rune's analytic springs.
- **Zero-drift background timer** using `std::time::Instant` that performs zero UI redraws while paused or idle.
- **Built-in Settings view** to customize Focus, Short Break, Long Break durations, long-break interval, auto-start toggles, and Light / Dark / System theme.
- **Native Windows GUI binary** (`windows_subsystem = "windows"` — opens cleanly with no background console window).

## Download Windows `.exe`

Every push to `main` automatically runs tests and builds `pomodoro-windows-rune.exe` via GitHub Actions:

1. Open the **Actions** tab in this repository.
2. Select the latest **Build Windows Pomodoro** workflow run.
3. Download the **`pomodoro-windows-rune-x86_64`** artifact and extract `pomodoro-windows-rune.exe`.

## Build Locally on Windows

Requires [Rust](https://rustup.rs/) (`1.99.1`) and Visual Studio C++ Build Tools (`x86_64-pc-windows-msvc`):

```powershell
cargo run --release
```

Run unit and headless Rune UI tests:

```powershell
cargo test
```

Render headless UI snapshots:

```powershell
cargo run -- --snap pomodoro-default.png
cargo run -- --snap pomodoro-running.png --scene running
cargo run -- --snap pomodoro-settings.png --scene settings
```
