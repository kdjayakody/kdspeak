const { Notice, Plugin, PluginSettingTab, Setting } = require("obsidian");
const fs = require("node:fs");
const path = require("node:path");
const { pathToFileURL } = require("node:url");

const DEFAULTS = {
  modelPath: "",
  configPath: "",
};

function markdownToText(source) {
  return source
    .replace(/^---[\s\S]*?---\s*/, "")
    .replace(/^#{1,6}\s+/gm, "")
    .replace(/!\[[^\]]*\]\([^)]+\)/g, "")
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
    .replace(/[*_`>#-]+/g, " ")
    .replace(/\n{3,}/g, "\n\n")
    .trim();
}

function pickBuild() {
  const valid = (bytes) =>
    WebAssembly.validate(
      new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, ...bytes]),
    );
  if (valid([10, 15, 1, 13, 0, 65, 1, 253, 15, 65, 2, 253, 15, 253, 128, 2, 11])) return "relaxed";
  if (valid([10, 10, 1, 8, 0, 65, 0, 253, 15, 253, 98, 11])) return "simd";
  return "basic";
}

module.exports = class KdspeakPlugin extends Plugin {
  async onload() {
    this.settings = Object.assign({}, DEFAULTS, await this.loadData());
    this.engine = null;
    this.audio = null;
    this.addCommand({
      id: "speak-note",
      name: "Speak current note",
      callback: () => this.speakCurrent(),
    });
    this.addCommand({
      id: "speak-selection",
      name: "Speak selection",
      editorCallback: (editor) => this.speakText(editor.getSelection() || editor.getValue()),
    });
    this.addSettingTab(new KdspeakSettingTab(this.app, this));
  }

  onunload() {
    this.stop();
    this.engine?.free?.();
  }

  async saveSettings() {
    await this.saveData(this.settings);
    this.engine = null;
  }

  stop() {
    if (this.audio) {
      this.audio.pause();
      this.audio = null;
    }
  }

  pluginDir() {
    const base = this.app.vault.adapter.basePath || this.app.vault.adapter.getBasePath?.();
    return path.join(base, this.manifest.dir);
  }

  async speakCurrent() {
    const file = this.app.workspace.getActiveFile();
    if (!file) {
      new Notice("Open a note to speak.");
      return;
    }
    await this.speakText(await this.app.vault.read(file));
  }

  async loadEngine() {
    if (this.engine) return this.engine;
    const modelPath = this.settings.modelPath;
    const configPath = this.settings.configPath;
    if (!modelPath || !configPath) {
      throw new Error("Choose the voice .onnx and .onnx.json files in the KDSpeak settings.");
    }
    if (!fs.existsSync(modelPath) || !fs.existsSync(configPath)) {
      throw new Error("The selected KDSpeak voice files were not found.");
    }
    const build = pickBuild();
    const dir = this.pluginDir();
    const wasm = await import(pathToFileURL(path.join(dir, "wasm", build, "kdspeak.js")).href);
    const wasmBytes = fs.readFileSync(path.join(dir, "wasm", build, "kdspeak_bg.wasm"));
    await wasm.default({ module_or_path: wasmBytes });
    this.engine = new wasm.KDSpeak(
      new Uint8Array(fs.readFileSync(modelPath)),
      fs.readFileSync(configPath, "utf8"),
    );
    return this.engine;
  }

  wavBytes(sampleRate, samples) {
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
    return view.buffer;
  }

  async speakText(raw) {
    try {
      const text = markdownToText(raw || "");
      if (!text) {
        new Notice("There is no text to speak.");
        return;
      }
      const engine = await this.loadEngine();
      const samples = engine.synthesize(text);
      this.stop();
      const blob = new Blob([this.wavBytes(engine.sampleRate, samples)], { type: "audio/wav" });
      this.audio = new Audio(URL.createObjectURL(blob));
      await this.audio.play();
    } catch (error) {
      new Notice(String(error.message || error));
    }
  }
};

class KdspeakSettingTab extends PluginSettingTab {
  constructor(app, plugin) {
    super(app, plugin);
    this.plugin = plugin;
  }

  display() {
    const { containerEl } = this;
    containerEl.empty();
    containerEl.createEl("h2", { text: "KDSpeak" });
    new Setting(containerEl)
      .setName("Voice model")
      .setDesc("Absolute path to the local .onnx file.")
      .addText((text) =>
        text.setValue(this.plugin.settings.modelPath).onChange(async (value) => {
          this.plugin.settings.modelPath = value.trim();
          await this.plugin.saveSettings();
        }),
      );
    new Setting(containerEl)
      .setName("Voice config")
      .setDesc("Absolute path to the matching .onnx.json file.")
      .addText((text) =>
        text.setValue(this.plugin.settings.configPath).onChange(async (value) => {
          this.plugin.settings.configPath = value.trim();
          await this.plugin.saveSettings();
        }),
      );
  }
}
