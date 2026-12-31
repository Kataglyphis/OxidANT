#!/usr/bin/env bash
# quality-report.sh --perf-host inside :latest: `setup` builds the release CLI, `text` is one crates/text run; it times no build.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}"
CLI="target/release/kataglyphis_cli"
LLM_MODEL="resources/models/smollm2-perf"

setup() {
  # shellcheck source=/dev/null
  source "${REPO_ROOT}/scripts/linux/lib/antfrastructure.sh"
  local fetcher
  fetcher="$(antfrastructure_path linux/scripts/lib/fetch-data-lock.py)"
  python3 -I "${fetcher}" --lock resources/models/models.lock
  python3 -I "${fetcher}" --lock resources/models/llm.lock --extract
  python3 -I "$(antfrastructure_path linux/scripts/lib/genai-model-threads.py)" \
    --model resources/models/smollm2_135m_instruct-cpu --out "${LLM_MODEL}" --threads text
  # The fat-LTO link of this CLI dies at a 6 GB cap; a host under 12 GB links it thin into its own CPU's baseline (owner 2026-11-18).
  local lto=()
  if [ "$(awk '/^MemTotal:/ {print $2}' /proc/meminfo)" -lt $((12 * 1024 * 1024)) ]; then
    lto=(CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16)
  fi
  env "${lto[@]}" cargo build --locked --release -p kataglyphis_cli
}

# Sets chat, the CLI call with the family's load: third_party/ANTfrastructure/docs/fleet-health.md, "The shared load".
shared_chat() {
  # shellcheck source=/dev/null
  source "${REPO_ROOT}/scripts/linux/lib/antfrastructure.sh"
  antfrastructure_source linux/scripts/lib/perf-text.sh
  perf_text_contract
  chat=("${CLI}" chat --model-dir "${LLM_MODEL}" --prompt "${PERF_TEXT_PROMPT}" --max-new-tokens "${PERF_TEXT_TOKENS}")
}

text() {
  local chat
  shared_chat
  perf_text_median "${PERF_TEXT_REPLIES}" "${chat[@]}"
}

# The whole chat in one process, the median of a few: turn 5's first token stays near turn 1's while the generator continues.
text_turns() {
  local chat question run last middle figures
  shared_chat
  for question in "${PERF_TEXT_FOLLOW_UPS[@]}"; do chat+=(--then "${question}"); done
  last="$((${#PERF_TEXT_FOLLOW_UPS[@]} + 1))p" middle="$(((PERF_TEXT_CHATS + 1) / 2))p"
  figures="$(for ((run = 0; run < PERF_TEXT_CHATS; run++)); do
    "${chat[@]}" 2>&1 >/dev/null |
      sed -nE 's/^[0-9]+ tokens, ([0-9.]+) ms to the first, .*$/\1/p' | sed -n "1p;${last}" | paste -sd' ' -
  done)"
  printf '{"turn1_ttft_ms": %s, "turn5_ttft_ms": %s}\n' \
    "$(cut -d' ' -f1 <<< "${figures}" | sort -g | sed -n "${middle}")" \
    "$(cut -sd' ' -f2 <<< "${figures}" | sort -g | sed -n "${middle}")"
}

case "${1:-}" in
  setup) setup ;;
  text) text ;;
  text-turns) text_turns ;;
  *) echo "usage: perf-host.sh setup|text|text-turns" >&2; exit 2 ;;
esac
