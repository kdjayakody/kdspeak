=== KDSpeak ===
Contributors: kdjayakody
Requires at least: 6.0
Tested up to: 6.7
Requires PHP: 7.4
Stable tag: 0.1.0
License: MIT
License URI: https://opensource.org/licenses/MIT

Read Sinhala page text in the visitor's browser with the offline KDSpeak engine.

== Description ==

KDSpeak adds a Speak button that synthesizes Sinhala in the visitor's browser. The plugin does not send post text to a third-party speech API. The site owner hosts the MIT voice files.

== Installation ==

1. Run `./wordpress/sync.sh` in the KDSpeak repository so the plugin contains the WebAssembly builds.
2. Upload the `kdspeak` folder to `/wp-content/plugins/`.
3. Activate the plugin.
4. Host `si_LK-dilu-medium.onnx` and `si_LK-dilu-medium.onnx.json` and set the URLs in Settings → KDSpeak.
5. Add the `[kdspeak]` shortcode or the KDSpeak block.

== License ==

KDSpeak is released under the MIT License.
