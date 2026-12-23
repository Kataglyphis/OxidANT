#!/usr/bin/env bash
# Check the finished Linux GPU packages before uploading a candidate; the hub has the checks, this script knows the layout.
set -euo pipefail
# shellcheck source=lib/ort-runtime-bundle.sh
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/ort-runtime-bundle.sh"
if [ "$#" -ne 3 ]; then
    printf 'Usage: %s PACKAGE_DIR x64|arm64 nvidia|amd\n' "$0" >&2
    exit 2
fi
antfrastructure_exec linux/scripts/06-packaging/verify-gpu-packages.sh \
    --at tar=oxidant --at deb=opt/oxidant --at appimage=usr/lib/oxidant \
    --lib lib --core libonnxruntime.so --core libonnxruntime.so.1 --reject-links \
    --notices licenses/onnxruntime --plugin-notices "$ORT_AMDGPU_EP_NOTICES" \
    --models resources/models --lock "${KATAGLYPHIS_REPO_ROOT}/resources/models/models.lock" \
    --deb-field Package=oxidant --deb-field "Version=*+gpu-$3" \
    "$3" "$2" "$1"/*.tar.gz "$1"/*.deb "$1"/*.AppImage
