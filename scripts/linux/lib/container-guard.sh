#!/usr/bin/env bash
# require_container_run: a host toolchain is not CI's, so a build, test or package script runs only in the CI image.

require_container_run() {
    if [[ "${KATAGLYPHIS_IN_CONTAINER:-}" == 1 ]]; then
        return 0
    fi
    printf 'error: %s runs in the CI image only: bash scripts/linux/run-in-container.sh bash scripts/linux/%s ...\n' \
        "${0##*/}" "${0##*/}" >&2
    exit 2
}
