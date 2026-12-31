#!/usr/bin/env bash
# In the family's GPU image: builds and checks one vendor's Linux packages. It needs no card, so it proves nothing about one.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
vendor="${GPU_VENDOR:?GPU_VENDOR must be nvidia or amd}" arch="${GPU_ARCH:?GPU_ARCH must be x64 or arm64}"
: "${VERSION:?VERSION is required}" "${CARGO_HOME:?CARGO_HOME is required}"
hub=third_party/ANTfrastructure
# shellcheck source=/dev/null
source "${hub}/linux/scripts/lib/gpu-variants.sh"
provider="$(gpu_variant_fact "linux-${vendor}-${arch}" provider)"
case "${arch}" in
    x64) platform=linux/amd64 ;;
    *) platform="linux/${arch}" ;;
esac

# The container starts as root and the image is checked first; the build runs as the image's own user.
if [ "$(id -u)" -eq 0 ]; then
    bash "${hub}/linux/scripts/06-packaging/check-gpu-image-runtime.sh" "${provider}"
    mkdir -p "${CARGO_HOME}"
    chown 1001:1001 "${CARGO_HOME}"
    exec runuser -u kataglyphis -- bash scripts/linux/ci-gpu-candidate.sh
fi

cargo test --locked -p kataglyphis_ort
cargo test --locked -p kataglyphis_inference --lib device_tests
cargo test --locked -p kataglyphis_inference --test gpu_request
cargo build --locked --release -p kataglyphis_cli
packaging="${TMPDIR:-/tmp}/oxidant-gpu-package-work"
KATAGLYPHIS_IN_CONTAINER=1 KATAGLYPHIS_PACKAGING_WORKDIR="${packaging}" bash scripts/linux/package-linux.sh \
    --binary-path target/release/kataglyphis_cli --version "${VERSION}" --arch "${arch}" --platform "${platform}" \
    --package-types tar,deb,appimage --ort-variant "${vendor}"

# shellcheck source=lib/gpu-check-common.sh
source scripts/linux/lib/gpu-check-common.sh
gpu_check_load_package_helpers
verifier="$(gpu_check_profile_tool 'Pinned ANTfrastructure lacks the ORT profile verifier')"
launcher="${packaging}/oxidant/oxidant" evidence="$(mktemp -d)"
# start DEVICE [ARG...]: one inference with the packaged program, model and ONNX Runtime.
start() { gpu_package_env KATAGLYPHIS_ORT_DEVICE="$1" "${launcher}" onnx-check "${@:2}"; }

start cpu --profile "${evidence}/cpu"
profile="$(gpu_package_only 'CPU profile' "${evidence}"/cpu*.json)"
python3 -I "${verifier}" "${profile}" --device cpu
if python3 -I "${verifier}" "${profile}" --device "${provider}"; then
    echo 'A profile of the CPU was accepted as GPU execution' >&2
    exit 1
fi
if [ "${provider}" = migraphx ]; then
    # No card here: the packaged module must refuse a named request, and auto must go on with the CPU.
    if start migraphx > "${evidence}/refused.log" 2>&1; then
        echo 'MIGraphX ran on a machine without a card' >&2
        exit 1
    fi
    cat "${evidence}/refused.log"
    grep -Fq "ProviderUnavailable: MIGraphX failed to register: ${launcher%/*}/lib/libmigraphx-ep.so" "${evidence}/refused.log"
    start auto
fi
bash scripts/linux/verify-gpu-packages.sh dist "${arch}" "${vendor}"
