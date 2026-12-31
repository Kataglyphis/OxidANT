#!/usr/bin/env bash
# Compare real-image detections from this package's CPU and GPU launchers.
set -euo pipefail
# shellcheck source=lib/gpu-check-common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/gpu-check-common.sh"
gpu_check_argc "$#" 3 4 'usage: check-gpu-detector-parity.sh LAUNCHER cuda|migraphx FIXTURE.jpg [RESULT_DIR]'
launcher=$(gpu_check_launcher "$1") device=$2 fixture=$(gpu_check_fixture "$3")
gpu_check_require_device "$device"
comparator=$(gpu_check_comparator 'Pinned ANTfrastructure lacks detector parity comparison')
intervals=$(gpu_check_profile_tool 'Pinned ANTfrastructure lacks per-run provider profiling')
gpu_check_load_package_helpers
work=${4:-}
if [[ -z "$work" ]]; then
  work=$(gpu_check_workspace detector-parity)
  trap 'rm -rf -- "$work"' EXIT
fi

for selected in cpu "$device"; do
  settings=(KATAGLYPHIS_ORT_DEVICE="$selected")
  if [[ "$selected" == cpu ]]; then settings=(-u LD_LIBRARY_PATH "${settings[@]}"); fi
  gpu_package_env "${settings[@]}" "$launcher" onnx-detect \
    --image "$fixture" --output "$work/$selected.json" --profile "$work/$selected-profile" \
    --repeat-output "$work/$selected-repeat.json"
  profile=$(gpu_package_only "$selected detector profile" "$work/$selected-profile"*.json)
  python3 -I "$intervals" "$profile" --device "$selected" --min-runs 2
done
python3 -I "$comparator" "$work/cpu.json" "$work/cpu-repeat.json" "$work/$device.json" "$work/$device-repeat.json"
