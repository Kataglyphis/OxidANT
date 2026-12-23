#!/usr/bin/env bash
# Remove host overrides before checking a packaged GPU variant on CPU.
set -euo pipefail
# shellcheck source=lib/gpu-check-common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/gpu-check-common.sh"
gpu_check_argc "$#" 2 2 'usage: check-gpu-clean-host.sh nvidia|amd EXECUTABLE'
case "$1" in nvidia|amd) ;; *) echo 'unsupported GPU vendor' >&2; exit 2 ;; esac
# The clean-host job checks out no submodule, so this list stands in for the hub's gpu_package_env.
exec env -u LD_PRELOAD -u LD_AUDIT -u LD_LIBRARY_PATH -u ORT_DYLIB_PATH -u ORT_LIB_LOCATION -u ORT_AMDGPU_EP_ROOT \
  -u KATAGLYPHIS_ONNX_MODEL -u KATAGLYPHIS_ONNX_BACKEND KATAGLYPHIS_ORT_DEVICE=cpu \
  bash -c 'set -euo pipefail
    "$2" onnx-check
    "$2" media-check
    bash "$GITHUB_WORKSPACE/scripts/linux/check-missing-gpu-runtime.sh" "$1" "$2"' _ "$1" "$2"
