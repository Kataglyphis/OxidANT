#!/usr/bin/env bash
# webgpu-demo-site.sh <site dir>: builds the web demo and writes the whole site, as BeschleunigerBallett publishes it, into a new or empty folder. See docs/testing.md#the-web-demo-in-a-browser
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${script_dir}/lib/antfrastructure.sh"
# shellcheck source=lib/cargo-target.sh
source "${script_dir}/lib/cargo-target.sh"
cd "${KATAGLYPHIS_REPO_ROOT}"

[ "$#" -eq 1 ] || { echo "usage: webgpu-demo-site.sh <site dir>" >&2; exit 2; }
site="$1"
# An older site's leftovers would be published, and somebody else's files are not ours to remove.
[ -z "$(ls -A -- "${site}" 2>/dev/null)" ] || { echo "webgpu-demo-site: ${site} is not empty" >&2; exit 2; }

wasm_web_tools || exit 2
antfrastructure_source linux/scripts/lib/wasm-opt.sh

crate="kataglyphis_webgpu_renderer"
sky="kloofendal_43d_clear_puresky"
scenes="resources/scenes"
fonts="crates/webgpu_renderer/assets/fonts"
# 12 MiB: a visitor loads all of the module before the first picture.
max_bytes=12582912
target_dir="$(cargo_target_dir)"
pkg="${target_dir}/webgpu-demo/pkg"
wasm="${pkg}/${crate}_bg.wasm"

# The network first, so a failed fetch costs no build; every platform's crates, as the licence stager works offline.
bash "${script_dir}/fetch-models.sh" --scenes --only Colosseum-web --only "${sky}"
cargo fetch --locked

wasm_web_build "${crate}" "${pkg}" "${target_dir}"
built_bytes="$(wc -c < "${wasm}")"
wasm_opt_optimize "${wasm}" "${pkg}/optimised.wasm" -Oz
mv -f "${pkg}/optimised.wasm" "${wasm}"
bytes="$(wc -c < "${wasm}")"
echo "webgpu-demo-site: the module has ${bytes} bytes, ${built_bytes} before wasm-opt -Oz; ${max_bytes} is the limit"
if [ "${bytes}" -gt "${max_bytes}" ]; then
    echo "webgpu-demo-site: the module is $((bytes - max_bytes)) bytes over its limit: make it smaller, or raise max_bytes on purpose" >&2
    exit 1
fi

mkdir -p "${site}/fonts" "${site}/Colosseum-web" "${site}/${sky}"
# The module embeds the editor's fonts.
cp "${fonts}/NOTICE" "${fonts}/Apache-2.0.txt" "${fonts}/OFL-1.1.txt" "${site}/fonts/"
python3 "$(antfrastructure_path linux/scripts/06-packaging/stage-cargo-licenses.py)" \
    --workspace "${KATAGLYPHIS_REPO_ROOT}" --root-package "${crate}" --target wasm32-unknown-unknown \
    --policy packaging/cargo-license-policy.json --output-dir "${site}/licenses/cargo"
cp "${scenes}/Colosseum-web/Colosseum-web.glb" "${site}/"
cp -R "${scenes}/Colosseum-web/"{ATTRIBUTION.txt,LICENSES} "${site}/Colosseum-web/"
cp -R "${scenes}/${sky}/"{RT.png,LF.png,UP.png,DN.png,FT.png,BK.png,ATTRIBUTION.txt,LICENSES} "${site}/${sky}/"
# Last: the hash covers every file above, and a site without its page is no site.
version="$(bash "${script_dir}/webgpu-demo-stage.sh" "${pkg}" "${site}")"
echo "webgpu-demo-site: version ${version} is in ${site}"
