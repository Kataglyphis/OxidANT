#!/usr/bin/env bash
# webgpu-demo-site.sh in a copied repository, with stand-ins for cargo, wasm-bindgen, wasm-opt, the fetcher and the licence stager: what the site holds, and what stops it.
set -u
# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"

real="${KATAGLYPHIS_REPO_ROOT}"
repo="${work}/repo"
hub="${work}/hub/linux/scripts"
bin="${work}/cargo/bin"
sky="kloofendal_43d_clear_puresky"
export FAKE_LOG="${work}/log" FAKE_TARGET="${work}/target"
mkdir -p "${repo}/scripts/linux" "${repo}/crates/webgpu_renderer/assets" "${repo}/resources/scenes" "${hub}/06-packaging" "${bin}"
cp "${real}/scripts/linux/"{webgpu-demo-site,webgpu-demo-stage,webgpu-demo-browser,fetch-models}.sh "${repo}/scripts/linux/"
cp -R "${real}/scripts/linux/lib" "${repo}/scripts/linux/"
cp -R "${real}/crates/webgpu_renderer/web" "${repo}/crates/webgpu_renderer/"
cp -R "${real}/crates/webgpu_renderer/assets/fonts" "${repo}/crates/webgpu_renderer/assets/"
cp "${real}/resources/scenes/scenes.lock" "${repo}/resources/scenes/"
cp -R "${ANTFRASTRUCTURE_DIR}/linux/scripts/"{lib,01-core} "${hub}/"
printf '[[package]]\nname = "wasm-bindgen"\nversion = "1.2.3"\n' > "${repo}/Cargo.lock"

stand_in() { cat > "${bin}/$1"; chmod +x "${bin}/$1"; }
stand_in cargo <<'SH'
#!/usr/bin/env bash
if [ "$1" = metadata ]; then printf '{"target_directory": "%s"}\n' "${FAKE_TARGET}"; exit; fi
printf 'cargo %s\n' "$*" >> "${FAKE_LOG}"
[ "$1" = build ] || exit 0
mkdir -p "${FAKE_TARGET}/wasm32-unknown-unknown/release"
printf 'built' > "${FAKE_TARGET}/wasm32-unknown-unknown/release/kataglyphis_webgpu_renderer.wasm"
SH
stand_in wasm-bindgen <<'SH'
#!/usr/bin/env bash
if [ "$1" = --version ]; then echo 'wasm-bindgen 1.2.3'; exit; fi
printf 'wasm-bindgen %s\n' "$*" >> "${FAKE_LOG}"
mkdir -p "$3"
printf 'glue' > "$3/kataglyphis_webgpu_renderer.js"
{ cat "$1"; printf ' bound'; } > "$3/kataglyphis_webgpu_renderer_bg.wasm"
SH
stand_in wasm-opt <<'SH'
#!/usr/bin/env bash
printf 'wasm-opt %s\n' "$*" >> "${FAKE_LOG}"
if [ -n "${FAKE_BYTES:-}" ]; then head -c "${FAKE_BYTES}" /dev/zero > "${@: -1}"; exit; fi
{ cat "${@: -3:1}"; printf ' optimised'; } > "${@: -1}"
SH
# The real one would install the target.
stand_in rustup <<'SH'
#!/usr/bin/env bash
exit "${FAKE_RUSTUP_RC:-0}"
SH
stand_in node <<'SH'
#!/usr/bin/env bash
printf 'node %s\n' "$*" >> "${FAKE_LOG}"
SH
cat > "${hub}/lib/fetch-data-lock.py" <<'PY'
import os, pathlib, sys
args = sys.argv[1:]
with open(os.environ["FAKE_LOG"], "a", newline="\n") as log:
    log.write("fetch " + " ".join(args) + "\n")
names = [value for flag, value in zip(args, args[1:]) if flag == "--only"]
if os.environ.get("FAKE_MISSING") in names:
    sys.exit(1)
content = {"Colosseum-web": ["Colosseum-web.glb"],
           "kloofendal_43d_clear_puresky": ["RT.png", "LF.png", "UP.png", "DN.png", "FT.png", "BK.png"]}
for name in names:
    for file in [*content[name], "ATTRIBUTION.txt", "LICENSES/NOTICE.txt", ".assetant-sha256"]:
        path = pathlib.Path(args[args.index("--lock") + 1]).parent / name / file
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(f"{name} {file}")
PY
cat > "${hub}/06-packaging/stage-cargo-licenses.py" <<'PY'
import os, pathlib, sys
args = sys.argv[1:]
with open(os.environ["FAKE_LOG"], "a", newline="\n") as log:
    log.write("licences " + " ".join(args) + "\n")
if os.environ.get("FAKE_UNREVIEWED"):
    sys.exit(1)
out = pathlib.Path(args[args.index("--output-dir") + 1])
out.mkdir(parents=True)
(out / "manifest.json").write_text("the crates")
PY

# demo SCRIPT ARGS...: that script of the copied repository, what it started in ${FAKE_LOG}.
demo() {
    : > "${FAKE_LOG}"
    suite_run env PATH="${bin}:${PATH}" CARGO_HOME="${work}/cargo" KATAGLYPHIS_REPO_ROOT="${repo}" \
        ANTFRASTRUCTURE_DIR="${work}/hub" bash "${repo}/scripts/linux/$1.sh" "${@:2}"
}
rc() { cat "${work}/rc"; }
started() { grep -oE '^(fetch|cargo [a-z]+|wasm-bindgen|wasm-opt|licences|node)' "${FAKE_LOG}" | paste -sd, -; }

