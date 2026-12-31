# Contributing to KDSpeak

Thanks for your interest in KDSpeak. Bug reports, pronunciation fixes, tests, and documentation improvements are all welcome.

## Setup

KDSpeak needs Rust 1.94 or newer.

```sh
git clone https://github.com/kdjayakody/kdspeak.git
cd kdspeak
cargo test --release
```

To try the web demo locally:

```sh
cd web
python3 -m http.server 8000
```

Then open http://localhost:8000.

## Rebuilding the WebAssembly files

If you change anything under `src/`, rebuild the browser files before opening a pull request:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131
./build.sh
```

This writes `web/relaxed`, `web/simd` and `web/basic`, and copies those builds into `js/wasm` for the Node package. Please commit the rebuilt files so the live demo and the package stay in sync with the source. Each `.wasm` file must stay at or under 5,000,000 bytes; `python3 scripts/check_wasm_size.py` checks that budget.

The WASM GitHub Actions job rebuilds with Rust 1.94.0 and `wasm-bindgen` 0.2.131, then fails if the output differs from the committed files. `build.sh` sets `CARGO_INCREMENTAL=0`, `SOURCE_DATE_EPOCH=0`, and remaps source paths so a rebuild on the same toolchain can be compared byte for byte. If a local rebuild differs, check `rustc --version` and `wasm-bindgen --version` before changing the committed files.

## Property tests and fuzzing

`cargo test --release` includes deterministic property tests in `tests/props.rs`. They feed random mixed text and SSML fragments into the normalizer and check that it returns.

The optional fuzz target lives in `fuzz/`. It needs a nightly toolchain and `cargo fuzz`:

```sh
cargo install cargo-fuzz
cargo +nightly fuzz run normalize
```

## Checking pronunciation

`eval/cases.json` is the fixed pronunciation and pause set. Run `cargo run --release --example eval` to check it without a voice model.

`examples/compare.rs` reads a JSON list of `[text, expected phonemes]` pairs on stdin and prints any mismatches:

```sh
echo '[["ආයුබෝවන්", "ˈaːjubˌoːwən"]]' | cargo run --release --example compare
```

## Pull requests

1. Look through the [open issues](https://github.com/kdjayakody/kdspeak/issues), especially those labeled `good first issue`, or open a new issue to discuss a larger change.
2. Keep each pull request focused on one change.
3. Add or update tests in `tests/` when you change the normalizer or the phoneme rules.
4. Run `cargo fmt --all -- --check`, `cargo clippy --release --all-targets -- -D warnings` and `cargo test --release` and make sure they pass. If you change the browser engine, also run `node js/check.mjs` and `python3 scripts/check_wasm_size.py`. CI runs the test job on Linux, Windows, and macOS.
5. Describe what changed and why in plain language.

## Good first issues

These open issues are suitable for a first contribution. Read the complete issue
before starting and check the issue status again before opening a pull request.
An issue is available when nobody has announced work on it in the issue thread.
Do not describe an issue as claimed until you have opened a pull request.

- [#61 Read Roman numerals and numbered list markers](https://github.com/kdjayakody/kdspeak/issues/61)
- [#62 Add CLI flags for phoneme-only and JSON output](https://github.com/kdjayakody/kdspeak/issues/62)
- [#63 Verify downloaded voice files with SHA-256 checksums](https://github.com/kdjayakody/kdspeak/issues/63)
- [#64 Expand the built-in English word list for everyday mixed text](https://github.com/kdjayakody/kdspeak/issues/64)

When choosing an issue, explain your planned change in the pull request and
include the checks you ran. For pronunciation changes, include the input text,
the expected phonemes, and the observed result.

## Reporting pronunciation problems

Open an issue with the exact input text, what you heard, and what you expected to hear. The phoneme output from the demo's Phonemes panel or from the `say` example helps a lot.
