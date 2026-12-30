const CACHE = "kdspeak-shell-v6";
const SHELL = [
  "./",
  "./index.html",
  "./samples.html",
  "./bench.html",
  "./worker.js",
  "./voice-checksums.js",
  "./reader.js",
  "./manifest.webmanifest",
  "./icon-192.png",
  "./icon-512.png",
  "./relaxed/kdspeak.js",
  "./relaxed/kdspeak_bg.wasm",
  "./simd/kdspeak.js",
  "./simd/kdspeak_bg.wasm",
  "./basic/kdspeak.js",
  "./basic/kdspeak_bg.wasm",
];

self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(SHELL)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys().then((keys) => Promise.all(keys.filter((key) => key !== CACHE && key !== "kdspeak-voices").map((key) => caches.delete(key)))).then(() => self.clients.claim()),
  );
});

self.addEventListener("fetch", (event) => {
  const url = new URL(event.request.url);
  if (event.request.method !== "GET" || url.origin !== self.location.origin) return;
  // Prefer the network so a new deploy is not stuck behind the cached shell.
  // Fall back to the cache when offline.
  event.respondWith(
    fetch(event.request).then((response) => {
      if (response.ok) {
        const copy = response.clone();
        caches.open(CACHE).then((cache) => cache.put(event.request, copy)).catch(() => {});
      }
      return response;
    }).catch(() => caches.match(event.request).then((hit) => hit || caches.match("./index.html"))),
  );
});
