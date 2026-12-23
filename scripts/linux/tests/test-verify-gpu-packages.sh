#!/usr/bin/env bash
# verify-gpu-packages.sh names the right places of our packages; the checks behind it are the hub's, with tests of their own.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/antfrastructure.sh
source "${here}/../lib/antfrastructure.sh"
# shellcheck source=third_party/ANTfrastructure/linux/scripts/tests/gpu-package-fixture.sh
source "$(antfrastructure_path linux/scripts/tests/gpu-package-fixture.sh)"
GPU_FIXTURE_AT=([tar]=oxidant [deb]=opt/oxidant [appimage]=usr/lib/oxidant)
GPU_FIXTURE_PLACE=([lib]=lib [notices]=licenses/onnxruntime [plugin]=licenses/onnxruntime-ep-amdgpu [models]=resources/models)
GPU_FIXTURE_CORES=(libonnxruntime.so libonnxruntime.so.1)
GPU_FIXTURE_DEB=([Package]=oxidant [Architecture]=amd64)
gpu_fixture_start
gpu_fixture_repo "${here}/../../.." resources/models/models.lock
app="${GPU_FIXTURE}/app" arch=x64
check() { bash "${GPU_FIXTURE}/repo/scripts/linux/verify-gpu-packages.sh" "${GPU_FIXTURE}/packages" "$arch" "$vendor"; }

t_case 'complete AMD packages pass, and every place of the layout counts'
vendor=amd GPU_FIXTURE_FORMATS=(deb) GPU_FIXTURE_DEB[Version]=1.0+gpu-amd
gpu_fixture_places_count amd

t_case 'complete NVIDIA packages pass, and every place counts in every format'
vendor=nvidia GPU_FIXTURE_FORMATS=(tar deb appimage) GPU_FIXTURE_DEB[Version]=1.0+gpu-nvidia
gpu_fixture_places_count nvidia

t_case 'the program needs both core names, as real files'
GPU_FIXTURE_FORMATS=(tar)
gpu_fixture_refused 'Missing GPU ORT library: libonnxruntime.so' rm "${app}/lib/libonnxruntime.so"
gpu_fixture_refused 'Missing GPU ORT library: libonnxruntime.so.1' rm "${app}/lib/libonnxruntime.so.1"
gpu_fixture_refused 'Linked GPU ORT library' ln -sf libonnxruntime.so.1 "${app}/lib/libonnxruntime.so"

t_case "the DEB is our package, in this vendor's version, for the target"
for field in Package=other Version=1.0+gpu-amd Architecture=arm64; do
    gpu_fixture_pack deb "$field"
    t_assert_contains "$(check 2>&1)" "DEB ${field%%=*} is \"${field#*=}\""
done
arch=arm64
t_assert_ok check

t_case 'a wrong call and an AMD package for arm64 are refused'
t_assert_rc 2 bash "${here}/../verify-gpu-packages.sh" "${GPU_FIXTURE}/packages" x64
vendor=amd
t_assert_rc 2 check
t_summary
