#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "${here}/../lib/ort-runtime-bundle.sh"
# shellcheck source=scripts/linux/tests/lib-fake-gpu.sh
source "${here}/lib-fake-gpu.sh"
fake_gpu_workspace
mkdir -p "${work}/ort" "${work}/ep/lib"
# The hub stages AMD's plugin module from its own prefix; the chain ORT has no in-tree MIGraphX provider.
export ORT_AMDGPU_EP_ROOT="${work}/ep"
printf 'plugin\n' > "${work}/ep/lib/libmigraphx-ep.so"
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
# launcher_says BUNDLE [VAR=value...]: what the program behind the launcher sees.
launcher_says() { local bundle="$1"; shift; env -u KATAGLYPHIS_ORT_DEVICE -u LD_LIBRARY_PATH "$@" "${bundle}/oxidant"; }
for device in cpu cuda migraphx; do
    mkdir -p "${work}/${device} bundle"
    printf '#!/bin/bash\necho "device=${KATAGLYPHIS_ORT_DEVICE-unset} search=${LD_LIBRARY_PATH-unset}"\n' > "${work}/${device} bundle/oxidant"
    chmod +x "${work}/${device} bundle/oxidant"
done
if stage_launcher "${work}/cuda bundle" oxidant tract 2>/dev/null; then
    echo 'An unknown GPU device was accepted' >&2; exit 1
fi
for device in cuda migraphx; do
    bundle="${work}/${device} bundle"
    fake_gpu_stage_launcher "${bundle}" "${device}"
    [ "$(launcher_says "${bundle}")" = "device=${device} search=${bundle}/lib" ]
    [ "$(launcher_says "${bundle}" KATAGLYPHIS_ORT_DEVICE=cpu LD_LIBRARY_PATH='::/sdk::/driver:')" = "device=cpu search=${bundle}/lib:/sdk:/driver" ]
done
fake_gpu_stage_launcher "${work}/cpu bundle"
[ "$(launcher_says "${work}/cpu bundle" LD_LIBRARY_PATH=/sdk)" = 'device=unset search=/sdk' ]
printf 'ORT provider staging tests passed\n'
