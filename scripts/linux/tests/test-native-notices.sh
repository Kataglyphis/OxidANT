#!/usr/bin/env bash
# Runs package-linux.sh's list_native_libraries on a stand-in bundle with the real inventory and catalogue; dpkg is a stand-in, and no package is built.
set -u
# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"
package_script="${tests_dir}/../package-linux.sh"
python="${PYTHON:-$(command -v python3)}"
bundle="${work}/oxidant"
distro="${work}/distro"
mkdir -p "${work}/bin" "${work}/compiler" "${distro}" "${bundle}/lib/gstreamer-1.0" "${bundle}/lib/glibc" \
    "${bundle}/licenses/onnxruntime" "${bundle}/licenses/onnxruntime-ep-amdgpu"
elf() { local file; for file in "$@"; do printf '\177ELF' > "${file}"; done; }

# Ubuntu's libraries, their packages as dpkg names them, and the image's documentation of them.
printf '%s\n' 'libc.so.6 libc6 2.43-2ubuntu2.9 glibc' 'ld-linux-x86-64.so.2 libc6 2.43-2ubuntu2.9 glibc' \
    'libgtk-4.so.1 libgtk-4-1 4.22.1-1 gtk4' > "${work}/packages"
while read -r file package _; do
    elf "${distro}/${file}"
    mkdir -p "${work}/doc/${package}"
    printf 'terms of %s\n' "${package}" > "${work}/doc/${package}/copyright"
done < "${work}/packages"
printf '#!/usr/bin/env bash\nawk -v file="${2##*/}" '"'"'$1 == file { print $2 ":amd64: /" file; found = 1 } END { exit !found }'"'"' %q\n' \
    "${work}/packages" > "${work}/bin/fake-dpkg"
printf '#!/usr/bin/env bash\nawk -v package="${!#}" '"'"'$2 == package { printf "%%s %%s %%s", $3, $4, $3; exit }'"'"' %q\n' \
    "${work}/packages" > "${work}/bin/fake-dpkg-query"
# The reader as the package calls it, but with the stand-ins; its arguments are kept.
printf '#!/usr/bin/env bash\nprintf "%%s " "$@" > %q\nexec %q "$@" --dpkg %q --dpkg-query %q --doc-root %q --common-licenses %q\n' \
    "${work}/args" "${python}" "${work}/bin/fake-dpkg" "${work}/bin/fake-dpkg-query" "${work}/doc" "${work}/none" > "${work}/bin/python3"
chmod +x "${work}/bin/"*

elf "${bundle}/oxidant.bin" "${bundle}/ld-linux-x86-64.so.2" "${bundle}/lib/glibc/libc.so.6" "${bundle}/lib/libgtk-4.so.1" \
    "${bundle}/lib/libstdc++.so.6" "${work}/compiler/libstdc++.so.6" "${distro}/libstdc++.so.6" "${bundle}/lib/libgstreamer-1.0.so.0" \
    "${bundle}/lib/gstreamer-1.0/libgstapp.so" "${bundle}/lib/gstreamer-1.0/libgstgtk4.so" "${bundle}/lib/liborc-0.4.so.0" \
    "${bundle}/lib/libavcodec.so.63" "${bundle}/lib/libonnxruntime.so.1" "${bundle}/lib/libmigraphx-ep.so"
for text in LICENSE licenses/onnxruntime/LICENSE licenses/onnxruntime/ThirdPartyNotices.txt; do printf 'terms\n' > "${bundle}/${text}"; done

list() {
    (
        # shellcheck disable=SC2030  # the stand-ins are for this call alone
        export PATH="${work}/bin:${PATH}"
        # shellcheck disable=SC2034  # read by list_native_libraries
        REPO_ROOT="${1:?}"
        export KATAGLYPHIS_IMAGE_VERSIONS="${work}/${image_versions:-no-image.env}"
        hub() { antfrastructure_path "linux/scripts/06-packaging/$1"; }
        eval "$(t_fn_src "${package_script}" list_native_libraries)"
        list_native_libraries "${bundle}" "${work}/compiler" "${distro}"
    )
}
repo="${KATAGLYPHIS_REPO_ROOT}"

t_case 'each library is listed with its license, and each GNU or Mozilla one with the source of its version'
t_assert_rc 0 list "${repo}"
t_assert_contains "$(cat "${work}/args")" '--dpkg dpkg '
t_assert_ok "${python}" - "${bundle}/licenses/third-party-inventory.json" "$(antfrastructure_path linux/scripts/06-packaging)" <<'PY'
import json
import re
import sys

