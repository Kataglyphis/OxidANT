#!/usr/bin/env bash
# Argument, hub-tool, package and profile checks shared by the Linux GPU check scripts; it runs no GPU check itself.

gpu_device_known() {
    case "$1" in
        cuda|migraphx) return 0 ;;
        *) return 1 ;;
    esac
}

gpu_check_argc() {
    local actual="$1" least="$2" most="$3" usage="$4"
    if [ "${actual}" -lt "${least}" ] || [ "${actual}" -gt "${most}" ]; then
        printf '%s\n' "${usage}" >&2
        exit 2
    fi
}

gpu_check_require_device() {
    gpu_device_known "$1" || { echo 'unsupported GPU device' >&2; exit 2; }
}

gpu_check_launcher() {
    local launcher
    launcher="$(realpath -e "$1")"
    [[ -x "${launcher}" ]] || { echo 'missing launcher or fixture' >&2; exit 1; }
    printf '%s\n' "${launcher}"
}

gpu_check_fixture() {
    local fixture
    fixture="$(realpath -e "$1")"
    [[ -f "${fixture}" ]] || { echo 'missing launcher or fixture' >&2; exit 1; }
    printf '%s\n' "${fixture}"
}

gpu_check_hub_dir() {
    local repo
    repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
    printf '%s\n' "${ANTFRASTRUCTURE_DIR:-${repo}/third_party/ANTfrastructure}"
}

# gpu_check_hub_tool RELATIVE_PATH MESSAGE: the tool's path; a pinned hub without it refuses with MESSAGE.
gpu_check_hub_tool() {
    local tool
    tool="$(gpu_check_hub_dir)/$1"
    [[ -f "${tool}" ]] || { printf '%s\n' "$2" >&2; exit 1; }
    printf '%s\n' "${tool}"
}

gpu_check_comparator() {
    gpu_check_hub_tool shared/python/compare_detector_parity.py "$1"
}

gpu_check_profile_tool() {
    gpu_check_hub_tool shared/python/verify_ort_profile.py "$1"
}

# The hub's gpu_package_* functions: a clean environment, the one file of a kind, and opening each package format.
gpu_check_load_package_helpers() {
    local helper
    helper="$(gpu_check_hub_tool linux/scripts/lib/gpu-profile-env.sh 'Pinned ANTfrastructure lacks the GPU package helpers')"
    # shellcheck source=/dev/null
    source "${helper}"
    declare -F gpu_package_env gpu_package_only gpu_package_open >/dev/null || {
        echo 'Pinned ANTfrastructure lacks the GPU package API' >&2
        exit 1
    }
}

gpu_check_workspace() {
    mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/oxidant-$1.XXXXXXXX"
}
