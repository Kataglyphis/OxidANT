<div align="center">
  <a href="https://jonasheinle.de">
    <img src="images/logo.svg" alt="OxidANT logo: a rusted ant inside a gear" width="200" />
  </a>

  <h1>OxidANT</h1>

  <h4>The Kataglyphis family's Rust crates and the Rust best practices they follow.</h4>
</div>

<div align="center">
  <a href="https://jonasheinle.de">
    <img src="images/Rust.webp" alt="Rust" width="400" />
  </a>
</div>

[![Linux x64 · build + test](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-x64.yml/badge.svg)](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-x64.yml)
[![Linux arm64 · build + test](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-arm64.yml/badge.svg)](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-arm64.yml)
[![Linux riscv64 · cross build + test](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-riscv64.yml/badge.svg)](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-riscv64.yml)
[![Windows x64 · build + test](https://github.com/Kataglyphis/OxidANT/actions/workflows/windows-x64.yml/badge.svg)](https://github.com/Kataglyphis/OxidANT/actions/workflows/windows-x64.yml) [![Linux NVIDIA GPU candidates](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-nvidia-gpu.yml/badge.svg?branch=develop)](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-nvidia-gpu.yml) [![Linux AMD GPU candidate](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-x64-amd-gpu.yml/badge.svg?branch=develop)](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-x64-amd-gpu.yml) [![Windows GPU candidates](https://github.com/Kataglyphis/OxidANT/actions/workflows/windows-gpu-candidates.yml/badge.svg?branch=develop)](https://github.com/Kataglyphis/OxidANT/actions/workflows/windows-gpu-candidates.yml)
[![Windows arm64 · cross build + test](https://github.com/Kataglyphis/OxidANT/actions/workflows/windows-arm64-cross.yml/badge.svg)](https://github.com/Kataglyphis/OxidANT/actions/workflows/windows-arm64-cross.yml)
[![CodeQL](https://github.com/Kataglyphis/OxidANT/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/Kataglyphis/OxidANT/actions/workflows/github-code-scanning/codeql)
[![TopLang](https://img.shields.io/github/languages/top/Kataglyphis/OxidANT)]()
[![Donate](https://img.shields.io/badge/Donate-PayPal-green.svg)](https://www.paypal.com/paypalme/JonasHeinle)
[![Twitter](https://img.shields.io/twitter/follow/Cataglyphis_?style=social)](https://twitter.com/Cataglyphis_)

A push to `develop` and every PR run Linux x64; the other lanes run on request and before a release, so a lane's badge shows its runs started by hand and a requested run is listed under *On request*
([docs/ci.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/ci.md)).
PowerShell lint stays strict. The separate quality workflow fails a push or PR on PowerShell
complexity and uploads its report; a manual run without `strict` only measures.

[**Docs site**](https://rust.jonasheinle.de)

OxidANT is the Kataglyphis family's **Rust workspace**: the crates four other
repositories build as a submodule, plus the Rust practices, gates and packaging they
all inherit. [OmniAccelerANT](https://github.com/Kataglyphis/OmniAccelerANT) calls the
root package through flutter_rust_bridge and ships ObservANT, the cat cam;
[BeschleunigerBallett](https://github.com/Kataglyphis/BeschleunigerBallett) links the
cxx bridge crate through Corrosion and builds the WebGPU renderer. It started as a project template and
that scaffolding is still here, but the crates are real code with real consumers.

Dependency updates: run `bash scripts/linux/renovate-local.sh` to report, `--apply --dry-run` to plan,
and `--apply` to update. CI checks the wrapper and config; see
[the shared Renovate guide](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/dependency-updates.md).
The Burn demos use Flex; the [documented Burn patch](https://github.com/Kataglyphis/OxidANT/blob/develop/third_party/burn-dispatch-0.22.1/PATCHED.md)
keeps their unused legacy Torch backend and its vulnerable ZIP/Zstd chain out of the lockfile.

## Highlights

- **ObservANT** (`crates/observant`): camera, cat detection, WebRTC stream and web page in one service; its [shared producer container helper](https://github.com/Kataglyphis/OxidANT/blob/develop/scripts/linux/observant/lib/producer-container.sh) also serves OmniAccelerANT's bundle packager.
- **A WebGPU glTF renderer**, native and in the browser: PBR with IBL, shadows, SSAO, bloom, golden tests.
- **ONNX inference** on the family's chain-built ONNX Runtime (CPU, DirectML, CUDA), with tract as its fallback.
- **No feature flags**: every build carries everything its target can run.
- **GStreamer capture**, a wgpu GUI overlay with FPS, latency and CPU, and a GTK4 camera GUI on Linux.
- **Five build lanes**: Linux x64, arm64 and riscv64, Windows x64 and arm64.
- **Packages** that carry their own GStreamer, ONNX Runtime, model and project license: tar, deb, AppImage and flatpak on Linux; portable zip, MSI, MSIX and a test-signed NSIS setup on Windows. Linux packages verify the matched ONNX wheel's license and notices; Windows uses the project icon and generates the MSI's RTF from the project license.

## GPU package candidates

On demand: [Linux NVIDIA x64/arm64](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-nvidia-gpu.yml), [Linux AMD x64](https://github.com/Kataglyphis/OxidANT/actions/workflows/linux-x64-amd-gpu.yml), and [Windows NVIDIA/AMD x64](https://github.com/Kataglyphis/OxidANT/actions/workflows/windows-gpu-candidates.yml). Open a successful run and download its matching artifact under **Artifacts**
(sign-in required). Linux candidates contain tar, DEB and AppImage; Windows candidates are portable ZIPs. They are experimental, separate from releases and require matching host GPU drivers and runtimes. The current infrastructure pin blocks the workflows; see [packaging](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/packaging.md) for prerequisites and verification status. CPU packages remain available through the existing lanes.
The NVIDIA and Windows candidate workflows also accept reusable workflow calls; GPU profiling remains opt-in and does not promote their artifacts to releases. The Linux NVIDIA `architecture` input defaults to both architectures and can select `x64` or `arm64` alone. For Linux AMD x64 and NVIDIA x64/arm64, `promote-verified` is disabled until CPU and GPU detector output parity is checked. GPU operator profiling remains available with `verify-gpu`; its results alone do not make a candidate verified.

## Quick start

```bash
git clone --recurse-submodules --branch develop https://github.com/Kataglyphis/OxidANT.git
cd OxidANT
cargo build --workspace --locked
```

Prerequisites, the API docs and Linux containers locally:
[docs/getting-started.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/getting-started.md).

## Documentation

| Topic | Read |
| --- | --- |
| Getting started | [docs/getting-started.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/getting-started.md) |
| The crates, what each target builds, and the consumers | [docs/crates.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/crates.md) |
| Language models: the chain GenAI or an endpoint, the CLI, the Flutter bridge | [docs/text.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/text.md) |
| Tests, lints and the GPU tests | [docs/testing.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/testing.md) |
| Running the CLI, the GUI and the demos | [docs/running.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/running.md) |
| ObservANT, the cat cam | [docs/observant.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/observant.md) |
| Windows: shared source selection, config, build, test and arm64 source fixtures | [docs/windows.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/windows.md#the-driver) |
| Packages: Linux tar, deb, AppImage, flatpak; Windows MSIX, MSI and NSIS setup | [docs/packaging.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/packaging.md) |
| Continuous integration, lane by lane | [docs/ci.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/ci.md) |
| Dependency updates | [docs/updates.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/updates.md) |
| The WebGPU renderer | [crates/webgpu_renderer/README.md](https://github.com/Kataglyphis/OxidANT/blob/develop/crates/webgpu_renderer/README.md) |
| Shader ownership and regeneration | [docs/shaders.md](https://github.com/Kataglyphis/OxidANT/blob/develop/docs/shaders.md) |
| API docs (rustdoc) | [rust.jonasheinle.de](https://rust.jonasheinle.de) |
| Rules for agents and contributors, CI | [AGENTS.md](https://github.com/Kataglyphis/OxidANT/blob/develop/AGENTS.md) |
| Known work | [BACKLOG.md](https://github.com/Kataglyphis/OxidANT/blob/develop/BACKLOG.md) |
| Changes | [CHANGELOG.md](https://github.com/Kataglyphis/OxidANT/blob/develop/CHANGELOG.md) |

## Contributing and contact

OxidANT is one of the [Kataglyphis repositories](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/repository-family.md),
which share one way to contribute and one contact. Licence: MIT, see [LICENSE](https://github.com/Kataglyphis/OxidANT/blob/develop/LICENSE).
