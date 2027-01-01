# AGENTS.md

Rules and commands for coding agents and contributors in OxidANT. The family-wide rules (reuse the hub
before writing a helper, one-line why-comments, `rg`, branches and pull requests against `develop`,
Renovate, the writing rules, checks in the family image first) are the hub's:
[rules for every family repository](third_party/ANTfrastructure/AGENTS.md#rules-for-every-family-repository).

## 1. What this project is

The Kataglyphis family's Rust workspace. Four other repositories build its crates as a submodule,
so a rename is expensive ([§ 3](#3-critical-invariant-submodule-pins)). The root `Cargo.toml` is both
the workspace and the root package `oxidant`, a `cdylib`/`staticlib`/`rlib` library.

| Path | What lives there |
| --- | --- |
| `src/` | The root package `oxidant`: `src/api` (the flutter_rust_bridge surface), `src/knowledge_host` (the index behind it) and `src/platform` |
| `crates/` | The workspace crates; what each one is: [docs/crates.md](docs/crates.md) |
| `tests/` | The CLI's integration tests |
| `shaders/` | The Slang sources and their checked-in WGSL ([docs/shaders.md](docs/shaders.md)) |
| `abi/` | `texture.json`, which generates `include/kataglyphis_texture_abi.h` and `src/texture_abi.rs` |
| `resources/models/` | `models.lock`, `llm.lock`, `speech.lock` and `meaning.lock`: the models by URL and SHA-256, never the files |
| `crates/inference/models/` | `detector-m.lock`: the larger detector, fetched on request and never packaged |
| `crates/inference/tests/frames/` | `frames.lock`: the labelled photos the detector is measured on, never the files |
| `scripts/linux/`, `scripts/windows/` | Thin wrappers over hub drivers, plus this repo's checks |
| `third_party/` | The submodules `ANTfrastructure` and `ModelANT`, and the vendored crates, each with a `PATCHED.md` |

Crates from A to E: `crates/accel_bridge`, `crates/assets`, `crates/bridge_support`, `crates/burn_demos`,
`crates/cli`, `crates/core`, `crates/cxx_bridge`, `crates/esp32`, `crates/esp32-protocol`,
`crates/esp32-protocol-web`, `crates/etc2_decode`. From G to K: `crates/gui`, `crates/inference`,
`crates/knowledge`, `crates/knowledge_cli`. From M to P: `crates/media`, `crates/observant`, `crates/ort`, `crates/probes`,
`crates/py_bridge`. From R to W: `crates/render_core`, `crates/speech`, `crates/telemetry`, `crates/text`,
`crates/text_web`, `crates/vision_core`, `crates/vision_core_web`, `crates/webgpu_renderer`.

## 2. What ANTfrastructure owns — links only

Start at [`third_party/ANTfrastructure/docs/INDEX.md`](third_party/ANTfrastructure/docs/INDEX.md): it maps
each topic to its owning page. When this file contradicts the hub, the hub wins.

| Topic | Where |
| --- | --- |
| Lanes, `[ci ...]` tokens, releases | [branch-and-release-strategy.md](third_party/ANTfrastructure/docs/branch-and-release-strategy.md), [ci-build-triggers.md](third_party/ANTfrastructure/docs/ci-build-triggers.md) |
| Images, tags, the Windows host and container | [adopting-in-a-new-project.md](third_party/ANTfrastructure/docs/adopting-in-a-new-project.md), [windows-builds.md](third_party/ANTfrastructure/docs/windows-builds.md), [windows-container-build-performance.md](third_party/ANTfrastructure/docs/windows-container-build-performance.md) |
| Linux containers on Windows | [linux-containers-on-windows.md](third_party/ANTfrastructure/docs/linux-containers-on-windows.md) |
| sccache: two cache levels on every host | [sccache-standard.md](third_party/ANTfrastructure/docs/sccache-standard.md) |
| Helpers to reuse | [adopting § Reach for these](third_party/ANTfrastructure/docs/adopting-in-a-new-project.md#reach-for-these-before-writing-a-helper) |
| Dependency upgrades | [dependency-updates.md](third_party/ANTfrastructure/docs/dependency-updates.md) |
| Gates and their allowlists | [code-quality-tooling.md](third_party/ANTfrastructure/docs/code-quality-tooling.md) |

## 3. Critical invariant: submodule pins

- Build only against the recorded gitlinks; `git submodule update --checkout --recursive` restores them. A
  wanted drift moves the gitlink and fixes the fallout in the same change.
- Keep the `.gitmodules` URLs `https://`, never `git@`: every consumer's recursive checkout inherits them
  ([why](third_party/ANTfrastructure/docs/adopting-in-a-new-project.md#submodule-urls-are-https-never-git)).
- The hub pin supplies every gate, driver and module; a moved pin changes them all. The images are the
  exception: the lanes read `versions.env` through the hub's actions at `@develop`.
- Read `RUST_VERSION`, `CARGO_AUDIT_VERSION` and `CARGO_DENY_VERSION` from the hub's `versions.env`; never
  copy them. Write no CI image reference: `verify_ci_image_refs.py` fails one.
- `lint-gates.yml` runs the hub's `Submodule.Pins.Tests.ps1`.
- A change adds a file to `changelog.d/` and leaves `CHANGELOG.md` alone
  ([how](third_party/ANTfrastructure/docs/changelog-entries.md)).
- Move `third_party/ModelANT` with the contract it carries; keep it aligned with the C++ consumers.

A rename, a `[lib] name` change or a bridge file change goes into every consumer in the same change
([crates.md § Consumers](docs/crates.md#consumers)):

- OmniAccelerANT: the root package through flutter_rust_bridge, and `crates/observant`.
- BeschleunigerBallett: `crates/cxx_bridge` through Corrosion (a new bridge file joins its `FILES`), and
  `crates/webgpu_renderer` through cargo. Its non-Debug builds select `[profile.bridge]`; without it
  `guarded()` catches no panic.
- AccelerANTgine: `crates/accel_bridge` through Corrosion. The same rules hold. Its engine runs on `crates/ort`.
- OrchestrANT: `crates/py_bridge` through a path dependency. Its patch entry names `third_party/tract-linalg`.

The C++ bridges link only wgpu-free crates. A renderer module moves to `crates/render_core`, re-exported
under its old path, in the change that bridges it.

## 4. Pitfalls specific to this project

- Add no Cargo feature: every target builds what it can run, gated by `cfg`
  ([crates.md § No features](docs/crates.md#no-features-the-target-decides)).
- Load ORT dynamically; pyke's `download-binaries` is banned and `check-ort-chain-only.sh` fails it
  ([crates.md § System dependencies](docs/crates.md#system-dependencies)).
- Add no CPU fallback for a named `KATAGLYPHIS_ORT_DEVICE`: it runs or fails with `ProviderUnavailable`
  ([running.md](docs/running.md)).
- Never edit `crates/ort/src/ort_plugin_eps.rs`; it is the hub's copy ([running.md](docs/running.md)).
- Keep `detect_persons_rgba` and `start_webcam_inference`, and rename nothing named `person_*`:
  OmniAccelerANT binds them. Class names live once, in `kataglyphis_core::coco`.
- Never rename the root lib back: `[lib] name` sets the file names consumers link
  ([packaging.md](docs/packaging.md#the-bin-was-renamed-not-the-lib--do-not-undo-it)).
- Never write a licence notice by hand; packages carry `LICENSE` and `licenses/cargo/`
  ([packaging.md](docs/packaging.md)).
- Regenerate `src/frb_generated.rs` with `scripts/linux/frb-codegen.sh` after changing `src/api`
  ([testing.md](docs/testing.md#the-bridge-bindings)).
- Regenerate the texture ABI from `abi/texture.json`; a breaking signature bumps `knt_api_version`
  ([testing.md](docs/testing.md)).
- Never hand-edit WGSL; regenerate it through the hub compiler ([shaders.md](docs/shaders.md)).
- Pass clippy flags through `CARGO_CLIPPY_ARGS`, never by editing the hub driver
  ([testing.md](docs/testing.md#formatting-and-lints)).
- Set `KATAGLYPHIS_REQUIRE_GPU=1` in a test run that must render; without it a GPU test passes on
  nothing ([testing.md](docs/testing.md#the-gpu-tests-must-render)).
- A missing model, GPU, GStreamer, GTK or GenAI fails a lane that requires it; never make it skip
  ([testing.md](docs/testing.md)).
- Update the source-text tests when you move the code they pin
  ([testing.md](docs/testing.md#tests-that-read-source-text)).
- Re-copy `scripts/linux/lib/antfrastructure.sh`, `scripts/windows/Resolve-BuildModule.ps1` and
  `scripts/linux/lib/renovate-git-mode.sh` from the hub; never edit them. `sync-shared-config.sh --check` guards them.
- Keep `*.sh` LF; a CRLF checkout fails at `set: pipefail\r`
  ([getting-started.md](docs/getting-started.md#on-a-windows-checkout)).
- Never let `crates/knowledge` write to a user's folder. Hand it a model only as `LocalModel`
  ([knowledge.md](docs/knowledge.md#rules)).
- Track no build output and no model file; models are rows in `resources/models/models.lock`
  ([crates.md](docs/crates.md#large-tracked-files)).

## 5. Build, run, test

Run every check locally first, in the family image where the table says so
([run it locally first](third_party/ANTfrastructure/docs/consumer-image-contract.md#run-it-locally-first)).
For a CI-image row, prefix the command with `bash scripts/linux/run-in-container.sh`: it keeps both
[sccache levels](third_party/ANTfrastructure/docs/sccache-standard.md#local-container-runs). Build and package scripts refuse the host.

| Task | Command | Runs in |
| --- | --- | --- |
| Build | `cargo build --workspace --locked` | CI image or host |
| Build the camera service | `cargo build --locked --profile observant -p kataglyphis_observant` | CI image or host |
| Build the program for your own files | `cargo build --locked --profile knowledge -p kataglyphis_knowledge_cli` | CI image or host |
| Build a C++ bridge | `cargo build --locked --profile bridge -p kataglyphis_cxx_bridge` (or `-p kataglyphis_accel_bridge`) | CI image or host |
| Test | `cargo test --workspace --locked` | CI image |
| Test one crate | `cargo test -p kataglyphis_observant --locked` | CI image or host |
| Format and lint | `bash scripts/linux/ci-container-steps.sh fmt-clippy` | CI image |
| Lint gates | `bash scripts/linux/run-lint-gates.sh` | host |
| Lint the workflows | `bash third_party/ANTfrastructure/linux/scripts/lint-workflows.sh .` | host |
| Quality report | `bash scripts/linux/quality-report.sh --compare previous-develop` | host |
| API docs | `bash scripts/linux/ci-container-steps.sh docs` | CI image |
| Docs site and link gate | `bash scripts/linux/check-docs-site.sh` | CI image |
| Windows build | `pwsh scripts/windows/container/Invoke-StevedoreBuild.ps1` ([windows.md](docs/windows.md)) | Windows host |
| Run the CLI | `cargo run -p kataglyphis_cli -- --help` | host |

- Hooks, once per clone, by absolute path:
  `git config core.hooksPath "$(git rev-parse --show-toplevel)/third_party/ANTfrastructure/shared/linux/templates/git-hooks"`. A push runs
  `run-lint-gates.sh` and `scripts/linux/pre-push-checks.sh`. Stage files by name, never `git add -A`.
- Fix a regressed quality verdict on `develop`, or record it in `BACKLOG.md`, before new feature work.
- Binaries: `kataglyphis_cli`, `kataglyphis_observant`, `burn_demos`, `knowledge`
  ([running.md](docs/running.md), [observant.md](docs/observant.md), [knowledge.md](docs/knowledge.md)).
- Workflows, each described in [docs/ci.md](docs/ci.md#workflows): `linux-x64.yml`, `linux-arm64.yml`,
  `linux-riscv64.yml`, `reusable-linux.yml`, `windows-x64.yml`, `windows-arm64-cross.yml`, `on-request.yml`,
  `web-browser.yml`, `release.yml`, `retry-disk-refusal.yml`, `docs.yml`, `lint-gates.yml`,
  `python-refactor.yml`, `code-quality-report.yml`,
  `security-audit.yml`, `ort-license-mutations.yml`, `rust-mutants.yml`, `settings-sweep.yml`,
  `linux-gpu-candidates.yml`, `windows-gpu-candidates.yml`,
  `gpu-receipt.yml`. Also `nightly.yml` and `codeql.yml`.

## 6. Docs owned by this repo

Write docs by the hub's [writing rules](third_party/ANTfrastructure/docs/writing-docs.md), and change a doc
in the same change as the behaviour it describes.

| Page | Topic |
| --- | --- |
| [getting-started.md](docs/getting-started.md) | Prerequisites, build, API docs, local containers |
| [crates.md](docs/crates.md) | Every crate, what each target builds, the consumers, large files |
| [testing.md](docs/testing.md) | The suites, lints, GPU tests, coverage and mutants |
| [support-matrix.md](docs/support-matrix.md) | Build-target and capability evidence, rendered from [parity.toml](docs/parity.toml) |
| [running.md](docs/running.md) | The CLI, the GUIs, the demos and their variables |
| [observant.md](docs/observant.md) | The ObservANT cat cam service |
| [text.md](docs/text.md) | Language models and the text contract |
| [knowledge.md](docs/knowledge.md) | Questions about your own files: the index, the program, the rules |
| [shaders.md](docs/shaders.md) | Shader ownership and regeneration |
| [windows.md](docs/windows.md) | The Stevedore Windows container build |
| [packaging.md](docs/packaging.md) | Packages and GPU candidates |
| [ci.md](docs/ci.md) | Every workflow and lane |
| [updates.md](docs/updates.md) | Dependency updates and the patched crates |

- A new guide gets a row in the README's *Documentation* table. The row is its card and its place
  in the docs site's sidebar.
- Regenerate the support matrix with `python3 third_party/ANTfrastructure/linux/scripts/parity_manifest.py --root . --write`;
  never hand-edit its block. Every cell names a test, an open backlog row or an approved n/a.
- The README is also the `oxidant` crate's rustdoc front page (`src/lib.rs`): link with absolute GitHub
  URLs and give every code block a language. The guides keep relative links.
- `agents-drift` holds this file to the tree: § 1 names every crate and `src` module,
  § 5 every workflow and binary, the README every page, `BACKLOG.md` every open `LAI-O` ID. Fix a finding
  by naming the thing.
