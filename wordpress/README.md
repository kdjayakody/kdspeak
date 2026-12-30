# KDSpeak WordPress plugin

This plugin adds a **Listen to this page** button. The visitor's browser runs the same offline WebAssembly engine as the KDSpeak demo. Post text is not uploaded for synthesis.

## Install

1. From the repository root, copy the WebAssembly builds into the plugin:

```sh
./wordpress/sync.sh
```

2. Copy the `wordpress/kdspeak` folder to `wp-content/plugins/kdspeak`.
3. Activate **KDSpeak** in WordPress.
4. Host the MIT voice files on your site and set their URLs under **Settings → KDSpeak**.

The plugin does not bundle a voice. Host these files yourself:

| Voice | Model | Config |
|---|---|---|
| Dilu (MIT) | `si_LK-dilu-medium.onnx` | `si_LK-dilu-medium.onnx.json` |
| chan4lk Sinhala medium (MIT) | `si_LK-sinhala-medium.onnx` | matching `.json` |
| UNICEF Ashoka (MIT) | `si_LK-ashoka-medium.onnx` | matching `.json` |

Download Dilu from:

- https://huggingface.co/chaturadilan/dilu-tts/resolve/main/onnx/si_LK-dilu-medium.onnx
- https://huggingface.co/chaturadilan/dilu-tts/resolve/main/onnx/si_LK-dilu-medium.onnx.json

5. Add the `[kdspeak]` shortcode to a post, or insert the **KDSpeak** block.

`[kdspeak text="ආයුබෝවන්"]` reads the given text. With no `text` attribute, the button reads the post content.

After the voice is cached by the browser, later visits can speak without downloading it again. Synthesis stays on the visitor's device.

Do not upload this plugin to WordPress.org from this repository's automation. The plugin is MIT-licensed with the rest of KDSpeak.
