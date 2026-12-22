#!/usr/bin/env bash
# Mutation tests for the candidate package verification wiring.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/antfrastructure.sh
source "${here}/../lib/antfrastructure.sh"
# shellcheck source=third_party/ANTfrastructure/linux/scripts/tests/test-harness.sh
source "$(antfrastructure_path linux/scripts/tests/test-harness.sh)"
t_skip_unless "dpkg-deb, which builds the .deb fixture" command -v dpkg-deb
shared_verify="$(antfrastructure_path shared/python/verify_locked_files.py)"
shared_scripts="$(antfrastructure_path linux/scripts)"
real_python="$(command -v python3)"
unset KATAGLYPHIS_REPO_ROOT
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
hub="${work}/hub/linux/scripts/06-packaging"
mkdir -p "$hub" "${work}/hub/linux/scripts/01-core" "${work}/hub/linux/scripts/lib" "${work}/hub/shared/python" "${work}/bin" "${work}/packages" "${work}/tree/oxidant/lib" "${work}/tree/oxidant/licenses/onnxruntime" "${work}/tree/oxidant/resources/models" "${work}/source/scripts/linux/lib" "${work}/source/resources/models"
cp "$shared_verify" "${work}/hub/shared/python/verify_locked_files.py"
cp "${shared_scripts}/lib/"{fetch-data-lock.py,gpu-profile-env.sh,log-bootstrap.sh} "${work}/hub/linux/scripts/lib/"
cp "${shared_scripts}/06-packaging/"{ort-package-proof,ort-runtime-bundle}.sh "$hub/"
cp "${here}/../verify-gpu-packages.sh" "${work}/source/scripts/linux/"
cp "${here}/../lib/antfrastructure.sh" "${here}/../lib/renovate-git-mode.sh" "${here}/../lib/models-lock.sh" "${here}/../lib/gpu-check-common.sh" \
    "${here}/../lib/ort-runtime-bundle.sh" "${work}/source/scripts/linux/lib/"
# The image's plugin tree: the module, its licence texts and its provenance.
notices=licenses/onnxruntime-ep-amdgpu
mkdir -p "${work}/ep/lib" "${work}/ep/licenses/onnxruntime-ep-amdgpu" "${work}/ep/licenses/fmt" "${work}/appimage-notices"
printf 'plugin\n' > "${work}/ep/lib/libmigraphx-ep.so"
printf 'plugin license\n' > "${work}/ep/licenses/onnxruntime-ep-amdgpu/LICENSE"
printf 'seed license\n' > "${work}/ep/licenses/fmt/LICENSE.rst"
printf 'onnxruntime-ep-amdgpu fixture\n' > "${work}/ep/provenance.txt"
export ORT_AMDGPU_EP_ROOT="${work}/ep"
stage_notices() { rm -rf "$1"; mkdir -p "$1"; cp -a "${work}/ep/licenses" "${work}/ep/provenance.txt" "$1/"; }
for name in deim_dfine_n_coco.onnx deim_dfine_n_coco.LICENSE deim_dfine_n_coco.NOTICE; do
    printf 'fixture %s\n' "$name" > "${work}/tree/oxidant/resources/models/$name"
    printf '%s  %s  https://example.invalid/%s\n' \
        "$(sha256sum "${work}/tree/oxidant/resources/models/$name" | cut -d ' ' -f1)" "$name" "$name" \
        >> "${work}/source/resources/models/models.lock"
done
export REAL_PYTHON="$real_python" FIXTURE_APPIMAGE_TREE="${work}/appimage-tree"
cat > "${work}/hub/linux/scripts/01-core/platform.sh" <<'STUB'
arch_normalize() { case "$1" in x64) echo amd64 ;; arm64) echo arm64 ;; *) return 1 ;; esac; }
STUB
touch "${hub}/stage-ort-wheel-licenses.py"
cat > "${work}/bin/python3" <<'STUB'
#!/usr/bin/env bash
if [ "$1" = -I ]; then exec "$REAL_PYTHON" "$@"; fi
shift
destination=
strip_seen=false
exact=false
while [ "$#" -gt 0 ]; do
    case "$1" in
        --destination) destination="$2"; shift 2 ;;
        --library) [ "$(cat "$2")" = "${2##*/}" ] || exit 1; shift 2 ;;
        --wheel-dir) shift 2 ;;
        --strip) [ -n "$2" ] || exit 1; strip_seen=true; shift 2 ;;
        --require-unstripped) exact=true; shift ;;
        *) exit 1 ;;
    esac
