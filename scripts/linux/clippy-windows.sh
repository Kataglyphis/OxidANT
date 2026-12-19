#!/usr/bin/env bash
# Lints a crate for a Windows target from Linux, as the Windows lanes do: in :latest, which carries the toolchain.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
# shellcheck source=lib/cli-args.sh
source "${root}/scripts/linux/lib/cli-args.sh"
# shellcheck source=lib/container-guard.sh
source "${root}/scripts/linux/lib/container-guard.sh"
require_container_run
package=kataglyphis_observant
target=x86_64-pc-windows-gnu

usage() {
  printf 'usage: %s [--package NAME]\n' "${BASH_SOURCE[0]##*/}"
  printf 'clippy --all-targets -D warnings for %s: what the Windows lanes fail on an hour later.\n' "${target}"
}

usage_error() {
  usage >&2
  exit 2
}

cli_args_parse 'a crate name' usage usage_error --package=package -- "$@"

# aws-lc-sys compiles C for the target; the image carries mingw and the target, and its lane has no apt.
if ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
  echo "clippy-windows: x86_64-w64-mingw32-gcc is missing (aws-lc-sys compiles C with it). :latest carries gcc-mingw-w64-x86-64; on another host install that package." >&2
  exit 1
fi
installed_targets="$(rustup target list --installed 2>/dev/null || true)"
if ! grep -qx "${target}" <<< "${installed_targets}"; then
  echo "clippy-windows: the Rust target ${target} is not installed. :latest carries it; on another host run: rustup target add ${target}" >&2
  exit 1
fi
cd "${root}"
# The host's .pc files stand in for the target's: clippy compiles, it links nothing.
PKG_CONFIG_ALLOW_CROSS=1 cargo clippy -p "${package}" --all-targets --locked --target "${target}" -- -D warnings
