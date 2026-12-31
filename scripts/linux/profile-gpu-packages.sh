#!/usr/bin/env bash
# Profile every finished Linux GPU package without installing on the runner.
set -euo pipefail
# shellcheck source=lib/gpu-check-common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/gpu-check-common.sh"
gpu_check_argc "$#" 2 3 'usage: profile-gpu-packages.sh PACKAGE_DIR cuda|migraphx [FIXTURE.jpg]'
package_dir="$(realpath -e "$1")" device="$2"
fixture="${3:-}"
if [ -n "${fixture}" ]; then fixture="$(realpath -e "${fixture}")"; fi
gpu_check_require_device "${device}"
command -v dpkg-deb >/dev/null || { echo 'dpkg-deb is required to inspect the DEB' >&2; exit 1; }
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
gpu_check_load_package_helpers
tarball="$(gpu_package_only tarball "${package_dir}"/*.tar.gz)"
deb="$(gpu_package_only DEB "${package_dir}"/*.deb)"
appimage="$(gpu_package_only AppImage "${package_dir}"/*.AppImage)"
work="$(gpu_check_workspace gpu-packages)"
trap 'rm -rf -- "${work}"' EXIT
# A check for a receipt keeps its profiles and detections; else they go with the unpacked packages.
evidence="${GPU_EVIDENCE_DIR:-${work}}"

# profile_format tar|deb|appimage FILE BUNDLE: an AppImage is its own launcher, the other two start the bundle's.
profile_format() {
    local bundle launcher
    gpu_package_open "$1" "$2" "${work}"
    bundle="${GPU_PACKAGE_ROOT}/$3"
    launcher="${GPU_PACKAGE_IMAGE:-${bundle}/oxidant}"
    printf 'Profiling the launcher of the finished %s package\n' "$1"
    env "${GPU_PACKAGE_ENV[@]}" bash "${script_dir}/profile-gpu-bundle.sh" "${bundle}" "${device}" "${evidence}/$1-profile" "${launcher}"
    if [ -n "${fixture}" ]; then
        mkdir -- "${evidence}/$1-parity"
        env "${GPU_PACKAGE_ENV[@]}" bash "${script_dir}/check-gpu-detector-parity.sh" "${launcher}" "${device}" "${fixture}" "${evidence}/$1-parity"
    fi
    rm -rf -- "${GPU_PACKAGE_ROOT}"
}

profile_format tar "${tarball}" oxidant
profile_format deb "${deb}" opt/oxidant
profile_format appimage "${appimage}" usr/lib/oxidant
echo 'All finished package launchers profiled the requested GPU provider'
