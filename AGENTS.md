# AGENTS.md

Guidance for AI agents (and humans) working in OxidANT.

**Reuse before adding Bash or PowerShell code.** Search this repository and every direct
submodule, including `third_party/ANTfrastructure`, for an existing implementation. Call or
extend its canonical owner, passing project-specific values as arguments. For new behavior
needed by multiple consumers, create or extend one shared owner module and call it here.
Keep unique product logic in this repository.

Laid out on the hub's [six-section template](third_party/ANTfrastructure/shared/templates/AGENTS.md.template):
what would be true in another project is linked in § 2, the rest is written out in § 4. Dated history
lives in [`CHANGELOG.md`](CHANGELOG.md).

## 1. What this project is

The Kataglyphis family's Rust workspace: the crates four other repositories build as a submodule,
so renames are expensive ([Consumers](#consumers)).

The root `Cargo.toml` is both the workspace and the root package `oxidant`: a lib with
`cdylib`/`staticlib`/`rlib` crate types. No crate has a Cargo feature: every target builds what it
can run ([§ Targets and their system dependencies](#targets-and-their-system-dependencies)). Every
crate, what `src/` and `tests/` hold, and the two vendored crates under `third_party/`:
[`docs/crates.md`](docs/crates.md). Crates: `crates/accel_bridge`, `crates/assets`, `crates/bridge_support`,
`crates/burn_demos`, `crates/cli`, `crates/core`, `crates/cxx_bridge`, `crates/esp32`, `crates/esp32-protocol`,
`crates/esp32-protocol-web`, `crates/gui`, `crates/inference`, `crates/media`, `crates/observant`, `crates/py_bridge`, `crates/render_core`, `crates/telemetry`,
`crates/text`, `crates/text_web`, `crates/vision_core`, `crates/vision_core_web` and `crates/webgpu_renderer`;
the root package's modules are `src/api` (the flutter_rust_bridge surface) and `src/platform`.

### Consumers

A rename or a `[lib] name` change goes into each of these **in the same change**; what each one
names, file by file: [`docs/crates.md` § Consumers](docs/crates.md#consumers).

- [OmniAccelerANT](https://github.com/Kataglyphis/OmniAccelerANT): the root package through
  flutter_rust_bridge, and `crates/observant`.
- [BeschleunigerBallett](https://github.com/Kataglyphis/BeschleunigerBallett): `crates/cxx_bridge`
  through Corrosion, `crates/webgpu_renderer` through plain cargo. The package name, the staticlib
  and the bridge file names are part of its build: a new bridge file joins its `FILES` in the same
  change. Its non-Debug builds select `[profile.bridge]`, without which `guarded()` catches no panic.
  The bridge links only wgpu-free crates (`crates/assets`, `crates/render_core`, `crates/bridge_support`);
  a renderer module moves to `crates/render_core`, re-exported under its old path, in the change that bridges it.
- [OrchestrANT](https://github.com/Kataglyphis/OrchestrANT): `crates/py_bridge` through a path dependency.
- [AccelerANTgine](https://github.com/Kataglyphis/AccelerANTgine): `crates/accel_bridge` through
  Corrosion, the same rules as BeschleunigerBallett's bridge.

## 2. What ANTfrastructure owns — links only

Containers, CI plumbing and PowerShell belong to the submodule; search it before writing a helper. Start at
[`third_party/ANTfrastructure/docs/INDEX.md`](third_party/ANTfrastructure/docs/INDEX.md), which maps
topic → owning document.

| Question | Document |
| --- | --- |
| Setting up a Windows host for Stevedore | [`windows-host-setup.md`](third_party/ANTfrastructure/docs/windows-host-setup.md) |
| Layer commits, process isolation, wcifs and bindFlt | [`windows-builds.md`](third_party/ANTfrastructure/docs/windows-builds.md) |
| Dev Drive filter setup, bind mount vs tar-pipe, container reuse | [`windows-container-build-performance.md`](third_party/ANTfrastructure/docs/windows-container-build-performance.md) |
| The sccache standard: two cache levels on every host | [`sccache-standard.md`](third_party/ANTfrastructure/docs/sccache-standard.md) |
| How do I run Linux containers on Windows? | [`linux-containers-on-windows.md`](third_party/ANTfrastructure/docs/linux-containers-on-windows.md); this repo's command and its traps: [`docs/getting-started.md`](docs/getting-started.md#linux-containers-locally-rancher-desktop) |
| Which image, which tag, which engine? | [`adopting-in-a-new-project.md`](third_party/ANTfrastructure/docs/adopting-in-a-new-project.md) |
| Which lanes run when, how to ask for one (`[ci windows]`, `[ci arm64]`, `[ci all]`), and when `main` is released | [`branch-and-release-strategy.md`](third_party/ANTfrastructure/docs/branch-and-release-strategy.md) |
| Why did my lane not run? | [`ci-build-triggers.md`](third_party/ANTfrastructure/docs/ci-build-triggers.md) |
| How do I upgrade a dependency, and what will `--apply` refuse to move? | [`dependency-updates.md`](third_party/ANTfrastructure/docs/dependency-updates.md) |
| Helpers to reach for before writing a PowerShell function, a cargo step or a CI action | [adopting § *Reach for these before writing a helper*](third_party/ANTfrastructure/docs/adopting-in-a-new-project.md#reach-for-these-before-writing-a-helper); the MSI step is the hub's `Invoke-MsiPackage` in `WindowsMsix.Common` |
| Code comments: one line, only the why; gated | [the hub rule, Comments](third_party/ANTfrastructure/AGENTS.md#comments-one-line-only-the-why) |
| Searching the tree: `rg`, not `grep -r` | [the hub rule, Searching](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/AGENTS.md#searching-the-tree-ripgrep-rg) |

**When this file contradicts one of those, the submodule wins.** Link procedures; never retype them here.
Every script and module carries `#requires -Version 7.0` and CI invokes `pwsh`. The arm64 test staging,
its Pester fixtures and the shader copy: [`docs/windows.md` § The rules, and the host side](docs/windows.md#the-rules-and-the-host-side).

## 3. Critical invariant: submodule pins

Builds are only supported against the recorded submodule gitlink, the commit CI builds green;
`git submodule update --checkout --recursive` restores it. If a drifted submodule is what you want,
move the gitlink **and** fix the fallout in the same change; do not fork upstream behaviour locally.

**The `.gitmodules` url is `https://`, never `git@github.com:`**: a recursive checkout of any of the
[Consumers](#consumers) inherits it. Why, and how to change one:
[the hub's § *Submodule URLs are https, never `git@`*](third_party/ANTfrastructure/docs/adopting-in-a-new-project.md#submodule-urls-are-https-never-git).

`third_party/ANTfrastructure` supplies every gate: the shellcheck/actionlint/gitleaks binaries, the
cargo, packaging and docs drivers, the Windows modules and the ORT census. A drifted gitlink silently
changes every gate, and `git submodule status` marks it only with a `+`. The images are the exception:
the lanes take them from the hub's actions and reusable workflows at `@develop`, which read
`versions.env` at that ref, not at the pin.

The hub's `Submodule.Pins.Tests.ps1` guards the pins from
[`.github/workflows/submodule-pins.yml`](.github/workflows/submodule-pins.yml): every configured
submodule is checked out, at its recorded commit, and pinned to a commit its remote still has. It
stays separate from `lint-gates.yml` because the Pester pin (`3.4.0`) has no Linux release.

`RUST_VERSION`, `CARGO_AUDIT_VERSION` and `CARGO_DENY_VERSION` are read from the hub's
`third_party/ANTfrastructure/linux/scripts/01-core/versions.env` at run time, never copied. No CI image reference is written here:
`verify_ci_image_refs.py` check D fails one.

## 4. Pitfalls specific to this project

### The trap a Windows checkout hits before anything runs

A CRLF checkout breaks bash in the container at `set: pipefail\r: invalid option name`. `.gitattributes`
pins `*.sh` (and the workflows and `models.lock`) to LF; an older checkout needs the one-time fix in
[the hub's linux-cross-failures.md](third_party/ANTfrastructure/docs/linux-cross-failures.md#set-pipefailr-invalid-option-name).

### The bin was renamed, not the lib — do not undo it

A bin named `oxidant` would collide with the root lib on `oxidant.pdb`
([rust-lang/cargo#6313](https://github.com/rust-lang/cargo/issues/6313)), and `[lib] name` decides
file names the [Consumers](#consumers) build against: any rename moves them in the same commit.
`BINARY_FILE` is the cargo artefact, `BINARY` what a user invokes. Every package carries its runtime
closure, its model, the project's `LICENSE` and `licenses/cargo/`; never write a notice by hand:
[`docs/packaging.md`](docs/packaging.md#the-bin-was-renamed-not-the-lib--do-not-undo-it).

### Inside the Stevedore Windows container

Sources and artifacts travel by tar-pipe, cargo's trees stay outside the workspace, and everything
is `pwsh`: [`docs/windows.md`](docs/windows.md#inside-the-stevedore-windows-container).

### `cargo_fmt_clippy.sh`

The `fmt-clippy` step runs ANTfrastructure's `cargo_fmt_clippy.sh` and gates on it. Pass clippy flags
through `CARGO_CLIPPY_ARGS`, never by editing the driver.

- Scope: `scripts/linux/ci-container-steps.sh` sets `CARGO_CLIPPY_ARGS` to `--workspace --locked`,
  the whole workspace with nothing left out. Positional arguments reach `cargo fmt` only.
- Then the renderer and the vision crates on wasm32: `cargo clippy -p kataglyphis_webgpu_renderer -p
  kataglyphis_vision_core -p kataglyphis_vision_core_web --locked --target wasm32-unknown-unknown -- -D warnings`,
  since the browser's code gets no lint from the host run. The `vision-web` step replays ModelANT's
  contract on the browser's vision module in node ([testing.md](docs/testing.md#vision_core-in-the-browser)).
- The step first fails a stale `src/frb_generated.rs`. `scripts/linux/frb-codegen.sh` is the one
  flutter_rust_bridge input and flag set, also used by OmniAccelerANT's generator; regenerate after
  changing `src/api`: [the bridge bindings](docs/testing.md#the-bridge-bindings).

### Never expand a manifest template with `-replace`

PowerShell treats the replacement side as a substitution template, so a value containing `$&`
re-inserts the matched token into the manifest. `Expand-XmlTemplateTokens` uses an ordinal
`[string].Replace` and escapes each value itself.

### Targets and their system dependencies

**No crate has a Cargo feature, and none may get one.** Every dependency is unconditional or
`[target.'cfg(...)'.dependencies]`; every gate in the code is a target `cfg` or the root's
`cfg(desktop)` (Linux, Windows, macOS, set by `build.rs`). A `--features` on the command line fails.

| Target | What builds | Needs |
| --- | --- | --- |
| Linux x64/arm64 (`:latest`), riscv64 (cross, the image's sysroot), Windows x64/arm64 (`:winamd64`, `:winarm64`) | The whole workspace: tract plus the chain ORT with CUDA registered (DirectML on Windows), GStreamer capture, the webcam engine, the wgpu GUI, the ESP32 bridge, the burn demos | GStreamer's development files (source-built into `/opt/gstreamer` on `PKG_CONFIG_PATH`; never the distro's `libgstreamer*-dev`, which the image purges), the chain ORT at run time |
| `aarch64-linux-android` (OmniAccelerANT's Cargokit) | `oxidant` alone: the detector on tract; the webcam and ESP32 calls answer that the target has neither | The NDK: no GStreamer, serial port or chain ORT exists there |
| `wasm32-unknown-unknown` (OmniAccelerANT's web build) | `oxidant` alone, without the detector, whose model loads from a file the web cannot have | The wasm target |

- **ORT is `load-dynamic` everywhere**; `download-binaries` (pyke's prebuilt ORT, plus `openssl-sys`)
  is banned, and `scripts/linux/check-ort-chain-only.sh` gates it. `crates/core/src/ort_dylib.rs`
  finds the chain ORT (`ORT_DYLIB_PATH`, the exe's directory and its `lib/`, then `$env:ONNX_ROOT\bin`
  or `ORT_LIB_LOCATION`, then `/usr/local/lib/onnxruntime-cpu/lib`; never a bare-name load) and refuses
  a file without the chain's source path.
- tract is the fallback, and says so: with `KATAGLYPHIS_ONNX_BACKEND` unset a failed ORT load warns
  `Falling back to tract: <ORT's reason>`. `ort` refuses the fallback, `tract` skips ORT.
- Both GUIs build on Linux; GTK4 >= 4.10 comes from the image and the Linux test step requires the
  GTK lifecycle test under Xvfb ([running.md](docs/running.md#the-gtk4-camera-gui-linux)).
- The camera GUI's wgpu has no GL backend: the `opengl32.dll` import GL brings stops the CLI from
  loading in Windows Server Core ([testing.md](docs/testing.md#on-windows-the-renderers-tests-run-outside-the-container)).

In the image, "install the -dev package" is the wrong instinct; a plain Ubuntu box does need them.

### Known gaps

- On arm64 the renderer tests run llvmpipe at 128-bit vectors: `ci-container-steps.sh` exports
  `LP_NATIVE_VECTOR_WIDTH=128` on an aarch64 host, and the GPU tests refuse a wider llvmpipe there
  ([testing.md § The GPU tests must render](docs/testing.md#the-gpu-tests-must-render)).
- The Linux lanes render the golden tests on lavapipe, Windows on WARP. `KATAGLYPHIS_REQUIRE_GPU=1`
  fails a test that found no adapter instead of passing it.
- OxidANT owns `shaders/` and its checked-in generated WGSL. Regenerate through the hub compiler and
  run `compile-slang-shaders.sh --check`; never hand-edit WGSL ([shaders.md](docs/shaders.md)).

### Shared inference and texture contracts

`third_party/ModelANT` supplies test-only preprocessing, decode and text-generation references; model
weights come from `models.lock`. Keep its gitlink aligned with the C++ consumer when the contract
changes. The one-entry model cache returns a stable reference per request, so replacing the model
path cannot redirect an in-flight call.

`abi/texture.json` generates `include/kataglyphis_texture_abi.h` and `src/texture_abi.rs`; run
`scripts/generate-texture-abi.py --check`. A contract change regenerates both files and updates
Omni's pinned header. Rust checks `knt_api_version` before resolving `knt_push_frame`; a breaking
signature needs a version bump and coordinated consumer changes ([testing.md](docs/testing.md)).

Detection API: `detect_rgba`, `detector_labels` and `WebcamStreamConfig.classes` take class ids.
Keep `detect_persons_rgba` and `start_webcam_inference` as wrappers and rename nothing named
`person_*`: OmniAccelerANT binds them. The class names live once, in `kataglyphis_core::coco`. Every
`KATAGLYPHIS_ORT_DEVICE` but `cpu` and `auto` fails with `ProviderUnavailable` when its provider is
missing; never add a CPU fallback for a named provider. `migraphx`'s path and registration policy is
the hub's exact `crates/inference/src/ort_plugin_eps.rs`: never edit that copy, change the hub.
`ort_plugin.rs` registers it by path once per process and appends exactly one device by `device_id`:
never the by-name append, an option the plugin does not list, or an unregister
([running.md](docs/running.md)). `check-backend-parity.sh` compares ORT against tract, XNNPACK and
DNNL ([testing.md](docs/testing.md)).

### Tests and scripts that read source text

- `crates/webgpu_renderer/tests/buffer_desc_single_definition.rs` pins the two `BufferDescriptor`
  outliers in `crates/webgpu_renderer/src/render/occlusion.rs` and `crates/webgpu_renderer/src/render/histogram.rs` by line number: update its `assert_eq!` when you move one.
- `TEXTURE_2D_SHAPE_OK` must stay on the first line of its `wgpu::TextureDescriptor {` body
  (`crates/webgpu_renderer/tests/texture_desc_single_definition.rs`).
- `scripts/linux/check-ort-chain-only.sh --help` prints lines 2-10 of the file.
- The bootstrap copies (`scripts/linux/lib/antfrastructure.sh`, `scripts/windows/Resolve-BuildModule.ps1`)
  and `scripts/linux/lib/renovate-git-mode.sh` come from the hub; `sync-shared-config.sh --check` guards
  them. Re-copy after an upstream change.

### Verifying locally on a Windows box (no MSVC required)

Without MSVC nothing links (`link: missing operand`): use the container
([`docs/getting-started.md`](docs/getting-started.md#linux-containers-locally-rancher-desktop)).

## 5. Build, run, test

Local runs use the CI image: prefix each command with `bash scripts/linux/run-in-container.sh`
([sccache](third_party/ANTfrastructure/docs/sccache-standard.md#local-container-runs)). Build and package scripts refuse the host.

```bash
cargo build --workspace --locked                      # dev/debug
cargo build --workspace --locked --profile profile    # custom: release + debuginfo
cargo build --workspace --locked --release            # fat LTO, codegen-units 1, panic=abort, stripped
cargo build --locked --profile observant -p kataglyphis_observant  # the camera service: release, but a panic unwinds
cargo build --locked --profile bridge -p kataglyphis_cxx_bridge    # the C++ engine's bridge: release, but a panic unwinds
cargo build --locked --profile bridge -p kataglyphis_accel_bridge  # AccelerANTgine's bridge, the same profile
cargo test  --workspace --locked                      # unit + integration + proptest fuzz + doc tests
cargo test  -p kataglyphis_observant --locked         # one crate; package names are in docs/crates.md
cargo run -p kataglyphis_cli -- --help                # the CLI is its own package
cargo run -p kataglyphis_burn_demos --bin burn_demos  # the burn demos
```

The suite with its `KATAGLYPHIS_REQUIRE_*` variables, the benchmarks and the real-model test:
[`docs/testing.md`](docs/testing.md).
A missing model, GPU, GStreamer, GTK or GenAI fails a lane that requires it; it never skips.

- `bash scripts/linux/quality-report.sh` measures this checkout into `logs/code-quality/`;
  `--compare previous-develop` grades it (exit 0 ok, 1 regressed, 2 incomplete). A regressed verdict on
  develop is fixed or recorded in `BACKLOG.md` before new feature work. `--perf-host` grades latency on a
  quiet host ([testing.md § Latency](docs/testing.md#latency-on-a-quiet-host)).
- riscv64 runs the text contract on scalar MLAS alone ([`docs/ci.md`](docs/ci.md#the-riscv64-lane)): keep
  the detector suites on RVV, and remove the override when the chain's ORT carries the RVV fix.
- Text generation keeps its contract ([`docs/text.md`](docs/text.md)): `seed`, `json_schema` and `stop`
  reach both backends; a schema on a GenAI built without llguidance fails with
  `TextError::JsonSchemaUnsupported`, never an unconstrained answer. The SmolLM2 contract model comes from
  `resources/models/llm.lock` through `fetch-models.sh --llm` only, never the default fetch, so no installer carries it.
- Coverage holds each crate to its floor (`check-crate-coverage.py`); floors and `cargo mutants`:
  [`docs/testing.md`](docs/testing.md#coverage-and-mutation-testing).

**Run the lint gates before pushing**: `bash scripts/linux/run-lint-gates.sh` and `fmt-clippy`. Once per clone, `git config core.hooksPath
third_party/ANTfrastructure/shared/linux/templates/git-hooks` makes a commit check what is staged and a
push run `scripts/linux/run-lint-gates.sh` and `scripts/linux/pre-push-checks.sh`. Stage files by name,
never `git add -A`.

### The cat cam service

`kataglyphis_observant` is everything an ObservANT board runs: [`docs/observant.md`](docs/observant.md#the-cat-cam-service); the
Raspberry Pi 5 runner: [§ The cat producer](docs/observant.md#the-cat-producer-on-a-raspberry-pi-5).

### Build & test in the Stevedore Windows container

The driver is `scripts\windows\container\Invoke-StevedoreBuild.ps1`. Host-side mechanics are the hub's, so never copy their commands
back here: [`docs/windows.md`](docs/windows.md#the-rules-and-the-host-side).

### Continuous integration

Linux x64 and the gates run on every push; a change to code only another lane builds asks for it with
`[ci windows]`, `[ci arm64]`, `[ci linux]`, `[ci riscv64]`, `[ci x64]` or `[ci all]`. Lane by lane, the security audit and the static-analysis
lanes: [`docs/ci.md`](docs/ci.md).

| Workflow | What it is |
| --- | --- |
| `linux-x64.yml`, `linux-arm64.yml` | Build, test, package and benchmark through `reusable-linux.yml` |
| `linux-riscv64.yml` | Cross-built on amd64, tested under QEMU; the GPU suites weekly |
| `windows-x64.yml`, `windows-arm64-cross.yml` | Thin callers of the hub's `container-ci-windows.yml` |
| `on-request.yml` | Reads the commit message's `[ci ...]` tokens and starts those lanes |
| `web-browser.yml` | On request (`[ci web]`, `[ci browser]`): the wasm demo in headless Chrome ([testing.md](docs/testing.md#the-web-demo-in-a-browser)) |
| `release.yml` | Every push to `main`: all five lanes, then `v<version>` |
| `retry-disk-refusal.yml` | Re-runs one job refused for runner disk; never `On request`, `release.yml` or a GPU candidate lane |
| `docs.yml` | The rustdoc site and the `docs/` guides |
| `lint-gates.yml` | The hub's lint gates, PowerShell lint, script suites and generated-artifact checks |
| `powershell-quality.yml` | PowerShell complexity, strict on every push and PR |
| `python-static.yml` | Strict Ruff and ty |
| `python-refactor.yml` | On-demand refactor preview; uploads a patch and publishes nothing |
| `code-quality-report.yml` | `quality-report.sh` on every push and PR |
| `security-audit.yml` | The hub's lockfile audit over `Cargo.lock` |
| `ort-license-mutations.yml` | The package-license and ORT mutation recipes |
| `rust-mutants.yml` | Sundays and by hand: the `cargo mutants` groups of [testing.md](docs/testing.md), nothing gated |
| `settings-sweep.yml` | Sundays and by hand: the renderer's all-maximum settings sweep on lavapipe |
| `renovate-entrypoint.yml` | Checks the Renovate wrapper and config; runs no upgrade |
| `submodule-pins.yml` | The hub's pin suite when a gitlink moves |
| `linux-x64-amd-gpu.yml` | Dispatch only: an unverified AMD GPU package candidate |
| `linux-nvidia-gpu.yml`, `linux-nvidia-gpu-build.yml` | Dispatch only: unverified NVIDIA candidates and their reusable build |
| `windows-gpu-candidates.yml` | Dispatch only: unverified Windows GPU candidates |

Nothing generated may be tracked, and a PowerShell unit over 15
cyclomatic, 5 nesting or 80 function lines fails the job: split it, never raise a limit. Lint the
workflows locally with `bash third_party/ANTfrastructure/linux/scripts/lint-workflows.sh .`; the
trailing `.` is load-bearing, since without it the script lints the hub's workflows.

### Dependency upgrades

Renovate runs as a local CLI (`bash scripts/linux/renovate-local.sh`); its commands, what `--apply`
writes, WSL and the token: [`docs/updates.md`](docs/updates.md). CI verifies the wrapper and config,
without running upgrades; the Renovate GitHub App stays disabled. **A run reports; `--apply` only when
the owner asked for it in that turn**
([`dependency-updates.md`](third_party/ANTfrastructure/docs/dependency-updates.md)).

## 6. Docs owned by this repo

**Write docs like a developer: short and precise** ([the hub's rules](third_party/ANTfrastructure/docs/writing-docs.md)).
State what a thing does, how to run it and what breaks; no filler, no marketing, no repetition.

`run-lint-gates.sh --agents-drift` holds this file to the tree: section 1 names every crate and `src`
module, section 5 every workflow and binary, `docs.yml` every page in `docs/`, and `BACKLOG.md` every
open `LAI-O` ID. A finding is fixed by naming the thing, never by an exception.

Besides the guides in `docs/`: `crates/webgpu_renderer/README.md` and `docs/`, and each vendored crate's
`PATCHED.md`. `docs.yml` publishes rustdoc to <https://rust.jonasheinle.de> on every push to `develop` or `main`. A behaviour change updates its doc in the same change.

The README is a short overview ([the family's README rule](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/repository-family.md#the-readme-rule)).
Everything else is a guide in `docs/`, one row each in the README's *Documentation* table:
[`getting-started.md`](docs/getting-started.md), [`crates.md`](docs/crates.md),
[`testing.md`](docs/testing.md), [`running.md`](docs/running.md), [`observant.md`](docs/observant.md),
[`windows.md`](docs/windows.md), [`packaging.md`](docs/packaging.md), [`text.md`](docs/text.md),
[`shaders.md`](docs/shaders.md), [`ci.md`](docs/ci.md) and [`updates.md`](docs/updates.md). A new guide
gets a row there and a line in `docs.yml`'s `guides`. The README links with absolute GitHub URLs and
tags every code block with a language, because it is also the `oxidant` crate's rustdoc front page
(`src/lib.rs`): a relative link 404s there and an untagged block compiles as a doc test. The guides
keep relative links ([`getting-started.md` § API docs](docs/getting-started.md#api-docs)).

### Large tracked files and models

Only the README's hero image is tracked large. Models are data, named with their SHA-256 in
`resources/models/models.lock` and fetched by `scripts/linux/fetch-models.sh`; the class names are the
hub's synced `coco-classes.txt`. What may join them: [`docs/crates.md`](docs/crates.md#large-tracked-files).

### Conventions

- Version pins and single sources of truth follow the ANTfrastructure ecosystem; link what the submodule documents.
- Never commit build outputs: `/target`, root `/debug`, `/profile`, `/release` and `logs/` are gitignored.
