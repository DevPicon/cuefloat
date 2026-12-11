# CueFloat

**English** · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md)

[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue)](LICENSE)
[![Release](https://img.shields.io/github/v/release/DevPicon/cuefloat)](https://github.com/DevPicon/cuefloat/releases)
![Platform: macOS Apple Silicon](https://img.shields.io/badge/platform-macOS%20%C2%B7%20Apple%20Silicon-lightgrey)

CueFloat is a floating teleprompter for macOS, written in Rust. Keep your notes near the camera while you present.

![Full-screen Google Meet test. CueFloat notes appear on the presenter’s Mac. The Meet preview and the guest’s phone show the shared desktop without the notes.](docs/images/cuefloat-hero-en.webp)

- **Tested in Google Meet, Microsoft Teams, OBS, and Riverside.** With protection enabled, the reader stayed out of what each app shared or recorded. In Google Meet on Chrome, the participant saw the desktop without the reader during full-screen sharing and only the TextEdit window during single-window sharing. Meet tab sharing is untested.
- **Local and private.** No network access, no telemetry, no account. Your script lives in memory for the session.
- **Markdown aware.** Headings, emphasis, lists, links, code, and tables. HTML tables pasted from the clipboard are converted to Markdown.
- **Available in English, Spanish, and Brazilian Portuguese.**

## Install

Requires a Mac with Apple Silicon. Tested on macOS 26.5.2.

```sh
brew install --cask devpicon/tools/cuefloat
```

Or [download the ZIP for Apple Silicon](https://github.com/DevPicon/cuefloat/releases/download/v0.1.0/CueFloat-0.1.0-macOS-arm64.zip), unzip it, and move **CueFloat.app** to Applications.

CueFloat 0.1.0 is signed with a Developer ID Application certificate and notarized by Apple. Homebrew installs the same app as the ZIP. The [release includes the SHA-256 checksum](https://github.com/DevPicon/cuefloat/releases/tag/v0.1.0).

## Use

Paste your script with **⌘V**, drag the reader near your camera, and press **▶ Play**. Speed, text size, and background opacity are under the gear icon. **CueFloat → Settings…** (**⌘,**) adds language, appearance, screen-share protection, and multiple instances.

The [user guide](docs/guide-en.md) covers every control, the one-line mode, editing, and Markdown preview.

## How screen-share protection works

When **Protect script when sharing** is on (the default), CueFloat sends egui’s `ViewportCommand::ContentProtected(true)`. On macOS this sets the window’s `NSWindow.sharingType` to `.none`, which asks the window server to leave the window out of screen captures and recordings.

- **Turning it off** takes effect immediately.
- **Turning it back on** relaunches the app in a fresh, protected process (`src/restart.rs`). The script, reading position, and playback state move to the new process over a Unix socket. If the new process fails to start, the original session stays open.
- **It depends on the capturing app.** Every app that respects the system exclusion hides the reader. Others may not, so check your setup before you present.

### Compatibility

| App | Mode | Result | Notes |
| --- | --- | --- | --- |
| Google Meet (Chrome) | Entire screen | ✅ Hidden | macOS 26.5.2, Dec 11, 2026. [Presenter vs. participant](docs/guide-en.md#present-in-google-meet) |
| Google Meet (Chrome) | Single window | ✅ Hidden | Same test, sharing only TextEdit |
| Google Meet (Chrome) | Tab | ⏳ Pending | |
| Class | Entire screen | ✅ Reported hidden | Reported by a presenter, without captures |
| OBS 32.1.2 | Window / display capture | ✅ Hidden | Confirmed Dec 11, 2026 |
| Microsoft Teams | Window / entire screen | ✅ Hidden | Confirmed Dec 11, 2026 |
| Riverside | Browser screen recording | ✅ Hidden | Confirmed Dec 11, 2026 |

To test an app, run CueFloat with `--test-content-protection` (see [Development](#development)), share your screen, and check the result on a second device. Results for pending apps are welcome as [issues](https://github.com/DevPicon/cuefloat/issues). Include the app version, the sharing mode, and your macOS version.

## Development

### Requirements

- Apple Silicon Mac. Intel Macs are untested.
- Stable Rust and Cargo.
- Xcode command-line tools (`xcode-select --install`). `build.rs` compiles the Objective-C sources in `macos/` with `clang` and links AppKit.

### Build, run, and test

```sh
cargo run --locked      # run from Terminal while you iterate
cargo test --locked     # unit tests, no window required
./macos/package.sh      # release build → dist/CueFloat.app, ad hoc signed
open dist/CueFloat.app
```

Local builds from `macos/package.sh` use an ad hoc signature for local use. Official releases are signed with Developer ID and notarized by Apple in a separate distribution step.

The step-by-step [build guide](docs/build-from-source.md) covers prerequisite checks and the expected output.

### Test protection manually

```sh
cargo run --locked -- --test-content-protection
```

This starts with protection on and a recognizable script (`LUNA-47 · CueFloat` repeated). Share your screen and confirm the marker never reaches the other side.

`macos/tests/resize_drag.swift` checks resizing from the lower-right grip through the Accessibility API. Grant Accessibility access to your terminal, open a new expanded window, and run:

```sh
swift macos/tests/resize_drag.swift <pid>
```

### Project map

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | `Prompter` app state, eframe/egui window, editor, reader, and controls |
| `src/playback.rs` | Scroll position from elapsed time, speed, and text bounds. Unit tested. |
| `src/reader_layout.rs` | Reader text layout |
| `src/markdown.rs` | Markdown parsing (pulldown-cmark) and fonts for the preview |
| `src/outline.rs` | Reading styles for slide scripts pasted as plain text |
| `src/html_paste.rs` · `macos/html_paste.m` | Converts pasted HTML tables to Markdown (htmd) |
| `src/restart.rs` | Relaunch that turns protection back on and hands over the session |
| `src/instances.rs` · `macos/instances.m` | Single-instance lock and focus, plus the optional multiple instances |
| `src/preferences.rs` | Preferences stored with `defaults` |
| `src/settings_menu.rs` · `macos/settings_menu.m` · `macos/settings_window.m` | App menu, About window, and native Settings window |
| `src/resize_grip.rs` · `macos/resize_grip.m` | Native resize grip in the lower-right corner |
| `src/language.rs` | UI strings in English, Spanish, and Brazilian Portuguese |
| `macos/package.sh` · `macos/Info.plist` | App bundle, icon, legal notices, ad hoc signature |

### Preferences

Settings live in the `dev.picon.kuromaku` defaults domain. The bundle ID keeps the project’s original codename. To inspect or reset them:

```sh
defaults read dev.picon.kuromaku
defaults delete dev.picon.kuromaku
```

## Contributing

Bug reports, compatibility results for meeting or recording apps, translation fixes, and suggestions are welcome as [issues](https://github.com/DevPicon/cuefloat/issues/new/choose).

Because CueFloat is dual licensed (AGPL-3.0 and commercial), contributions are currently accepted through issues only. External pull requests are closed without code review. Please describe your proposed change in an issue. [Contribution guide](CONTRIBUTING.md).

If CueFloat helps you, you can [support its development](https://picon.dev/en/support/) with a voluntary donation.

## License and trademarks

Copyright © 2026 Armando Picón ([@devpicon](https://picon.dev/)). CueFloat is available under [AGPL-3.0](LICENSE). For proprietary distribution, contact [DevPicon](https://picon.dev/) for a written commercial license. See [licensing and attribution](NOTICE.md).

Distributed forks must use their own name and icon and show **Based on CueFloat by devpicon** in their About window. [Trademark policy](TRADEMARKS.md) · [Third-party notices](THIRD_PARTY_NOTICES.md)
