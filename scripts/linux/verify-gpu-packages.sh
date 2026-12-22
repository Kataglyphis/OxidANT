#!/usr/bin/env bash
# Check the finished Linux GPU packages before uploading a candidate.
set -euo pipefail
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/models-lock.sh
source "${script_dir}/lib/models-lock.sh"
# shellcheck source=lib/ort-runtime-bundle.sh
source "${script_dir}/lib/ort-runtime-bundle.sh"
if [ "$#" -ne 3 ]; then
    printf 'Usage: %s PACKAGE_DIR x64|arm64 nvidia|amd\n' "$0" >&2
    exit 2
fi
package_dir="$(realpath -e "$1")"
case "$3" in
    nvidia) kind=cuda ;;
    amd) kind=migraphx ;;
    *) echo 'unsupported GPU vendor' >&2; exit 2 ;;
esac
case "$2" in x64|arm64) ;; *) echo 'unsupported package architecture' >&2; exit 2 ;; esac
if [ "$3" = amd ] && [ "$2" = arm64 ]; then
    echo 'Linux arm64 ROCm packages are not supported' >&2
    exit 2
fi
gpu_check_load_package_helpers
# shellcheck source=/dev/null
source "$(antfrastructure_path linux/scripts/06-packaging/ort-package-proof.sh)"
# shellcheck source=/dev/null
source "$(antfrastructure_path linux/scripts/01-core/platform.sh)"
verify_locked_files="$(antfrastructure_path shared/python/verify_locked_files.py)"
data_lock_fetcher="$(antfrastructure_path linux/scripts/lib/fetch-data-lock.py)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
tarball="$(gpu_package_only tarball "${package_dir}"/*.tar.gz)"
deb="$(gpu_package_only DEB "${package_dir}"/*.deb)"
appimage="$(gpu_package_only AppImage "${package_dir}"/*.AppImage)"
deb_arch="$(arch_normalize "$2")"
if [ "$(dpkg-deb --field "${deb}" Architecture)" != "$deb_arch" ] ||
   [ "$(dpkg-deb --field "${deb}" Package)" != oxidant ]; then
    echo 'GPU DEB package identity or architecture does not match its target' >&2
    exit 1
fi
case "$(dpkg-deb --field "${deb}" Version)" in
    *"+gpu-$3") ;;
    *) echo 'GPU DEB version does not match its vendor' >&2; exit 1 ;;
esac
model_lock="${KATAGLYPHIS_REPO_ROOT}/resources/models/models.lock"
locked_files="$(models_lock_files "$model_lock")"
model_file_args=()
while IFS= read -r name; do model_file_args+=(--file "$name"); done <<< "$locked_files"

# verify_format tar|deb|appimage FILE BUNDLE: BUNDLE is the application's directory inside the package.
verify_format() {
    local bundle
    gpu_package_open "$1" "$2" "$work"
    bundle="${GPU_PACKAGE_ROOT}/$3"
    ort_package_verify_gpu_tree --reject-invalid --reject-links --plugin-notices "${bundle}/${ORT_AMDGPU_EP_NOTICES}" \
        "$kind" "$GPU_PACKAGE_ROOT" "${bundle}/lib" "${bundle}/licenses/onnxruntime" libonnxruntime.so libonnxruntime.so.1
    python3 -I "$verify_locked_files" --root "$GPU_PACKAGE_ROOT" --directory "${bundle}/resources/models" \
        --fetcher "$data_lock_fetcher" --lock "$model_lock" "${model_file_args[@]}"
    rm -rf -- "$GPU_PACKAGE_ROOT"
}

verify_format tar "$tarball" oxidant
verify_format deb "$deb" opt/oxidant
verify_format appimage "$appimage" usr/lib/oxidant
printf 'Finished %s package payloads match the chain wheel and locked model and exclude host runtimes\n' "$3"
