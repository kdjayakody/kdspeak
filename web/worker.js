// Runs the voice off the main thread, so the page never freezes.
import { assertChecksum } from "./voice-checksums.js";

const valid = (b) => WebAssembly.validate(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, ...b]));
const simdBuild = valid([10, 15, 1, 13, 0, 65, 1, 253, 15, 65, 2, 253, 15, 253, 128, 2, 11]) ? "relaxed"
  : valid([10, 10, 1, 8, 0, 65, 0, 253, 15, 253, 98, 11]) ? "simd" : "basic";

async function pickBuild() {
  // GitHub Pages cannot set COOP/COEP, so SharedArrayBuffer is usually missing.
  // Use the threaded build only when the page is isolated and that build loads.
  if (self.crossOriginIsolated && typeof SharedArrayBuffer === "function") {
    try {
      const probe = await fetch("./threads/kdspeak.js", { method: "GET" });
      if (probe.ok) {
        const threaded = await import("./threads/kdspeak.js");
        await threaded.default();
        if (typeof threaded.initThreadPool === "function") {
          const threads = Math.max(1, Math.min(4, navigator.hardwareConcurrency || 2));
          await threaded.initThreadPool(threads);
        }
        return { build: "threads", wasm: threaded };
      }
    } catch {
      // Fall through to the single-thread builds.
    }
  }
  const wasm = await import(`./${simdBuild}/kdspeak.js`);
  await wasm.default();
  return { build: simdBuild, wasm };
}

let tts, current = 0;

async function download(url) {
  const cache = await caches.open("kdspeak-voices").catch(() => null);
  const hit = await cache?.match(url);
  if (hit) {
    const bytes = new Uint8Array(await hit.arrayBuffer());
    await assertChecksum(url, bytes);
    return bytes;
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Download failed (${response.status}): ${url}`);
  const total = Number(response.headers.get("content-length")) || 0, parts = [];
  let got = 0;
  for (const reader = response.body.getReader(); ;) {
    const { done, value } = await reader.read();
    if (done) break;
    parts.push(value);
    postMessage({ type: "progress", got: got += value.length, total });
  }
  const blob = new Blob(parts);
  const bytes = new Uint8Array(await blob.arrayBuffer());
  await assertChecksum(url, bytes);
  await cache?.put(url, new Response(blob)).catch(() => {});
  return bytes;
}

const handle = {
  async load({ model, config }) {
    const bytes = typeof model === "string"
      ? await download(model)
      : model instanceof ArrayBuffer
        ? new Uint8Array(model)
        : ArrayBuffer.isView(model)
          ? new Uint8Array(model.buffer, model.byteOffset, model.byteLength)
          : new Uint8Array(await model.arrayBuffer());
    const text = typeof config === "string" && !config.trimStart().startsWith("{")
      ? new TextDecoder().decode(await download(config))
      : typeof config === "string"
        ? config
        : await config.text();
    const picked = await pickBuild();
    const next = new picked.wasm.KDSpeak(bytes, text);
    tts?.free();
    tts = next;
    postMessage({ type: "ready", build: picked.build, sampleRate: tts.sampleRate });
  },
  async speak({ id, text, fromSentence, speed, expressiveness, volume, pitch, singlish, spellUnknown }) {
    current = id;
    tts.speed = speed;
    tts.expressiveness = expressiveness;
    tts.volume = volume ?? 1;
    tts.pitch = pitch ?? 1;
    tts.singlish = !!singlish;
    tts.spellUnknown = !!spellUnknown;
    const count = tts.sentenceCount(text);
    const sentences = Array.from({ length: count }, (_, i) => tts.sentenceText(text, i));
    postMessage({ type: "plan", id, count, sentences, phonemes: tts.phonemes(text), skipped: tts.skippedWords(text) });
    const start = Math.max(0, Math.min(count, Number(fromSentence) || 0));
    for (let i = start; i < count; i++) {
      await new Promise((r) => setTimeout(r)); // let a newer request or a stop in
      if (current !== id) return;
      const start = performance.now(), audio = tts.speakSentence(text, i);
      const durationMs = Math.round((audio.length / tts.sampleRate) * 1000);
      let words = [];
      try { words = JSON.parse(tts.wordTimings(text, i, durationMs)); } catch { words = []; }
      postMessage({ type: "audio", id, index: i, audio, pause: tts.sentencePause(text, i), ms: performance.now() - start, words }, [audio.buffer]);
    }
    postMessage({ type: "done", id });
  },
  addWord({ word, sinhala }) {
    if (!tts) throw new Error("voice is not loaded");
    tts.addWord(word, sinhala);
  },
  removeWord({ word }) {
    if (!tts) throw new Error("voice is not loaded");
    tts.removeWord(word);
  },
  loadLexicon({ json }) {
    if (!tts) throw new Error("voice is not loaded");
    tts.loadLexicon(json);
  },
  setSinglish({ on }) {
    if (!tts) throw new Error("voice is not loaded");
    tts.singlish = !!on;
  },
  setSpellUnknown({ on }) {
    if (!tts) throw new Error("voice is not loaded");
    tts.spellUnknown = !!on;
  },
  addPhonemes({ word, ipa }) {
    if (!tts) throw new Error("voice is not loaded");
    tts.addPhonemes(word, ipa);
  },
  stop() { current = 0; },
};

onmessage = ({ data }) =>
  Promise.resolve(handle[data.type](data)).catch((e) => postMessage({ type: "error", id: data.id, message: String(e?.message ?? e) }));
