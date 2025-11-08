#!/usr/bin/env bash

cd "$(dirname "$0")/../rust"

cargo +nightly build --features nothreads -Zbuild-std --target wasm32-unknown-emscripten --release
