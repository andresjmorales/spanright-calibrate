<p align="center">
  <a href="https://github.com/andresjmorales/spanright-calibrate/releases/latest">
    <img src="./src-tauri/icons/icon.png" alt="Spanright Calibrate logo" width="128" height="128">
  </a>
</p>

<h1 align="center">Spanright Calibrate</h1>

<p align="center">
  Measure how your monitors physically sit on your desk, then open the layout in <a href="https://spanright.com">Spanright</a>.
</p>

<p align="center">
  <a href="https://github.com/andresjmorales/spanright-calibrate/releases/latest"><img src="https://img.shields.io/github/v/release/andresjmorales/spanright-calibrate?color=blue" alt="Latest release"></a>
  <a href="https://github.com/andresjmorales/spanright-calibrate/releases"><img src="https://img.shields.io/github/downloads/andresjmorales/spanright-calibrate/total?color=brightgreen" alt="Total downloads"></a>
  <a href="https://github.com/andresjmorales/spanright-calibrate/actions/workflows/ci.yml"><img src="https://github.com/andresjmorales/spanright-calibrate/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="./LICENSE"><img src="https://img.shields.io/github/license/andresjmorales/spanright-calibrate?color=blue" alt="License: MIT"></a>
  <a href="https://github.com/andresjmorales/spanright-calibrate/commits/main"><img src="https://img.shields.io/github/last-commit/andresjmorales/spanright-calibrate" alt="Last commit"></a>
  <a href="https://github.com/andresjmorales/spanright-calibrate/stargazers"><img src="https://img.shields.io/github/stars/andresjmorales/spanright-calibrate?style=flat" alt="GitHub stars"></a>
  <br>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20|%2011-0078D4" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/platform-Linux-FCC624?logo=linux&logoColor=black" alt="Linux">
  <img src="https://img.shields.io/badge/Tauri-2-24C8D8?logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/React-19-149ECA?logo=react&logoColor=white" alt="React 19">
  <img src="https://img.shields.io/badge/TypeScript-5-3178C6?logo=typescript&logoColor=white" alt="TypeScript">
  <a href="https://buymeacoffee.com/andresjmorales"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00?logo=buymeacoffee&logoColor=black" alt="Buy Me a Coffee"></a>
</p>

<p align="center">
  <a href="https://github.com/andresjmorales/spanright-calibrate/releases/latest"><b>Download</b></a> ·
  <a href="https://spanright.com"><b>Spanright</b></a> ·
  <a href="#how-calibration-works"><b>How it works</b></a> ·
  <a href="#getting-started"><b>Build from source</b></a>
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/bac3cb66-f3fc-452f-889e-d8e4f4c04c34" alt="Spanright Calibrate showing a measured physical layout of three monitors" width="700">
</p>

