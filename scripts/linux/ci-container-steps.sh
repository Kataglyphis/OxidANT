#!/usr/bin/env bash
# In-container half of reusable-linux.yml: the workflow names the step, this delegates to the hub driver.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${SCRIPT_DIR}/lib/antfrastructure.sh"
# shellcheck source=lib/cargo-target.sh
source "${SCRIPT_DIR}/lib/cargo-target.sh"
# shellcheck source=lib/container-guard.sh
source "${SCRIPT_DIR}/lib/container-guard.sh"
require_container_run

RUST_DRIVERS='linux/scripts/02-toolchain/rust'
# Each crate's own floor, just under its latest figure, so one well-tested crate cannot carry a weak one; raise them as tests come.
COVERAGE_FLOORS='--floor crates/observant=86 --floor crates/webgpu_renderer=91 --floor crates/ort=85 --floor crates/inference=85 --floor crates/text=94 --floor crates/cli=91 --floor crates/core=90 --floor crates/telemetry=89 --floor crates/esp32=91 --floor crates/esp32-protocol=97 --floor crates/esp32-protocol-web=62 --floor crates/burn_demos=95 --floor crates/cxx_bridge=100 --floor crates/bridge_support=99 --floor crates/accel_bridge=97 --floor crates/py_bridge=87 --floor crates/speech=65 --floor crates/probes=97 --floor crates/assets=94 --floor crates/etc2_decode=100 --floor crates/render_core=100 --floor crates/vision_core=90 --floor crates/vision_core_web=83 --floor crates/text_web=91 --floor crates/media=82 --floor crates/gui=39 --floor crates/knowledge=94 --floor crates/knowledge_cli=82 --floor src=76 --max-slack 3'
# The vendored crates under third_party/ are upstream's code: tract-linalg's took the workspace figure from 71 % to 56 %.
COVERAGE_EXCLUDE='third_party/*'
# flutter_rust_bridge's output, 1157 of src's 1795 lines and never run by a Rust test: src read 24 % with it, 67.6 % without.
COVERAGE_GENERATED='src/frb_generated.rs'

usage() {
    cat >&2 <<'USAGE'
usage: ci-container-steps.sh <step>

  debug       cargo_debug.sh            - dev profile build
  security    cargo_security_checks.sh  - cargo audit + cargo deny (GATING)
  fmt-clippy  cargo_fmt_clippy.sh         - bridge freshness + fmt --check + clippy -D warnings, the bridge, renderer and vision crates on wasm32 too (GATING)
  test        cargo_test.sh             - unit + integration + proptest + doc, the probes in release, then ORT/tract/XNNPACK/DNNL parity
  coverage    cargo_coverage.sh         - tarpaulin over the workspace
  bench       cargo_bench.sh
  release     cargo_release.sh          - fat LTO release build
  docs        cargo_build_doc.sh        - rustdoc into target/doc
  rustdoc-log cargo_build_doc.sh        - docs, logged to logs/code-quality/rustdoc.txt for quality-report
  ort-chain-only  check-ort-chain-only.sh - no downloaded ONNX Runtime (GATING)
  clippy-windows  clippy-windows.sh - clippy -D warnings for x86_64-pc-windows-gnu, the Windows lanes' type check (GATING)
  riscv64-test    the workspace tests, cross-built for riscv64 and run under QEMU
  web-browser     webgpu-demo-browser.sh    - the web demo's every mode drawn in headless Chrome
  vision-web      vision-core-web.sh        - the browser's vision module on wasm32: ModelANT's contract in node, bit for bit against native (GATING)
  esp32-web       esp32-protocol-web.sh     - the ESP32 protocol on wasm32 for Web Serial: its cases replayed in node, bit for bit against native (GATING)
  text-web        text-web.sh               - the browser's tokenizer on wasm32: text-generation-v1's prompt ids in node against native and GenAI (GATING)
  mutants <group> run-mutants.sh            - one group of docs/testing.md's cargo-mutants commands, reported, not gated

Run inside the family Linux CI image, from the repository root.
USAGE
}

