<div align="center">

<img src="docs/icon.png" width="128" alt="RustyMediaPlayer icon">

# RustyMediaPlayer

**A lightweight video player for Windows that can trim and crop too.**<br>
Written in Rust, powered by mpv.

[![Latest release](https://img.shields.io/github/v/release/FyReO/RustyMediaPlayer?color=f5821f)](https://github.com/FyReO/RustyMediaPlayer/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/FyReO/RustyMediaPlayer/total?color=f5821f)](https://github.com/FyReO/RustyMediaPlayer/releases)
![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20%7C%2011-3d3d44)
[![License: GPL v3](https://img.shields.io/badge/license-GPL--3.0-3d3d44)](LICENSE)

[![Download for Windows](https://img.shields.io/badge/Download_for_Windows-f5821f?style=for-the-badge)](https://github.com/FyReO/RustyMediaPlayer/releases/latest/download/RustyMediaPlayer-Setup.exe)

<br>

<img src="docs/player.png" width="900" alt="RustyMediaPlayer playing a video">

</div>

| **Simple to use** | **Edit without another app** | **Stays out of the way** |
|---|---|---|
| Drop in a video and it plays. Controls hide when you aren't using them. | Trim, crop, export to a target size and save screenshots. | No account and no ads. Updates install when you close it. |

## Features

**Playback**
- MP4, MKV, AVI, MOV, WebM, WMV, FLV, M4V, TS and MPEG
- Speed from 0.25× to 4×, loop, frame stepping and volume up to 130%
- Hover over the timeline to preview a moment
- Scroll to zoom at the cursor, drag to move around
- Previous and next video in the same folder

**Editing**
- Trim with drag handles on a filmstrip
- Crop freely or with presets: Original, Square, 16:9, 9:16 and 4:5
- Export to a target size such as 10, 25, 50 or 100 MB

**Make it yours**
- Dark glass, light glass or solid black themes, with your own accent colour
- Rebindable keyboard shortcuts

## Editor

Trim and crop right in the player, no separate app needed.

### Trim

<p align="center">
  <img src="docs/editor.png" width="900" alt="Trimming a video in RustyMediaPlayer">
</p>

### Crop

<p align="center">
  <img src="docs/crop.png" width="900" alt="Cropping a video in RustyMediaPlayer">
</p>

## Install

1. [Download RustyMediaPlayer-Setup.exe](https://github.com/FyReO/RustyMediaPlayer/releases/latest/download/RustyMediaPlayer-Setup.exe) and run it. No administrator password is needed.
2. To open videos with it by default, tick the option on the installer's last page and choose RustyMediaPlayer in Windows Settings.

> [!NOTE]
> The app isn't code-signed yet, so Windows may say it "protected your PC". Choose **More info**, then **Run anyway**.

Requires 64-bit Windows 10 (1809) or later.

## Keyboard shortcuts

| Key | Action |
|---|---|
| `Space` | Play / pause |
| `←` `→` | Back / forward 5 seconds |
| `↑` `↓` | Volume |
| `,` `.` | Previous / next frame |
| `F` | Fullscreen |
| `M` | Mute |
| `L` | Loop |
| `P` `N` | Previous / next video |
| `S` | Screenshot |
| `Ctrl` + `O` | Open a file |

## Updates and privacy

The installed app checks this repository's releases when it starts and verifies each download against its published checksum. Turn this off, or check by hand, in **Settings**. The app has no telemetry. Settings are stored in `%APPDATA%\RustyMediaPlayer`.

## Build from source (developers only)

**You don't need this to use the app.** Just [download the installer](#install).

1. Install [Rust](https://rustup.rs) with the Visual Studio C++ build tools.
2. Run `cargo build --release`.
3. Copy `libmpv-2.dll` next to the new `.exe` in `target/release`. It comes in the **mpv-dev** archive linked from [mpv.io](https://mpv.io/installation/).

## Contributing

Bug reports and pull requests are welcome. Please [open an issue](https://github.com/FyReO/RustyMediaPlayer/issues) and include your Windows version and the steps to reproduce the problem.

## License

[GPL-3.0](LICENSE). Releases include libmpv from [mpv](https://github.com/mpv-player/mpv), built by [shinchiro](https://github.com/shinchiro/mpv-winbuild-cmake).