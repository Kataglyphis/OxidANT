#!/usr/bin/env bash
# One group of the cargo-mutants commands in docs/testing.md § Coverage and mutation testing, for the weekly job: it reports scores and gates nothing.
set -euo pipefail

usage() {
    echo "usage: run-mutants.sh <network|arrival|camera|media|capture|session> [output dir, default logs/mutants]" >&2
}

group="${1-}"
out="${2:-logs/mutants}"
package=kataglyphis_observant
tests=(--lib)
src=crates/observant/src
case "${group}" in
    network) files=(web.rs static_files.rs) ;;
    arrival) files=(motion.rs presence.rs status.rs status/{kept,model,picture,settings,visits}.rs) ;;
    camera) files=(camera.rs config.rs notify.rs) ;;
    media) files=(clip.rs frame.rs stats.rs output.rs precompress.rs) ;;
    # The recorded scenarios grade `replay` and the visit rules, which the unit tests alone do not.
    capture) files=(capture.rs capture/logic.rs); tests+=(--test scenarios) ;;
    # Not ObservANT's: the root package's lib holds the slot and its unit tests.
    session) package=oxidant; src=src; files=(session_slot.rs) ;;
    *)
        echo "run-mutants.sh: unknown group '${group}'" >&2
        usage
        exit 2
        ;;
esac

results="${out}/${group}/mutants.out"

# :latest pins cargo-mutants since hub CON238, so an image without it is a broken image, not a skipped score.
if ! command -v cargo-mutants > /dev/null 2>&1; then
    echo "::error title=No cargo-mutants::the image has no cargo-mutants; pull a :latest from 2026-11-27 or later" >&2
    exit 1
fi

file_args=()
for file in "${files[@]}"; do file_args+=(--file "${src}/${file}"); done
rc=0
# cargo-mutants creates only the last component of --output.
mkdir -p "${out}"
cargo mutants -p "${package}" "${file_args[@]}" --jobs 1 --output "${out}/${group}" -- "${tests[@]}" || rc=$?
# 2 is missed mutants and 3 timed-out ones: the score this job reports, not a broken run.
case "${rc}" in
    0 | 2 | 3) ;;
    *) exit "${rc}" ;;
esac

for kind in caught missed timeout unviable; do
    count=0
    [ -f "${results}/${kind}.txt" ] && count="$(wc -l < "${results}/${kind}.txt")"
    printf 'mutants %s %s: %s\n' "${group}" "${kind}" "${count}"
done
