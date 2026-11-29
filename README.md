# Blade ControlHub

A lightweight, native Windows application for Razer Blade laptops that provides granular hardware control via direct HID communication — no Razer Synapse required.

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/language-Rust-orange.svg)
![Platform](https://img.shields.io/badge/platform-Windows-green.svg)
[![Release](https://img.shields.io/github/v/release/edzchen747/Blade-ControlHub)](https://github.com/edzchen747/Blade-ControlHub/releases/latest)

## Features

- **Native Settings Window:** Tray-hosted Tauri + Svelte interface that follows Windows light/dark mode live, supports custom accent colors, and stays synchronized with hardware state without polling.
- **Dual Power Profiles:** Independent **AC Power** and **Battery** profiles that switch automatically when plugging or unplugging the charger — and can be edited separately in the UI with clear live-profile indicators.
- **Performance & Fan Control:** Switch between `Battery Saver`, `Silent`, `Quiet`, `Balanced`, `Performance`, `Turbo`, and `Custom` (configurable CPU/GPU boost levels and manual fan speeds), with optional per-mode **Windows power mode** synchronization.
- **RGB, Ambient & Audio Lighting:** Hardware effects (`Cycle`, `Wave`, `Breathe`, `Static`, `Starlight`, `Reactive`) plus real-time **Ambient** (matches keyboard backlighting to your screen) and **Audio Bloom** (reacts to system audio), alongside keyboard brightness, lid logo, lights-always-on, and vapour chamber lighting (on supported models).
- **Razer Key Mappings & Multimedia Row:** Low-level keyhooks supporting primary `F1`–`F12` multimedia actions (including held multi-key combos) with `Fn` secondary functions, plus custom remapping for Razer keys, chords, app launches, and Command Lab actions.
- **Adaptive OSD:** Native Win32 click-through layered-window overlays rendered with `resvg` on a dedicated thread — smooth fade animations and instant feedback, automatically suppressed for controls adjusted inside the settings window.
- **Command Lab *(experimental)*:** Capture USB/HID packets via USBPcap, replay them on demand, promote pairs into custom Dashboard toggles (remembered per power profile), or bind captures directly to keys with OSD feedback.

### Settings Window Pages

| Page | Controls |
|---|---|
| **Dashboard** | Performance modes, custom CPU/GPU boost, manual fan speeds, Windows power mode sync, screen brightness & refresh rate, battery charge limit, and custom toggles |
| **Lighting** | RGB effects (`Cycle`, `Wave`, `Breathe`, `Ambient`, `Audio Bloom`, `Static`, `Starlight`, `Reactive`), keyboard & vapour chamber brightness, accent color, lid logo, and lights-always-on |
| **Keys** | Primary multimedia/Fn row toggle, Razer key remapping, custom key chords, app launchers, and Command Lab bindings |
| **System** | App theme & accent color, Start with Windows / admin startup, experimental features toggle, and device info |
| **Command Lab** | *(Experimental)* USBPcap packet capture, replay, and custom Dashboard toggle builder |

### Hardware Controls

| Category | Options |
|---|---|
| **Performance Mode** | Battery Saver, Silent, Quiet, Balanced, Performance, Turbo, Custom (CPU/GPU boost + manual fan speeds) |
| **Windows Power Mode** | Optional per-performance-mode Windows power mode sync |
| **RGB Lighting** | Cycle, Wave, Breathe, Ambient, Audio Bloom, Static, Starlight, Reactive |
| **Battery Limit** | Off, 50%, 55%, 60%, 65%, 70%, 75%, 80% |
| **Display** | Internal screen brightness, refresh rate, and external monitor controls |
| **Keyboard & Chassis** | Backlight brightness, lid logo, lights-always-on, vapour chamber brightness (Blade 18 2025), multimedia/Fn toggle |

## Supported Devices

Models are detected automatically from the Windows BIOS `SystemSKU` and matched against [`librazer/src/descriptor.rs`](./librazer/src/descriptor.rs):

| Model | Model Prefix | VID:PID | Capabilities |
|---|---|---|---|
| Razer Blade 18" (2025) | `RZ09-05299` | `1532:02C7` | Perf, Fan, Battery Care, Keyboard Backlight, Lid Logo, Lights Always On, Vapour Chamber |
| Razer Blade 16" (2023) Black | `RZ09-0483T` | `1532:029F` | Perf, Fan, Battery Care, Keyboard Backlight, Lid Logo, Lights Always On |
| Razer Blade 14" (2023) Mercury | `RZ09-0482X` | `1532:029D` | Perf, Fan, Battery Care, Keyboard Backlight, Lights Always On |

Other Razer Blade models can be added by registering their `SystemSKU` prefix, PID, and supported feature list in [`librazer/src/descriptor.rs`](./librazer/src/descriptor.rs).

## Architecture

![Blade ControlHub architecture](./assets/architecture.svg)

One process, one owner of the hardware. Tauri's event loop runs on the main
thread and hosts the tray icon and the settings window (a WebView2 view over an
embedded Svelte UI). The OSD keeps its own Win32 thread and message pump, so
overlay latency never depends on the webview.

- **UI:** `ui::webui` builds the Tauri app, its tray and its command surface;
  the settings window calls those commands and receives pushed state, and never
  opens a HID device or persists configuration itself. See
  [`docs/UI-SPEC.md`](./docs/UI-SPEC.md) for the UI design specification.
- **OSD:** `ui::osd_controller` owns a stack of click-through layered windows
  rendered with `resvg`. It is fully independent of the UI toolkit. An overlay is
  suppressed per command by whoever issued it — the window's own controls silence
  theirs, the keys keep theirs — so opening the settings window takes nothing
  away from the Razer keys, Fn detection or the actions they run.
- **Hardware:** `razer::DeviceHandle` serializes normal and urgent commands to
  the single `razer::Executer`, which owns `librazer::Device`, config updates,
  and persistence. Every window command is moved off the event loop before it
  touches the device.
- **Windows services:** input hooks, power/standby, power mode, display/GPU,
  external monitor, brightness, audio/ambient workers, and USBPcap capture
  publish commands or events without becoming additional HID owners.
- **State:** `runtime::SettingsState` is the runtime snapshot; a successful HID
  command marks it stale and `ui::webui::push` coalesces those into at most one
  snapshot per window. The window never polls. Persisted `AppConfig` keeps the
  AC and battery profiles while device-backed state is queried by the executor.

Core device control is powered by locally vendored `librazer` (derived from [razer-ctl](https://github.com/tdakhran/razer-ctl)).

## Configuration

Settings are persisted to disk as JSON and support **dual power profiles** (**AC Power** and **Battery**).

Each profile independently stores: performance mode, manual fan speeds, per-mode Windows power modes, RGB effect, keyboard backlight level, vapour chamber brightness, screen brightness, refresh rate, and custom Command Lab toggle states. Machine-wide settings (custom CPU/GPU mode levels, key bindings, theme & accent color, startup options, and Command Lab captures) are shared across profiles.

## Download

Pre-built Windows executables (`blade-controlhub.exe`) are available on the [Releases](https://github.com/edzchen747/Blade-ControlHub/releases/latest) page. No installer or separate UI bundle is required — just download and run `blade-controlhub.exe`.

### Runtime requirement

The settings window uses the Microsoft Edge WebView2 runtime, which ships with
Windows 11 and recent Windows 10. Nothing else is required.

## Usage

```bash
# Normal start (shows initialization notification)
blade-controlhub.exe

# Silent start (no startup notification)
blade-controlhub.exe --silent
```

The application enforces single-instance operation — launching a second instance will close the new one.

## Building

Requires a Rust toolchain (edition 2024 / Rust 1.85+) and Node.js (the build script compiles the Svelte UI and Tauri embeds the result in the executable).

```bash
cargo build --release
```

The single self-contained binary is produced at
`target/release/blade-controlhub.exe`. There is no separate UI bundle to ship.

The UI is embedded because the `embedded-ui` feature is on by default, which
turns on Tauri's `custom-protocol`. The Tauri CLI normally supplies that flag;
this project builds with plain cargo, so it is a default instead.

To iterate on the UI with hot reload, start the Vite dev server and build
without that feature, which makes Tauri load `build.devUrl` instead:

```bash
npm --prefix ui run dev          # in one terminal
cargo run --no-default-features  # in another
```

### Tests

```bash
cargo test                # runtime
npm --prefix ui test      # settings window
```

`cargo test` links the executable, so Windows refuses to replace it while a
build of ControlHub is running — close it first, or keep the running copy and
use a scratch target directory:

```bash
CARGO_TARGET_DIR=target/test cargo test
```

### Publishing a release

Releases are built and published manually via the [Release](.github/workflows/release.yml) GitHub Actions workflow (`workflow_dispatch` only — it never runs automatically).

To publish a release, go to **Actions → Release → Run workflow** (or run `gh workflow run release.yml`) and provide:

- `tag` *(required)* — Git tag for the release (e.g. `v1.0.0`)
- `release_name` *(optional)* — Release title (defaults to `tag`)
- `notes` *(optional)* — Custom release description (the built commit SHA and GitHub's changelog link are appended automatically)
- `draft` / `prerelease` *(optional)* — Publish as a draft or pre-release

The workflow compiles `target/release/blade-controlhub.exe` on `windows-latest`, uploads it as a build artifact, and attaches it to the GitHub Release.

## License

MIT
