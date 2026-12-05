#!/usr/bin/env bash
# Install the working copy as a linked development plugin inside OpenIDEA's
# own data directory. Linking the workspace directly can fail on macOS when
# OpenIDEA has no access to ~/Documents ("Operation not permitted").
set -euo pipefail
cd "$(dirname "$0")/.."

PLUGINS="${OPENIDEA_PLUGINS_DIR:-$HOME/Library/Application Support/ai.l0ng.openidea/plugins}"
DEST="$PLUGINS/dev/voltlang.volt"

mkdir -p "$DEST"
# Do not delete DEST first: OpenIDEA may have files from it open.
rsync -a --exclude target --exclude .git --exclude '*.oiplugin' --exclude .gh --exclude .tools ./ "$DEST/"

python3 - "$PLUGINS" "$DEST" <<'PY'
import json, pathlib, sys
plugins = pathlib.Path(sys.argv[1])
dest = pathlib.Path(sys.argv[2])
links = plugins / "links.json"
data = {"paths": []}
if links.exists():
    try:
        data = json.loads(links.read_text())
    except Exception:
        pass
paths = [p for p in data.get("paths", []) if p != str(dest)]
paths.append(str(dest))
data["paths"] = paths
links.write_text(json.dumps(data, indent=2) + "\n")
print(f"linked: {dest}")
PY

echo "Restart OpenIDEA (or reload the plugin from Settings › Plugins) to pick up the build."
