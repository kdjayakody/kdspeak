#!/bin/sh
# Needs: rustup target add wasm32-unknown-unknown
#        cargo install wasm-bindgen-cli --version 0.2.131
# Rebuilds are meant to be compared with the committed files in web/.
# Use Rust 1.94.0 and wasm-bindgen 0.2.131 so the output stays stable.
set -e
cd "$(dirname "$0")"
export CARGO_INCREMENTAL=0
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-0}"
ROOT="$(pwd)"
build() { # name, target features
  RUSTFLAGS="-C target-feature=$2 --remap-path-prefix ${ROOT}=/kdspeak --remap-path-prefix ${CARGO_HOME:-$HOME/.cargo}=/cargo" \
    cargo build --release --locked --lib --target wasm32-unknown-unknown --target-dir "target/$1"
  wasm-bindgen --target web --no-typescript --out-dir "web/$1" "target/$1/wasm32-unknown-unknown/release/kdspeak.wasm"
}
build relaxed +simd128,+relaxed-simd
build simd +simd128
build basic -simd128
ls -l web/*/*.wasm
sh js/sync-wasm.sh
