#!/usr/bin/env bash
# The CLI with its GStreamer, ONNX Runtime, model and C library; GPU variants also need the vendor runtime on the host.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${SCRIPT_DIR}/lib/antfrastructure.sh"
# shellcheck source=lib/cli-args.sh
source "${SCRIPT_DIR}/lib/cli-args.sh"
# shellcheck source=lib/container-guard.sh
source "${SCRIPT_DIR}/lib/container-guard.sh"
require_container_run

usage() {
    cat >&2 <<'USAGE'
usage: package-linux.sh --binary-path FILE --version V --arch x64|arm64 [options]

  --binary NAME          command the packages install (default: oxidant)
  --binary-path FILE     the release kataglyphis_cli
  --version V            package version
  --arch x64|arm64       package architecture
  --platform P           only names the tarball, e.g. linux/amd64
  --package-types CSV    tar,deb,appimage,flatpak (default: all four)
  --ort-variant NAME     cpu (default), nvidia or amd; GPU variants require host runtimes
  --desktop-file FILE    desktop entry (default: packaging/linux/oxidant.desktop)
  --icon-file FILE       icon (default: images/logo.png)
  --out DIR              where the packages land (default: dist)

Run inside the family Linux CI image, from the repository root.
USAGE
}

binary=oxidant
binary_path=""
version=""
arch=""
platform=""
package_types="tar,deb,appimage,flatpak"
ort_variant=cpu
desktop_file="${REPO_ROOT}/packaging/linux/oxidant.desktop"
icon_file="${REPO_ROOT}/images/logo.png"
out_dir="${REPO_ROOT}/dist"
unknown_with_usage() {
    printf 'unknown argument: %s\n' "$1" >&2
    usage
    exit 2
}
cli_args_parse '' usage unknown_with_usage --binary=binary --binary-path=binary_path --version=version --arch=arch \
    --platform=platform --package-types=package_types --ort-variant=ort_variant --desktop-file=desktop_file \
    --icon-file=icon_file --out=out_dir -- "$@"
desktop_file="$(realpath "${desktop_file}")"
icon_file="$(realpath "${icon_file}")"
[ -x "${binary_path}" ] || { printf 'no executable --binary-path: %s\n' "${binary_path:-<empty>}" >&2; exit 2; }
[ -n "${version}" ] || { printf -- '--version is required\n' >&2; exit 2; }
case "${ort_variant}" in
    cpu) ;;
    nvidia|amd)
        # Flatpak cannot be assumed to expose host CUDA/ROCm libraries.
        read -r -a requested_formats <<< "${package_types//,/ }"
        for format in "${requested_formats[@]}"; do
            [ "${format}" != flatpak ] || { printf 'GPU variants do not support flatpak host runtimes\n' >&2; exit 2; }
        done
        version="${version}+gpu-${ort_variant}"
        ;;
    *) printf 'unknown --ort-variant: %s\n' "${ort_variant}" >&2; exit 2 ;;
esac
# The image's login shell exports ARCH as uname -m spells it, so the lanes' --arch "${ARCH}" arrives that way.
case "${arch}" in
    x64|x86_64|amd64) arch=x64 ;;
    arm64|aarch64) arch=arm64 ;;
    *) printf -- '--arch must be x64 or arm64, not %s\n' "${arch:-<empty>}" >&2; exit 2 ;;
esac
if [ "${arch}" = arm64 ] && [ "${ort_variant}" = amd ]; then
    printf 'Linux arm64 ROCm GPU packages are not supported by this build matrix\n' >&2
    exit 2
fi
mkdir -p "${out_dir}"
out_dir="$(realpath "${out_dir}")"

hub() { antfrastructure_path "linux/scripts/06-packaging/$1"; }

# list_native_libraries BUNDLE LIB_DIR...: the hub's reader writes licenses/THIRD-PARTY-NOTICES.txt; it fails on a library without a row, a Debian package or a source address.
list_native_libraries() {
    local bundle="$1" dir
    local -a search=()
    shift
    for dir in "$@"; do search+=(--search "${dir}"); done
    python3 -I "$(hub third_party_notices_tree.py)" --manifest "${REPO_ROOT}/packaging/third-party/components.json" \
        --root "${bundle}" --dest "${bundle}/licenses" --platform linux --repo "${REPO_ROOT}" --project OxidANT \
        --project-license LICENSE --versions-env "$(antfrastructure_path linux/scripts/01-core/versions.env)" \
        --dpkg dpkg "${search[@]}"
}

# Container-native: the bind mount refuses the chmod and utime the packers need.
work="${KATAGLYPHIS_PACKAGING_WORKDIR:-/tmp/packaging-work}"
bundle="${work}/${binary}"
rm -rf "${bundle}"
mkdir -p "${bundle}/lib/gstreamer-1.0"
install -m 0755 "${binary_path}" "${bundle}/${binary}"

