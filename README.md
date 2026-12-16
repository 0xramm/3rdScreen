<p align="center">
  <img src="assets/logo.svg" width="112" height="112" alt="3rdScreen logo: two displays inside one window">
</p>

<h1 align="center">3rdScreen: Share Multiple Monitors at Once</h1>

<p align="center">
  <b>Share two or more monitors simultaneously on Discord, Google Meet, Zoom and Microsoft Teams through a single shareable window.</b><br>
  A lightweight, open-source Windows screen-sharing utility built with Rust. No OBS, no virtual display driver, nothing for viewers to install.
</p>

<p align="center">
  <a href="https://0xramm.github.io/3rdScreen/">Website</a> ·
  <a href="https://github.com/0xramm/3rdScreen/releases/latest">Download for Windows</a>
</p>

<p align="center">
  <a href="https://github.com/0xramm/3rdScreen/releases/latest"><img src="https://img.shields.io/github/v/release/0xramm/3rdScreen?label=download" alt="Latest release"></a>
  <img src="https://github.com/0xramm/3rdScreen/actions/workflows/build.yml/badge.svg" alt="Build status">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0F6CBD" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/built%20with-Rust-B7410E" alt="Built with Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3ccf7a" alt="MIT license"></a>
</p>

---

## The problem

Discord, Zoom, Teams and most other meeting apps only let you **share one screen at a
time**. With a dual-monitor or multi-monitor setup you have to keep switching which
display you share, or share the "entire desktop", which most apps don't support across
monitors either.

## The solution

3rdScreen captures every monitor you choose and composes them into **one window, the
"3rd screen"**. Share that single window in your meeting app and everyone sees all of
your screens side by side (or stacked, or in a grid), live.

- No virtual display driver, no OBS setup, no install. It's a single portable `.exe`.
- GPU capture (DXGI Desktop Duplication + Direct2D): a steady 30 fps, at most one frame
  behind, light enough for entry-level laptops and AMD/Intel integrated graphics.
- Built-in **Discord stream presets** (720p, 1080p, 1440p, 4K), so text stays readable
  on the stream.

## Download

