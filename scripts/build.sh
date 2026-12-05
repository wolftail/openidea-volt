#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

cargo test

if command -v openidea-plugin >/dev/null 2>&1; then
    openidea-plugin build
else
    echo "openidea-plugin not found; building with cargo directly."
    rustup target add wasm32-wasip2
    cargo build --release --target wasm32-wasip2
    mkdir -p dist
    cp target/wasm32-wasip2/release/openidea_plugin_volt.wasm dist/plugin.wasm
fi

echo "Built dist/plugin.wasm"
