#!/usr/bin/env bash
# run-in-container.sh <command...>: the hub runner with this repo's cargo volumes; it adds both sccache levels itself.
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${SCRIPT_DIR}/lib/antfrastructure.sh"
[[ $# -gt 0 ]] || { echo "usage: run-in-container.sh <command...>" >&2; exit 2; }
# A volume on target/ keeps the Linux build off a Windows checkout's MSVC target/; the docs step writes ./target/doc.
antfrastructure_exec linux/scripts/run-in-ci-image.sh "${KATAGLYPHIS_REPO_ROOT}" \
  --env CARGO_HOME=/tmp/cargo-home \
  --volume ox-target:/workspace/target --volume ox-cargo-home:/tmp/cargo-home \
  --volume ox-sccache:/var/cache/sccache -- "$@"
