#!/usr/bin/env bash
# The build, package and lint entry points refuse a host run; the hub tests the guard itself.
set -u
# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"

t_case 'every entry point refuses a host run'
t_assert_container_only "${tests_dir}"/../{ci-container-steps,package-linux,clippy-windows}.sh

t_summary
