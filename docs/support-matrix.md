# Support matrix

Evidence for selected OxidANT build-target and crate capabilities. This is not OmniAccelerANT's complete app parity matrix. C and A IDs are reused only for matching core capabilities. D, E, R, X and Q are local IDs.

Every cell's test, gap or approval lives in [`parity.toml`](parity.toml). Edit that file, then regenerate the block below.

```bash
python3 third_party/ANTfrastructure/linux/scripts/parity_manifest.py --root . --write
python3 third_party/ANTfrastructure/linux/scripts/parity_manifest.py --root .
python3 third_party/ANTfrastructure/linux/scripts/verify_agents_drift.py --root . --hub third_party/ANTfrastructure
```

## How to read the evidence

Targets are build workspaces, not app variants or hardware receipts. Native `yes` cells name tests in the workspace or staged suites linked below. Web `yes` cells name first-party wasm or browser checks. The lane links establish where those tests run. Accelerator labels are selective. They list only providers with direct matrix evidence, not every provider a build might load.

The `n/a` cells cite the owner's [target-parity decisions](https://github.com/Kataglyphis/OmniAccelerANT/blob/develop/BACKLOG.md#open--target-parity-owner-plan-2026-11-30) and [browser-port assignments](https://github.com/Kataglyphis/OmniAccelerANT/blob/develop/BACKLOG.md#open--browserwebassembly-feature-parity). They mark ownership or target exclusions, not missing tests.

- **Linux x64 and arm64:** [x64](../.github/workflows/linux-x64.yml) and [arm64](../.github/workflows/linux-arm64.yml) call [the reusable lane](../.github/workflows/reusable-linux.yml). Its full [test step](../scripts/linux/ci-container-steps.sh) requires the GPU, model, GStreamer and GenAI. The same workflow runs the vision, ESP32 and text wasm checks.
- **Windows x64:** [the lane](../.github/workflows/windows-x64.yml) runs [workspace tests](../scripts/windows/Invoke-DebugTests.ps1) and [renderer tests](../scripts/windows/Invoke-HostTests.ps1). The workspace script requires the real model. The lane requires rendering on the host.
- **Windows arm64:** [the cross lane](../.github/workflows/windows-arm64-cross.yml) stages the workspace tests with the model and GPU required. Its separate lavapipe job runs the renderer tests.
- **wasm32 and browser:** [the reusable Linux lane](../.github/workflows/reusable-linux.yml) runs the first-party vision, ESP32 and text web drivers. [The browser lane](../.github/workflows/web-browser.yml) draws every renderer mode. Text Chrome runs where the image carries ORT Web bundles; the node checks run on both Linux architectures.

<!-- parity-matrix:begin -->
<!-- Rendered from docs/parity.toml by the hub's parity_manifest.py --write; edit the manifest. -->

| Feature | Linux x64 workspace (CPU, XNNPACK, DNNL) | Linux arm64 workspace (CPU, XNNPACK) | Windows x64 workspace (CPU, XNNPACK, DNNL) | Windows arm64 workspace (CPU, QNN) | wasm32 and browser (WASM, WebGPU, ORT Web) |
| --- | :---: | :---: | :---: | :---: | :---: |
| C1 GStreamer camera capture | yes | yes | yes | yes | n/a |
| C2 Detector preprocess and decode contract | yes | yes | yes | yes | yes |
| C4 Class and score decode controls | yes | yes | yes | yes | yes |
| C6 Provider labels and CPU sessions | yes | yes | yes | yes | n/a |
| C10 ObservANT visits and event payloads | yes | yes | yes | yes | n/a |
| D1 Real-model ORT and tract parity | yes | yes | yes | yes | n/a |
| E1 ESP32 frame protocol | yes | yes | yes | yes | yes |
| A1 Endpoint chat streaming | yes | yes | yes | yes | yes |
| A3 Tool-call contract | yes | yes | yes | yes | yes |
| A4 Agent consent and budgets | yes | yes | yes | yes | yes |
| A7 Native locked-model download | yes | yes | yes | yes | n/a |
| R1 WebGPU rendered modes | yes | yes | yes | yes | yes |
| X1 TensorRT detector device | no | n/a | no | n/a | n/a |
| Q1 QNN detector device | n/a | part | n/a | part | n/a |

