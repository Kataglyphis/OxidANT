#!/usr/bin/env bash
# The script suites of lint-gates.yml in one file, which the hub's pre-push hook runs too: a red suite stops the push.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
# As the hub's run-tests.sh: only Git Bash may skip a suite (t_skip_unless, exit 77); on Linux, where CI runs, every suite must run.
case "$(uname -s)" in MINGW* | MSYS* | CYGWIN*) skip_ok=1 ;; *) skip_ok=0 ;; esac
skipped=()
for suite in scripts/linux/tests/test-*.sh; do
  rc=0
  bash "${suite}" || rc=$?
  if [ "${rc}" -eq 77 ] && [ "${skip_ok}" -eq 1 ]; then
    skipped+=("${suite##*/}")
  elif [ "${rc}" -ne 0 ]; then
    echo "pre-push-checks: ${suite} FAILED (exit ${rc})" >&2
    exit "${rc}"
  fi
done
bash scripts/linux/check-rust-function-sizes.sh
python3 scripts/check-slang-imports.py
python3 scripts/check-shared-shader-copies.py
python3 scripts/generate-shader-vectors.py --check
python3 scripts/linux/tests/test-detector-parity.py
for suite in "${skipped[@]}"; do
  echo "pre-push-checks: SKIPPED on $(uname -s): ${suite} (its SKIP line names what this host lacks); the image's Linux lane runs it"
done
