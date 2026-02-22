#!/usr/bin/env bash

cd "$(dirname "$0")/../rust"

RUSTFLAGS="-C link-args=-pthread \
-C target-feature=+atomics \
-C link-args=-sSIDE_MODULE=2 \
-Zlink-native-libraries=no \
-Cllvm-args=-enable-emscripten-cxx-exceptions=0" cargo +nightly build --features=wasm -Zbuild-std --target wasm32-unknown-emscripten --release
