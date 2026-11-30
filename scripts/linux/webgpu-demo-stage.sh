#!/usr/bin/env bash
# webgpu-demo-stage.sh <pkg dir> <site dir>: the web demo as a site serves it, stamped with one content hash. See docs/testing.md#the-web-demo-in-a-browser
# The page, its manifest, icons and service worker from crates/webgpu_renderer/web, and wasm-bindgen's module and wasm from <pkg dir>.
# Everything else in <site dir> (a scene, the sky, notices) is the caller's. Prints the hash.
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
cp "${web}/manifest.json" "${site}/"
cp "${web}/icons/"* "${site}/icons/"
# Over every staged byte, so a release that changes any of them is a new sw.js, which the browser installs.
version="$(cat "${site}/pkg/${module}.js" "${site}/pkg/${module}_bg.wasm" "${web}/index.html" "${web}/sw.js" \
    "${web}/manifest.json" "${web}/icons/"* | sha256sum | cut -c1-16)"
sed "s/__DEMO_VERSION__/${version}/g" "${web}/index.html" > "${site}/index.html"
sed "s/__DEMO_VERSION__/${version}/g" "${web}/sw.js" > "${site}/sw.js"
echo "${version}"
