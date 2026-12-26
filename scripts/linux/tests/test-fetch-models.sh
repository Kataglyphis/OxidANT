#!/usr/bin/env bash
# fetch-models.sh hands its lock to the hub's fetcher: the default fetches files, --llm, --scenes and --frames unpack archives.
set -u
tests_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo="$(cd "${tests_dir}/../../.." && pwd)"
source "${repo}/scripts/linux/lib/antfrastructure.sh"
# shellcheck source=third_party/ANTfrastructure/linux/scripts/tests/test-harness.sh
source "$(antfrastructure_path linux/scripts/tests/test-harness.sh)"
work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT
mkdir -p "${work}/hub/linux/scripts/lib"
printf 'import sys\nprint(" ".join(sys.argv[1:]))\n' > "${work}/hub/linux/scripts/lib/fetch-data-lock.py"
fetch() { ANTFRASTRUCTURE_DIR="${work}/hub" bash "${repo}/scripts/linux/fetch-models.sh" "$@" 2>&1; }
# The repository as python3 receives it: Git Bash hands a Windows Python C:/ where bash says /c/.
seen="$(python3 -I -c 'import sys; print(sys.argv[1])' "${repo}")"

t_case 'each flag names its lock, and the archives unpack'
t_assert_eq "--lock ${seen}/resources/models/models.lock --dest out" "$(fetch --dest out)" 'the models, as files'
t_assert_eq "--lock ${seen}/resources/models/llm.lock --extract --only x" "$(fetch --llm --only x)" \
    'the language models, a named one alone'
t_assert_eq "--lock ${seen}/resources/scenes/scenes.lock --extract --only Colosseum-web" \
    "$(fetch --scenes --only Colosseum-web)" 'the scenes, the rest of the line passed on'
t_assert_eq "--lock ${seen}/crates/inference/tests/frames/frames.lock --extract" "$(fetch --frames)" 'the labelled photos'

t_case 'off Windows --llm names every archive but the DirectML ones, which only Windows runs'
expected="--lock ${seen}/resources/models/llm.lock --extract"
case "$(uname -s)" in MINGW* | MSYS* | CYGWIN*) ;; *)
    for name in $(awk '!/^#/ && NF == 3 && $2 !~ /-dml\.tar/ { sub(/\.tar\..*$/, "", $2); print $2 }' \
        "${repo}/resources/models/llm.lock"); do
        expected+=" --only ${name}"
    done
    t_assert_contains "${expected}" '--only qwen3_0_6b-cpu' 'the int4 CPU directory'
    t_assert_eq 0 "$(grep -c -- '-dml' <<< "${expected}")" 'no DirectML directory'
    ;;
esac
t_assert_eq "${expected}" "$(fetch --llm)" 'the rows this host runs, in lock order'
t_assert_eq 1 "$(grep -c 'qwen3_0_6b-dml.tar.xz  *https://' "${repo}/resources/models/llm.lock")" \
    'the DirectML row stays in the lock for Windows'

t_case 'the scene lock pins both Colosseums and the sky by SHA-256, in the format the fetcher reads'
rows="$(grep -v '^#' "${repo}/resources/scenes/scenes.lock")"
t_assert_contains "${rows}" 'Colosseum-gltf-v1/Colosseum-gltf.tar.xz' 'the native scene'
t_assert_contains "${rows}" 'Colosseum-web-v2/Colosseum-web.tar.xz' 'the browser scene'
t_assert_contains "${rows}" 'kloofendal_43d_clear_puresky-v1/kloofendal_43d_clear_puresky.tar.xz' "the web demo's sky"
t_assert_eq 3 "$(grep -cE '^[0-9a-f]{64}  [^ ]+\.tar\.xz +https://' <<< "${rows}")" 'three well-formed rows'

t_case 'the frame lock is empty until the photos are published, and the fetcher takes it as nothing to do'
rows="$(grep -v '^#' "${repo}/crates/inference/tests/frames/frames.lock" || true)"
[ -z "${rows}" ] || t_assert_eq 1 "$(grep -cE '^[0-9a-f]{64}  detection-frames\.tar\.xz +https://' <<< "${rows}")" \
    'one well-formed row, unpacking to detection-frames/'
grep '^#' "${repo}/crates/inference/tests/frames/frames.lock" > "${work}/frames.lock"
t_assert_ok python3 -I "$(antfrastructure_path linux/scripts/lib/fetch-data-lock.py)" \
    --lock "${work}/frames.lock" --dest "${work}/frames" --cache "${work}/cache" --extract

t_summary
