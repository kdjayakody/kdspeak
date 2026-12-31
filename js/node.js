import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { pickBuild } from "./index.js";

function defaultWasmBase() {
  const here = dirname(fileURLToPath(import.meta.url));
  const packaged = join(here, "wasm");
  if (existsSync(join(packaged, "basic", "kdspeak_bg.wasm"))) return packaged;
  return join(here, "..", "web");
}

function wavBytes(sampleRate, samples) {
  const view = new DataView(new ArrayBuffer(44 + samples.length * 2));
  const tag = (at, text) => {
    for (let i = 0; i < text.length; i++) view.setUint8(at + i, text.charCodeAt(i));
  };
  tag(0, "RIFF");
  view.setUint32(4, 36 + samples.length * 2, true);
  tag(8, "WAVEfmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true);
  view.setUint16(22, 1, true);
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  tag(36, "data");
  view.setUint32(40, samples.length * 2, true);
  for (let i = 0; i < samples.length; i++) {
    const clipped = Math.max(-1, Math.min(1, samples[i]));
    view.setInt16(44 + i * 2, clipped * 32767, true);
  }
  return new Uint8Array(view.buffer);
}

export async function createNodeEngine({ modelPath, configPath, wasmBase } = {}) {
  if (!modelPath || !configPath) {
    throw new Error("modelPath and configPath are required");
  }
  const build = pickBuild();
  const root = wasmBase ?? defaultWasmBase();
  const wasm = await import(pathToFileURL(join(root, build, "kdspeak.js")).href);
  const wasmFile = await readFile(join(root, build, "kdspeak_bg.wasm"));
  await wasm.default({ module_or_path: wasmFile });
  const model = new Uint8Array(await readFile(modelPath));
  const config = await readFile(configPath, "utf8");
  const engine = new wasm.KDSpeak(model, config);
  engine.synthesizeWav = (text) => wavBytes(engine.sampleRate, engine.synthesize(text));
  return engine;
}

export { wavBytes };