A Windows and Linux desktop tool that visually calibrates the physical arrangement of a multi-monitor setup and exports an accurate layout for use with the [Spanright](https://spanright.com) multi-monitor wallpaper alignment tool (Spanright repo [here](https://github.com/andresjmorales/spanright)). This is like a calibration companion app for Spanright.

## Installation

Download the latest release from the [Releases page](https://github.com/andresjmorales/spanright-calibrate/releases/latest):

| Format | Description |
|--------|-------------|
| `.msi` | Standard Windows installer (recommended) |
| `.exe` | NSIS installer |
| `.AppImage` | Linux — `chmod +x` and run, no installation needed |
| `.deb` | Linux installer for Debian, Ubuntu and derivatives |

> **Requirements:** Windows 10 or 11, or a Linux desktop (X11 or Wayland) with WebKitGTK 4.1. Multiple monitors must be connected during calibration.

### Linux notes

Linux support is newer than Windows support, so please [open an issue](https://github.com/andresjmorales/spanright-calibrate/issues) if something looks off on your setup.

- **Monitor detection** uses GTK/GDK for positions and resolutions, and the kernel's DRM connectors (`/sys/class/drm`) for EDID data. Both work on X11 and Wayland.
- **Calibration** opens one full-screen overlay window per monitor. If your window manager puts an overlay on the wrong monitor, please report it with your desktop environment name.
- **Editing the virtual layout** (the **Edit** / **Apply** feature) works on X11 through `xrandr`. Wayland doesn't let apps move monitors, so use your desktop's display settings there. Calibration and export work the same either way.
- **Fractional scaling on Wayland** (for example 125% or 150%): GTK reports a rounded-up scale, so the resolution is looked up in the monitor's list of supported modes. If the resolution shown is still wrong, please report it with your desktop environment and scale.
- **Updating the AppImage:** version 1.4.0 and later include update information, so [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) and tools like Gear Lever can update the app for you.
- **Blank window or crash on start:** if you use the AppImage, make sure it's a version after 1.2.1. That one didn't work with recent graphics drivers (Mesa), for example on Fedora 44. If a newer one fails, try starting it with `GDK_BACKEND=x11` or `WEBKIT_DISABLE_DMABUF_RENDERER=1` in front of the command, and report which one helped.

## What it does

Most multi-monitor setups have monitors of different sizes, pixel densities, and physical gaps between them. Windows only knows about pixel coordinates — it has no idea how your screens are physically positioned on your desk. **Spanright Calibrate** bridges that gap:

1. **Discovers monitors** — enumerates all connected displays, reads resolutions, pixel positions, and physical panel dimensions via EDID. For monitors where EDID size data isn't available, it can estimate from the model name or accept a manual diagonal input.

2. **Calibrates physical layout** — guides you through an interactive on-screen alignment process using colored overlay lines drawn directly on your monitors:
   - **Scale and offset step**: align horizontal colored lines across adjacent monitors to establish vertical/horizontal alignment and offset, and relative pixel density.
   - **Gap step**: align diagonal (45°) lines to measure the precise physical gap between monitors.

3. **Shows your real layout** — renders a physical layout visualization that reflects actual monitor sizes, calibrated gaps, and height offsets — matching what your desk actually looks like.

4. **Exports to Spanright** — generates a configuration matching Spanright's format and can open your calibrated layout directly in the [Spanright editor](https://spanright.com) via a compressed URL. Also supports copying JSON to clipboard or saving to a file. An **Include virtual layout** checkbox lets you embed the exact Windows virtual-desktop coordinates (pixel positions from Display Settings) so Spanright can reproduce imprecise monitor offsets without manual adjustment.

5. **Fine-tunes the Windows virtual layout** — click the pencil (**Edit**) button above the virtual layout map to rearrange displays without leaving gaps: drag a display and it slides along its neighbours' edges (and around corners onto the next edge), snapping to aligned tops, bottoms and centres (hold Alt to skip snapping). For pixel-exact control, nudge with the arrow keys (1 px, Shift = 10 px, Ctrl = 100 px) or type exact X/Y coordinates; the panel shows how each edge lines up with its neighbours. After calibrating, **Match physical layout** suggests positions that make the cursor cross each edge where the screens physically meet. Nothing is written to Windows until you click **Apply** (with **Reset to system settings** and **Undo apply**).

6. **Detailed monitor info** — each detected monitor has an info panel showing everything the OS and EDID data can provide: manufacturer, model, serial number, manufacture date, native resolution, color format, bit depth, gamma, refresh rate range, connection type, and more.

7. **Remembers your setup** — the last calibration, manual monitor sizes and overlay colors are kept between runs. The calibration is shown only while the same monitors are connected, on the same sides and at the same resolutions, so results from another setup are never exported by mistake.

The app follows your system's light or dark theme; you can pick one yourself in **Settings**. The line and background colors used during calibration are also set there. They are separate from the theme because a dark background is best for lining things up, as glare from bright screens makes the lines harder to match.

On startup the app asks GitHub whether a newer version has been released and shows a notice if so. You can turn this off in **Settings**. Nothing about your setup is sent.

## How Calibration Works

This uses a method like that of the [k85 wallpaper tool](https://github.com/kisielo85/k85-wallpaper-tool).

Calibration runs pairwise between adjacent monitors:

1. **Scale and offset calibration** — two colored horizontal lines appear spanning both monitors. You drag each line so they visually align across the physical boundary. The vertical/horizontal distance between the lines, combined with each monitor's known PPI, determines the relative scale and vertical/horizontal offset.

2. **Gap calibration** — two diagonal lines (always at 45°) appear on the boundary monitors. You drag them until they form a continuous line across the physical gap. Since the angle is fixed at 45°, the pixel offset directly translates to the physical gap distance in inches.

The math relies on each monitor having a known diagonal size (from EDID, a name-based estimate, or manual entry) to compute pixels-per-inch. All measurements are derived from these PPI values and the pixel offsets you set during calibration.

The following screenshots are from the calibration of my setup: left to right, a 14" 1920x1200 laptop screen, a 24" 1920x1080 primary monitor, and a 34" ultrawide 2560x1080 monitor.

### Monitor detection
<img width="1029" height="662" alt="Screenshot 2026-02-28 234846" src="https://github.com/user-attachments/assets/648b1551-7ada-4f9c-8e9c-acd32242faf6" />

### Aligning displays 1 and 2
Scale calibration between displays 1 and 2
<img width="6400" height="1200" alt="Screenshot 2026-03-01 151236" src="https://github.com/user-attachments/assets/4e32e38e-13e1-439a-a114-c5de0e8a955f" />
Gap calibration between displays 1 and 2
<img width="6400" height="1200" alt="Screenshot 2026-03-01 151252" src="https://github.com/user-attachments/assets/137cbd73-7d75-4b62-a42e-8a4a6ed4f4d3" />

### Aligning displays 2 and 3
Scale calibration between displays 2 and 3
<img width="6400" height="1200" alt="Screenshot 2026-03-01 151350" src="https://github.com/user-attachments/assets/9bf0c08f-b602-4bfd-9bd3-66b7f124cd13" />
Gap calibration between displays 2 and 3
<img width="6400" height="1200" alt="Screenshot 2026-03-01 151406" src="https://github.com/user-attachments/assets/23a2a5c2-4ecc-42b0-9711-fc78df23cbe3" />

### Post-calibration layout
Once all the calibration steps are completed, the app will show you your measured layout (a 2D representation of the physical layout of your monitors). Then the layout can be loaded directly into Spanright (opens a web link to [spanright.com](https://spanright.com) with the layout encoded in the URL).
<img width="1027" height="661" alt="Screenshot 2026-02-28 234926" src="https://github.com/user-attachments/assets/bac3cb66-f3fc-452f-889e-d8e4f4c04c34" />

## Tech Stack

- **[Tauri 2](https://v2.tauri.app/)** — desktop app framework (Rust backend + web frontend in a native OS webview)
- **React + TypeScript** — frontend UI
- **Rust** — backend: Win32 API calls (Windows) or GDK + `/sys/class/drm` (Linux), EDID parsing, fullscreen calibration overlay windows, display config queries
- **Target**: Windows 10/11 and Linux (X11 and Wayland)

## Prerequisites

- **Node.js** (v18+)
- **Rust** (install from [rustup.rs](https://rustup.rs))
- **Platform deps**: [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform. On Debian/Ubuntu:
  `sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf`

## Getting Started

```bash
npm install
npm run tauri dev
```

A window titled "Spanright Calibrate" will open.

### Local Spanright development

To test against a local Spanright dev server (e.g. `http://localhost:5173`), run Spanright web first (`npm run dev` in the Spanright repo), then:

```bash
npm run tauri:dev:local
```

This starts Calibrate's frontend on port 1421 and points "Open in Spanright" at `http://localhost:5173`.

To build a production binary:

```bash
npm run tauri build
```

The installer will be in `src-tauri/target/release/bundle/`.

To run the tests:

```bash
npm test                                          # frontend (Vitest)
cargo test --manifest-path src-tauri/Cargo.toml   # Rust
```

## Releases
1. Create new branch with pattern `release/vX.X.X`
2. Bump versions in relevant files (`package.json`, `tauri.conf.json`, `cargo.toml`)
3. Update lock files with `cargo check --manifest-path src-tauri/Cargo.toml ; npm install`
4. Push branch, create PR into main, and merge
5. Checkout main locally, pull, add tag (`git checkout main ; git pull ; git tag vX.X.X ; git push origin vX.X.X`)
6. Check release workflow in [Actions](https://github.com/andresjmorales/spanright-calibrate/actions)

## Project Structure

```
spanright-calibrate/
├── src/                          # React frontend
│   ├── App.tsx                   # Main app component
│   ├── components/               # UI components
│   │   ├── Overlay.tsx           # Linux calibration overlay (canvas, one window per monitor)
│   │   ├── MonitorList.tsx       # Monitor cards + info popup
│   │   ├── MonitorLayoutMap.tsx  # Virtual layout SVG + layout editor
│   │   ├── PhysicalLayoutMap.tsx # Physical layout SVG
│   │   ├── CalibrationPanel.tsx  # Calibration controls + results
│   │   ├── ExportPanel.tsx       # Export buttons
│   │   ├── StatusBar.tsx         # Monitor count + refresh
│   │   ├── SettingsDialog.tsx    # Theme, calibration colors, update check
│   │   └── AboutDialog.tsx       # About modal
│   ├── hooks/
│   │   └── useTauriCommands.ts   # Tauri invoke wrappers
│   ├── calibrationStore.ts       # Remembered calibration, matched to the connected monitors
│   ├── layoutEdit.ts             # Virtual layout editing + validation
│   ├── theme.ts                  # Light/dark theme
│   ├── color.ts                  # Color conversion + contrast
│   ├── updateCheck.ts            # New version check
│   ├── *.test.ts                 # Vitest tests
│   ├── spanrightUrl.ts           # Spanright URL encoder
│   └── types.ts                  # Shared TypeScript types
└── src-tauri/                    # Rust backend
    └── src/
        ├── lib.rs                # Tauri commands
        ├── settings.rs           # Remembered monitor sizes and overlay colors
        ├── gtk_main.rs           # Linux: GTK main-thread helpers
        ├── linux_env.rs          # Linux: NVIDIA workaround, clean environment for other programs
        ├── monitors/
        │   ├── discovery.rs      # Win32 monitor enumeration
        │   ├── linux.rs          # Linux monitor enumeration (GDK + /sys/class/drm EDID)
        │   ├── edid.rs           # EDID parsing (physical size + detailed info)
        │   ├── layout.rs         # Validate + apply virtual layout (ChangeDisplaySettingsEx / xrandr)
        │   └── models.rs         # Monitor data structures
        ├── calibration/
        │   ├── overlay/
        │   │   ├── mod.rs        # Shared overlay types + starting line positions
        │   │   ├── colors.rs     # Overlay colors shaded from the chosen background
        │   │   ├── win.rs        # Windows: native fullscreen overlay (GDI drawing)
        │   │   └── linux.rs      # Linux: per-monitor full-screen webview windows
        │   └── mod.rs            # Calibration flow + math
        └── export/
            └── mod.rs            # Spanright JSON export
```

## License

[MIT](LICENSE)
