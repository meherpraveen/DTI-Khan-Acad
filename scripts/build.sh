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
cat static/style.css static/payday.css static/courses.css static/phone_lab.css static/chores_lab.css static/vehicle_lab.css >dist/style.css
cp LICENSE dist/LICENSE.txt
wasm-bindgen "${CARGO_TARGET_DIR:-target}/$target/$mode/adult_learning.wasm" \
  --target web --no-typescript --remove-name-section --remove-producers-section --out-dir dist --out-name app
touch dist/.nojekyll

# Change the asset URLs together so cached glue and WASM stay in sync.
build_id=$(cat dist/app.js dist/app_bg.wasm dist/style.css dist/platform.js dist/resources.js dist/i18n/*.json | cksum | awk '{print $1}')
sed "s/BUILD_ID/$build_id/g" static/index.html > dist/index.html

# The endpoint is public. OpenRouter credentials belong only on the proxy.
if [[ -z ${ASSISTANT_URL:-} && ${GITHUB_REPOSITORY:-} == "meherpraveen/DTI-Khan-Acad" && ${GITHUB_REF:-} == "refs/heads/main" ]]; then
  ASSISTANT_URL=https://adult-learning-search-dti.rusticcake32.chatgpt.site/ask
fi
if [[ -n ${ASSISTANT_URL:-} && ${ASSISTANT_URL:-} != off ]]; then
  [[ $ASSISTANT_URL =~ ^https://[a-zA-Z0-9.-]+(:[0-9]+)?(/[a-zA-Z0-9_./-]*)?$ ]] || { echo "Invalid public assistant URL" >&2; exit 1; }
  sed -i "s|name=\"assistant-url\" content=\"\"|name=\"assistant-url\" content=\"$ASSISTANT_URL\"|" dist/index.html
fi