# The hub's cargo drivers register it as a git safe.directory (uid 1001 does not own the bind mount).
export CARGO_SAFE_DIRECTORY="${CARGO_SAFE_DIRECTORY-${KATAGLYPHIS_REPO_ROOT}}"

# 256-bit llvmpipe (hub CON44) is for Mesa's BVH sort; LLVM's AArch64 JIT aborts on it, and nothing here needs it.
if [ "$(uname -m)" = aarch64 ]; then export LP_NATIVE_VECTOR_WIDTH=128; fi

step="${1-}"
[ "$#" -ge 1 ] || { usage; exit 2; }
shift
# Each step is a container of its own, so its cache counts print here or are lost; they never change its verdict.
if [ -n "${RUSTC_WRAPPER:-}" ] && [ -z "${CI_STEP_CHILD:-}" ]; then
    rc=0
    CI_STEP_CHILD=1 bash "${BASH_SOURCE[0]}" "${step}" "$@" || rc=$?
    echo "compiler cache after ${step}:" >&2
    (antfrastructure_source linux/scripts/01-core/compiler-cache.sh && dump_compiler_cache_stats) || true
    exit "${rc}"
fi
# A full disk stops whichever build comes next, so the log shows what each step used.
echo "free disk before ${step}: $(df -BG --output=avail . | tail -n 1)" >&2
# PROBE, never merged: how busy the cores are while this step runs.
probe_cpu() {
    local -a a b; local i ta tb
    read -ra a < /proc/stat
    while sleep 10; do
        read -ra b < /proc/stat
        ta=0; tb=0
        for i in 1 2 3 4 5 6 7 8; do ta=$((ta + a[i])); tb=$((tb + b[i])); done
        echo "PROBE-CPU ${step} busy $((100 - 100 * (b[4] + b[5] - a[4] - a[5]) / (tb - ta)))% mem $(free -m | awk '/^Mem/{print $3}')M load $(cut -d' ' -f1 /proc/loadavg)" >&2
        a=("${b[@]}")
    done
}
probe_cpu &

