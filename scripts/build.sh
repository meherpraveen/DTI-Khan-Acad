#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

mode=release
args=(--release)
if [[ ${1:-} == --debug ]]; then
  mode=debug
  args=()
fi

target=wasm32-unknown-unknown
version=$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/"/, "", $3); print $3; exit }' Cargo.lock)
if [[ $(wasm-bindgen --version 2>/dev/null || true) != "wasm-bindgen $version" ]]; then
  echo "Install the matching CLI with cargo install wasm-bindgen-cli --locked --version $version" >&2
  exit 1
fi
cargo build --locked --target "$target" "${args[@]}"
mkdir -p dist
cp -R static/. dist/
cp LICENSE dist/LICENSE.txt
wasm-bindgen "${CARGO_TARGET_DIR:-target}/$target/$mode/adult_learning.wasm" \
  --target web --no-typescript --out-dir dist --out-name app
touch dist/.nojekyll

# Change all three URLs together so cached glue and WASM stay in sync.
build_id=$(cat dist/app.js dist/app_bg.wasm dist/style.css | cksum | awk '{print $1}')
sed "s/BUILD_ID/$build_id/g" static/index.html > dist/index.html
