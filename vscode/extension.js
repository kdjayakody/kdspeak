const vscode = require("vscode");
const { spawn } = require("node:child_process");
const { existsSync, mkdtempSync, readFileSync, rmSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { join } = require("node:path");

function playWav(file) {
  const platform = process.platform;
  if (platform === "darwin") return spawn("afplay", [file], { stdio: "ignore" });
  if (platform === "win32") {
    return spawn("powershell", ["-NoProfile", "-Command", `(New-Object Media.SoundPlayer '${file.replaceAll("'", "''")}').PlaySync()`], {
      stdio: "ignore",
    });
  }
  return spawn("aplay", [file], { stdio: "ignore" });
}

function runBinary(binary, model, config, text, out) {
  return new Promise((resolve, reject) => {
    const child = spawn(binary, [model, config, text, out], { stdio: ["ignore", "ignore", "pipe"] });
    let err = "";
    child.stderr.on("data", (chunk) => {
      err += chunk;
    });
    child.on("error", reject);
    child.on("close", (code) => {
      if (code === 0) resolve();
      else reject(new Error(err.trim() || `kdspeak exited with ${code}`));
    });
  });
}

async function speakWithServer(serverUrl, text, out) {
  const response = await fetch(new URL("/speak", serverUrl), {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ text }),
  });
  if (!response.ok) {
    throw new Error(`Local server returned ${response.status}`);
  }
  const bytes = Buffer.from(await response.arrayBuffer());
  require("node:fs").writeFileSync(out, bytes);
}

async function speakSelection() {
  const editor = vscode.window.activeTextEditor;
  const text = editor?.document.getText(editor.selection).trim();
  if (!text) {
    vscode.window.showErrorMessage("Select Sinhala text to speak.");
    return;
  }
  const config = vscode.workspace.getConfiguration("kdspeak");
  const model = config.get("modelPath") || "";
  const voice = config.get("configPath") || "";
  const serverUrl = (config.get("serverUrl") || "").trim();
  const binary = config.get("binaryPath") || "kdspeak";
  if (!serverUrl) {
    if (!model || !voice) {
      vscode.window.showErrorMessage("Set kdspeak.modelPath and kdspeak.configPath to the local voice files.");
      return;
    }
    if (!existsSync(model) || !existsSync(voice)) {
      vscode.window.showErrorMessage("The configured KDSpeak voice files were not found.");
      return;
    }
  }
  const dir = mkdtempSync(join(tmpdir(), "kdspeak-"));
  const out = join(dir, "speak.wav");
  try {
    if (serverUrl) await speakWithServer(serverUrl, text, out);
    else await runBinary(binary, model, voice, text, out);
    if (!existsSync(out) || readFileSync(out).length < 44) {
      throw new Error("KDSpeak did not write a WAV file.");
    }
    playWav(out);
  } catch (error) {
    vscode.window.showErrorMessage(String(error.message || error));
  } finally {
    setTimeout(() => rmSync(dir, { recursive: true, force: true }), 60_000);
  }
}

function activate(context) {
  context.subscriptions.push(vscode.commands.registerCommand("kdspeak.speakSelection", speakSelection));
}

function deactivate() {}

module.exports = { activate, deactivate };
