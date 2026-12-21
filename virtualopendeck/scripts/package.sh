#!/usr/bin/env bash
# Baut dist/dev.virtualopendeck-<version>.zip (Wurzel = dev.virtualopendeck.sdPlugin/)
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(node -p "require('./dev.virtualopendeck.sdPlugin/manifest.json').Version")
mkdir -p dist
out="dist/dev.virtualopendeck-${version}.zip"
rm -f "$out"
zip -qr "$out" dev.virtualopendeck.sdPlugin -x '*/devices.json' -x '*/settings.json' -x '*/.DS_Store'
echo "$out"
