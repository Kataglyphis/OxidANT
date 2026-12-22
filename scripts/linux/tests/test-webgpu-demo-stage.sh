#!/usr/bin/env bash
# webgpu-demo-stage.sh's content hash: one per build and caller payload, so a new scene is a new service-worker cache.
set -u
# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"

stager="${tests_dir}/../webgpu-demo-stage.sh"
pkg="${work}/pkg"
mkdir -p "${pkg}"
printf 'module' > "${pkg}/kataglyphis_webgpu_renderer.js"
printf 'wasm' > "${pkg}/kataglyphis_webgpu_renderer_bg.wasm"

# stage SITE: the hash the stager prints for SITE, in ${work}/out.
stage() { suite_run bash "${stager}" "${pkg}" "$1"; }
hash_of() { stage "$1"; tail -n1 "${work}/out"; }
# differs SITE: "new" when SITE stages to another hash than the first.
differs() { if [ "$(hash_of "$1")" != "${first}" ]; then echo new; else echo same; fi; }

site="${work}/site"
mkdir -p "${site}"
printf 'scene v1' > "${site}/Colosseum-web.glb"
first="$(hash_of "${site}")"
t_case 'a staged site carries one 16-digit hash in its page and its worker'
t_assert_eq "$(cat "${work}/rc")" "0"
t_assert_grep "${work}/out" '^[0-9a-f]{16}$'
t_assert_grep "${site}/index.html" "${first}"
t_assert_grep "${site}/sw.js" "const VERSION = '${first}';"

t_case 'the page knows how many bytes its wasm has, which a compressed answer does not say'
t_assert_grep "${site}/index.html" '<meta name="demo-wasm-bytes" content="4">'

t_case 'what the page loads from beside itself is staged'
beside="$(grep -oE '(src|href)="[^"#]+"' "${site}/index.html" | cut -d'"' -f2 | grep -vE '^(\.\./|https?:)' | sort -u)"
t_assert_eq "$(for file in ${beside}; do [ -s "${site}/${file}" ] || echo "${file}"; done)" ""
t_assert_grep <(echo "${beside}") '^brand\.css$'

t_case 'staging the same build and scene again gives the same hash'
t_assert_eq "$(hash_of "${site}")" "${first}"

printf 'scene v2' > "${site}/Colosseum-web.glb"
t_case 'a scene-only release is a new hash, so a returning visitor drops the cached scene'
t_assert_eq "$(differs "${site}")" "new"

printf 'scene v1' > "${site}/Colosseum-web.glb"
mv "${site}/Colosseum-web.glb" "${site}/Other.glb"
t_case 'a renamed scene is a new hash'
t_assert_eq "$(differs "${site}")" "new"

t_case 'a missing wasm stops the stage'
rm "${pkg}/kataglyphis_webgpu_renderer_bg.wasm"
stage "${site}"
t_assert_eq "$(cat "${work}/rc")" "2"
t_assert_grep "${work}/out" 'run wasm-bindgen'

t_summary
