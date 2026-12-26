#!/usr/bin/env bash
# Runs package-linux.sh's pack_format on a stand-in bundle, and checks which steps stage the texts; no real packager or build runs.
set -u
# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"
package_script="${tests_dir}/../package-linux.sh"
texts=(LICENSE licenses/cargo/manifest.json licenses/cargo/one@1.0/LICENSE licenses/onnxruntime/LICENSE
    licenses/onnxruntime/ThirdPartyNotices.txt licenses/onnxruntime-ep-amdgpu/provenance.txt
    resources/models/model.LICENSE resources/models/model.NOTICE)
for text in "${texts[@]}"; do
    mkdir -p "$(dirname "${work}/stage/oxidant/${text}")"
    printf 'text of %s\n' "${text}" > "${work}/stage/oxidant/${text}"
done
printf 'model\n' > "${work}/stage/oxidant/resources/models/model.onnx"

# Each packager below packs a copy of the bundle without the file ${DROP} names.
hub_dir="$(antfrastructure_path linux/scripts/06-packaging)"
{
    printf 'set -euo pipefail\nREPO_ROOT=%q hub_dir=%q\n' "${work}/stage/oxidant" "${hub_dir}"
    printf 'work=%q bundle=%q out=%q\n' "${work}/stage" "${work}/stage/oxidant" "${work}/out"
    t_fn_src "${package_script}" pack_format
    cat <<'WORKER'
binary=oxidant arch=x64 tarball="${out}/oxidant.tar.gz"
hub() { printf '%s\n' "${hub_dir}/$1"; }
copy_bundle() {
    rm -rf "${out:?}/root"
    mkdir -p "$(dirname "${out}/root/$1")"
    cp -a "${bundle}" "${out}/root/$1"
    rm -f "${out}/root/$1/${DROP:-none}"
}
tar() { copy_bundle oxidant; command tar -C "${out}/root" -czf "${tarball}" oxidant; }
report() { APP_PACKAGING_ARTIFACT="$1" APP_PACKAGING_PREFIX="$2"; }
app_packaging_package_linux_bundle_deb() { copy_bundle opt/oxidant; report "${out}/root" opt/oxidant; }
app_packaging_package_linux_bundle_flatpak() { copy_bundle files/lib/oxidant; report "${out}/root" files/lib/oxidant; }
app_packaging_package_linux_bundle_appimage() {
    copy_bundle usr/lib/oxidant
    printf '#!/bin/sh\n[ "$*" = --appimage-extract ] && cp -a "%s" squashfs-root\n' "${out}/root" > "${out}/oxidant.AppImage"
    chmod +x "${out}/oxidant.AppImage"
    report "${out}/oxidant.AppImage" usr/lib/oxidant
}
mkdir -p "${out}"
pack_format "$1"
WORKER
} > "${work}/worker"

for format in tar deb appimage flatpak; do
    t_case "the ${format} is packed and read back whole, and a lost text fails it"
    t_assert_ok bash "${work}/worker" "${format}"
    for text in "${texts[@]}"; do
        DROP="${text}" t_assert_fails bash "${work}/worker" "${format}"
    done
done
t_case 'an unknown format is refused'
t_assert_eq 2 "$(t_rc bash "${work}/worker" rpm)"

# assert_steps LITERAL...: the packaging script takes each step.
assert_steps() {
    local step
    for step in "$@"; do t_assert_contains "$(cat "${package_script}")" "${step}"; done
}
t_case 'the bundle gets the project license, the wheel texts and the reviewed crate texts'
assert_steps 'app_packaging_stage_project_license "${REPO_ROOT}/LICENSE" "${bundle}"' \
    'stage_ort_wheel_licenses "${bundle}"' \
    'python3 "$(hub stage-cargo-licenses.py)" --workspace "${REPO_ROOT}" --root-package kataglyphis_cli' \
    '--policy "${REPO_ROOT}/packaging/cargo-license-policy.json" --output-dir "${bundle}/licenses/cargo"'
t_case 'the list of native libraries comes after the project license that it names'
order="$(grep -oE '^(app_packaging_stage_project_license|list_native_libraries) ' "${package_script}")"
t_assert_eq $'app_packaging_stage_project_license \nlist_native_libraries ' "${order}"
t_case "glibc stays out of lib/, and each GPU variant's launcher asks for its own card"
assert_steps ' --glibc-system)' \
    'case "${ort_variant}" in cpu) default_device="" ;; nvidia) default_device=cuda ;; amd) default_device=migraphx ;; esac' \
    'stage_launcher "${bundle}" "${binary}" "${default_device}"'
t_case "the AMD variant takes the CPU ONNX Runtime, leaves the plugin's bytes alone and stages its texts"
assert_steps 'cpu|amd) ort_dir="${ORT_LIB_LOCATION:-/usr/local/lib/onnxruntime-cpu/lib}" ;;' \
    'closure+=(--protect "lib/${ORT_AMDGPU_EP_MODULE}")' \
    '[ "${ort_variant}" != amd ] || stage_plugin_ep_notices "$(ort_amdgpu_ep_root)" "${bundle}/${ORT_AMDGPU_EP_NOTICES}"' \
    '[ "${ort_variant}" != amd ] || census+=(--library-path lib/glibc:lib)' \
    'bash "$(hub check-ort-provenance.sh)" "${census[@]}" "${bundle}"'
t_summary
