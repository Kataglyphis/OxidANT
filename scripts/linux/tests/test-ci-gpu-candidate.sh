#!/usr/bin/env bash
# ci-gpu-candidate.sh: the image first, the build as the image's user, then what the packaged program does without a card. Cargo, packaging and the program are stand-ins.
set -u

# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"
# shellcheck source=scripts/linux/tests/lib-fake-gpu.sh
source "${tests_dir}/lib-fake-gpu.sh"
repo="${work}/repo"
hub="${repo}/third_party/ANTfrastructure"
export CALLS="${work}/calls"
mkdir -p "${work}/bin" "${repo}/scripts/linux/lib" "${hub}/linux/scripts/06-packaging" "${hub}/linux/scripts/lib" "${hub}/shared/python"
cp "${tests_dir}/../ci-gpu-candidate.sh" "${repo}/scripts/linux/"
cp "${tests_dir}/../lib/gpu-check-common.sh" "${repo}/scripts/linux/lib/"
cp "${ANTFRASTRUCTURE_DIR}/linux/scripts/lib/"{gpu-variants,gpu-profile-env,log-bootstrap}.sh "${hub}/linux/scripts/lib/"
cp "${ANTFRASTRUCTURE_DIR}/shared/python/"{gpu_variants,verify_ort_profile}.py "${hub}/shared/python/"
cp -R "${ANTFRASTRUCTURE_DIR}/shared/contracts" "${hub}/shared/"

# stub PATH: a logged program; stdin is what else it does.
stub() {
    {
        printf '#!/bin/bash\nprintf "%%s %%s\\n" "${TEST_USER:-root} %s" "$*" >> "${CALLS}"\n' "${1##*/}"
        cat
    } > "$1"
    chmod +x "$1"
}
stub "${work}/bin/cargo" <<<''
stub "${work}/bin/chown" <<<''
stub "${work}/bin/runuser" <<<'[ "$1 $2 $3" = "-u kataglyphis --" ] && TEST_USER=kataglyphis exec "${@:4}"'
printf '#!/bin/bash\n[ -n "${TEST_USER:-}" ] && echo 1001 || echo 0\n' > "${work}/bin/id"
chmod +x "${work}/bin/id"
stub "${hub}/linux/scripts/06-packaging/check-gpu-image-runtime.sh" <<<'exit "${IMAGE_RC:-0}"'
stub "${repo}/scripts/linux/verify-gpu-packages.sh" <<<'exit "${PACKAGES_RC:-0}"'
fake_gpu_write_launcher "${work}/launcher" <<'LAUNCHER'
printf '%s oxidant %s %s\n' "${TEST_USER}" "${KATAGLYPHIS_ORT_DEVICE}" "${*//"${TMPDIR}"/TMP}" >> "${CALLS}"
fake_gpu_assert_unset KATAGLYPHIS_ONNX_MODEL ORT_DYLIB_PATH ORT_AMDGPU_EP_ROOT
case "${KATAGLYPHIS_ORT_DEVICE}" in
    cpu) fake_gpu_node_profile "$3_1.json" CPUExecutionProvider Conv ;;
    migraphx)
        printf 'ProviderUnavailable: MIGraphX failed to register: %s: no device\n' "${MODULE:-${here}/lib/libmigraphx-ep.so}"
        exit "${NAMED_RC:-1}" ;;
    auto) exit "${AUTO_RC:-0}" ;;
esac
LAUNCHER
stub "${repo}/scripts/linux/package-linux.sh" <<<'mkdir -p "${KATAGLYPHIS_PACKAGING_WORKDIR}/oxidant"
cp "${LAUNCHER}" "${KATAGLYPHIS_PACKAGING_WORKDIR}/oxidant/oxidant"'
export LAUNCHER="${work}/launcher"