sys.path.insert(0, sys.argv[2])
from third_party_notices_core import SOURCE_LICENSE

with open(sys.argv[1], encoding="utf-8") as stream:
    listed = {item["id"]: item for item in json.load(stream)["components"]}
assert set(listed) == {"deb-libc6", "deb-libgtk-4-1", "ffmpeg", "gcc-runtime", "gst-plugin-gtk4", "gstreamer", "libvpl", "onnxruntime",
                       "onnxruntime-ep-amdgpu", "orc"}, sorted(listed)
assert listed["deb-libc6"]["source"] == "https://launchpad.net/ubuntu/+source/glibc/2.43-2ubuntu2.9"
assert listed["deb-libc6"]["files"] == ["ld-linux-x86-64.so.2", "lib/glibc/libc.so.6"]
named = {key: item for key, item in listed.items() if key.startswith("deb-") or SOURCE_LICENSE.search(item["license"])}
assert {"ffmpeg", "gcc-runtime", "gst-plugin-gtk4", "gstreamer"} <= set(named), sorted(named)
for key, item in named.items():
    version = re.sub(r"^[nv]", "", item["version"])
    assert item["source"].startswith("https://") and version in item["source"], item
PY

version_of() { "${python}" -c 'import json, sys; print(next(c["version"] for c in json.load(open(sys.argv[1]))["components"] if c["id"] == sys.argv[2]))' "${bundle}/licenses/third-party-inventory.json" "$1"; }
t_case 'without an image the pinned recipe gives the versions'
t_assert_eq "$(sed -n 's/^ONNXRUNTIME_VERSION=//p' "$(antfrastructure_path linux/scripts/01-core/versions.env)")" "$(version_of onnxruntime)"

t_case 'an image older than the pinned recipe gives its own versions, also for a library linked into another'
printf 'ONNXRUNTIME_VERSION=v1.31.1\nLIBVPL_VERSION=2.0.7\n' > "${work}/image.env"
image_versions=image.env t_assert_rc 0 list "${repo}"
t_assert_eq v1.31.1 "$(version_of onnxruntime)"
t_assert_contains "$(cat "${bundle}/licenses/THIRD-PARTY-NOTICES.txt")" 'Source: https://github.com/microsoft/onnxruntime/tree/v1.31.1, '
t_assert_eq 2.0.7 "$(version_of libvpl)"

t_case 'a version that no address was given for stops the package'
printf 'ONNXRUNTIME_VERSION=v1.0.7\n' > "${work}/unknown.env"
image_versions=unknown.env suite_run list "${repo}"
t_assert_eq 1 "$(cat "${work}/rc")"
t_assert_contains "$(cat "${work}/out")" 'the package has v1.0.7'

# inventory_without FIND: a checkout whose inventory has lost the lines with FIND.
inventory_without() {
    mkdir -p "${work}/repo/packaging/third-party"
    grep -vF -- "$1" "${repo}/packaging/third-party/components.json" > "${work}/repo/packaging/third-party/components.json"
}
t_case 'a library without the source of its version stops the package'
inventory_without 'video/gtk4'
suite_run list "${work}/repo"
t_assert_eq 1 "$(cat "${work}/rc")"
t_assert_contains "$(cat "${work}/out")" 'gst-plugin-gtk4 (MPL-2.0)'

t_case 'a library that has neither a row nor a Debian package stops the package'
elf "${bundle}/lib/libmystery.so.1"
suite_run list "${repo}"
t_assert_eq 1 "$(cat "${work}/rc")"
t_assert_contains "$(cat "${work}/out")" 'libmystery.so.1'

t_case 'the package lists what the closure copied, before it is packed'
after() { awk -v first="$1" -v then="$2" 'index($0, first) { seen = 1 } index($0, then) && seen { found = 1 } END { exit !found }' "${package_script}"; }
t_assert_ok after '"${closure[@]}" --ldconfig' 'list_native_libraries "${bundle}" "$(cxx_dir libstdc++.so.6)" "${library_dirs[@]}" "/usr/lib/$(uname -m)-linux-gnu"'
t_assert_ok after 'list_native_libraries "${bundle}"' 'pack_format "${format}"; done'
t_summary
