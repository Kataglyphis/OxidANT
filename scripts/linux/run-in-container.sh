#!/usr/bin/env bash
# run-in-container.sh <command...>: every local build, test and lint run goes through the CI image, as CI's does.
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${SCRIPT_DIR}/lib/antfrastructure.sh"
[[ $# -gt 0 && "$1" != -h && "$1" != --help ]] || { echo "usage: run-in-container.sh <command...>" >&2; exit 2; }
# This repo's named volumes, not the runner's checkout-named default, so every clone of it shares each cache.
RUN_IN_CONTAINER_ARGS=(--env CARGO_HOME=/tmp/cargo-home --volume ox-target:/workspace/target --volume ox-cargo-home:/tmp/cargo-home --volume ox-sccache:/var/cache/sccache)
antfrastructure_exec linux/scripts/run-in-ci-image.sh "${KATAGLYPHIS_REPO_ROOT}" "${RUN_IN_CONTAINER_ARGS[@]}" -- "$@"
