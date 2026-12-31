#!/usr/bin/env bash
# The hub stages the chain ORT core, its GPU module and the AMD plugin's texts; this file adds the package's launcher.
# shellcheck source=antfrastructure.sh
source "$(dirname "${BASH_SOURCE[0]}")/antfrastructure.sh" || return $?
# shellcheck source=gpu-check-common.sh
source "$(dirname "${BASH_SOURCE[0]}")/gpu-check-common.sh" || return $?
# shellcheck source=/dev/null
source "$(antfrastructure_path linux/scripts/06-packaging/ort-runtime-bundle.sh)" || return $?

# Where a package keeps the AMD plugin's texts: one folder of their own, so no name meets another notice directory.
# shellcheck disable=SC2034  # read by package-linux.sh and verify-gpu-packages.sh
ORT_AMDGPU_EP_NOTICES=licenses/onnxruntime-ep-amdgpu

# stage_launcher BUNDLE BINARY [DEVICE]: with DEVICE the package asks for that card unless the user names one, and keeps the host's library path for its CUDA or ROCm.
stage_launcher() {
    local -a options=(--beside)
    if [ -n "${3:-}" ]; then
        gpu_device_known "$3" || { printf 'unknown GPU device: %s\n' "$3" >&2; return 2; }
        options+=(--external-library-path --default-env "KATAGLYPHIS_ORT_DEVICE=$3")
    fi
    bash "$(antfrastructure_path linux/scripts/06-packaging/bundle-loader.sh)" "${options[@]}" "$1" "$1/lib" "$2"
}
