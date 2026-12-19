#!/usr/bin/env bash
# clippy-windows.sh's preflight on stubs: it stops with a message when mingw or the target is missing, and installs neither.
# shellcheck disable=SC2016 # the stub bodies are single-quoted on purpose: they expand when they run.
set -u
# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"
script="${KATAGLYPHIS_REPO_ROOT}/scripts/linux/clippy-windows.sh"

# The script runs under a PATH of ${bin} alone, so mingw is missing there unless a case stubs it.
bin="${work}/bin"
mkdir -p "${bin}"
for tool in bash dirname grep cat; do ln -s "$(command -v "${tool}")" "${bin}/${tool}"; done

# stub NAME BODY: an executable in ${bin}; the cases read what it logged from SUITE_WORK.
stub() {
  printf '#!/usr/bin/env bash\n%s\n' "$2" > "${bin}/$1"
  chmod +x "${bin}/$1"
}
stub apt-get 'printf "%s\n" "$*" >> "${SUITE_WORK}/apt.log"'
stub cargo 'printf "%s\n" "$*" >> "${SUITE_WORK}/cargo.log"'
stub rustup 'printf "%s\n" "$*" >> "${SUITE_WORK}/rustup.log"
if [ "$*" = "target list --installed" ]; then cat "${SUITE_WORK}/installed-targets"; fi'

# case_env MINGW(yes|no) TARGET...: logs cleared, mingw stubbed when yes, the installed targets listed.
case_env() {
  local mingw="$1"
  shift
  rm -f "${work}"/*.log "${bin}/x86_64-w64-mingw32-gcc"
  if [ "${mingw}" = yes ]; then stub x86_64-w64-mingw32-gcc 'exit 0'; fi
  printf '%s\n' "$@" > "${work}/installed-targets"
}

# lint ARGS...: the script's output in ${work}/out, its status in ${work}/rc; the stubs stand in for the CI image.
lint() { suite_run env -i PATH="${bin}" SUITE_WORK="${work}" KATAGLYPHIS_IN_CONTAINER=1 bash "${script}" "$@"; }

t_case 'no mingw: the lint stops with a message and runs no apt-get'
case_env no x86_64-pc-windows-gnu
lint
t_assert_grep "${work}/rc" '^1$'
t_assert_grep "${work}/out" 'x86_64-w64-mingw32-gcc is missing'
t_assert_ok test ! -e "${work}/apt.log"

t_case 'no mingw: nothing reaches cargo'
t_assert_ok test ! -e "${work}/cargo.log"

t_case 'mingw without the target: the lint stops with a message and adds no target'
case_env yes x86_64-unknown-linux-gnu
lint
t_assert_grep "${work}/rc" '^1$'
t_assert_grep "${work}/out" 'Rust target x86_64-pc-windows-gnu is not installed'
t_assert_no_grep "${work}/rustup.log" 'target add'
t_assert_ok test ! -e "${work}/cargo.log"

t_case 'mingw and the target present: clippy runs for the target and installs nothing'
case_env yes x86_64-unknown-linux-gnu x86_64-pc-windows-gnu
lint --package kataglyphis_core
t_assert_grep "${work}/rc" '^0$'
t_assert_grep "${work}/cargo.log" '^clippy -p kataglyphis_core --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings$'
t_assert_ok test ! -e "${work}/apt.log"
t_assert_no_grep "${work}/rustup.log" 'target add'

t_summary
