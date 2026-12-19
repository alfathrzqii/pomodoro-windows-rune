# Pomodorune

[![Build Pomodorune](https://github.com/alfathrzqii/pomodorune/actions/workflows/build.yml/badge.svg)](https://github.com/alfathrzqii/pomodorune/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/alfathrzqii/pomodorune?include_prereleases&label=release)](https://github.com/alfathrzqii/pomodorune/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A cross-platform, native GPU-rendered desktop Pomodoro timer for **Windows, macOS, and Linux** written in Rust using [Rune](https://github.com/anomalyco/rune) — zero Electron, zero WebView, lightweight native binary.

<p align="center">
  <img src="docs/preview-dark.png" alt="Pomodorune Dark Mode" width="260" />
  <img src="docs/preview-light.png" alt="Pomodorune Light Mode" width="260" />
  <img src="docs/preview-settings.png" alt="Pomodorune Settings Panel" width="260" />
</p>
<p align="center">
  <img src="docs/preview-mini.png" alt="Pomodorune Compact Mini Mode" width="300" />
</p>

## Features

- **Cross-Platform Native GPU Rendering:** Runs natively on Windows (Direct3D 12), macOS (Metal), and Linux (Vulkan / Wayland / X11) with automatic software fallback—zero Electron or WebView overhead.
- **Three Pomodoro Phases:** Switch seamlessly between **Focus** (25 min), **Short Break** (5 min), and **Long Break** (15 min) with calm phase-specific color accents and automatic 4-session cycle tracking.
- **Smooth Native Motion:** Circular progress ring (`ProgressCircle`) paired with tabular rolling odometer digits (`RollingText`) driven by Rune's analytic springs.
- **Always-on-Top & Compact Mini Mode:** Pin Pomodorune above your browser or IDE (`T`), or collapse into a sleek floating `300×168` mini timer (`M`) with live progress bar and quick controls.
- **Daily Focus Stats Persistence:** Automatically remembers today's completed focus sessions and total focus time in `stats.conf` and resets cleanly at the start of each new day.
- **Zero-Drift, Zero-Idle-Work Timer:** Uses a monotonic `std::time::Instant` background worker that only wakes the UI when the displayed second changes—zero redraws while paused or idle.
- **Native Desktop Alerts & Taskbar/Dock Integration:** Native OS notifications (`rune-notify`) with a sound toggle, live Windows taskbar progress & session badge, macOS Dock badge, and window flash on phase completion.
- **Persistent Settings:** Automatically saves durations, long-break interval, auto-start toggles, notification sound, always-on-top, and **System / Light / Dark** appearance to your OS config directory:
  - Windows: `%APPDATA%\pomodorune\`
  - macOS: `~/Library/Application Support/pomodorune/`
  - Linux: `$XDG_CONFIG_HOME/pomodorune/` (or `~/.config/pomodorune/`)
- **Keyboard-First Control:** Full single-key shortcuts for starting, resetting, skipping, switching modes, pinning, mini mode, and opening preferences.

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `Space` | Start or pause timer |
| `R` | Reset current phase |
| `S` | Skip to next phase |
| `1` / `2` / `3` | Switch to Focus / Short Break / Long Break |
| `M` | Toggle Compact Mini Mode |
| `T` | Toggle Always-on-Top |
| `,` | Toggle Settings panel |
| `Esc` | Close Settings or exit Mini Mode |

## Download

Open the [**Releases**](https://github.com/alfathrzqii/pomodorune/releases) page and grab the package for your OS:

| Platform | Package | Notes |
| --- | --- | --- |
| **Windows (x64)** | `pomodorune-windows-x86_64.exe` / `.zip` | Portable executable—double-click to run (~14.4 MB `.exe` / ~7.6 MB `.zip`). |
| **Windows (ARM64)** | `pomodorune-windows-arm64.exe` / `.zip` | Native ARM64 portable executable for Snapdragon / Windows on ARM devices. |
| **macOS (Apple Silicon)** | `pomodorune-macos-arm64.zip` | Extract and move `Pomodorune.app` to `/Applications`. |
| **macOS (Intel)** | `pomodorune-macos-x86_64.zip` | Extract and move `Pomodorune.app` to `/Applications`. |
| **Linux (x64)** | `pomodorune-linux-x86_64.tar.gz` | Includes `pomodorune` binary, `pomodorune.desktop`, and `pomodorune.png`. |

### Verify Download Integrity

Every release includes a unified `SHA256SUMS.txt` and **GitHub Artifact Attestations**:

```powershell
# Windows (PowerShell)
Get-FileHash .\pomodorune-windows-x86_64.exe -Algorithm SHA256
```

```bash
# macOS / Linux
shasum -a 256 pomodorune-*
# Or verify GitHub build provenance directly with GitHub CLI
gh attestation verify pomodorune-* --owner alfathrzqii
```

> **Note on unsigned binaries:** Because releases are not yet signed with a commercial Authenticode / Apple Developer certificate, Windows SmartScreen may ask you to click **More info → Run anyway**, and macOS Gatekeeper may require right-click → **Open** (or `xattr -dr com.apple.quarantine /Applications/Pomodorune.app`) on first launch.

## Build from Source

### Prerequisites

- [Rust](https://rustup.rs/) `1.99.1` (auto-selected via `rust-toolchain.toml`)
- **Windows:** Visual Studio C++ Build Tools (`x86_64-pc-windows-msvc`)
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **Linux:** Runtime `libxkbcommon0` and `libwayland-client0` (loaded via `dlopen`; no `-dev` headers needed to compile)

### Commands

```bash
# Run in release mode
cargo run --release

# Run unit tests and headless Rune UI tests
cargo test

# Render headless 2x UI snapshots (no display server required)
cargo run --features snapshot -- --snap docs/preview-dark.png --scene running --settle --scale 2
cargo run --features snapshot -- --snap docs/preview-light.png --scene light --settle --scale 2
cargo run --features snapshot -- --snap docs/preview-settings.png --scene settings --settle --scale 2
cargo run --features snapshot -- --snap docs/preview-mini.png --scene mini --size 300x168 --settle --scale 2
```

## Project Structure

```text
pomodorune/
├── .github/workflows/
│   ├── build.yml                # Cross-platform CI matrix (Windows x64/ARM64, macOS, Linux)
│   ├── release.yml              # Unified cross-platform GitHub Release + SHA-256 + provenance
│   └── screenshots.yml          # Manual Ubuntu headless 2x screenshot capture
├── assets/
│   ├── icon.ico                 # Multi-resolution Windows app icon (16–256 px)
│   └── icon.png                 # 512 px app icon for macOS .icns and Linux desktop entry
├── docs/
│   ├── preview-dark.png
│   ├── preview-light.png
│   ├── preview-settings.png
│   ├── preview-mini.png
│   └── social-preview.png
├── packaging/
│   └── linux/pomodorune.desktop # FreeDesktop launcher entry
├── src/
│   ├── main.rs                  # Entry point, shortcuts, notifications, taskbar, window sync
│   ├── model.rs                 # Pure Pomodoro state machine + unit tests
│   ├── storage.rs               # Zero-dependency OS-native settings & daily stats persistence
│   └── ui.rs                    # Full, Compact Mini, and Settings views + headless UI tests
├── build.rs                     # Embeds Windows icon & product metadata via winresource
├── Cargo.toml
├── rust-toolchain.toml
└── LICENSE
```

## Built With

- [Rune](https://github.com/anomalyco/rune) — Native GPU-rendered Rust UI framework
- `rune-kit` — Themable UI component library for Rune
- `rune-notify` — Native desktop notifications (Windows, macOS, Linux)

## License

Released under the [MIT License](LICENSE).
