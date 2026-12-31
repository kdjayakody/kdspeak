# KDSpeak C# bindings

These bindings P/Invoke the KDSpeak C ABI. `Speak` returns WAV bytes. Dispose the engine after use. Synthesis stays on this machine.

```sh
cargo build --release
dotnet build bindings/csharp/Example/Example.csproj
```

Place the native library where the runtime can find it:

- Windows: `kdspeak.dll` next to the executable, or on `PATH`
- Linux: `libkdspeak.so` on `LD_LIBRARY_PATH`, for example `target/release`
- macOS: `libkdspeak.dylib` on `DYLD_LIBRARY_PATH`

```sh
LD_LIBRARY_PATH=target/release dotnet run --project bindings/csharp/Example -- \
  si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json "ආයුබෝවන්" hello.wav
```

The example skips cleanly when the voice files are missing. This package is not published to NuGet.