Grab **`3rdScreen.exe`** from the [latest release](https://github.com/0xramm/3rdScreen/releases/latest)
and run it. Nothing to install. Made for Windows 11; Windows 10 works too (without the
Mica backdrop and some icons).

## How to use it

1. **Choose displays.** Tick the monitors you want to share. Each one keeps its real
   resolution, even when they're different (for example 1366×768 + 1920×1080).
2. **Pick an output size.** For Discord, pick the preset that matches your Discord
   *Stream Quality* (720p free, 1080p/1440p/4K with Nitro). The layout shrinks to fit
   without stretching anything.
3. **Share.** Click **Start shared view**, then in Discord/Zoom/Teams share the window
   named **"3rdScreen Output"**.

Arrange things with one click using the **layout templates** (As in Windows, Side by
side, Stacked, Primary large, Grid), or drag and resize the displays yourself. They snap
to edges, and Ctrl+Z undoes.

The output window stays pinned behind all your other windows and refuses to minimize,
because a minimized window stops streaming. Press `Esc` on it, or click **Stop shared
view**, to end.

## Features

- Share **multiple monitors as one screen** in Discord, Zoom, Microsoft Teams, Google
  Meet, Slack huddles, Skype, OBS Studio and any app with window sharing.
- Works with **mixed resolutions** and any number of displays; uses Windows' own display
  names and numbers.
- **Discord-friendly quality:** output sized exactly to the stream resolution,
  high-quality downscaling and optional text sharpening, so code, documents and small
  text stay readable.
- **Low latency:** frames go GPU to GPU with no CPU copies, and nothing is queued.
- **Low resource use:** idles when the screens don't change; tested on AMD Radeon 610M
  integrated graphics.
- Windows 11 **Fluent design** with Mica, light and dark mode, keyboard shortcuts and
  screen-reader labels.
- Layout, output size and options are remembered between runs (saved next to the exe).

## FAQ

**How do I share multiple monitors at once on Discord?**
Discord's Go Live shares one screen or one window. Run 3rdScreen, tick the monitors you
want, click *Start shared view*, then in Discord choose *Share Your Screen →
Applications → 3rdScreen Output*. All the selected monitors appear in one stream. Set
3rdScreen's output size to the Discord preset that matches your Stream Quality.

**How do I share two screens simultaneously on Google Meet?**
In Meet, click *Present now → A window* and pick *3rdScreen Output*. Both monitors are
shown together in that one window.

**Can I share multiple monitors on Zoom?**
Yes. In Zoom's *Share Screen* dialog, pick the *3rdScreen Output* window. You don't need
Zoom's "share multiple screens" option, and viewers see one combined view.

**How do I share both screens in Microsoft Teams?**
Use *Share → Window* and choose *3rdScreen Output*.

**How do I stream two monitors without OBS?**
3rdScreen replaces the OBS scene setup for this one job. It captures the monitors on the
GPU and draws them into one window that any streaming or meeting app can share. There
are no scenes, sources or virtual camera to configure.

**How do I share my entire extended desktop?**
Tick every display in step 1 and keep the *As in Windows* template. The output is
laid out exactly like *Settings → Display*, so viewers see your whole extended desktop.

**Does 3rdScreen require a virtual display driver?**
No. It reads the screens through the standard Windows Desktop Duplication API and
draws them into a normal window. Nothing is installed or changed in Windows.

**Does the viewer need to install 3rdScreen?**
No. Only the person sharing runs it. Viewers just watch the normal Discord, Meet, Zoom
or Teams share.

**Text is blurry on my Discord stream. How do I fix it?**
Set *Output size* to the Discord preset that matches your Stream Quality (for example
*Discord 1080p*) and keep *Sharpen text for streaming* on. Sharing a 3840-pixel-wide
window into a 720p stream is what makes text unreadable; matching sizes avoids
Discord's own blurry rescale.

**Can I minimize the output window?**
Windows stops drawing minimized windows, so meeting apps would freeze. 3rdScreen keeps
the window behind everything else instead, so it's out of your way and still streaming.

**Is it free? Does it collect data?**
Free and open source under the MIT license. It makes no network connections at all.

**Does it work on macOS or Linux?**
No, Windows 10/11 only. It is built on DirectX screen capture.

## Build from source

Requires the [Rust toolchain](https://rustup.rs) (stable) on Windows.

```
cargo build --release
```

The exe is `target\release\thirdscreen.exe` (icon embedded, single file, no runtime).

- `cargo test` runs the layout and settings tests.
- `cargo test --release -- --ignored` also runs a live capture check that opens the
  output window for 3 seconds.
- `cargo run --example make_icon` regenerates `assets/icon.ico` from the SVG logos.

GitHub Actions builds `3rdScreen.exe` on every push to `main` and attaches it to a
Release when a `v*` tag is pushed.

### Project layout

| Path | What it is |
| --- | --- |
| `src/main.rs` | App state, undo/redo, settings, UI wiring |
| `src/layout.rs` | Layout templates, fit-to-output, snapping (pure, tested) |
| `src/output.rs` | Capture and compositing: DXGI duplication → Direct2D → swap chain, output window |
| `ui/app.slint` | The interface (Slint, Fluent style) |
| `assets/` | Logo SVGs and the app icon |

## Keywords

share multiple monitors on Discord · stream two monitors at once on Discord · dual monitor
screen sharing · share two screens on Google Meet · share multiple screens on Zoom ·
share multiple screens in Microsoft Teams · multiple monitors as one window · share
multiple screens without OBS · open-source multi-monitor screen sharing · multi-monitor
screen sharing Windows 11 · share extended desktop · combine monitors into one window

## License

[MIT](LICENSE) © Sivaram M (0xramm)
