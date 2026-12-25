#!/usr/bin/env bash
set -u

# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"
t_skip_unless 'Python 3.11+ with tomllib' python3 -c 'import tomllib'
gate="${tests_dir}/../check-cargo-patches-used.py"

t_case 'every patched source copy in this workspace is in its lockfile'
t_assert_rc 0 python3 "${gate}" "${KATAGLYPHIS_REPO_ROOT}"

mkdir -p "${work}/vendor/demo"
printf '[package]\nname = "demo"\nversion = "1.0.0"\n' > "${work}/vendor/demo/Cargo.toml"
printf '[workspace]\n\n[patch.crates-io]\ndemo = { path = "vendor/demo" }\n' > "${work}/Cargo.toml"

t_case 'a patched copy that the lockfile holds as a path package passes'
printf '[[package]]\nname = "demo"\nversion = "1.0.0"\n' > "${work}/Cargo.lock"
t_assert_rc 0 python3 "${gate}" "${work}"

t_case 'lock maintenance that moved past the patched version fails'
printf '[[package]]\nname = "demo"\nversion = "1.0.1"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n' > "${work}/Cargo.lock"
t_assert_rc 1 python3 "${gate}" "${work}"
t_assert_contains "$(python3 "${gate}" "${work}" 2>&1)" 'vendor/demo (demo 1.0.0) is not in Cargo.lock'

t_case 'the same version from the registry is not the patched copy'
printf '[[package]]\nname = "demo"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n' > "${work}/Cargo.lock"
t_assert_rc 1 python3 "${gate}" "${work}"

t_case 'a malformed lockfile cannot pass'
printf '[[package]]\nname = "demo"\nversion = ' > "${work}/Cargo.lock"
t_assert_rc 2 python3 "${gate}" "${work}"

t_case 'a copy the lockfile holds still fails while its folder carries the version'
mv "${work}/vendor/demo" "${work}/vendor/demo-1.0.0"
printf '[workspace]\n\n[patch.crates-io]\ndemo = { path = "vendor/demo-1.0.0" }\n' > "${work}/Cargo.toml"
printf '[[package]]\nname = "demo"\nversion = "1.0.0"\n' > "${work}/Cargo.lock"
t_assert_rc 1 python3 "${gate}" "${work}"
t_assert_contains "$(python3 "${gate}" "${work}" 2>&1)" 'rename the folder vendor/demo-1.0.0 to demo'

t_summary
