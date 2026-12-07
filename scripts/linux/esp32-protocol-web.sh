#!/usr/bin/env bash
# esp32-protocol-web.sh [pkg dir]: builds the ESP32 protocol for wasm32 and replays its cases in node, bit for bit against native. See docs/testing.md#the-esp32-protocol-in-the-browser
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${script_dir}/lib/antfrastructure.sh"
# shellcheck source=lib/cargo-target.sh
source "${script_dir}/lib/cargo-target.sh"
cd "${KATAGLYPHIS_REPO_ROOT}"

wasm_web_tools || exit 2

target_dir="$(cargo_target_dir)"
pkg="${1:-${target_dir}/esp32-protocol-web/pkg}"

wasm_web_build kataglyphis_esp32_proto_web "${pkg}" "${target_dir}"
cargo run --locked --quiet -p kataglyphis_esp32_proto_web --example replay_report > "${pkg}/native-report.json"
exec node "${script_dir}/esp32-protocol-web.mjs" "${pkg}" "${pkg}/native-report.json"
