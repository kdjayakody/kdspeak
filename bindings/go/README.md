# KDSpeak Go bindings

These bindings call the KDSpeak C ABI through cgo. Synthesis stays on this machine.

```sh
cargo build --release
export CGO_LDFLAGS="-L$(pwd)/target/release"
export LD_LIBRARY_PATH="$(pwd)/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
# macOS: export DYLD_LIBRARY_PATH="$(pwd)/target/release"
go run ./bindings/go/example si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json "ආයුබෝවන්" hello.wav
```

On Windows, put `kdspeak.dll` next to the Go program or on `PATH`.

`New`, `Synthesize`, and `Close` are the public API. The example skips cleanly when the voice files are missing.