# build VENDOR ARCH [NAME=VALUE...]: one container start, from a host with settings of its own.
build() {
    rm -rf -- "${work}/tmp"
    mkdir "${work}/tmp"
    : > "${CALLS}"
    suite_run env -u ANTFRASTRUCTURE_DIR -u KATAGLYPHIS_REPO_ROOT PATH="${work}/bin:${PATH}" TMPDIR="${work}/tmp" \
        ORT_DYLIB_PATH=/wrong ORT_AMDGPU_EP_ROOT=/wrong KATAGLYPHIS_ONNX_MODEL=/wrong \
        VERSION=1.2.3 CARGO_HOME="${work}/tmp/cargo" GPU_VENDOR="$1" GPU_ARCH="$2" "${@:3}" bash "${repo}/scripts/linux/ci-gpu-candidate.sh"
}
rc() { cat "${work}/rc"; }
calls() { sed "s#${work}/tmp#TMP#g; s#TMP/tmp\.[A-Za-z0-9]*#TMP/dir#g" "${CALLS}"; }
# expected VENDOR ARCH PLATFORM PROVIDER [LINE...]: a whole build in its order, with LINE... before the package check.
expected() {
    cat <<CALLS_OF_A_BUILD
root check-gpu-image-runtime.sh $4
root chown 1001:1001 TMP/cargo
root runuser -u kataglyphis -- bash scripts/linux/ci-gpu-candidate.sh
kataglyphis cargo test --locked -p kataglyphis_ort
kataglyphis cargo test --locked -p kataglyphis_inference --lib device_tests
kataglyphis cargo test --locked -p kataglyphis_inference --test gpu_request
kataglyphis cargo build --locked --release -p kataglyphis_cli
kataglyphis package-linux.sh --binary-path target/release/kataglyphis_cli --version 1.2.3 --arch $2 --platform $3 --package-types tar,deb,appimage --ort-variant $1
kataglyphis oxidant cpu onnx-check --profile TMP/dir/cpu
CALLS_OF_A_BUILD
    [ "$#" -lt 5 ] || printf '%s\n' "${@:5}"
    printf 'kataglyphis verify-gpu-packages.sh dist %s %s\n' "$2" "$1"
}

t_case 'each variant builds as the user of its image, for its platform'
for variant in 'nvidia x64 linux/amd64 cuda' 'nvidia arm64 linux/arm64 cuda'; do
    read -r vendor arch platform provider <<< "${variant}"
    build "${vendor}" "${arch}"
    t_assert_eq 0 "$(rc)"
    t_assert_eq "$(expected "${vendor}" "${arch}" "${platform}" "${provider}")" "$(calls)"
done
build amd x64
t_assert_eq 0 "$(rc)"
t_assert_eq "$(expected amd x64 linux/amd64 migraphx 'kataglyphis oxidant migraphx onnx-check' 'kataglyphis oxidant auto onnx-check')" "$(calls)"

t_case 'a wrong image or an unknown variant stops before the build'
build amd x64 IMAGE_RC=1
t_assert_eq 1 "$(rc)"
t_assert_eq 'root check-gpu-image-runtime.sh migraphx' "$(calls)"
build amd arm64
t_assert_eq '' "$(calls)"
t_assert_contains "$(cat "${work}/out")" 'linux-amd-arm64'

t_case "without a card AMD's packaged module must refuse, and the CPU must go on"
build amd x64 NAMED_RC=0
t_assert_eq 1 "$(rc)"
t_assert_contains "$(cat "${work}/out")" 'MIGraphX ran on a machine without a card'
build amd x64 MODULE=/opt/other/lib/libmigraphx-ep.so
t_assert_eq 1 "$(rc)"
build amd x64 AUTO_RC=1
t_assert_eq 1 "$(rc)"

t_case 'a refused package fails the build'
build nvidia x64 PACKAGES_RC=3
t_assert_eq 3 "$(rc)"

t_case 'a profile check that accepts everything is caught'
printf 'raise SystemExit(0)\n' > "${hub}/shared/python/verify_ort_profile.py"
build nvidia x64
t_assert_eq 1 "$(rc)"
t_assert_contains "$(cat "${work}/out")" 'A profile of the CPU was accepted as GPU execution'
t_summary
