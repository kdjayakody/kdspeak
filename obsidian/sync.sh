#!/bin/sh
# Copy the committed WebAssembly builds into the Obsidian plugin folder.
set -e
cd "$(dirname "$0")"
for build in relaxed simd basic; do
  mkdir -p "wasm/$build"
  cp "../web/$build/kdspeak.js" "../web/$build/kdspeak_bg.wasm" "wasm/$build/"
done
