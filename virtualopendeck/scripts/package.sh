#!/usr/bin/env bash
# Baut dist/GhostDeck-v<version>.zip (Wurzel = io.github.captaincooklp.ghostdeck.sdPlugin/)
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(node -p "require('./io.github.captaincooklp.ghostdeck.sdPlugin/manifest.json').Version")
mkdir -p dist
out="dist/GhostDeck-v${version}.zip"
rm -f "$out"
zip -qr "$out" io.github.captaincooklp.ghostdeck.sdPlugin -x '*/devices.json' -x '*/settings.json' -x '*/*.imported' -x '*/.DS_Store'
echo "$out"
