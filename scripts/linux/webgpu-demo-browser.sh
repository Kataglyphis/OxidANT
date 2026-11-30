#!/usr/bin/env bash
# webgpu-demo-browser.sh [webgpu-demo-browser.js options]: builds and stages the web demo with the Colosseum beside it, then checks it in headless Chrome. See docs/testing.md#the-web-demo-in-a-browser
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${script_dir}/lib/antfrastructure.sh"
# shellcheck source=lib/cargo-target.sh
source "${script_dir}/lib/cargo-target.sh"
cd "${KATAGLYPHIS_REPO_ROOT}"
web="crates/webgpu_renderer/web"

# cargo install puts the pinned CLI here, which the image's PATH leaves out.
export PATH="${CARGO_HOME:-${HOME}/.cargo}/bin:${PATH}"
antfrastructure_source linux/scripts/lib/rust-toolchain.sh
ensure_wasm_bindgen Cargo.lock || exit 2

# The release profile, as the docs site publishes it.
target_dir="$(cargo_target_dir)"
wasm_web_build kataglyphis_webgpu_renderer "${web}/pkg" "${target_dir}"
# The site as BeschleunigerBallett's docs build publishes it: stamped page, manifest, icons, service worker, and the Colosseum.
site="${target_dir}/webgpu-demo-site"
rm -rf "${site}"
mkdir -p "${site}"
bash "${script_dir}/fetch-models.sh" --scenes --only Colosseum-web
cp resources/scenes/Colosseum-web/Colosseum-web.glb "${site}/"
# Last, so the scene is in the hash the worker's cache carries.
bash "${script_dir}/webgpu-demo-stage.sh" "${web}/pkg" "${site}" >/dev/null
exec node "${script_dir}/webgpu-demo-browser.js" "${site}" "$@"
