# CueFloat

**English** · [Español](README.es.md) · [Português do Brasil](README.pt-BR.md)

CueFloat is a local teleprompter for macOS, built with Rust. Keep your notes near the camera while you present.

![Full-screen Google Meet test. CueFloat notes appear on the presenter’s Mac. The Meet preview and the guest’s phone show the shared desktop without the notes.](docs/images/cuefloat-hero-en.webp)

## Install with Homebrew on Apple Silicon

```sh
brew install --cask devpicon/tools/cuefloat
```

Alternatively, [download the ZIP](https://github.com/DevPicon/cuefloat/releases/download/v0.1.0/CueFloat-0.1.0-macOS-arm64.zip), unzip it, and move **CueFloat.app** to Applications.

[Release and SHA-256](https://github.com/DevPicon/cuefloat/releases/tag/v0.1.0) · [User guide](docs/guide-en.md)

## Read your first script

Open **CueFloat.app** from Applications. Click the editor and paste your script with **⌘V**. Keep the original document: CueFloat holds the script in memory for the session. Select text and press **⌘C** to copy it back.

Drag the title bar to place the reader near your camera. Drag the lower-right corner to resize it. The upper-right arrow collapses the reader to one line and restores its previous size while keeping your place.

- **▶ Play** starts or resumes scrolling. **⏸ Pause** holds your place. **■ Stop** returns to the beginning. The controls move to the top in one-line mode.
- Open the gear to adjust scrolling speed, text size, and background opacity. **CueFloat → Settings…** (**⌘,**) also lets you choose the language and system, light, or dark appearance. CueFloat remembers the language you select.
- To change a line, pause or stop, expand the window, and click **Edit**. **Preview** renders Markdown headings, emphasis, lists, links, code, and tables. **Plain text** shows the markup literally. Clearing the editor restores automatic format detection. Pasting an HTML selection containing a table converts it to editable Markdown, including the surrounding paragraphs.

Reopening CueFloat brings the existing session forward. For separate scripts, enable **Allow multiple instances** in Settings and open another instance with `open -n /Applications/CueFloat.app`. Turning this setting off preserves the scripts already open. **About CueFloat** shows the version and developer credits.

## Share your screen

**Protect script when sharing** is on by default. Turning it off takes effect immediately. Turning it back on requires **Restart and enable**, which preserves the script and reading position.

In Google Meet on macOS 26.5.2 with protection enabled, the participant’s phone showed the shared desktop without the notes or reader controls. When sharing only TextEdit, the participant saw the ORBIT-24 document. The guide includes the original presenter photo and participant screenshots. [See the Google Meet test](docs/guide-en.md#present-in-google-meet).

A presenter also reported that Class hid the script during a full-screen test. Meet tab sharing, OBS, Teams, and Riverside are pending verification. Check your own setup with a sample script and a second device before presenting.

## Build from source

On an Apple Silicon Mac with stable Rust, Cargo, and the Xcode command-line tools, run these commands from the repository root:

```sh
cargo test --locked
./macos/package.sh
open dist/CueFloat.app
```

The editor and window use eframe/egui in `src/main.rs`. Scrolling is implemented in `src/playback.rs`; macOS packaging lives under `macos/`. [Full build guide (Spanish)](docs/build-from-source.md).

## License and trademarks

Copyright © 2026 Armando Picón (@devpicon). CueFloat is available under [AGPL-3.0](LICENSE). Contact [DevPicon](https://picon.dev/) for a written commercial license for proprietary distribution. [Licensing and attribution](NOTICE.md).

Distributed forks must use their own name and icon and show **Based on CueFloat by devpicon** in their About window. [Trademark policy](TRADEMARKS.md) · [Third-party notices](THIRD_PARTY_NOTICES.md).
