# kdspeak JavaScript package

This folder is the typed browser entry for KDSpeak. It stays offline at runtime: you pass the voice bytes in, and synthesis runs in WebAssembly.

The WebAssembly builds live in `../web/relaxed`, `../web/simd` and `../web/basic`. Serve those files next to your page, or copy them into your app.

```js
import { createEngine } from "./index.js";

const model = new Uint8Array(await (await fetch("si_LK-dilu-medium.onnx")).arrayBuffer());
const config = await (await fetch("si_LK-dilu-medium.onnx.json")).text();
const tts = await createEngine({ model, config, wasmBase: "../web" });
tts.speed = 1;
tts.volume = 1;
tts.pitch = 1;
const samples = tts.synthesize("ආයුබෝවන්");
```

`createWorkerClient` talks to `web/worker.js` so synthesis does not block the page. The worker picks the fastest WebAssembly build the browser supports. `speak` streams sentence audio; `synthesize` waits for that stream and returns the full waveform.

Turn on romanised Sinhala with `tts.singlish = true` or `client.setSinglish(true)`. Leave it off to keep unknown English words skipped. `tts.spellUnknown = true` spells leftover Latin words with letter names. `tts.addPhonemes(word, ipa)` pins a pronunciation, and `tts.subtitles(text, "srt")` returns sentence timings.

## React

`react.js` exports a `useKdspeak` hook and a `SpeakButton`. Pass the voice URLs yourself. The hook fetches only those URLs, then synthesizes in the existing worker. Unmounting stops playback and terminates the worker.

```js
import { SpeakButton, useKdspeak } from "./react.js";

function Reader() {
  const kdspeak = useKdspeak({
    modelUrl: "/voices/si_LK-dilu-medium.onnx",
    configUrl: "/voices/si_LK-dilu-medium.onnx.json",
    workerUrl: "/web/worker.js",
  });
  return <SpeakButton kdspeak={kdspeak} text="ආයුබෝවන්" />;
}
```

The hook returns `ready`, `speak`, `stop`, and `error`. Serve `web/worker.js` next to the `relaxed`, `simd`, and `basic` builds. After the voice is cached, synthesis stays offline.

`react-example.html` speaks Sinhala from a local voice file. Serve the repository root, then open `/js/react-example.html`. That page loads React from esm.sh so it can run without a bundler. An app should bundle React itself.

## Node.js

```js
import { writeFile } from "node:fs/promises";
import { createNodeEngine } from "./node.js";

const tts = await createNodeEngine({
  modelPath: "si_LK-dilu-medium.onnx",
  configPath: "si_LK-dilu-medium.onnx.json",
});
await writeFile("hello.wav", tts.synthesizeWav("ආයුබෝවන්"));
tts.free();
```

The package includes the `relaxed`, `simd`, and `basic` WebAssembly builds in `wasm/`, so Node can synthesize offline without a separate `wasmBase`. Pass `wasmBase` only to override those files. The voice files stay on disk.
