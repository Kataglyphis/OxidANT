#!/usr/bin/env bash
# Proves the policy covers the Cargo graph of every crate this repository or another one ships, on each of its targets; it does not prove linkage or native-library coverage.
set -u
# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"
t_skip_unless 'cargo' command -v cargo
stager="$(antfrastructure_path linux/scripts/06-packaging/stage-cargo-licenses.py)"
policy="${KATAGLYPHIS_REPO_ROOT}/packaging/cargo-license-policy.json"
python="$(command -v python3 || command -v python)"
targets=(x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-pc-windows-msvc aarch64-pc-windows-msvc)
# BeschleunigerBallett and AccelerANTgine link their bridges into their packages, riscv64 included.
bridge_targets=("${targets[@]}" riscv64gc-unknown-linux-gnu)
# OmniAccelerANT's inventory takes its crate texts from here for every target of its app, the browser included.
app_targets=("${bridge_targets[@]}" aarch64-linux-android wasm32-unknown-unknown)

# stage ROOT TARGET POLICY OUTPUT_DIR
stage() {
    "$python" "$stager" --workspace "${KATAGLYPHIS_REPO_ROOT}" --root-package "$1" --target "$2" --policy "$3" --output-dir "$4"
}

# covers ROOT WHAT CRATE TARGET...: each crate WHAT has its texts on every target, and CRATE is one of them.
covers() {
    local root="$1" what="$2" crate="$3" target
    shift 3
    for target in "$@"; do
        t_case "every crate ${what} on ${target} has reviewed original license texts"
        t_assert_ok stage "$root" "$target" "$policy" "${work}/${root}-${target}"
        t_assert_grep "${work}/${root}-${target}/manifest.json" "\"name\": \"${crate}\""
    done
}

t_case 'the locked dependencies are available for every packaged target'
fetch=(cargo fetch --locked --manifest-path "${KATAGLYPHIS_REPO_ROOT}/Cargo.toml")
for target in "${app_targets[@]}"; do fetch+=(--target "$target"); done
t_assert_ok "${fetch[@]}"

covers kataglyphis_cli 'the CLI ships' kataglyphis_cli "${targets[@]}"
covers kataglyphis_cxx_bridge "BeschleunigerBallett's bridge links" kataglyphis_cxx_bridge "${bridge_targets[@]}"
covers kataglyphis_accel_bridge "AccelerANTgine's bridge links" kataglyphis_accel_bridge "${bridge_targets[@]}"
covers kataglyphis_webgpu_renderer "the demo on BeschleunigerBallett's docs site ships" bevy_mikktspace wasm32-unknown-unknown
covers oxidant 'the OmniAccelerANT app ships' kataglyphis_core "${app_targets[@]}"
covers kataglyphis_observant 'ObservANT ships' kataglyphis_observant "${app_targets[@]}"
covers kataglyphis_vision_core_web "the browser's vision module ships" kataglyphis_vision_core wasm32-unknown-unknown
covers kataglyphis_text_web "the browser's text module ships" kataglyphis_text wasm32-unknown-unknown
covers kataglyphis_esp32_proto_web "the browser's ESP32 module ships" kataglyphis_esp32_proto wasm32-unknown-unknown

t_case 'every vendored text is named by the policy'
orphans() {
    "$python" - "${KATAGLYPHIS_REPO_ROOT}" "$1" <<'PY'
import json
import pathlib
import sys

repo = pathlib.Path(sys.argv[1])
named = {item["path"] for entry in json.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf-8"))["packages"].values()
         for item in entry["files"] if item["root"] == "workspace"}
vendored = {path.relative_to(repo).as_posix() for path in (repo / "packaging/licenses/cargo").rglob("*") if path.is_file()}
sys.exit(1 if vendored - named else 0)
PY
}
t_assert_ok orphans "$policy"

mutate() {
    "$python" - "$policy" "$1" "$2" <<'PY'
import json
import pathlib
import sys

policy = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
packages = policy["packages"]


def entry(name):
    # By crate name, so a lock refresh that moves a version cannot turn a mutation into a KeyError.
    return next(key for key in packages if key.split("@")[0] == name)


if sys.argv[2] == "drop":
    packages.pop(entry("accesskit"))
elif sys.argv[2] == "digest":
    packages[entry("clipboard-win")]["files"][0]["sha256"] = "0" * 64
elif sys.argv[2] == "unreviewed":
    packages[entry("unicode-ident")].pop("reviewed_expression")
elif sys.argv[2] == "orphan":
    packages[entry("clipboard-win")]["files"] = []
pathlib.Path(sys.argv[3]).write_text(json.dumps(policy), encoding="utf-8")
PY
}
for kind in drop digest unreviewed; do
    t_case "a policy with a ${kind} defect cannot stage"
    t_assert_ok mutate "$kind" "${work}/${kind}.json"
    t_assert_fails stage kataglyphis_cli x86_64-pc-windows-msvc "${work}/${kind}.json" "${work}/mutant-${kind}"
done
t_case 'an unreferenced vendored text is detected'
t_assert_ok mutate orphan "${work}/orphan.json"
t_assert_fails orphans "${work}/orphan.json"
t_summary
