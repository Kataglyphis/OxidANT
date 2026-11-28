#!/usr/bin/env bash
# text-web.sh [pkg dir]: builds the browser's tokenizer module for wasm32 and checks ModelANT's text-generation-v1 on it in node, against native and GenAI. See docs/testing.md#the-tokenizer-in-the-browser
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${script_dir}/lib/antfrastructure.sh"
# shellcheck source=lib/cargo-target.sh
source "${script_dir}/lib/cargo-target.sh"
cd "${KATAGLYPHIS_REPO_ROOT}"

# cargo install puts the pinned CLI here, which the image's PATH leaves out.
export PATH="${CARGO_HOME:-${HOME}/.cargo}/bin:${PATH}"
antfrastructure_source linux/scripts/lib/rust-toolchain.sh
ensure_wasm32_target || exit 2
ensure_wasm_bindgen Cargo.lock || exit 2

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
exec node "${script_dir}/text-web-contract.mjs" "${pkg}" "${contract}" "${models}" "${pkg}/native-report.json" "${genai}"