case "$step" in
    debug)     antfrastructure_exec "${RUST_DRIVERS}/cargo_debug.sh" "$@" ;;
    security)  antfrastructure_exec "${RUST_DRIVERS}/cargo_security_checks.sh" "$@" ;;
    # Golden tests must render (the image has lavapipe), the detector meet its model, the clips their encoder, the text suites the chain GenAI; `-` opts out.
    test)
        export KATAGLYPHIS_REQUIRE_GPU="${KATAGLYPHIS_REQUIRE_GPU-1}"
        export KATAGLYPHIS_REQUIRE_MODEL="${KATAGLYPHIS_REQUIRE_MODEL-1}"
        export KATAGLYPHIS_REQUIRE_GENAI="${KATAGLYPHIS_REQUIRE_GENAI-1}"
        export KATAGLYPHIS_REQUIRE_GST="${KATAGLYPHIS_REQUIRE_GST-1}"
        export KATAGLYPHIS_REQUIRE_GTK=1
        # The image has GenAI's header: genai.rs's hand-typed signatures are checked against it before any build.
        python3 "${SCRIPT_DIR}/check-genai-signatures.py" \
            --header "${KATAGLYPHIS_GENAI_HEADER:-/usr/local/lib/onnxruntime-genai/include/ort_genai_c.h}"
        bash "${SCRIPT_DIR}/fetch-models.sh"
        bash "${SCRIPT_DIR}/fetch-models.sh" --frames
        bash "${SCRIPT_DIR}/fetch-models.sh" --llm
        bash "${SCRIPT_DIR}/fetch-models.sh" --meaning
        # Xvfb omits its readiness signal when xvfb-run is PID 1, so retain this parent shell.
        rc=0
        xvfb-run -a bash "$(antfrastructure_path "${RUST_DRIVERS}/cargo_test.sh")" --no-fail-fast "$@" || rc=$?
        [ "${rc}" = 0 ] || exit "${rc}"
        # The driver tests the dev profile only, and the probes must record nothing in a release build.
        cargo test --locked --release -p kataglyphis_probes
        # The tests' own build of the CLI; alone it has other features, so over a hundred crates would compile again.
        cargo test --locked --workspace --test integration --no-run
        # A package's device is a build value; after the CLI's build, which keeps the plain crates. Four minutes, and a quick run packages nothing.
        [ "${TEST_TIER:-full}" = quick ] || KATAGLYPHIS_PACKAGE_ORT_DEVICE=cuda cargo test --locked --workspace --test package_device -- --ignored
        target_dir="$(cargo_target_dir)"
        exec bash "${SCRIPT_DIR}/check-backend-parity.sh" "${target_dir}/debug/kataglyphis_cli" \
            "${KATAGLYPHIS_REPO_ROOT}/third_party/ModelANT/contracts/fixtures/two_cats.jpg"
        ;;
    # Without --workspace tarpaulin measures the root package alone, which has no unit tests: 0.00%.
    coverage)
        export KATAGLYPHIS_REQUIRE_GPU="${KATAGLYPHIS_REQUIRE_GPU-1}"
        export KATAGLYPHIS_REQUIRE_MODEL="${KATAGLYPHIS_REQUIRE_MODEL-1}"
        export KATAGLYPHIS_REQUIRE_GENAI="${KATAGLYPHIS_REQUIRE_GENAI-1}"
        export KATAGLYPHIS_REQUIRE_GST="${KATAGLYPHIS_REQUIRE_GST-1}"
        export KATAGLYPHIS_REQUIRE_GTK=1
        bash "${SCRIPT_DIR}/fetch-models.sh"
        bash "${SCRIPT_DIR}/fetch-models.sh" --frames
        bash "${SCRIPT_DIR}/fetch-models.sh" --llm
        bash "${SCRIPT_DIR}/fetch-models.sh" --meaning
        # Not antfrastructure_exec, which replaces this shell: the per-crate floors run after it. 900 s bound a whole test program: sky_visibility's path tracing passed 300.
        WORKSPACE_ROOT="${WORKSPACE_ROOT:-$KATAGLYPHIS_REPO_ROOT}" xvfb-run -a bash "$(antfrastructure_path "${RUST_DRIVERS}/cargo_coverage.sh")" \
            --workspace --exclude-files "${COVERAGE_EXCLUDE}" "${COVERAGE_GENERATED}" --timeout 900 --fail-under 70 "$@"
        # shellcheck disable=SC2086 # COVERAGE_FLOORS is a list of --floor arguments.
        python3 "${SCRIPT_DIR}/check-crate-coverage.py" cobertura.xml ${COVERAGE_FLOORS}
        ;;
    # Only the [[bench]] targets: --benches also runs every library's unit tests under the bench profile.
    bench)
        bash "${SCRIPT_DIR}/fetch-models.sh"
        antfrastructure_exec "${RUST_DRIVERS}/cargo_bench.sh" --workspace --locked --bench '*' "$@"
        ;;
    release)   antfrastructure_exec "${RUST_DRIVERS}/cargo_release.sh" "$@" ;;
    docs)      antfrastructure_exec "${RUST_DRIVERS}/cargo_build_doc.sh" "$@" ;;
    # quality-report.toml counts rustdoc warnings from this log; pipefail keeps a rustdoc error fatal.
    rustdoc-log)
        mkdir -p logs/code-quality
        # The lane sets CARGO_TERM_COLOR=always, and an ANSI-wrapped `warning:` escapes the counting pattern.
        CARGO_TERM_COLOR=never bash "$(antfrastructure_path "${RUST_DRIVERS}/cargo_build_doc.sh")" "$@" 2>&1 | tee logs/code-quality/rustdoc.txt
        ;;
    # This repo's own gate, not a hub driver: the owner rule is chain-built ORT only.
    ort-chain-only) exec bash "${SCRIPT_DIR}/check-ort-chain-only.sh" "$@" ;;
    # Gating: the Windows target's clippy, which the Windows lanes fail on an hour later (CON239).
    clippy-windows) exec bash "${SCRIPT_DIR}/clippy-windows.sh" "$@" ;;

    # The workspace, not the driver's root-package default; exported, since the helper execs.
    fmt-clippy)
        bash "${SCRIPT_DIR}/compile-slang-shaders.sh" --check
        python3 "${SCRIPT_DIR}/../generate-texture-abi.py" --check
        bash "${SCRIPT_DIR}/frb-codegen.sh" check --hub "${ANTFRASTRUCTURE_DIR}"
        export CARGO_CLIPPY_ARGS="${CARGO_CLIPPY_ARGS---workspace --locked}"
        bash "$(antfrastructure_path "${RUST_DRIVERS}/cargo_fmt_clippy.sh")" "$@"
        # Code behind a wasm32 gate gets no build from the host clippy above. The bridge crate's native-only helpers are dead there.
        cargo clippy -p oxidant --locked --target wasm32-unknown-unknown -- -D warnings -A dead-code
        exec cargo clippy -p kataglyphis_webgpu_renderer -p kataglyphis_vision_core -p kataglyphis_vision_core_web -p kataglyphis_text_web -p kataglyphis_text -p kataglyphis_esp32_proto_web \
            --locked --target wasm32-unknown-unknown -- -D warnings
        ;;

    # GPU suites skip unless RISCV64_GPU_TESTS=1: lavapipe under QEMU is the long pole. See docs/ci.md § The riscv64 lane
    riscv64-test)
        # Runs cargo itself, so it takes the drivers' guards (safe.directory, CARGO_HOME, toolchain) directly.
        antfrastructure_source linux/scripts/02-toolchain/rust/_cargo_wrapper.sh
        antfrastructure_source linux/scripts/lib/riscv64-cross.sh
        riscv64_cross_env
        # The detector meets its model here too: without it the real-model tests passed by skipping.
        export KATAGLYPHIS_REQUIRE_MODEL="${KATAGLYPHIS_REQUIRE_MODEL-1}"
        bash "${SCRIPT_DIR}/fetch-models.sh"
        bash "${SCRIPT_DIR}/fetch-models.sh" --llm
        if [ "${RISCV64_GPU_TESTS:-0}" = 1 ]; then
            export KATAGLYPHIS_REQUIRE_GPU=1
        else
            unset KATAGLYPHIS_REQUIRE_GPU
            export VK_LOADER_DRIVERS_DISABLE='*'
            echo "riscv64-test: GPU suites excluded (no Vulkan driver); RISCV64_GPU_TESTS=1 runs them on lavapipe"
        fi
        cargo test --workspace --locked --target riscv64gc-unknown-linux-gnu "$@" -- --skip every_contract_case_decodes_to_its_expected_ids
        # ORT's RVV MatMulNBits gets null scales from a 4-bit model; scalar MLAS for this one test: docs/ci.md § The riscv64 lane
        ORT_MLAS_RISCV_FORCE_SCALAR=1 KATAGLYPHIS_REQUIRE_GENAI=1 exec cargo test -p kataglyphis_text --locked --target riscv64gc-unknown-linux-gnu --test contract
        ;;

    web-browser) exec bash "${SCRIPT_DIR}/webgpu-demo-browser.sh" "$@" ;;
    vision-web) exec bash "${SCRIPT_DIR}/vision-core-web.sh" "$@" ;;
    esp32-web) exec bash "${SCRIPT_DIR}/esp32-protocol-web.sh" "$@" ;;
    text-web) exec bash "${SCRIPT_DIR}/text-web.sh" "$@" ;;

    mutants) exec bash "${SCRIPT_DIR}/run-mutants.sh" "$@" ;;

    -h|--help|help) usage; exit 0 ;;
    *)
        echo "ci-container-steps.sh: unknown step '${step}'" >&2
        usage
        exit 2
        ;;
esac
