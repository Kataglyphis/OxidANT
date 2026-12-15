#!/usr/bin/env bash
# A build, test or package entry point refuses a host run; only the runner's marker 1 passes the guard.
set -u
# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"

printf '#!/usr/bin/env bash\nset -euo pipefail\nsource %q\nrequire_container_run\necho "guard passed"\n' \
    "${tests_dir}/../lib/container-guard.sh" > "${work}/probe.sh"

# run_probe [VAR=VALUE...]: the probe without the caller's marker, unless one is given.
run_probe() { suite_run env -u KATAGLYPHIS_IN_CONTAINER "$@" bash "${work}/probe.sh"; }

run_probe
t_case 'a host run without the marker stops with exit 2 and names the wrapper'
t_assert_grep "${work}/rc" '^2$'
t_assert_grep "${work}/out" 'bash scripts/linux/run-in-container\.sh bash scripts/linux/probe\.sh'
t_assert_no_grep "${work}/out" 'guard passed'

run_probe KATAGLYPHIS_IN_CONTAINER=0
t_case 'a marker other than 1 does not pass the guard'
t_assert_grep "${work}/rc" '^2$'

run_probe KATAGLYPHIS_IN_CONTAINER=1
t_case 'the marker 1, which the runner sets, passes the guard'
t_assert_grep "${work}/rc" '^0$'
t_assert_grep "${work}/out" '^guard passed$'

for entry in ci-container-steps.sh package-linux.sh clippy-windows.sh; do
    suite_run env -u KATAGLYPHIS_IN_CONTAINER bash "${tests_dir}/../${entry}" --help
    t_case "${entry} refuses a host run before it parses an argument"
    t_assert_grep "${work}/rc" '^2$'
    t_assert_grep "${work}/out" "run-in-container\\.sh bash scripts/linux/${entry}"
done

t_summary
