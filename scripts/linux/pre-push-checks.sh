#!/usr/bin/env bash
# This repo's script suites and source checks, run by the hub's pre-push hook after the lint gates and by the lint workflow.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
bash scripts/linux/check-rust-function-sizes.sh
python3 scripts/check-slang-imports.py
python3 scripts/check-shared-shader-copies.py
python3 scripts/generate-shader-vectors.py --check
exec bash third_party/ANTfrastructure/linux/scripts/tests/run-tests.sh --root "$PWD" "$@"
