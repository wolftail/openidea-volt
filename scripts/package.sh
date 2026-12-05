#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' plugin.toml | head -1)"
NAME="voltlang.volt-${VERSION}.oiplugin"

if command -v openidea-plugin >/dev/null 2>&1; then
    openidea-plugin build
    openidea-plugin pack --out "$NAME"
else
    test -f dist/plugin.wasm || ./scripts/build.sh
    rm -f "$NAME"
    zip -q -r "$NAME" \
        plugin.toml dist/plugin.wasm languages snippets icons icon.svg \
        README.md README.zh-CN.md LICENSE NOTICE third-party docs
fi

echo "Created $NAME"
