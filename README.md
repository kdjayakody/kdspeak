# KDSpeak

Sinhala text-to-speech in pure Rust. KDSpeak runs in the browser through WebAssembly and natively on the CPU. Your text is turned into speech on your own device and is never uploaded anywhere.

**Live demo:** https://kdjayakody.github.io/kdspeak/

## Features

- **Pure Rust engine.** The ONNX voice runs on [RTen](https://github.com/robertknight/rten), so there is no Python or native library to install.
- **Browser and native.** The same code builds to WebAssembly for the web and to a normal library or command-line tool.
- **On-device and offline-first.** After the voice is downloaded once, the browser keeps it in its cache and synthesis happens locally.
- **Sinhala text normalizer.** Numbers (including Sinhala digits `෦`–`෯`), rupees and cents, percentages, clock times, dates such as `2026-12-26`, ordinals such as `1st`, fractions, ranges, phone numbers, email addresses, URLs, and short acronyms are turned into the words a reader would say. For example, `රු. 1,250.50` is read as `රුපියල් එක්දහස් දෙසිය පනහයි සත පනහක්`. Bare hosts such as `www.example.lk` are spelled, `+94 77 123 4567` is read digit by digit, and `10-20-30` is read as a list of numbers.
- **Sinhala letters to phonemes.** One style matches the eSpeak NG `si` phonemes that Piper voices are trained on, and a second, natural style is meant for voices trained from scratch.
- **English words.** A built-in word list covers common English words such as "computer", "YouTube", month names and days of the week. You can teach more with `addWord`, and unknown English words are reported instead of being mispronounced.
- **Streaming playback.** The web demo speaks one sentence at a time, so long text starts playing quickly.
- **Speed, pitch, expressiveness and volume controls**, punctuation-aware pauses, question pauses, emphasis with `*word*`, pause and resume, sentence highlighting, keyboard shortcuts, sample texts, a voice picker, WAV, SRT and VTT download, an audio player, a phoneme view with a copy button, and a panel for teaching word pronunciations, including JSON import and export.
- **Phoneme overrides** pin the IPA of a name when the spelling rules are not enough. `--spell-unknown` reads leftover English words with letter names instead of dropping them.
- **Installable demo.** The GitHub Pages demo can be installed as an offline app after the first visit.
- **Units and abbreviations.** Forms such as `5km`, `30°C`, `7:30 AM` and `පෙ.ව.` are read in Sinhala.
- **Voice support.** Piper VITS voices work today. The runner also supports tiny-voca voices trained with Sinhala symbols.
- **Local server, C ABI, Python, Go, and C# bindings, a browser extension, a VS Code extension, an Obsidian plugin, a React hook, and a WordPress plugin** for apps that should keep the voice loaded.
- **Tamil names in Sinhala text** are transliterated with the table in [docs/tamil.html](docs/tamil.html). Roman numerals `I`–`XX` and numbered list markers are read in Sinhala.
- **Sample sentences** are on [samples.html](https://kdjayakody.github.io/kdspeak/samples.html).
- **Reading mode** in the demo enlarges the text and Speak controls for screen-reader use.
- **Word highlighting, chapter export, and document opening.** The demo marks the current word, can move through Markdown chapters, and can open `.txt`, `.md`, and `.epub` files. The last text and sentence stay in the browser so a long reading can continue after a reload.
- **More written forms.** `LKR 500`, `රුපියල් 250`, `26 December 2026`, `26 දෙසැම්බර් 2026`, and `ක්‍රි.ව. 2026` are read in Sinhala.
- **A Node.js entry** in `js/node.js` loads the WebAssembly engine from local voice files. The npm package includes the WebAssembly builds.

## Quick start

### Web demo on your machine

The repository already includes the WebAssembly builds in `web/`.

```sh
cd web
python3 -m http.server 8000
```

Open http://localhost:8000. On the first visit the page downloads the Dilu voice (about 61 MB) and keeps it in the browser cache. The voice picker also lists other Sinhala Piper voices whose model cards are MIT-licensed.

### Prebuilt binaries

Each tagged GitHub Release attaches `kdspeak` for Linux x86_64, Linux aarch64, macOS x86_64, macOS aarch64, and Windows x86_64, plus a `SHA256SUMS` file. The same binary runs the command line and `kdspeak serve`. Voice models are not included; download them as below.

### Command line

Download the voice files:

```sh
curl -LO https://huggingface.co/chaturadilan/dilu-tts/resolve/main/onnx/si_LK-dilu-medium.onnx
curl -LO https://huggingface.co/chaturadilan/dilu-tts/resolve/main/onnx/si_LK-dilu-medium.onnx.json
python3 scripts/check_voice.py si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json
```

SHA-256 of the listed MIT voice files:

| File | SHA-256 |
|---|---|
| `si_LK-dilu-medium.onnx` | `04f56c9ed332e976ff8549b6420387d1b39f59b502a897ebc6b2ea6745502b9d` |
| `si_LK-dilu-medium.onnx.json` | `c30fb4b53afe9249a45902d529f87b334c38fcd657f4762e3f5b72beff1749b7` |
| `si_LK-sinhala-medium.onnx` | `64265b84e6ea227070b0eed61838dd03463a17cf0c34a2cc64297cdbbee9b5d3` |
| `si_LK-sinhala-medium.onnx.json` | `ab55a924395e70c73819d20ea620860a08821a6f1776ccfbac4bbf9f42074598` |
| `si_LK-ashoka-medium.onnx` | `7ad3e2fae1c8abbb389abb2cc7b17624b620082193e88407791ae68b9011a166` |
| `si_LK-ashoka-medium.onnx.json` | `ff7910b0816934384fe5d7342b64a84596837fba513547062dada08844b2c184` |

The demo worker checks the same digests after a download and refuses a truncated file.

Then synthesize a WAV file:

```sh
cargo run --release -- si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json "ආයුබෝවන්" hello.wav
```

The `kdspeak` binary accepts `--speed`, `--pitch`, `--volume`, `--expressiveness`, `--lexicon`, `--ipa-lexicon`, `--singlish`, `--spell-unknown`, `--srt`, `--vtt`, `--phonemes`, `--json` and `--help`. `--phonemes` prints phoneme lines and skips WAV synthesis. `--json` prints `phonemes`, `skipped`, and the output path. Use `-` as the text to read stdin, and `-` as the output path to write the WAV to stdout. The `say` example still works with the same flags. `--singlish` reads unknown Latin words such as `ayubowan` as romanised Sinhala; leave it off to keep today's skip behaviour. `--spell-unknown` spells any leftover Latin word with English letter names.

```sh
echo "ආයුබෝවන්" | cargo run --release -- --speed 1.1 --volume 0.9 si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json - hello.wav
```

Set `EXPRESSIVENESS` (0 to 1) to change how much the voice varies, for example `EXPRESSIVENESS=0.2 cargo run ...`. The `--expressiveness` flag overrides that variable.

`--pitch 1.0` leaves the audio unchanged. For tiny-voca voices, pitch maps onto the model's `pitch_shift` input (`ln(pitch)`). Piper voices have no pitch input, so KDSpeak time-stretches the waveform without changing its pitch, then resamples it back to the original length. That keeps duration, with a documented quality tradeoff: formants move with the pitch.

### Local HTTP server

```sh
cargo run --release -- serve --model si_LK-dilu-medium.onnx --config si_LK-dilu-medium.onnx.json
```

The server binds to `127.0.0.1:59125` unless you pass `--bind`. It loads the voice once.

```sh
curl -s http://127.0.0.1:59125/health
curl -s -X POST http://127.0.0.1:59125/speak \
  -H 'Content-Type: application/json' \
  -d '{"text":"ආයුබෝවන්","speed":1.0}' \
  --output hello.wav
```

Invalid JSON returns 400. `POST /speak` also accepts `expressiveness`, `singlish`, `spellUnknown`, `lexicon`, `phonemes`, and `subtitles`. `POST /phonemes` returns the phoneme lines without synthesizing audio.

### Batch synthesis

```sh
cargo run --release -- batch --model si_LK-dilu-medium.onnx --config si_LK-dilu-medium.onnx.json --in texts --out wavs --srt
```

The voice is loaded once. Every `.txt` file in `--in` becomes a `.wav` in `--out`.

### Audiobook chapters

```sh
cargo run --release -- audiobook --model si_LK-dilu-medium.onnx --config si_LK-dilu-medium.onnx.json --in book.txt --out chapters
```

The text is split at Markdown headings or a line that is only `---`. The command writes `chapter-01.wav` and `chapters.json`.

### From JavaScript

Use the typed helper in `js/`, or import a WebAssembly build directly:

```js
import { createEngine } from "./js/index.js";

const tts = await createEngine({ model: modelBytes, config: configText, wasmBase: "./web" });
tts.addWord("Colombo", "කොළඹ");          // teach a word
tts.volume = 1;
tts.pitch = 1;
const samples = tts.synthesize("ආයුබෝවන්"); // Float32Array at tts.sampleRate
```

`web/worker.js` shows how to pick the fastest build the browser supports and how to speak sentence by sentence. The worker client `synthesize` method waits for that stream and returns the full audio. See [js/README.md](js/README.md).

React apps can use `useKdspeak` and `SpeakButton` from `js/react.js`. Pass the voice URLs; the hook does not hard-code a download.

### WordPress

See [wordpress/README.md](wordpress/README.md). After `./wordpress/sync.sh`, the plugin adds a Speak button that reads the post in the visitor's browser. Host the MIT voice files on the site. Post text is not uploaded.

A small SSML subset is accepted when the text starts with `<speak>`: `<break time="400ms"/>`, `<say-as interpret-as="characters|spell-out|cardinal|ordinal|telephone|date|time">`, `<sub alias="...">`, `<emphasis>`, and `<prosody rate="slow|fast|1.2|80%">`. Plain text is unchanged, except that `*word*` marks emphasis.

### From Rust

```rust
use kdspeak::engine::Tts;

let mut tts = Tts::new(std::fs::read("voice.onnx")?, std::fs::read_to_string("voice.onnx.json")?)?;
tts.volume = 1.0;
tts.pitch = 1.0;
let audio: Vec<f32> = tts.synthesize("ආයුබෝවන්")?;
```

### From C

See [include/kdspeak.h](include/kdspeak.h) and [examples/c/speak.c](examples/c/speak.c). `kdspeak_new` returns a handle that you free with `kdspeak_free`. `kdspeak_synthesize` writes a WAV buffer that you free with `kdspeak_free_bytes`.

```sh
cargo build --release
cc -I include examples/c/speak.c -L target/release -lkdspeak -o speak
LD_LIBRARY_PATH=target/release ./speak si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json "ආයුබෝවන්" hello.wav
```

### From Python

See [python/README.md](python/README.md). The bindings call the C ABI and do not use the network during synthesis.

### From Go

See [bindings/go/README.md](bindings/go/README.md).

### From C#

See [bindings/csharp/README.md](bindings/csharp/README.md).

### VS Code

See [vscode/README.md](vscode/README.md). The command **Speak with KDSpeak** uses a local binary or the local HTTP server.

### Obsidian

See [obsidian/README.md](obsidian/README.md). The plugin reads the current note with the WebAssembly engine and a voice file you choose.

### Browser extension

See [extension/README.md](extension/README.md). After you download the Dilu voice once, select Sinhala text and choose **Speak with KDSpeak**. The selected text stays on the device.

### Docker

The image builds the server and does not include a voice. Mount the model files at runtime:

```sh
docker build -t kdspeak .
docker run --rm -p 59125:59125 \
  -v "$PWD/si_LK-dilu-medium.onnx:/voice.onnx:ro" \
  -v "$PWD/si_LK-dilu-medium.onnx.json:/voice.onnx.json:ro" \
  --entrypoint kdspeak kdspeak serve --model /voice.onnx --config /voice.onnx.json --bind 0.0.0.0:59125
```

Keep the published port private. Synthesis stays inside the container.

### Documentation

Guides for each API are in [docs/](docs/index.html). The GitHub Pages site publishes them next to the demo, with the Rust API reference under `/docs/api/`.

## Building

KDSpeak needs Rust 1.94 or newer.

```sh
cargo test --release

# WebAssembly builds (writes web/relaxed, web/simd and web/basic)
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131
./build.sh
```

The worker checks which WebAssembly features the browser supports and loads `relaxed`, `simd` or `basic`.

Each WebAssembly build must stay at or under 5,000,000 bytes. CI prints the three sizes and fails if a build grows past that budget. Current sizes are about 3.83 MB (`relaxed` 3,825,605 bytes, `simd` 3,825,834 bytes, `basic` 3,832,125 bytes). After a source change, rebuild with `./build.sh` and commit the new files.

Time native synthesis when the voice files are in the current directory:

```sh
cargo run --release --example bench -- si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json
```

The example skips cleanly when those files are missing. Pass `--json` to print the model, sample rate, audio seconds, wall seconds, and real-time factor. The demo also publishes a browser dashboard at [bench.html](https://kdjayakody.github.io/kdspeak/bench.html). Timings stay on the device.

Check the pronunciation evaluation set without a voice model:

```sh
cargo run --release --example eval
```

The cases live in [eval/cases.json](eval/cases.json).

## Voices

| Voice | License | Demo |
|---|---|---|
| [Dilu](https://huggingface.co/chaturadilan/dilu-tts) (`si_LK-dilu-medium`) | MIT | Default download |
| [chan4lk Sinhala medium](https://huggingface.co/chan4lk/piper-tts-sinhala) | MIT | Listed in the picker |
| [UNICEF Ashoka](https://huggingface.co/unicef/piper-si_LK-ashoka-medium) | MIT | Listed in the picker |
| tiny-voca ONNX | Depends on the voice | The runner supports a Sinhala tiny-voca voice. The published tiny-voca voice is English only and is refused. |

A tiny-voca voice's JSON needs `sample_rate` and `symbols`, as written by `tiny_voca.export`. You can still load any local Piper `.onnx` and `.json` pair from the demo.

The voice models are not part of this repository. They are downloaded from Hugging Face, and their licenses belong to their authors. If you run KDSpeak in production, consider hosting your own copy of the voice files.

## Privacy and fair use

- KDSpeak does not send your text anywhere. Synthesis runs in your browser or on your computer.
- The web demo downloads the chosen voice model, and nothing else.
- Please do not use synthesized speech to impersonate real people or to mislead listeners. Follow the license of any voice you use.

## Project layout

- `src/normalize.rs`: numbers, rupees, percent, units, abbreviations, acronyms, named-month dates, era years, sentence splitting, and the word list for English words
- `eval/cases.json`: pronunciation, spoken-word, and pause checks
- `src/ssml.rs`: a small SSML subset for pauses, spelling, substitutions, and emphasis
- `src/subtitles.rs`: SRT and WebVTT sentence timings
- `src/g2p.rs`: Sinhala letters to phonemes
- `src/engine.rs`: runs the voice with RTen
- `src/lib.rs`: the public crate docs and the WebAssembly bindings
- `src/bin/kdspeak.rs`: the command-line synthesizer
- `src/serve.rs`: the local HTTP server
- `src/ffi.rs`: the C ABI
- `include/kdspeak.h`: the C header
- `src/tamil.rs`: Tamil letters to Sinhala letters
- `python/`: ctypes bindings
- `bindings/go/`: Go bindings around the C ABI
- `bindings/csharp/`: C# bindings around the C ABI
- `extension/`: the Manifest V3 browser extension
- `vscode/`: VS Code command that speaks the selection
- `obsidian/`: Obsidian plugin that reads the current note
- `web/`: the demo page, sample sentences, the worker, and the WebAssembly builds
- `js/`: typed JavaScript helpers for embedding the engine, including the React hook
- `wordpress/`: WordPress plugin that reads page text in the browser
- `examples/`: `say` writes a WAV file, `compare` checks phonemes against expected output, `bench` times synthesis

## Contributing

Contributions are welcome, from fixing a mispronounced word to adding tests or improving the demo. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [open issues](https://github.com/kdjayakody/kdspeak/issues).

## Support the project

If you find KDSpeak useful, consider [sponsoring it on GitHub](https://github.com/sponsors/kdjayakody). Your sponsorship helps keep the project free, offline and maintained.

## Roadmap

Open the [issue tracker](https://github.com/kdjayakody/kdspeak/issues) for remaining work, including more voices and the good-first pronunciation tasks.

## License

KDSpeak is released under the [MIT License](LICENSE). Copyright (c) 2026 KD Jayakody.
