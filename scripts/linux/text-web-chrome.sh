#!/usr/bin/env bash
# text-web-chrome.sh PKG TINY: the hub tiny model's fixture and tool cases in the image's Chrome, through the hub's loader check with kataglyphis_text_web as its --chat module (llguidance's mask on ORT Web's CPU build). See docs/testing.md#the-tokenizer-in-the-browser
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${script_dir}/lib/antfrastructure.sh"
pkg="$1" tiny="$2"
source_dir="${ORT_WEB_SOURCE:-/usr/local/lib/onnxruntime-web}"
# The image builds ORT Web's ort.*.mjs bundles on amd64 only, so arm64 skips as the hub's generate check does.
if [ -z "${ORT_WEB_JS_DIR:-}" ] && [ "$(uname -m)" != x86_64 ]; then
  printf 'text-web-chrome.sh: SKIP: no ort.*.mjs bundles on %s and no ORT_WEB_JS_DIR\n' "$(uname -m)"
  exit 0
fi
js_args=()
[ -n "${ORT_WEB_JS_DIR:-}" ] && js_args=(--js-dir "${ORT_WEB_JS_DIR}")
[ -f "${source_dir}/ort-wasm-simd-threaded.wasm" ] || { printf 'text-web-chrome.sh: no ORT Web CPU build in %s; the family image carries it\n' "${source_dir}" >&2; exit 2; }
work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT

python3 -I "$(antfrastructure_path linux/scripts/lib/stage-ort-web.py)" --source "${source_dir}" --out "${work}/site" "${js_args[@]}" > /dev/null
mkdir -p "${work}/site/text-web"
cp "${pkg}/kataglyphis_text_web.js" "${pkg}/kataglyphis_text_web_bg.wasm" "${script_dir}/../../crates/text_web/js/text-web-agent.mjs" "${work}/site/text-web/"
node "$(antfrastructure_path linux/scripts/ort-web-loader-check.js)" --site "${work}/site" --case no-adapter --in worker \
  --generate "${tiny}" --chat "${script_dir}/text-web-chat.mjs" --out "${work}/chat.json"
verdict="$(node "$(antfrastructure_path linux/scripts/lib/ort-web-fixture-verdict.js)" "${work}/chat.json" "${tiny}/fixture.json")"
printf 'text-web-chrome.sh: %s\n' "${verdict}"
# Every fixture case and every tool case answers as the fixture says, the schema case and the forced calls through the mask.
case "${verdict}" in
  "$(python3 -I -c 'import json, sys; f = json.load(open(sys.argv[1])); print(len(f["cases"]) + len(f["tool_cases"]))' "${tiny}/fixture.json") cases agree, "*) ;;
  *) printf 'text-web-chrome.sh: FAIL\n' >&2; exit 1 ;;
esac
