# Read your first script with CueFloat

[Español](guide-es.md) · [Português do Brasil](guide-pt-BR.md)

CueFloat 0.1.0 is a teleprompter for Apple Silicon Macs.

## Install with Homebrew on Apple Silicon

```sh
brew install --cask devpicon/tools/cuefloat
```

Alternatively, [download the ZIP](https://github.com/DevPicon/cuefloat/releases/download/v0.1.0/CueFloat-0.1.0-macOS-arm64.zip), unzip it, and move **CueFloat.app** to Applications.

Open **CueFloat.app** from Applications.

If you have the source code, run `cargo test --locked` and then `./macos/package.sh` from the project root. Open the app in `dist/`. The [build guide](build-from-source.md) covers Rust and Xcode prerequisites.

## Paste and read

1. Click the editor and paste your script with **⌘V**. For a first run, use enough paragraphs to fill more than one screen. Keep your original document: CueFloat holds the script in memory during the session.
2. Click **▶ Play** at the bottom. The text starts scrolling up. Click **⏸ Pause** at a sentence, then **▶** to continue from that spot. **■ Stop** returns to the beginning.
3. Click the gear in the lower-left corner. Adjust **Speed (pt/s)** until you can finish each sentence before it leaves the window. If you increase **Text size**, check the pace again. **Background opacity** controls how much of the window behind the reader you can see.
4. Drag the title bar to place the reader near your camera. The arrow at the top right collapses the reader to one line and moves the playback controls to the top. Click it again to restore the previous size.

To fix a sentence, pause playback and click **Edit** in the expanded window. Use **Preview** to check formatting before reading. If you pasted Markdown and want to read the markup literally, select **Plain text**.

## Present in Google Meet

Press **⌘,** to open **CueFloat → Settings…** and check **Protect script when sharing**. If protection was off, **Restart and enable** keeps your script and reading position. Select **English** under **Language** to match the interface in the images.

**Entire screen.** In the December 11, 2026 test with Chrome on macOS 26.5.2, the presenter could see LUNA-47 over the desktop. The participant’s phone showed TextEdit and the website behind it. The notes and reader controls were absent from the shared image. The two images show different moments of the same test.

| Original photo of the presenter’s Mac | Participant’s phone screenshot |
| --- | --- |
| ![LUNA-47 speaker notes over the presenter’s desktop](images/meet-full-screen-presenter.png) | ![Shared desktop with TextEdit over the website on the participant’s phone](images/meet-full-screen-participant.png) |

**One window.** When the presenter shared only TextEdit, the participant saw “Single window test” and **ORBIT-24**. The screenshot shows the selected window without the notes or reader controls.

![The participant’s phone showing TextEdit with ORBIT-24](images/meet-window-participant.png)

**Other apps.** The reader also stayed hidden in Microsoft Teams, OBS 32.1.2, and Riverside. Before presenting with a different setup, share a sample line and check what reaches a second device.