site="${work}/site"
demo webgpu-demo-site "${site}"
t_case 'the site holds the module, the notices of its fonts and crates, the Colosseum and the sky with theirs'
t_assert_eq 0 "$(rc)"
t_assert_eq "Colosseum-web.glb
Colosseum-web/ATTRIBUTION.txt
Colosseum-web/LICENSES/NOTICE.txt
fonts/Apache-2.0.txt
fonts/NOTICE
fonts/OFL-1.1.txt
${sky}/ATTRIBUTION.txt
${sky}/BK.png
${sky}/DN.png
${sky}/FT.png
${sky}/LF.png
${sky}/LICENSES/NOTICE.txt
${sky}/RT.png
${sky}/UP.png
licenses/cargo/manifest.json
pkg/kataglyphis_webgpu_renderer.js
pkg/kataglyphis_webgpu_renderer_bg.wasm" \
    "$(cd "${site}" && find . -type f \( -path './*/*' -o -name '*.glb' \) ! -path './icons/*' | cut -c3- | LC_ALL=C sort)"

t_case 'it fetches, builds the locked release module, binds it and publishes what wasm-opt -Oz made of it'
t_assert_eq 'fetch,cargo fetch,cargo build,wasm-bindgen,wasm-opt,licences' "$(started)"
t_assert_grep "${FAKE_LOG}" '^cargo fetch --locked$'
t_assert_grep "${FAKE_LOG}" '^cargo build --locked -p kataglyphis_webgpu_renderer --target wasm32-unknown-unknown --release$'
t_assert_grep "${FAKE_LOG}" '^wasm-opt -Oz --enable-'
t_assert_eq 'built bound optimised' "$(cat "${site}/pkg/kataglyphis_webgpu_renderer_bg.wasm")"
t_assert_grep "${work}/out" '^webgpu-demo-site: the module has 21 bytes, 11 before wasm-opt -Oz; 12582912 is the limit$'

t_case "both rows come from this repository's scene lock"
t_assert_grep "${FAKE_LOG}" "^fetch --lock .*/repo/resources/scenes/scenes\.lock --extract --only Colosseum-web --only ${sky}\$"
for row in Colosseum-web "${sky}"; do t_assert_grep "${real}/resources/scenes/scenes.lock" "^[0-9a-f]{64} +${row}\.tar\.xz +https://"; done

t_case "the crate licences are the module's, under this repository's policy"
t_assert_grep "${FAKE_LOG}" '^licences .*--root-package kataglyphis_webgpu_renderer --target wasm32-unknown-unknown --policy packaging/cargo-license-policy\.json '

t_case 'the stamp comes last: staging the finished site again finds the same bytes'
version="$(sed -n "s/^const VERSION = '\([0-9a-f]*\)';\$/\1/p" "${site}/sw.js")"
t_assert_grep "${work}/out" "^webgpu-demo-site: version ${version:-none} is in "
t_assert_eq "${version}" "$(bash "${repo}/scripts/linux/webgpu-demo-stage.sh" "${FAKE_TARGET}/webgpu-demo/pkg" "${site}")"

t_case 'the browser check opens that very site, without the last one, and passes its options on'
mkdir -p "${FAKE_TARGET}/webgpu-demo-site"
printf 'old' > "${FAKE_TARGET}/webgpu-demo-site/old.glb"
demo webgpu-demo-browser --frames out
t_assert_eq 0 "$(rc)"
t_assert_eq '' "$(diff -r "${site}" "${FAKE_TARGET}/webgpu-demo-site" 2>&1)"
t_assert_grep "${FAKE_LOG}" '^node .*/scripts/linux/webgpu-demo-browser\.js .*/target/webgpu-demo-site --frames out$'

t_case 'a module at its limit is published, one byte more is not'
FAKE_BYTES=12582912 demo webgpu-demo-site "${work}/full"
t_assert_eq 0 "$(rc)"
FAKE_BYTES=12582913 demo webgpu-demo-site "${work}/over"
t_assert_eq 1 "$(rc)"
t_assert_grep "${work}/out" 'the module is 1 bytes over its limit'
t_assert_fails test -e "${work}/over"

t_case 'a scene or sky that cannot be fetched stops it before the build, and the browser check with it'
for missing in Colosseum-web "${sky}"; do
    FAKE_MISSING="${missing}" demo webgpu-demo-site "${work}/bare"
    t_assert_eq "1 fetch" "$(rc) $(started)" "${missing}"
done
t_assert_fails test -e "${work}/bare"
FAKE_MISSING="${sky}" demo webgpu-demo-browser
t_assert_eq "1 fetch" "$(rc) $(started)"

t_case 'a crate without a reviewed licence leaves no page'
FAKE_UNREVIEWED=1 demo webgpu-demo-site "${work}/unreviewed"
t_assert_eq 1 "$(rc)"
t_assert_fails test -e "${work}/unreviewed/index.html"

t_case 'a folder with files, no folder and no wasm32 target are refused before anything runs'
mkdir "${work}/mine"
printf 'mine' > "${work}/mine/index.html"
demo webgpu-demo-site "${work}/mine"
t_assert_eq "2 " "$(rc) $(started)"
t_assert_eq mine "$(cat "${work}/mine/index.html")"
demo webgpu-demo-site
t_assert_eq "2 " "$(rc) $(started)"
t_assert_grep "${work}/out" '^usage: webgpu-demo-site\.sh <site dir>$'
FAKE_RUSTUP_RC=1 demo webgpu-demo-site "${work}/none"
t_assert_eq "2 " "$(rc) $(started)"

t_summary
