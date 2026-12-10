#!/usr/bin/env bash
set -euo pipefail

version=0.15.0
checksum=c09f971ecaed9a2efc80fdcea7a00ef6b53c7fadc8c57d1f61b53a6aa66b668a
release="wasm-pack-v${version}-x86_64-unknown-linux-musl"
directory="${1:?usage: install-wasm-pack.sh <directory>}"

mkdir -p "$directory"
archive="$(mktemp)"
trap 'rm -f "$archive"' EXIT
curl --fail --silent --show-error --location --output "$archive" \
  "https://github.com/rustwasm/wasm-pack/releases/download/v${version}/${release}.tar.gz"
echo "${checksum}  ${archive}" | sha256sum --check --quiet
tar -xzf "$archive" --strip-components=1 -C "$directory" "${release}/wasm-pack"
