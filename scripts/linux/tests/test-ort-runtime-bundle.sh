#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "${here}/../lib/ort-runtime-bundle.sh"
work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT
mkdir -p "${work}/ort" "${work}/ep/lib" "${work}/ep/licenses/onnxruntime-ep-amdgpu/LICENSES" "${work}/ep/licenses/fmt"
# The hub stages AMD's plugin module from its own prefix; the chain ORT has no in-tree MIGraphX provider.
export ORT_AMDGPU_EP_ROOT="${work}/ep"
printf 'plugin\n' > "${work}/ep/lib/libmigraphx-ep.so"
printf 'plugin license\n' > "${work}/ep/licenses/onnxruntime-ep-amdgpu/LICENSES/MIT.txt"
printf 'seed license\n' > "${work}/ep/licenses/fmt/LICENSE.rst"
for file in libonnxruntime.so libonnxruntime.so.1 libonnxruntime_providers_shared.so libonnxruntime_providers_cuda.so; do
    printf '%s\n' "${file}" > "${work}/ort/${file}"
done
for variant in cpu nvidia amd; do
    stage_ort_runtime "${work}/${variant}" "${work}/ort" "${variant}"
    cmp "${work}/ort/libonnxruntime.so" "${work}/${variant}/libonnxruntime.so"
done
[ ! -e "${work}/cpu/libonnxruntime_providers_shared.so" ]
[ -f "${work}/nvidia/libonnxruntime_providers_cuda.so" ]
[ ! -e "${work}/nvidia/libmigraphx-ep.so" ]
cmp "${work}/ep/lib/libmigraphx-ep.so" "${work}/amd/libmigraphx-ep.so"
if compgen -G "${work}/amd/libonnxruntime_providers_*" > /dev/null; then
    echo 'an in-tree provider was staged for AMD' >&2; exit 1
fi
texts="${work}/bundle/licenses/onnxruntime-ep-amdgpu"
if stage_amdgpu_ep_notices "${work}/bundle" 2>"${work}/error"; then
    echo 'a plugin tree without provenance was staged' >&2; exit 1
fi
grep -Fq "no licence texts or provenance under ${work}/ep" "${work}/error"
[ ! -e "${work}/bundle" ]
printf 'onnxruntime-ep-amdgpu fixture\n' > "${work}/ep/provenance.txt"
stage_amdgpu_ep_notices "${work}/bundle"
cmp "${work}/ep/provenance.txt" "${texts}/provenance.txt"
cmp "${work}/ep/licenses/fmt/LICENSE.rst" "${texts}/fmt/LICENSE.rst"
cmp "${work}/ep/licenses/onnxruntime-ep-amdgpu/LICENSES/MIT.txt" "${texts}/onnxruntime-ep-amdgpu/LICENSES/MIT.txt"
verify_amdgpu_ep_notices "${work}/bundle"
printf 'extra\n' > "${texts}/fmt/NOTICE"
if verify_amdgpu_ep_notices "${work}/bundle" 2>/dev/null; then
    echo 'a text the image does not carry was accepted' >&2; exit 1
fi
rm "${work}/ort/libonnxruntime_providers_cuda.so"
if stage_ort_runtime "${work}/missing" "${work}/ort" nvidia 2>"${work}/error"; then
    echo 'missing provider unexpectedly succeeded' >&2; exit 1
fi
[ ! -e "${work}/missing" ]
if stage_ort_runtime "${work}/unknown" "${work}/ort" other 2>/dev/null; then
    echo 'unknown variant unexpectedly succeeded' >&2; exit 1
fi
if KATAGLYPHIS_IN_CONTAINER=1 bash "${here}/../package-linux.sh" --binary-path /bin/true --version 1.0.0 --arch aarch64 \
    --ort-variant amd --package-types tar --out "${work}/unsupported" 2>"${work}/error"; then
    echo 'Linux arm64 ROCm unexpectedly succeeded' >&2; exit 1
fi
grep -Fq 'Linux arm64 ROCm GPU packages are not supported' "${work}/error"
[ ! -e "${work}/unsupported" ]
cat > "${work}/launcher" <<'LAUNCHER'
#!/bin/bash
here=/fake
printf 'device=%s\n' "$KATAGLYPHIS_ORT_DEVICE"
printf 'search=%s\n' "$LD_LIBRARY_PATH"
printf '%s\n' '--library-path "$here/lib/glibc:$here/lib"'
LAUNCHER
if configure_gpu_launcher "${work}/launcher" tract 2>/dev/null; then
    echo 'An unknown GPU device was accepted' >&2; exit 1
fi
configure_gpu_launcher "${work}/launcher" cuda
env -u KATAGLYPHIS_ORT_DEVICE bash "${work}/launcher" > "${work}/out"
grep -q '^device=cuda$' "${work}/out"
KATAGLYPHIS_ORT_DEVICE=cpu bash "${work}/launcher" > "${work}/out"
grep -q '^device=cpu$' "${work}/out"
LD_LIBRARY_PATH='::/sdk::/driver:' bash "${work}/launcher" > "${work}/out"
grep -q '^search=/fake/lib:/sdk:/driver$' "${work}/out"
# shellcheck disable=SC2016
grep -Fq -- 'lib${gpu_library_path}' "${work}/launcher"
printf 'ORT provider staging tests passed\n'
