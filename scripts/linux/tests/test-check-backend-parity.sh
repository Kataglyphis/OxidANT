#!/usr/bin/env bash
# The backend parity driver against a fake CLI: each drift, CPU fallback, unnamed DNNL failure and missing amd64 DNNL must fail it.
set -u
# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"
printf fixture > "$work/photo.jpg"
cp "${tests_dir}/fake-detector-cli.sh" "$work/cli"
mkdir "$work/bin"
printf '#!/bin/sh\necho "${FAKE_MACHINE:-x86_64}"\n' > "$work/bin/uname"
chmod +x "$work/cli" "$work/bin/uname"
export FAKE_SEEN="$work/seen" RUNNER_TEMP="$work" PATH="$work/bin:$PATH"

check() {
  : > "$FAKE_SEEN"
  suite_run env "$@" bash "${tests_dir}/../check-backend-parity.sh" "$work/cli" "$work/photo.jpg"
}

check FAKE_DNNL=run
t_case "every backend agreeing passes and runs cpu, tract, xnnpack and dnnl"
t_assert_grep "$work/rc" '^0$'
t_assert_grep "$work/out" '^ORT and tract agree$'
t_assert_grep "$work/out" '^ORT CPU and DNNL agree$'
for device in cpu tract xnnpack dnnl; do t_assert_grep "$FAKE_SEEN" "^LAUNCHER ${device}$"; done

check FAKE_DNNL=unavailable
t_case "DNNL reported as ProviderUnavailable fails on amd64, whose image ships it"
t_assert_grep "$work/rc" '^1$'
t_assert_grep "$work/out" '^DNNL must run on x86_64$'

check FAKE_DNNL=unavailable FAKE_MACHINE=aarch64
t_case "DNNL reported as ProviderUnavailable passes off amd64"
t_assert_grep "$work/rc" '^0$'
t_assert_grep "$work/out" '^DNNL is ProviderUnavailable here$'

check FAKE_DNNL=crash FAKE_MACHINE=aarch64
t_case "a DNNL failure without ProviderUnavailable fails off amd64 too"
t_assert_grep "$work/rc" '^1$'
t_assert_grep "$work/out" 'DNNL failed without ProviderUnavailable'

check FAKE_TRACT_DRIFT=1
t_case "tract drifting from ORT fails"
t_assert_grep "$work/rc" '^1$'
t_assert_no_grep "$work/out" '^ORT and tract agree$'

check FAKE_XNNPACK_ON_CPU=1
t_case "an XNNPACK request that ran on the CPU provider fails"
t_assert_grep "$work/rc" '^1$'
t_assert_grep "$work/out" 'No model operators executed on XnnpackExecutionProvider'

check FAKE_XNNPACK_DRIFT=1
t_case "XNNPACK drifting from CPU fails"
t_assert_grep "$work/rc" '^1$'
t_assert_no_grep "$work/out" '^ORT CPU and XNNPACK agree$'
t_summary