# The GUI's pipeline, crates/media's session (crates/media/src/capture.rs), and autovideosrc's camera and test sources.
plugins=(coreelements app videoconvertscale autodetect video4linux2 videotestsrc)
elements=(appsink autovideosrc v4l2src videoconvert videoscale videotestsrc)
gst_copy=(copy --dest "${bundle}/lib/gstreamer-1.0" --plugin-dir "$(pkg-config --variable=pluginsdir gstreamer-1.0)")
gtk_plugin="$(gst-inspect-1.0 gtk4paintablesink | awk '$1 == "Filename" { print $2; exit }')"
[ -f "${gtk_plugin}" ] || { printf 'gtk4paintablesink is missing from this image\n' >&2; exit 1; }
gst_copy+=(--plugin-dir "$(dirname "${gtk_plugin}")")
plugins+=(gtk4)
elements+=(gtk4paintablesink)
for plugin in "${plugins[@]}"; do gst_copy+=(--plugin "${plugin}"); done
bash "$(hub gstreamer-bundle.sh)" "${gst_copy[@]}"

# GPU variants carry their provider, while the driver and vendor runtime remain host prerequisites.
# shellcheck source=lib/ort-runtime-bundle.sh
source "${SCRIPT_DIR}/lib/ort-runtime-bundle.sh"
case "${ort_variant}" in
    # AMD's plugin module loads into the CPU build: the rocm image has no GPU ONNX Runtime.
    cpu|amd) ort_dir="${ORT_LIB_LOCATION:-/usr/local/lib/onnxruntime-cpu/lib}" ;;
    nvidia) ort_dir="${GPU_ORT_LIB_LOCATION:-/usr/local/lib/onnxruntime-gpu/lib}" ;;
esac
stage_ort_runtime "${bundle}/lib" "${ort_dir}" "${ort_variant}"

# The compiler's own runtime: the image also carries an older distro libstdc++.
cxx_dir() { dirname "$("${CXX:-g++}" -print-file-name="$1")"; }
closure=(--bundle "${bundle}" --lib-dir "${bundle}/lib" --relocatable --protect 'lib/libonnxruntime*'
    --from "libonnxruntime*=${ort_dir}" --from "libstdc++.so.6=$(cxx_dir libstdc++.so.6)"
    --from "libgcc_s.so.1=$(cxx_dir libgcc_s.so.1)" --no-default-system)
# glibc stays the system's; bundle-loader.sh carries a copy for older hosts.
glibc=(libc.so.6 libm.so.6 libmvec.so.1 libpthread.so.0 libdl.so.2 librt.so.1 libresolv.so.2 libutil.so.1
    libanl.so.1 libnsl.so.1 'libnss_*.so.2' 'ld-linux*.so*')
for soname in "${glibc[@]}"; do
    closure+=(--system "${soname}")
done
# The package must not copy a driver or silently substitute an image's SDK libraries.
case "${ort_variant}" in
    nvidia)
        for soname in 'libcuda.so.*' 'libcudart.so.*' 'libcublas.so.*' 'libcublasLt.so.*' 'libcurand.so.*'; do
            closure+=(--system "${soname}")
        done
        ;;
    amd)
        for soname in 'libamdhip64.so.*' 'libmigraphx_c.so.*'; do
            closure+=(--system "${soname}")
        done
        # The package check compares the module with the image's, so the closure must not patch it.
        closure+=(--protect "lib/${ORT_AMDGPU_EP_MODULE}")
        ;;
esac
# The image reaches these only through ld.so.conf, which no target has.
library_dirs=("$(pkg-config --variable=libdir gstreamer-1.0)" "$(pkg-config --variable=libdir gtk4)" /opt/gstreamer/lib /opt/ffmpeg/lib /opt/libcamera/lib)
for dir in "${library_dirs[@]}"; do
    closure+=(--search "${dir}")
done
bash "$(hub elf-closure.sh)" "${closure[@]}" --ldconfig
# Match the delivered ORT bytes before using the wheel's original notices.
# shellcheck source=third_party/ANTfrastructure/linux/scripts/06-packaging/ort-wheel-licenses.sh
source "$(antfrastructure_path linux/scripts/06-packaging/ort-wheel-licenses.sh)"
stage_ort_wheel_licenses "${bundle}"
# The plugin is no wheel's: its texts come from the image's plugin tree.
[ "${ort_variant}" != amd ] || stage_plugin_ep_notices "$(ort_amdgpu_ep_root)" "${bundle}/${ORT_AMDGPU_EP_NOTICES}"
bash "$(hub bundle-loader.sh)" --beside "${bundle}" "${bundle}/lib" "${binary}"
if [ "${ort_variant}" != cpu ]; then
    case "${ort_variant}" in nvidia) default_device=cuda ;; amd) default_device=migraphx ;; esac
    configure_gpu_launcher "${bundle}/${binary}" "${default_device}"