`yes` a test proves it, `part` a test proves part and a row closes the rest, `no` a row closes it, `n/a` approved as not applicable.

The rows that close the `part` and `no` cells:

- **TP-W3.7**: X1 on Linux x64 workspace, Windows x64 workspace
- **TP-W11.1**: Q1 on Linux arm64 workspace, Windows arm64 workspace

Not applicable, with the approval:

- **Q1** on Linux x64 workspace, Windows x64 workspace: QNN is scoped to Snapdragon X arm64 (owner 2026-11-30, extra-accelerator decision)
- **X1** on Linux arm64 workspace: hub TensorRT is amd64; Snapdragon X uses QNN (owner 2026-11-30, extra-accelerator decision)
- **X1** on Windows arm64 workspace: Snapdragon X uses DirectML and QNN, not TensorRT (owner 2026-11-30, extra-accelerator decision)
- **C1** on wasm32 and browser: getUserMedia capture belongs to the app, not OxidANT's wasm crates (owner 2026-11-24, browser port step 7)
- **C6** on wasm32 and browser: ORT Web loader and provenance belong to the hub and app (owner 2026-11-24, browser port step 4)
- **C10** on wasm32 and browser: events stay ObservANT-only (owner 2026-11-30, decision 3)
- **D1** on wasm32 and browser: hub owns ORT Web parity; the browser has no tract (owner 2026-11-24, browser port step 2 and defaults)
- **A7** on wasm32 and browser: locked-model mirrors and the browser cache belong to the hub and app (owner 2026-11-24, browser port steps 6 and 11)
- **X1** on wasm32 and browser: TensorRT is native; the browser uses ORT Web builds (owner 2026-11-24, browser port ORT Web defaults)
- **Q1** on wasm32 and browser: QNN is a native arm64 plugin, not an ORT Web build (owner 2026-11-24, browser port ORT Web defaults)

<!-- parity-matrix:end -->

## Limits and adjacent work

- C10 proves visit rules and event payloads with synthesised scenarios. It does not claim recorded field validation. The open scenario replacement work is in [BACKLOG.md](../BACKLOG.md).
- R1 proves structural rendering on software adapters and browser SwiftShader. It is not a physical-GPU certificate. [The GPU test contract](testing.md#the-gpu-tests-must-render) owns that distinction.
- Windows arm64 has no local GenAI decode cell. [Its lane does not require GenAI](testing.md#the-whole-suite), so this matrix does not turn skipped decode cases into support claims.
- Provider registration is not hardware proof. GPU package and receipt claims stay in [the packaging guide](packaging.md#gpu-package-candidates) and [BACKLOG.md](../BACKLOG.md), not in unrelated `yes` cells.
- Android arm64 is consumer-built and has no first-party Android runtime lane here. Local text remains TP-W2.4 in [BACKLOG.md](../BACKLOG.md). [The target table](crates.md#no-features-the-target-decides) and [build check](running.md#checking-the-wasm32-and-android-builds) own that target.
- riscv64 remains an OxidANT cross-test lane, but the owner plan has no riscv64 desktop app. [Its lane](../.github/workflows/linux-riscv64.yml), [its limits](ci.md#the-riscv64-lane) and [open work](../BACKLOG.md) stay outside this selected matrix.
- App frontend and camera UI proof remains in [OmniAccelerANT's support matrix](https://github.com/Kataglyphis/OmniAccelerANT/blob/develop/docs/source/support-matrix.md). This page covers only the OxidANT capabilities declared in the manifest.
