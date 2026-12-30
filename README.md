# Mousetroke

[![CI](https://github.com/eiaao/mousetroke/actions/workflows/ci.yml/badge.svg)](https://github.com/eiaao/mousetroke/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/eiaao/mousetroke?include_prereleases)](https://github.com/eiaao/mousetroke/releases/latest) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE) ![Windows 10/11](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0098d9) [![Mousetroke on OSSDrop](https://ossdrop.com/badge/mousetroke)](https://ossdrop.com/tool/mousetroke)

**Free, open-source mouse gestures for Windows.** Hold the right button and draw — `←` goes
back, `↓→` closes the tab, `↙` minimizes the window. Push the cursor into a screen corner for
the Start menu, or scroll along the top edge to change the volume. A plain right-click still
opens the context menu.

**[Website](https://mousetroke.com/) · [Download](https://github.com/eiaao/mousetroke/releases/latest) · [简体中文](README.zh-CN.md)**

Documentation / 文档: [User guide](docs/guide/en/index.md) · [使用指南](docs/guide/zh-CN/index.md) · [繁體中文指南](docs/guide/zh-TW/index.md)

![Mousetroke demo: draw ← to go back and ↓→ to close a tab, scroll along the top edge for volume, then an app group and the appearance settings (Chinese UI)](docs/images/mousetroke-demo.gif)

![Mousetroke settings: the Browsers app group with its own gestures](docs/images/settings-en.png)

- About 50 built-in gestures, all editable; record your own by drawing it once
- App groups: browsers, code editors, office and chat apps can each share one set of gestures,
  matched in the order app → group → all apps
- Per-app rules, or turn gestures off entirely in remote-desktop / 3D / design apps
- Screen corners and edges: Start menu, show desktop, volume, brightness (DDC/CI for external monitors)
- Eight action types: send keys, window actions, open an app, open a URL, run a command,
  media & system keys, popup menu, Lua script
- Screenshots (Windows): select a region or click a window, annotate, pick colors, pin it on screen;
  circle text to copy it, using the OCR built into Windows or the one in your installed WeChat
- A gesture library to reuse one gesture in several apps; copy or move gestures between apps
- Config sync over WebDAV: keep a copy of the configuration on Jianguoyun or another WebDAV server and
  download it on another computer; the uploaded copy leaves out the account and app password
- Show or hide the trail, the direction arrows and the gesture name separately, with a live preview
- Pauses automatically for fullscreen games, video and presentations, with global and per-app controls; `Win+Esc` pauses any time
- About 19 MB of memory; a single exe (≈16 MB) or a portable zip; 11 interface languages

## Install

1. Download `mousetroke.exe` from the [latest release](https://github.com/eiaao/mousetroke/releases/latest) and check its
   SHA-256 against `SHA256SUMS.txt` on the same page. If GitHub is slow or blocked where you are, use the
   mirror: [mousetroke.exe](https://dl.mousetroke.com/latest/mousetroke.exe) ·
   [portable zip](https://dl.mousetroke.com/latest/mousetroke-portable.zip) ·
   [SHA256SUMS.txt](https://dl.mousetroke.com/latest/SHA256SUMS.txt). In-app updates switch to the mirror
   automatically when GitHub can't be reached.
2. Double-click it. An icon appears in the notification area: left-click for settings,
   right-click to pause or quit. A short guide runs the first time.

Requirements: Windows 10 1809+ or Windows 11, 64-bit. The settings window uses Microsoft Edge
WebView2 (built into Windows 11). The exe is not code-signed yet, so SmartScreen may warn on
first run — choose **More info → Run anyway**.

Portable: download `mousetroke-portable.zip` instead and unzip it to a writable folder. Settings,
stats and logs are kept in a `data` folder next to `mousetroke.exe` instead of `%APPDATA%`, and
updates keep working. See [Portable edition](docs/guide/en/config.md#portable-edition-windows).

Uninstall: turn off *Start with Windows* in preferences, quit from the tray menu, then delete
`mousetroke.exe` and `%APPDATA%\mousetroke` (portable: the whole folder).

## Build from source

Needs Rust (stable, MSVC toolchain), Node.js 22.22+ and Python 3, on Windows.

```bat
scripts\build.cmd            :: UI + release exe → dist\mousetroke.exe
cargo test --workspace       :: engine, importer, i18n and settings tests
```

| Path | What it is |
|---|---|
| `crates/mousetroke-core` | Platform-independent logic: config schema, recognizer, matcher, key-sequence syntax, built-in defaults, legacy-format importer |
| `crates/mousetroke-win` | Windows layer: low-level hooks, capture state machine, trail overlay, input injection, tray |
| `crates/mousetroke-settings` | Settings window (Tauri 2 + React); runs as a separate process only while open |
| `crates/mousetroke` | The `mousetroke.exe` entry point and CLI |
| `i18n/` | Shared UI strings for every language (see `i18n/README.md`) |

The [website](https://mousetroke.com/) is maintained and deployed from a separate repository.
Its changelog reads `CHANGELOG.md` from this repository's `main` branch on raw.githubusercontent.com.

## Security

Shell and Lua actions run with your user rights — only import configurations you trust.
See [SECURITY.md](SECURITY.md) for what the program does and how to report a vulnerability.

## Contributing

Issues, translations and pull requests are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
