(function () {
  const config = window.kdspeakWp || {};
  let worker;
  let ready = false;
  let loading = null;
  let audioContext;
  let sources = [];
  let playAt = 0;
  let currentId = 0;
  let sampleRate = 22050;

  const players = () => Array.from(document.querySelectorAll(".kdspeak-player"));

  const setStatus = (player, text, bad) => {
    const status = player.querySelector(".kdspeak-status");
    if (status) {
      status.textContent = text;
      status.classList.toggle("bad", !!bad);
    }
  };

  const stopPlayback = () => {
    currentId += 1;
    sources.forEach((source) => {
      try {
        source.stop();
      } catch (err) {
        /* already stopped */
      }
    });
    sources = [];
    if (worker) worker.postMessage({ type: "stop" });
    players().forEach((player) => {
      const stop = player.querySelector(".kdspeak-stop");
      if (stop) stop.hidden = true;
    });
  };

  const pageText = (button) => {
    const custom = (button.getAttribute("data-kdspeak-text") || "").trim();
    if (custom) return custom;
    const root =
      document.querySelector(".entry-content") ||
      document.querySelector("article") ||
      document.querySelector("main") ||
      document.body;
    const copy = root.cloneNode(true);
    copy.querySelectorAll(".kdspeak-player, .kdspeak-notice").forEach((node) => node.remove());
    return (copy.textContent || "").replace(/\s+/g, " ").trim();
  };

  const ensureWorker = () => {
    if (worker) return worker;
    if (!config.workerUrl) throw new Error("KDSpeak worker URL is missing");
    worker = new Worker(config.workerUrl, { type: "module" });
    worker.onmessage = ({ data: message }) => {
      if (message.type === "progress") {
        players().forEach((player) => setStatus(player, "Downloading the voice…"));
      }
      if (message.type === "ready") {
        ready = true;
        sampleRate = message.sampleRate || sampleRate;
        players().forEach((player) => setStatus(player, "Ready."));
      }
      if (message.id && message.id !== currentId) return;
      if (message.type === "audio") {
        if (!audioContext) return;
        const buffer = audioContext.createBuffer(1, message.audio.length, sampleRate);
        buffer.copyToChannel(message.audio, 0);
        const source = audioContext.createBufferSource();
        source.buffer = buffer;
        source.connect(audioContext.destination);
        playAt = Math.max(playAt, audioContext.currentTime + 0.05);
        source.start(playAt);
        playAt += buffer.duration + (message.pause ?? 220) / 1000;
        source.onended = () => {
          sources = sources.filter((item) => item !== source);
        };
        sources.push(source);
      }
      if (message.type === "done") {
        players().forEach((player) => setStatus(player, "Finished."));
      }
      if (message.type === "error") {
        players().forEach((player) => setStatus(player, message.message || "Could not speak.", true));
      }
    };
    worker.onerror = () => {
      players().forEach((player) => setStatus(player, "The KDSpeak worker failed to start.", true));
    };
    return worker;
  };

  const loadVoice = () => {
    if (ready) return Promise.resolve();
    if (loading) return loading;
    if (!config.modelUrl || !config.configUrl) {
      return Promise.reject(new Error("Set the KDSpeak voice URLs in Settings → KDSpeak."));
    }
    const modelUrl = new URL(config.modelUrl, window.location.href).href;
    const configUrl = new URL(config.configUrl, window.location.href).href;
    const instance = ensureWorker();
    loading = new Promise((resolve, reject) => {
      const onMessage = ({ data: message }) => {
        if (message.type === "ready") {
          instance.removeEventListener("message", onMessage);
          resolve();
        }
        if (message.type === "error") {
          instance.removeEventListener("message", onMessage);
          loading = null;
          reject(new Error(message.message || "Could not load the voice"));
        }
      };
      instance.addEventListener("message", onMessage);
      instance.postMessage({ type: "load", model: modelUrl, config: configUrl });
    });
    return loading;
  };

  document.addEventListener("click", async (event) => {
    const speak = event.target.closest(".kdspeak-speak");
    const stop = event.target.closest(".kdspeak-stop");
    if (stop) {
      stopPlayback();
      const player = stop.closest(".kdspeak-player");
      if (player) setStatus(player, "Stopped.");
      return;
    }
    if (!speak) return;
    const player = speak.closest(".kdspeak-player");
    if (!player) return;
    const text = pageText(speak);
    if (!text) {
      setStatus(player, "There is no text to read.", true);
      return;
    }
    try {
      setStatus(player, "Loading the voice…");
      await loadVoice();
      stopPlayback();
      audioContext = audioContext || new AudioContext();
      await audioContext.resume();
      playAt = 0;
      currentId += 1;
      const stopButton = player.querySelector(".kdspeak-stop");
      if (stopButton) stopButton.hidden = false;
      setStatus(player, "Speaking…");
      worker.postMessage({
        type: "speak",
        id: currentId,
        text,
        speed: 1,
        volume: 1,
        expressiveness: 0.5,
        pitch: 1,
      });
    } catch (err) {
      setStatus(player, String(err && err.message ? err.message : err), true);
    }
  });
})();
