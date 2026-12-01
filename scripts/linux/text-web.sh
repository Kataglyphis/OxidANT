#!/usr/bin/env bash
# text-web.sh [pkg dir]: runs the agent and llguidance suites on wasm32, builds the browser's module, checks ModelANT's text-generation-v1 on it in node against native and GenAI, runs its chat turn and agent loop in node, and the hub tiny model's fixture and tool cases in Chrome. See docs/testing.md#the-tokenizer-in-the-browser
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${script_dir}/lib/antfrastructure.sh"
# shellcheck source=lib/cargo-target.sh
source "${script_dir}/lib/cargo-target.sh"
cd "${KATAGLYPHIS_REPO_ROOT}"

wasm_web_tools || exit 2
# The agent loop the browser will drive, its fake-model suite in node (OmniAccelerANT TP-W6.3).
wasm_test kataglyphis_text agent
# llguidance builds for wasm32 only, so its mask suite runs there.
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner cargo test --locked -p kataglyphis_text_web --target wasm32-unknown-unknown --lib

contract="third_party/ModelANT/contracts/text-generation-v1.json"
models="${KATAGLYPHIS_LLM_MODELS:-resources/models}"
fixture="$(antfrastructure_path linux/scripts/lib/genai-contract-fixture.py)"
[ -f "${fixture}" ] || { printf 'text-web.sh: the hub lacks genai-contract-fixture.py (hub d101bf16 or later)\n' >&2; exit 2; }
bash "${script_dir}/fetch-models.sh" --llm
target_dir="$(cargo_target_dir)"
pkg="${1:-${target_dir}/text-web/pkg}"

wasm_web_build kataglyphis_text_web "${pkg}" "${target_dir}"
cargo run --locked --quiet -p kataglyphis_text_web --example contract_report -- "${contract}" "${models}" > "${pkg}/native-report.json"
genai="${pkg}/genai"
mkdir -p "${genai}"
# GenAI's own ids for each model present, from the hub's fixture writer, so the browser is held to the native engine.
for model in $(python3 -I -c 'import json, sys; print(" ".join(sorted({c["model"] for c in json.load(open(sys.argv[1]))["cases"]})))' "${contract}"); do
  [ -f "${models}/${model}/tokenizer.json" ] || continue
  python3 -I "${fixture}" --model "${models}/${model}" --contract "${contract}" --out "${genai}/${model}.json"
done
node "${script_dir}/text-web-contract.mjs" "${pkg}" "${contract}" "${models}" "${pkg}/native-report.json" "${genai}"

# The hub's tiny model: its fixture's schema and tool cases through the wasm turn, and the agent loop over it.
tiny="${pkg}/tiny"
python3 -I "$(antfrastructure_path linux/scripts/lib/tiny-genai-model.py)" --out "${tiny}" > /dev/null
generator="$(antfrastructure_path shared/web/javascript/ort-web-generate.mjs)"
node "${script_dir}/text-web-agent.mjs" "${pkg}" "${tiny}" "${generator}"
bash "${script_dir}/text-web-chrome.sh" "${pkg}" "${tiny}"
