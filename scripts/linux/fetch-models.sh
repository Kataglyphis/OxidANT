#!/usr/bin/env bash
# Fetches each file models.lock (--llm: llm.lock, --meaning: meaning.lock, --scenes: scenes.lock, --frames: frames.lock, all unpacked; --detector-m: detector-m.lock) names into --dest (default: beside the lock), checked by SHA-256, through a cache: the hub's fetcher.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
# shellcheck source=lib/antfrastructure.sh
source "${root}/scripts/linux/lib/antfrastructure.sh"
fetcher="$(antfrastructure_path linux/scripts/lib/fetch-data-lock.py)"
lock="${root}/resources/models/models.lock"
extract=()
only=()
# Packaging calls this for what a bundle carries, so the language models and the scenes come only on request.
case "${1-}" in
    --llm)
        shift
        lock="${root}/resources/models/llm.lock"
        extract=(--extract)
        # DirectML runs only on Windows, so elsewhere a -dml archive is left out unless the caller names one.
        case "$(uname -s)" in MINGW* | MSYS* | CYGWIN*) ;; *)
            if [[ " $* " != *" --only "* ]]; then
                while read -r sha file _; do
                    [[ -z "${sha}" || "${sha}" == \#* || "${file}" == *-dml.t* ]] && continue
                    name="${file%.tgz}"
                    only+=(--only "${name%.tar.*}")
                done < "${lock}"
            fi
            ;;
        esac
        ;;
    --meaning)
        shift
        lock="${root}/resources/models/meaning.lock"
        extract=(--extract)
        ;;
    --scenes)
        shift
        lock="${root}/resources/scenes/scenes.lock"
        extract=(--extract)
        ;;
    --frames)
        shift
        lock="${root}/crates/inference/tests/frames/frames.lock"
        extract=(--extract)
        ;;
    # The larger detector: outside resources/, which the Windows bundle copies whole.
    --detector-m)
        shift
        lock="${root}/crates/inference/models/detector-m.lock"
        ;;
esac
exec python3 -I "${fetcher}" --lock "${lock}" "${extract[@]}" "${only[@]}" "$@"
