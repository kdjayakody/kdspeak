# KDSpeak for Obsidian

This plugin speaks the current note or the selection with the KDSpeak WebAssembly engine. The note is not uploaded. Markdown markers are stripped before synthesis.

The plugin is not published to the Obsidian community list. Copy this folder into a vault while developing.

## Voice files

The plugin needs a local Piper voice pair:

- `si_LK-dilu-medium.onnx`
- `si_LK-dilu-medium.onnx.json`

Download them from the MIT Dilu model card listed in the main README. Other MIT Sinhala Piper voices listed there also work.

## Install for development

```sh
./obsidian/sync.sh
```

Copy `obsidian/` to `<vault>/.obsidian/plugins/kdspeak/`, enable the plugin, and set the two voice paths in its settings.

Commands:

- **Speak current note**
- **Speak selection**
