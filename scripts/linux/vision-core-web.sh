#!/usr/bin/env bash
# vision-core-web.sh [pkg dir]: builds the browser's vision module for wasm32 and checks ModelANT's contract on it in node, bit for bit against native. See docs/testing.md#vision_core-in-the-browser
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${script_dir}/lib/antfrastructure.sh"
# shellcheck source=lib/cargo-target.sh
source "${script_dir}/lib/cargo-target.sh"
cd "${KATAGLYPHIS_REPO_ROOT}"

wasm_web_tools || exit 2

contract="third_party/ModelANT/contracts/inference-v1.json"
target_dir="$(cargo_target_dir)"
pkg="${1:-${target_dir}/vision-core-web/pkg}"

# The release profile, as a site ships it.
wasm_web_build kataglyphis_vision_core_web "${pkg}" "${target_dir}"
cargo run --locked --quiet -p kataglyphis_vision_core_web --example contract_report -- "${contract}" \
    > "${pkg}/native-report.json"
exec node "${script_dir}/vision-core-web-contract.mjs" "${pkg}" "${contract}" "${pkg}/native-report.json"