fi
bash "${SCRIPT_DIR}/fetch-models.sh" --dest "${bundle}/resources/models"

# Proof before packing: non-system ELF dependencies resolve inside, ORT is the chain's, and each element loads from the bundle.
bash "$(hub elf-closure.sh)" "${closure[@]}" --check
# AMD's module stays the image's bytes, so it has no run path: the census is told the launcher's library path instead.
census=()
[ "${ort_variant}" != amd ] || census+=(--library-path lib/glibc:lib)
bash "$(hub check-ort-provenance.sh)" "${census[@]}" "${bundle}"
bash "$(hub gstreamer-bundle.sh)" check --plugins "${bundle}/lib/gstreamer-1.0" --lib-dir "${bundle}/lib" "${elements[@]}"
# The compiler's own runtime comes first, as in the closure; the last folder has Ubuntu's libraries.
list_native_libraries "${bundle}" "$(cxx_dir libstdc++.so.6)" "${library_dirs[@]}" "/usr/lib/$(uname -m)-linux-gnu"
# A scrubbed environment, so nothing of the image's GStreamer or ORT setup reaches the run.
for command in --help onnx-runtime media-check; do
    env -i HOME="${work}/home" PATH=/usr/bin:/bin "${bundle}/${binary}" "${command}" >/dev/null
done
printf 'bundle %s: %s\n' "${bundle}" "$(du -sh "${bundle}" | cut -f1)"

tarball="${out_dir}/${binary}-${version//\//-}${platform:+-${platform/\//_}}-${arch}.tar.gz"
export APP_PACKAGING_BUNDLE_DIR="${bundle}"
export APP_PACKAGING_VERSION="${version#v}"
export APP_PACKAGING_DESKTOP_FILE="${desktop_file}"
export APP_PACKAGING_ICON_FILE="${icon_file}"
export APP_PACKAGING_OUT_DIR="${out_dir}"
# glibc travels and the launcher picks it on an older host, so the C library is all a deb needs.
export APP_PACKAGING_DEB_DEPENDS="${APP_PACKAGING_DEB_DEPENDS:-libc6}"
# The GUI's camera; flatpak has no --device=video.
export KATAGLYPHIS_FLATPAK_FINISH_ARGS="${KATAGLYPHIS_FLATPAK_FINISH_ARGS---device=all}"
# shellcheck source=/dev/null
source "$(antfrastructure_path linux/scripts/lib/app-packaging.sh)"
app_packaging_stage_project_license "${REPO_ROOT}/LICENSE" "${bundle}"
case "${arch}" in x64) rust_target=x86_64-unknown-linux-gnu ;; arm64) rust_target=aarch64-unknown-linux-gnu ;; esac
# The packaging container may not have extracted every crate the shipped CLI's target graph names.
cargo fetch --locked --manifest-path "${REPO_ROOT}/Cargo.toml" --target "${rust_target}"
python3 "$(hub stage-cargo-licenses.py)" --workspace "${REPO_ROOT}" --root-package kataglyphis_cli \
    --target "${rust_target}" --policy "${REPO_ROOT}/packaging/cargo-license-policy.json" --output-dir "${bundle}/licenses/cargo"
# pack_format FORMAT: writes one package, then finds the project's license and every text of the bundle in it.
pack_format() {
    local text
    local -a texts=("LICENSE=${REPO_ROOT}/LICENSE" "licenses=${bundle}/licenses")
    for text in "${bundle}"/resources/models/*.LICENSE "${bundle}"/resources/models/*.NOTICE; do
        texts+=("resources/models/${text##*/}=${text}")
    done
    case "$1" in
        tar)
            tar -C "${work}" -czf "${tarball}" "${binary}"
            APP_PACKAGING_ARTIFACT="${tarball}" APP_PACKAGING_PREFIX="${binary}" ;;
        deb|appimage|flatpak) "app_packaging_package_linux_bundle_$1" "${arch}" "${binary}" ;;
        *) printf 'unknown package type: %s\n' "$1" >&2; exit 2 ;;
    esac
    bash "$(hub verify-package-licenses.sh)" "${APP_PACKAGING_ARTIFACT}" "${texts[@]/#/${APP_PACKAGING_PREFIX}/}"
}
read -r -a formats <<< "${package_types//,/ }"
for format in "${formats[@]}"; do pack_format "${format}"; done
ls -l "${out_dir}"
