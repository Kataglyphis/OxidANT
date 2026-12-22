#!/usr/bin/env bash
# webgpu-demo-stage.sh <pkg dir> <site dir>: web/'s page and what it loads plus <pkg dir>'s module and wasm, stamped with one hash over them and what the caller staged in <site dir> first; prints it. See docs/testing.md#the-web-demo-in-a-browser
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: webgpu-demo-stage.sh <pkg dir> <site dir>" >&2; exit 2; }
pkg="$1"
site="$2"
web="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../crates/webgpu_renderer/web" && pwd)"
module="kataglyphis_webgpu_renderer"
for file in "${pkg}/${module}.js" "${pkg}/${module}_bg.wasm"; do
    [ -f "${file}" ] || { echo "webgpu-demo-stage: no ${file}: run wasm-bindgen --target web --out-dir ${pkg} first" >&2; exit 2; }
done

rm -rf "${site}/pkg" "${site}/icons"
mkdir -p "${site}/pkg" "${site}/icons"
cp "${pkg}/${module}.js" "${pkg}/${module}_bg.wasm" "${site}/pkg/"
# Beside the page as they are; index.html and sw.js are stamped below.
plain=(manifest.json brand.css sky-compass.js)
cp "${plain[@]/#/${web}/}" "${site}/"
cp "${web}/icons/"* "${site}/icons/"
# The caller's files by path and content: the worker caches a scene for good under this hash, so a new scene must be a new hash.
caller_files() {
    local file ours=(! -path './pkg/*' ! -path './icons/*')
    for file in index.html sw.js "${plain[@]}"; do ours+=(! -path "./${file}"); done
    (cd -- "${site}" && find . -type f "${ours[@]}" -print0 | LC_ALL=C sort -z | xargs -0 -r sha256sum)
}
# Over every staged byte, so a release that changes any of them is a new sw.js, which the browser installs.
version="$({ cat "${site}/pkg/${module}.js" "${site}/pkg/${module}_bg.wasm" "${web}/index.html" "${web}/sw.js" \
    "${plain[@]/#/${web}/}" "${web}/icons/"*; caller_files; } | sha256sum | cut -c1-16)"
wasm_bytes="$(wc -c < "${site}/pkg/${module}_bg.wasm")"
sed "s/__DEMO_VERSION__/${version}/g; s/__DEMO_WASM_BYTES__/${wasm_bytes}/g" "${web}/index.html" > "${site}/index.html"
sed "s/__DEMO_VERSION__/${version}/g" "${web}/sw.js" > "${site}/sw.js"
echo "${version}"
