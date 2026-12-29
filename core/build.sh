#!/bin/sh
# Reproducible build of paegr_core.wasm (pinned toolchain in rust-toolchain.toml).
# Usage: core/build.sh  → writes ./paegr_core.wasm at the repo root. No wasm-bindgen, no bundler.
set -eu
cd "$(dirname "$0")"
T="${CARGO_TARGET_DIR:-target}"
RUSTFLAGS="--remap-path-prefix=$PWD=paegr-core --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo" \
  cargo build --release --target wasm32-unknown-unknown --locked
cp "$T/wasm32-unknown-unknown/release/paegr_core.wasm" ../paegr_core.wasm
sha256sum ../paegr_core.wasm 2>/dev/null || shasum -a 256 ../paegr_core.wasm
