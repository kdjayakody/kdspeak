import { createElement, useCallback, useEffect, useRef, useState } from "react";
import { createWorkerClient } from "./index.js";

function samplesToWav(samples, sampleRate) {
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
  let at = 44;
  for (const value of samples) {
    view.setInt16(at, Math.max(-1, Math.min(1, value)) * 32767, true);
    at += 2;
  }
  return view.buffer;
}

async function readModel(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Could not load the voice (${response.status}): ${url}`);
  return response.arrayBuffer();
}

async function readConfig(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Could not load the voice config (${response.status}): ${url}`);
  return response.text();
}

export function useKdspeak({ modelUrl, configUrl, workerUrl = "../web/worker.js" } = {}) {
  const [ready, setReady] = useState(false);
  const [error, setError] = useState(null);
  const clientRef = useRef(null);
  const audioRef = useRef(null);
  const objectUrlRef = useRef("");

  const stopPlayback = useCallback(() => {
    const audio = audioRef.current;
    if (audio) {
      audio.pause();
      audio.removeAttribute("src");
      audio.load();
    }
    if (objectUrlRef.current) {
      URL.revokeObjectURL(objectUrlRef.current);
      objectUrlRef.current = "";
    }
  }, []);

  useEffect(() => {
    if (!modelUrl || !configUrl) {
      setReady(false);
      setError("modelUrl and configUrl are required");
      return undefined;
    }
    let cancelled = false;
    const client = createWorkerClient(workerUrl);
    clientRef.current = client;
    setReady(false);
    setError(null);
    client.onMessage((message) => {
      if (cancelled) return;
      if (message?.type === "ready") setReady(true);
      if (message?.type === "error") setError(message.message || "synthesis failed");
    });
    Promise.all([readModel(modelUrl), readConfig(configUrl)])
      .then(([model, config]) => {
        if (!cancelled) client.load(model, config);
      })
      .catch((err) => {
        if (!cancelled) setError(String(err?.message ?? err));
      });
    return () => {
      cancelled = true;
      stopPlayback();
      client.stop();
      client.terminate();
      clientRef.current = null;
    };
  }, [modelUrl, configUrl, workerUrl, stopPlayback]);

  const stop = useCallback(() => {
    clientRef.current?.stop();
    stopPlayback();
  }, [stopPlayback]);

  const speak = useCallback(
    async (text, options = {}) => {
      const client = clientRef.current;
      if (!client) throw new Error("voice is not loaded");
      stop();
      setError(null);
      try {
        const samples = await client.synthesize(text, options);
        const blob = new Blob([samplesToWav(samples, client.sampleRate)], { type: "audio/wav" });
        const url = URL.createObjectURL(blob);
        objectUrlRef.current = url;
        const audio = audioRef.current ?? new Audio();
        audioRef.current = audio;
        audio.src = url;
        await audio.play();
        return samples;
      } catch (err) {
        const message = String(err?.message ?? err);
        setError(message);
        throw err;
      }
    },
    [stop],
  );

  return { ready, speak, stop, error };
}

export function SpeakButton({ kdspeak, text, children = "Speak", ...props }) {
  const disabled = props.disabled || !kdspeak?.ready;
  return createElement(
    "button",
    {
      type: "button",
      ...props,
      disabled,
      onClick: (event) => {
        props.onClick?.(event);
        if (!event.defaultPrevented) kdspeak.speak(text);
      },
    },
    children,
  );
}
