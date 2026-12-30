#!/bin/sh
# Copy the committed WebAssembly builds and worker into the WordPress plugin.
set -e
cd "$(dirname "$0")"
mkdir -p kdspeak/assets
cp ../web/worker.js kdspeak/assets/worker.js
for build in relaxed simd basic; do
  mkdir -p "kdspeak/assets/$build"
  cp "../web/$build/kdspeak.js" "../web/$build/kdspeak_bg.wasm" "kdspeak/assets/$build/"
done
