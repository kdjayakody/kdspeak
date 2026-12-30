import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(fileURLToPath(import.meta.url));
const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
const types = readFileSync(join(root, "index.d.ts"), "utf8");
const source = readFileSync(join(root, "index.js"), "utf8");
const reactSource = readFileSync(join(root, "react.js"), "utf8");
const reactTypes = readFileSync(join(root, "react.d.ts"), "utf8");
const nodeSource = readFileSync(join(root, "node.js"), "utf8");
const nodeTypes = readFileSync(join(root, "node.d.ts"), "utf8");

const fail = (message) => {
  console.error(message);
  process.exit(1);
};

if (pkg.name !== "kdspeak") fail("package name must be kdspeak");
if (pkg.types !== "./index.d.ts") fail("package types must point at index.d.ts");
if (pkg.main !== "./index.js") fail("package main must point at index.js");
if (!types.includes("synthesize(text: string, options?: SpeakOptions): Promise<Float32Array>")) {
  fail("worker client types must declare synthesize");
}
if (!source.includes("synthesize(text, options = {})")) {
  fail("worker client must implement synthesize");
}
if (!source.includes("client.speak(text, options)")) {
  fail("synthesize must be built on the streaming speak method");
}
if (!types.includes("pitch: number")) {
  fail("engine types must declare pitch");
}
if (!types.includes("spellUnknown: boolean")) {
  fail("engine types must declare spellUnknown");
}
if (!types.includes('subtitles(text: string, format: "srt" | "vtt"): string')) {
  fail("engine types must declare subtitles");
}
if (!pkg.exports?.["./react"]?.import) fail("package must export ./react");
if (!reactSource.includes("export function useKdspeak")) fail("react.js must export useKdspeak");
if (!reactSource.includes("export function SpeakButton")) fail("react.js must export SpeakButton");
if (!reactSource.includes("client.terminate()")) fail("unmount must terminate the worker");
if (!reactTypes.includes("ready: boolean")) fail("react types must declare ready");
if (!reactTypes.includes("speak(text: string")) fail("react types must declare speak");
if (!reactTypes.includes("stop(): void")) fail("react types must declare stop");
if (!reactTypes.includes("error: string | null")) fail("react types must declare error");
if (!pkg.exports?.["./node"]?.import) fail("package must export ./node");
if (!nodeSource.includes("export async function createNodeEngine")) fail("node.js must export createNodeEngine");
if (!nodeSource.includes("synthesizeWav")) fail("node engine must write WAV bytes");
if (!nodeTypes.includes("createNodeEngine")) fail("node types must declare createNodeEngine");
if (!nodeTypes.includes("synthesizeWav(text: string): Uint8Array")) fail("node types must declare synthesizeWav");
if (!nodeSource.includes('join(here, "wasm")')) fail("node engine must load the packaged WebAssembly builds");
for (const build of ["relaxed", "simd", "basic"]) {
  if (!pkg.files?.includes(`wasm/${build}/kdspeak_bg.wasm`)) {
    fail(`package files must include wasm/${build}/kdspeak_bg.wasm`);
  }
}
console.log("js package checks passed");