done
[ "$strip_seen" = true ] || exit 1
# Exact bytes hold for the NVIDIA prefix only: the image strips the CPU core an AMD package carries.
[ "$exact" = "$FIXTURE_EXACT_WHEEL" ] || exit 1
mkdir -p "$destination/licenses/onnxruntime"
printf 'license\n' > "$destination/licenses/onnxruntime/LICENSE"
printf 'notices\n' > "$destination/licenses/onnxruntime/ThirdPartyNotices.txt"
STUB
chmod +x "${work}/bin/python3"
export PATH="${work}/bin:${PATH}" ANTFRASTRUCTURE_DIR="${work}/hub"
bundle="${work}/tree/oxidant"
# The wheel stub accepts a library whose text is its name; the plugin is compared with the image's module instead.
write_library() { printf '%s\n' "${1##*/}" > "$1"; }
write_library "${bundle}/lib/libonnxruntime.so"
write_library "${bundle}/lib/libonnxruntime.so.1"
printf 'license\n' > "${work}/tree/oxidant/licenses/onnxruntime/LICENSE"
printf 'notices\n' > "${work}/tree/oxidant/licenses/onnxruntime/ThirdPartyNotices.txt"
cat > "${work}/packages/test.AppImage" <<'APPIMAGE'
#!/usr/bin/env bash
set -euo pipefail
[[ "$#" = 1 && "$1" = --appimage-extract ]]
mkdir -p squashfs-root/usr/lib
cp -a "$FIXTURE_APPIMAGE_TREE" squashfs-root/usr/lib/oxidant
APPIMAGE
chmod +x "${work}/packages/test.AppImage"
pack_deb() {
    local root
    root="$(mktemp -d "${work}/deb.XXXXXX")"
    mkdir -p "$root/DEBIAN" "$root/opt/oxidant"
    cp -a "${work}/tree/oxidant/." "$root/opt/oxidant/"
    printf 'Package: %s\nVersion: %s\nArchitecture: %s\nMaintainer: Test <test@example.invalid>\nDescription: GPU package fixture\n' \
        "${deb_package:-oxidant}" "${deb_version:-1.0+gpu-$vendor}" "${deb_arch:-amd64}" > "$root/DEBIAN/control"
    dpkg-deb --root-owner-group --build "$root" "${work}/packages/test.deb" >/dev/null
}
pack_one() {
    case "$1" in
        tar) tar -czf "${work}/packages/test.tar.gz" -C "${work}/tree" oxidant ;;
        deb) pack_deb ;;
        appimage) rm -rf -- "$FIXTURE_APPIMAGE_TREE"; cp -a "$bundle" "$FIXTURE_APPIMAGE_TREE" ;;
    esac
}
check() { bash "${work}/source/scripts/linux/verify-gpu-packages.sh" "${work}/packages" "$1" "$2" >"${work}/check.log" 2>&1; }
# refused WHAT COMMAND...: COMMAND changes the tree; each format alone is packed from that and must be refused.
refused() {
    local what="$1" format
    shift
    for format in tar deb appimage; do
        cp -a "${work}/tree" "${work}/kept"
        "$@"
        pack_one "$format"
        rm -rf -- "${work}/tree"
        mv -- "${work}/kept" "${work}/tree"
        if check x64 "$vendor"; then echo "${what} was accepted in the ${vendor} ${format}" >&2; exit 1; fi
        pack_one "$format"
    done
}
change() { printf 'changed\n' > "$1"; }
link_core() { mkdir "${bundle}/lib/moved"; mv "${bundle}/lib/libonnxruntime.so.1" "${bundle}/lib/moved/"; ln -s moved/libonnxruntime.so.1 "${bundle}/lib/libonnxruntime.so.1"; }
shared_provider="${bundle}/lib/libonnxruntime_providers_shared.so"
for vendor in nvidia amd; do
    case "$vendor" in
        nvidia)
            host=libcuda.so.1 provider=libonnxruntime_providers_cuda.so
            export FIXTURE_EXACT_WHEEL=true
            write_library "$shared_provider"
            write_library "${bundle}/lib/${provider}" ;;
        amd)
            host=libamdhip64.so.7 provider=libmigraphx-ep.so
            export FIXTURE_EXACT_WHEEL=false
            stage_notices "${bundle}/${notices}"
            cp "${work}/ep/lib/${provider}" "${bundle}/lib/${provider}" ;;
    esac
    for format in tar deb appimage; do pack_one "$format"; done
    check x64 "$vendor" || { cat "${work}/check.log" >&2; echo "valid ${vendor} candidate was rejected" >&2; exit 1; }
    deb_arch=arm64 pack_deb
    if check x64 "$vendor"; then echo 'wrong DEB architecture was accepted' >&2; exit 1; fi
    if [ "$vendor" = nvidia ]; then
        check arm64 "$vendor" || { echo 'valid arm64 NVIDIA candidate was rejected' >&2; exit 1; }
    elif check arm64 "$vendor"; then
        echo 'arm64 AMD candidate was accepted' >&2; exit 1
    fi
    deb_package=other pack_deb
    if check x64 "$vendor"; then echo 'wrong DEB identity was accepted' >&2; exit 1; fi
    deb_version=1.0+gpu-other pack_deb
    if check x64 "$vendor"; then echo 'wrong DEB vendor version was accepted' >&2; exit 1; fi
    pack_deb
    for model in deim_dfine_n_coco.onnx deim_dfine_n_coco.LICENSE deim_dfine_n_coco.NOTICE; do
        refused "a missing ${model}" rm "${bundle}/resources/models/${model}"
        refused "a changed ${model}" change "${bundle}/resources/models/${model}"
    done
    refused 'a missing provider' rm "${bundle}/lib/${provider}"
    refused 'a changed provider' change "${bundle}/lib/${provider}"
    refused 'an additional changed ORT provider' change "${bundle}/lib/libonnxruntime_providers_unexpected.so"
    refused 'a linked ORT core' link_core
    refused 'a bundled host runtime' touch "${bundle}/lib/${host}"
    refused 'a changed notice' change "${bundle}/licenses/onnxruntime/LICENSE"
    if [ "$vendor" = nvidia ]; then rm "$shared_provider" "${bundle}/lib/${provider}"; continue; fi
    refused 'an in-tree provider' write_library "$shared_provider"
    for text in licenses/onnxruntime-ep-amdgpu/LICENSE licenses/fmt/LICENSE.rst provenance.txt; do
        refused "a missing plugin text ${text}" rm "${bundle}/${notices}/${text}"
        refused "a changed plugin text ${text}" change "${bundle}/${notices}/${text}"
    done
    refused 'a linked plugin text' ln -sf "${work}/ep/provenance.txt" "${bundle}/${notices}/provenance.txt"
done
if check x64 invalid; then echo 'unknown GPU vendor was accepted' >&2; exit 1; fi
printf 'GPU package verification mutation tests passed\n'
