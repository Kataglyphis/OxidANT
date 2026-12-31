#!/usr/bin/env bash
# The lane scripts source this path; require_container_run is the hub's.
source "$(dirname "${BASH_SOURCE[0]}")/antfrastructure.sh"
antfrastructure_source linux/scripts/lib/container-guard.sh
