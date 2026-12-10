#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
archive=go-game-engine.tgz
installed=package-tests/node_modules/@pstephenwille/go-game-engine

pnpm pack --out "$archive"
rm -rf "$installed"
mkdir -p "$installed"
tar -xzf "$archive" --strip-components=1 -C "$installed"
