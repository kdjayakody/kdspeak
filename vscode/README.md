# KDSpeak for VS Code

This extension adds the command **Speak with KDSpeak**. It speaks the current selection with a local `kdspeak` binary or a local `kdspeak serve` process. The selected text stays on the machine.

The extension is not published to a marketplace. Load it from this folder while developing.

## Setup

1. Build or download the `kdspeak` binary.
2. Download the MIT Dilu voice files listed in the main README.
3. Open this `vscode` folder in VS Code and run **Developer: Install Extension from Location**, or start an Extension Development Host.

### Linux

```sh
cargo build --release
# Settings:
#   kdspeak.binaryPath = /path/to/kdspeak/target/release/kdspeak
#   kdspeak.modelPath = /path/to/si_LK-dilu-medium.onnx
#   kdspeak.configPath = /path/to/si_LK-dilu-medium.onnx.json
```

Playback uses `aplay`. Install `alsa-utils` if that command is missing.

### macOS

Use the same three settings. Playback uses `afplay`.

### Windows

Point `kdspeak.binaryPath` at `kdspeak.exe`. Playback uses Windows PowerShell `Media.SoundPlayer`.

### Local server

```sh
kdspeak serve --model si_LK-dilu-medium.onnx --config si_LK-dilu-medium.onnx.json
```

Then set `kdspeak.serverUrl` to `http://127.0.0.1:59125`. The extension posts only to that local address.

If the voice files are missing, the command shows an error and does not call a cloud speech service.
