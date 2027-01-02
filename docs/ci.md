# Continuous integration

What each workflow does, when each lane runs and what it checks. The family's lane rules and `[ci ...]`
tokens are the hub's [branch-and-release-strategy.md](../third_party/ANTfrastructure/docs/branch-and-release-strategy.md).

## Workflows

| Workflow | What it is |
| --- | --- |
| `nightly.yml` | Tier 2: the heavy lanes on `develop` at 01:23 UTC when it moved, then `Nightly verdict` ([§ Tiers](#tiers)) |
| `codeql.yml` | CodeQL through the hub's reusable `codeql.yml`: Sundays, on a push to `main` and by hand |
| `linux-x64.yml`, `linux-arm64.yml` | Build, test, package and benchmark through `reusable-linux.yml` |
| `linux-riscv64.yml` | Cross-built on amd64, tested under QEMU; the GPU suites weekly ([§ The riscv64 lane](#the-riscv64-lane)) |
| `windows-x64.yml`, `windows-arm64-cross.yml` | Thin callers of the hub's `container-ci-windows.yml` |
| `on-request.yml` | Reads the commit message's `[ci ...]` tokens and starts those lanes |
| `web-browser.yml` | Every night when `develop` moved, and on `[ci web]` or `[ci browser]`: the wasm demo in headless Chrome ([testing.md](testing.md#the-web-demo-in-a-browser)) |
| `release.yml` | By hand on `develop`: a release candidate. Every push to `main`: `v<version>` from it, or every lane first |
| `retry-disk-refusal.yml` | Re-runs one job refused for runner disk; never `On request`, `release.yml` or a GPU candidate lane |
| `docs.yml` | The docs site: the README, the guides and rustdoc |
| `lint-gates.yml` | One job for the hub's lint gates, the script suites, Python, PowerShell, the lockfile audit, the Renovate entry point and the submodule pins; one for the generated-artifact checks |
| `python-refactor.yml` | On-demand refactor preview; uploads a patch and publishes nothing |
| `code-quality-report.yml` | `quality-report.sh`, nightly, on a push to `main` and by hand |
| `security-audit.yml` | Mondays and by hand: every finding of the lockfile audit over `Cargo.lock` |
| `ort-license-mutations.yml` | The package-license and ORT mutation recipes in the image, nightly, on a push to `main` and by hand |
| `rust-mutants.yml` | Sundays and by hand: the `cargo mutants` groups of [testing.md](testing.md#coverage-and-mutation-testing), nothing gated |
| `settings-sweep.yml` | Sundays and by hand: the renderer's all-maximum settings sweep on lavapipe |
| `linux-gpu-candidates.yml`, `windows-gpu-candidates.yml` | By hand, on `[ci gpu]` and for a release: the GPU packages, unverified ([packaging.md](packaging.md#gpu-package-candidates)) |
| `gpu-receipt.yml` | Files the receipt of a check on the owner's GPU ([packaging.md](packaging.md#from-a-candidate-to-a-release)) |

## Tiers

CI runs in the family's three tiers
([branch-and-release-strategy.md § Nightly](../third_party/ANTfrastructure/docs/branch-and-release-strategy.md#nightly)).
Runner slots are what is scarce, so a PR gets the cheap signal and the heavy work runs once a night.

- Tier 1, every PR and every push to `develop`. The gates, and one Linux x64 build: the ORT check,
  cargo audit and deny, and the [quick tests](../third_party/ANTfrastructure/docs/quick-and-full-tests.md).
  Fmt and clippy, the Windows target's included, the debug build and the three wasm parity checks run beside it in the job `lint`.
  Your own machine can run both first, and GitHub then skips them ([the build on your machine](#the-build-on-your-machine)).
  `scripts/nightly-tests.txt` names the slow tests that wait for the night.
  It and the riscv64 lane build with line tables only and no incremental caches: full debug info filled the runner's disk.
  The `docs.yml` PR run builds the guides without rustdoc. `reusable-linux.yml` takes `full: false` for this.
- Tier 2, `nightly.yml`. It runs only when `develop` moved. It calls the full Linux x64 lane,
  the license mutations, Windows x64, the docs site and its publish, and then `code-quality-report.yml`.
  Coverage is a job of its own. The full lane runs every test and adds the rustdoc log, the release build, the packages, the clean-host check,
  and the benchmarks. After a red Linux lane the site is built and its links are checked, but nothing is published.
  `Nightly verdict` grades the round.
- Tier 3, a push to `main`. `release.yml` publishes the candidate, or runs every lane, then tags. `codeql.yml` runs then too,
  and on Sundays.

`rust-mutants.yml`, `settings-sweep.yml`, both arm64 lanes and the riscv64 lane run every Sunday.

## The build on your machine

`prove-lane.sh` runs the pull request's Linux x64 jobs in the CI image and signs a receipt. GitHub finds the receipt and
skips both jobs. On a busy machine it starts nothing, and GitHub builds as usual
([hub lane-receipts.md](../third_party/ANTfrastructure/docs/lane-receipts.md)):

```bash
git merge origin/develop
bash third_party/ANTfrastructure/linux/scripts/prove-lane.sh --push
git push
```

## Lanes

**Security audit.** `lint-gates.yml` runs it on push and pull request, `security-audit.yml` on Mondays and by hand. It scans `Cargo.lock` with the hub-pinned osv-scanner, records `cargo_security_checks.sh` for each `Cargo.lock`, fails a push or PR that adds a HIGH or CRITICAL advisory absent from the base commit, lists every finding on the weekly and dispatched runs, and uploads `security-audit.json`. `osv-scanner.toml` lists the advisories the owner accepted, each with its reason; the reports leave them out. Locally: `bash third_party/ANTfrastructure/linux/scripts/security-audit.sh`. The lint gates enforce the hub's `sha-pin` workflow convention (`workflow-conventions` in `quality-report.toml`): every third-party `uses:` names a 40-hex commit SHA.

**Python static analysis is strict.** `lint-gates.yml` passes `python-static: strict`: one Ruff finding or ty diagnostic in a tracked `.py` file fails the lane. Locally: `bash third_party/ANTfrastructure/linux/scripts/python-static.sh --root "$PWD" --strict`. Fix a finding in the code; never add a suppression, and give a script with a shebang the executable mode.

A GPU package stays unverified until a release promotes it. Its upload belongs to one attempt of one run and is never overwritten. The promotion wants two receipts for exactly these bytes, from a clean host and from the owner's GPU ([packaging.md](packaging.md#from-a-candidate-to-a-release)).

The five build lanes, one file per platform + arch, run inside ANTfrastructure images rather than on
the runner. The gate lanes pull no image. Three of the four gate jobs are ANTfrastructure's reusable
workflows; the fourth runs its suite for tracked artifacts and this repo's own Pester suites.

| Lane (display name) | Workflow | Runs when | Image and runner |
| --- | --- | --- | --- |
| Lint gates | `lint-gates.yml` (job `lint-gates`) | every push/PR to `main`/`develop` | none — the hub's reusable `lint-gates.yml` with the flags of `quality-report.toml`'s `[lint-gates]` table; the same aggregator `bash scripts/linux/run-lint-gates.sh` runs locally. Then `bash scripts/linux/pre-push-checks.sh --lane` (`script-suites: true`): every suite in a `tests/` folder below `scripts/`, those of the GPU-candidate scripts among them. Last the small checks: Python, PowerShell, the lockfile audit, the Renovate entry point and the submodule pins |
| Lint gates | `lint-gates.yml` (job `generated-artifacts`) | same | none — the hub's `third_party/ANTfrastructure/shared/windows/tests/Repo.GeneratedArtifacts.Tests.ps1`, then every suite in `scripts/windows/tests/`, both under the hub's `PESTER_VERSION` on `windows-2025` |
| Linux x64 · build + test | `linux-x64.yml` → `reusable-linux.yml` | tier 1 on every push to `develop` and PR; the full lane nightly, by `workflow_dispatch` and on `main` through `release.yml` | family Linux CI image, inherited; `ubuntu-26.04` |
| Linux arm64 · build + test | `linux-arm64.yml` → `reusable-linux.yml` | on request: `[ci arm64]` or `[ci linux]` in a commit message (`on-request.yml`), or `workflow_dispatch` | same image (a multi-arch index); native `ubuntu-26.04-arm`, no QEMU |
| Linux riscv64 · cross build + test | `linux-riscv64.yml` → the hub's reusable `container-ci-riscv64.yml` | on request (`[ci riscv64]`, `[ci linux]`), and the weekly GPU run | family Linux CI image (amd64) on `ubuntu-26.04`, plus a sysroot exported from the image's riscv64 child; the tests run under QEMU |
| Windows x64 · build + test | `windows-x64.yml` → the hub's reusable `container-ci-windows.yml` | nightly, and on request (`[ci windows]`, `[ci x64]`) | family Windows CI image, inherited; `windows-2025`, whose host runs the packaged exe and, in jobs of their own, the renderer tests |
| Windows arm64 · cross build + test | `windows-arm64-cross.yml` → the hub's reusable `container-ci-windows.yml` | Sundays, and on request (`[ci windows]`, `[ci arm64]`) | the family image's arm64 bundle, inherited from the action's `image-arm64` default; `windows-2025` builds, `windows-11-arm` runs the product |
| Linux x64 / arm64 · clean host | `reusable-linux.yml` (job `clean-host`), in both Linux lanes | after the lane's build job, in a full run only | none — the hub's `clean-host-package-check` on the bare `ubuntu-26.04` / `ubuntu-26.04-arm`: the `.deb` through apt, the tarball and the AppImage, each running `--help`, `onnx-runtime` and `media-check` |
| Docs · build + publish | `docs.yml` (job `docs`) | a PR to `main`/`develop` builds the guides without rustdoc; nightly, `release.yml` and `workflow_dispatch` build and publish the full site | the hub's reusable `build-docs.yml` with `builder: markdown`, `api: rustdoc` and `link-allow: docs/site-links.allow` (both off on a PR); family Linux CI image on `ubuntu-26.04` |
| CI · retry a runner disk refusal | `retry-disk-refusal.yml` → the hub's `retry-disk-refusal` action | a named lane's failed run (`workflow_run`), never `On request`, `release.yml` or a GPU candidate lane | none — re-runs one job carrying the `runner-disk-refusal` annotation; any other failure stays failed |

**A push to `develop` runs tier 1 of Linux x64 and the gates; the nightly run grades the rest, and
every other build lane runs on request**. Tokens, *Run workflow*, merging
into `main` and the release:
[the hub's `branch-and-release-strategy.md`](../third_party/ANTfrastructure/docs/branch-and-release-strategy.md).
Here `on-request.yml` offers four lanes: `[ci windows]` runs both Windows lanes, `[ci arm64]`
both arm64 ones, `[ci linux]` arm64 and riscv64, `[ci riscv64]` and `[ci x64]` one each, and
`[ci all]` all four. A change to Windows-, arm64- or riscv64-only code asks for its lane in
its commit message. `[ci web]` or `[ci browser]` starts `web-browser.yml`, the wasm demo drawn in
headless Chrome ([testing.md](testing.md#the-web-demo-in-a-browser)). `[build-arm]` and `[build-win]`
are dead tokens. A requested lane's README badge shows its last run started by hand; the run is listed
under *On request*.

**Every push to `main` is a release** (`release.yml`): `v<version>` with the files of a candidate that
`gh workflow run release.yml --ref develop -f candidate=true` built for the same commit
([how](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/release-build-once.md)). Without one, every lane runs first, the web demo included. It has the Linux packages for both arches (each flatpak named for its arch), the Windows MSI, MSIX
and portable zip for x64 and arm64, and the promoted GPU packages. A `SHA256SUMS` and the version's
`## [<version>]` CHANGELOG section go with them;
[`changelog_entries.py join`](../third_party/ANTfrastructure/docs/changelog-entries.md#join-them) writes that section. The version check and the release job are the hub's
[`release-publish.yml`](../third_party/ANTfrastructure/docs/branch-and-release-strategy.md#the-reusable-release-workflow),
whose collector picks the files by the `collect:` options in `release.yml`. The version lives in `Cargo.toml`'s `[workspace.package]` alone. `gh workflow run release.yml --ref develop -f
dry-run=true` is the full round a merge needs, and publishes nothing.

**File names, display names and concurrency groups are the family's**
([§ *Workflow file names and display names*](../third_party/ANTfrastructure/docs/adopting-in-a-new-project.md#workflow-file-names-and-display-names),
[§ *How a repository implements it*](../third_party/ANTfrastructure/docs/branch-and-release-strategy.md#how-a-repository-implements-it)).
Here the steps both Linux arches share live once, in `reusable-linux.yml` ("Linux · reusable
build"), which declares no `concurrency:` group; each build and gate workflow groups on
`<lane>-${{ github.ref }}-${{ github.workflow }}` and cancels a superseded
run except on the default branch. A push runs them only on `main` and `develop`.
A PR runs them through `pull_request`. `docs.yml`, `on-request.yml` and `release.yml` never cancel.
The gate lanes are "Lint gates" and "Submodule pins".

**Both Windows lanes are thin callers of the hub's `container-ci-windows.yml`**. Their container half is `scripts/windows/Invoke-WindowsLane.ps1`. To
reproduce a lane, run it by hand in a local container of the image; no local driver starts it
([windows.md](windows.md#what-it-leaves-behind)). Per lane:

- **x64** (`windows-x64.yml`): `Invoke-DebugTests.ps1`, `Invoke-AppProfiles.ps1` (the CLI
  built and run in debug and release; its `profile` build, fat LTO plus debuginfo, runs the runner out of memory, so
  `Build-RustAll.ps1` builds it locally), then
  `Build-Windows.ps1 -SkipTests`. `Invoke-DebugTests.ps1`
  runs the workspace tests, all but the WebGPU renderer's, and builds the
  renderer's lib, one binary per `tests\*.rs` and one per `test = true` example into
  `target\host-tests`, with their list `tests.json`. The
  lane's `host-command` then runs the packaged exe's `onnx-runtime` and `media-check` on the runner host
  (`dist/windows-x64/bundle/kataglyphis_cli.exe`). Four `renderer-tests` jobs follow, and each runs a part of the
  renderer's binaries. They call `Invoke-HostTests.ps1` with `-Part` and `-Parts`, which starts the hub's
  `Invoke-StagedTests.ps1 -AssertVerdict`. That script lists the seconds the long programs take and gives each one to the
  part with the least to do. Counted off by position, one of three parts got the four longest and took 89 minutes, the
  other two 32 and 34. Add a new program there when it takes longer than 100 seconds. `KATAGLYPHIS_REQUIRE_GPU=1` is set. A job fails if the list, a binary or a
  passing test is missing, so it never reports green over nothing. At the end of the build these tests took up to three
  hours, too long for its time limit. `Invoke-DebugTests.ps1`
  fetches the model first and sets `KATAGLYPHIS_REQUIRE_MODEL=1`, so the real-model tests cannot pass by skipping. They find the chain ORT through
  `$env:ONNX_ROOT\bin`, before any staging.
  The renderer's programs run on two software drivers. `Invoke-HostTests.ps1` lists those for DirectX, on
  Microsoft's WARP. Every other one, and so each new one, runs on Mesa's lavapipe through Vulkan. A listed program
  draws, traces no rays and ends on WARP within minutes. `glass_shadows` is not one: no test of it ended there in seven
  minutes. On lavapipe all five took four. Each test with `reload` in its name leaves WARP too. A shader reload compiles
  every pipeline again, through Microsoft's old compiler FXC, as wgpu found no `dxcompiler.dll`. With its two reload
  tests `clouds` took 53 minutes there. Without them it took under four on a faster PC with four cores.
  WARP faults when several devices work at once, so its tests run one at a time. The open reports are for
  [`d3d10warp.dll`](https://github.com/gfx-rs/wgpu/issues/11159) and
  [`dxilconv.dll`](https://github.com/microsoft/DirectXShaderCompiler/issues/8819). If a program still crashes there,
  the runner starts it once more, with a warning. A second crash fails the lane, and
  is this repo's to explain.
- **arm64** (`windows-arm64-cross.yml`): `Build-Windows.ps1`, in the family image's arm64
  bundle, then `Stage-CrossTests.ps1`, which builds the whole workspace's tests for arm64,
  renderer included, and stages them with their DLL closure, the chain ORT beside the
  binaries that load it, the model under `resources\models`, the product's GStreamer
  plugins, the renderer's fixtures and `shaders/forward`.
  `Initialize-BuildDirectory -Empty` clears the test destination before any copy and fails
  on a broken path; its Pester fixture runs in lint gates. The source-copy fixture also
  rejects a missing shader path.
  The hub's arch gate then grades `dist/windows-arm64`
  and the test tree, and `windows-11-arm` runs `kataglyphis_cli.exe --help`, `stats`,
  `onnx-runtime` and `media-check` natively, then every staged test with
  `KATAGLYPHIS_REQUIRE_GPU=1` and `KATAGLYPHIS_REQUIRE_MODEL=1`, the renderer's
  one test at a time. The real-model tests there take the DirectML fallback below.
  WARP's arm64 driver crashes the renderer's tests: in parallel with an access violation in
  `d3d10warp.dll`, serially with a pointer-authentication fail-fast in its pixel JIT. The fault is
  Microsoft's, not this repo's. The `debugger-stack` input runs the first traced test under the
  image's arm64 `cdb.exe` and prints the faulting stack. So the renderer's entries (those with a
  `skip_pattern`) leave the WARP run. The hub's run job stops at 30 minutes, so four `lavapipe-renderer` jobs share
  them. Each checks out the hub alone, provisions its pinned lavapipe and loader with `Install-LavapipeHost.ps1`, and
  runs its programs with `WGPU_BACKEND=vulkan` through the staged runner with `-AssertVerdict`. No arm64 Windows
  container image exists, so an arm64 binary of this repo executes in these jobs and the hub's run job only.

**Every Windows build compiles C and C++ with the image's clang-cl, never MSVC's `cl`**
(owner rule): `Invoke-WindowsLane.ps1` sets `CC` and `CXX` for both lanes, and so do
`Build-RustAll.ps1` and `Test-RustAll.ps1`, the local driver's. Unset, cc-rs falls back to `cl`, which hid tract-linalg's
clang-cl break (`third_party/tract-linalg/PATCHED.md`). cc-rs adds `--target=<triple>`
to every clang-cl call itself (cc 1.8: `--target=aarch64-pc-windows-msvc` on the cross
lane) and archives with the `llvm-lib` beside it; tract-linalg calls `clang` on
aarch64 Windows by its own choice.

Both lanes resolve the version from `Cargo.toml`'s `[workspace.package]` (the lane's
`version-file`, read by the hub's `version_util.sh`), the only copy.
Both take the MSIX metadata and the GStreamer plugin list from `Build-Windows.config.psd1`,
and both upload `dist/windows-<x64|arm64>` whole: the portable bundle, the MSIX and the MSI.

**Every package carries its DLL closure, on both arches.** `Build-Windows.ps1` stages
beside the exe everything the exe and its DLLs import, transitively, with the hub's
`Copy-PeImportClosure`. The hub's `Get-ProductDllSearchPath` gives the search order: the
chain ONNX Runtime, then `C:\runtime\bin`, then the target's VC++ runtime. The bundle,
MSIX and MSI all ship the result.

**The exe loads the chain ONNX Runtime**, the GUI's detector included, with DirectML
registered. The chain ORT carries the DirectML EP on both arches. Where no
D3D12 adapter matches, as on the `windows-11-arm` runner (`No devices detected that match
the filter criteria`), the registration fails, the session runs on
the CPU and the detector logs `ORT DirectML provider unavailable`.
The `onnx-runtime` subcommand (`ort_runtime::ensure_ort_loaded`) loads it and prints where
it came from; both lanes run it.

**Every package carries the GUI's GStreamer plugins and its model.** The camera pipeline
(`crates/gui/src/gui_wgpu/pipeline.rs`) creates its elements by name, so their plugins are
in no import table and the closure cannot find them. `Build-Windows.ps1`'s *Stage
GStreamer Plugins* step copies `Build.GStreamerPlugins` (`Build-Windows.config.psd1`) from
the image's `C:\runtime\lib\gstreamer-1.0` into `lib\gstreamer-1.0` beside any exe that
imports `gstreamer-1.0-0.dll`, with the hub's
[`Copy-GStreamerPlugin`](../third_party/ANTfrastructure/docs/windows-package-runtime.md#plugins-and-scanner). A plugin
that the image lacks, or that is built for another machine, fails the step. The plugins seed the
closure, so what they import lands beside the exe, where Windows looks for a plugin's
imports. At run time GStreamer finds that directory by itself while its own DLL sits beside
the exe, and `kataglyphis_media::ensure_gst_initialized`, which the GUI calls instead of a
bare `gst::init`, points `GST_PLUGIN_PATH` at it as well. The `media-check` subcommand
builds the pipeline without starting it (no camera, no window) and fails when an element
is missing, or when an exe that carries plugins takes one from anywhere else. Where Media
Foundation is absent (Server Core has none) it builds the `autovideosrc` fallback. The model
travels in `resources\` (the *Fetch Models* step puts it there), and `resolve_model_path` takes
`resources\models\deim_dfine_n_coco.onnx` beside the exe before the compile-time checkout path, so a packaged app needs no
`KATAGLYPHIS_ONNX_MODEL`. The MSI installs the same tree as the bundle: a generated
component per file (`msi-payload-files.wxs`), placed with WiX v4's `Subdirectory`.

**The tests' plugins are the product's plus `Build.TestGStreamerPlugins`.** On the arm64
device the tests run against what `Stage-CrossTests.ps1` copied beside them, not the image's
runtime, so the cat cam's capture tests need their own: `videofilter` for the `videoflip`
that is always in the capture since its turn became a run-time setting, `multifile` and
`jpeg` for the image source. The product bundle stays as it was.

On a cross build the script also:

- builds with `--target aarch64-pc-windows-msvc` and `PKG_CONFIG_ALLOW_CROSS=1`
  (gstreamer-sys asks pkg-config; the bundle's `.pc` files are arm64);
- runs clippy for aarch64, and leaves audit/deny and fmt to the x64 lane, which
  grades the same commit; the tests it only builds, for `windows-11-arm` to run.

Every arch-dependent path and name comes from `Get-CargoTargetLayout`
(`scripts/windows/modules/WindowsCargoTarget.Common.psm1`, pinned by
`scripts/windows/tests/CargoTarget.Tests.ps1`). Locally, arm64 is the x64 lane's
container run with the arm64 bundle's reference
(`bash third_party/ANTfrastructure/linux/scripts/ci-image-ref.sh --windows-arm64`)
and `Invoke-WindowsLane.ps1 -TargetArch arm64`.

**"Inherited" is literal: no build workflow names an image.** Every step omits the `image:` input and takes the container
actions' default, which `verify_ci_image_refs.py` grades against `versions.env` on
ANTfrastructure's own build (check A); check D fails this repo's lint gate if the
reference is re-typed into a workflow, a script, or a comment.

**PowerShell is graded too, with the analyzer enforcing.** The input `powershell-path: scripts` of the hub's `lint-gates.yml` runs the family's PowerShell lint, on Linux. `Invoke-Lint.ps1` makes two passes: a parse + AST-trap gate that is always fatal, and PSScriptAnalyzer, which `-FailOnAnalyzer` makes fatal too: this tree has no analyzer finding, so a new one fails the job. `-Path scripts` is walked recursively, and the hub's `PSScriptAnalyzerSettings.psd1` is resolved against the *script's* own location: the ruleset is consumed by reference and nothing is copied in here.

**PowerShell complexity is strict on every push and PR.** The same input runs the hub's scanner over
`scripts` and keeps parser and analyzer failures fatal. A unit over 15 cyclomatic, 5 nesting or 80 function lines
fails the job, with no exception list: `Build-Windows.ps1` runs each build step from a named
function for that reason. Split code into functions; never raise a limit.

**Nothing generated may be tracked.** The hub's `third_party/ANTfrastructure/shared/windows/tests/Repo.GeneratedArtifacts.Tests.ps1` runs `Get-TrackedIgnoredFile` and `Get-TrackedGeneratedArtifact` over this root; only the generated-output pathspecs are local, one per line in `scripts/windows/generated-artifacts.txt`. Locally, from the repo root: `Invoke-Pester -Path third_party/ANTfrastructure/shared/windows/tests/Repo.GeneratedArtifacts.Tests.ps1`. A `.gitignore` rule stops a file from being *added* and does nothing once a path is in the index: untrack it with `git rm --cached`. Mind the pathspec form: `'**/__pycache__/*'` matches, `'**/__pycache__/'` matches **nothing**, and the suite refuses it.

**The lint lane runs with the ratchets on.** On top of the six always-on gates that adds the docs cross-reference gate plus eight measurement gates (code size, complexity, dead functions, comment size, stdout returns, masked declarations, trailing conditionals, and a shellcheck *warning* ratchet), each graded against a freeze file at the repo root. Three of them carry rows (`comment-size.allow`, `code-complexity.allow`, `dead-functions.allow`), seeded from the first run; the rest are absent, which the gates read as a zero baseline. The contract is two-way: a new offender fails, and so does an entry that is no longer over the limit, so fixing one means deleting or updating its row in the same change. The docs gate has no freeze file and never will: a `docs/…md` pointer in code either resolves from the repo root (or, when it starts `../`, from the file) or it is a finding.

## The riscv64 lane

**Cross-built on amd64, tested under QEMU**; why,
the sysroot, the wrappers and QEMU are
[the hub's `riscv64-cross-test-lanes.md`](../third_party/ANTfrastructure/docs/riscv64-cross-test-lanes.md).
`linux-riscv64.yml` is a thin caller of the hub's `container-ci-riscv64.yml`; its container
half, `bash scripts/linux/ci-container-steps.sh riscv64-test`, runs `cargo test --workspace
--locked --target riscv64gc-unknown-linux-gnu` after `riscv64_cross_env`.

- What runs: every workspace test. `observant` links the image's riscv64
  GStreamer, the inference tests the riscv64 ORT loader, and the CLI integration test spawns
  the riscv64 `kataglyphis_cli` through binfmt. The step fetches the model
  and sets `KATAGLYPHIS_REQUIRE_MODEL=1`, as the Linux `test` step does, since `cargo test` hides a
  passing test's `SKIP:` line.
- **The text contract runs apart, on scalar MLAS.** The workspace run takes `-- --skip
  every_contract_case_decodes_to_its_expected_ids`, then the step runs `--test contract` with
  `ORT_MLAS_RISCV_FORCE_SCALAR=1` and `KATAGLYPHIS_REQUIRE_GENAI=1`. It still decodes the
  exact token ids on riscv64 under QEMU, but it does not exercise the RVV `MatMulNBits` kernel:
  ORT 1.31.0 segfaults there on SmolLM2's 4-bit weights. `MatMulNBits::UseSharedPrePackedBuffers`
  guards its 4-bit exception with `MLAS_TARGET_ARM64` alone, so on riscv64 it sets
  `scales_are_packed_` although the scales were never packed, and the kernel reads
  `QuantBScale == nullptr`. Neither a larger stack nor another vector length helps.
  Every other test stays on RVV. The fix and its limits: `BACKLOG.md`, RVV `MatMulNBits`.
- What skips: the renderer's GPU rendering. The step disables every Vulkan driver
  (`VK_LOADER_DRIVERS_DISABLE='*'`) and leaves `KATAGLYPHIS_REQUIRE_GPU` unset, so
  `headless_or_skip()` returns `None` and the CPU-side assertions still run. lavapipe does
  work under QEMU: `RISCV64_GPU_TESTS=1` sets `KATAGLYPHIS_REQUIRE_GPU=1`, but that is too long for every push.
- **The GPU suites run weekly**: a `schedule` run every Sunday, and any manual run with
  the `gpu-tests` input, set `RISCV64_GPU_TESTS=1` and a 180-min timeout.
- Locally: build the sysroot once with the hub's
  `third_party/ANTfrastructure/linux/scripts/02-toolchain/riscv64-sysroot.sh`, mount it at `/opt/riscv64-sysroot`, and
  run the same step in the family image (the hub page has the command). The step prints
  `unstable feature specified for -Ctarget-feature: v` per crate: the image's riscv64 Rust
  flags, not a fault.
- **Not on a 16 KiB-page host** such as a Raspberry Pi 5: the cat cam's capture tests time
  out there, since no ORC-linked GStreamer plugin loads. Trust them only from a
  4 KiB-page host such as the CI runner;
  [the hub's traps](../third_party/ANTfrastructure/docs/riscv64-cross-test-lanes.md#traps-each-found-by-a-failing-run)
  say why.
- **Keep pkg-config on the riscv64 sysroot.** `riscv64_cross_env` removes the
  amd64 image's `PKG_CONFIG_PATH` before gstreamer-sys runs, and the hub's GStreamer cross smoke
  rejects an x86_64 link path. The earlier bad path was
  `/opt/riscv64-sysroot/opt/gstreamer/lib/x86_64-linux-gnu`, which has no riscv64 libraries.
- **GStreamer loads only riscv64 plugins.** The image's `GST_PLUGIN_PATH` starts with the amd64
  plugin dir, which QEMU opened on the host; `riscv64_cross_env` drops it.
- **The root crate's real-model tests take turns** (`model_turn` in `src/lib.rs`): on four cores,
  three model loads at once under QEMU keep the webcam engine's first event past its 60 s.
- **A spawned host program is not remapped** (`execve`, the same traps). A bare `sleep`
  exits at once there, so a test of `camera::run_with_timeout` goes through `sh -c`, and the function returns `None` for any failed exit.

## Lane facts that cost debugging time

- **The arm64 lane runs natively on `ubuntu-26.04-arm`**, on request; `:latest` is a multi-arch index.
- **Linux artifacts are named by `VERSION`, not by `github.ref_name`.** On a pull request the ref name is `<number>/merge`, `upload-artifact` refuses a `/` in a name, so a `/` in the name fails *Upload all artifacts* with the build, tests and package green.
- **Every container step of the Linux lanes is one named step of `scripts/linux/ci-container-steps.sh`**; `reusable-linux.yml` runs exactly `bash scripts/linux/ci-container-steps.sh <step>`, so reproduce one the same way inside the image. Packaging is the exception: `scripts/linux/package-linux.sh`, run `--privileged` for flatpak-builder.
- The x64 lane runs the Windows type check on every push, after fmt-clippy in the job `lint`. It installs nothing,
  and the arm64 lane skips it.
- `lint` keeps its own compiler cache, `<arch>-lint`: the tests read no object of clippy's, the debug build's or the
  browser modules', and all together outgrow one cache. Every container step ends with its cache counts, and a line that says
  `cache full` means the cap is too small for that job. `CARGO_CACHE_SIZE` and `LINT_CACHE_SIZE` in
  `reusable-linux.yml` set the two. The rustdoc log, the release build and coverage compile without the cache
  (`NO_COMPILER_CACHE`). No pull request reads their objects. They would push out the ones it reads.
- The docs site is `docs.yml`'s, not a lane's. The nightly run checks it after a red lane too, and then does not publish it. How the
  site is built and checked: the hub's [docs sites](../third_party/ANTfrastructure/docs/docs-sites.md). Two rules
  are this repository's:
  - A module or type re-exported from another workspace crate carries `#[doc(no_inline)]`. Rustdoc then links the
    owning crate's page instead of copying it.
  - `docs/site-links.allow` freezes the dead links rustdoc itself writes. A key that resolves again must go.
- **The container runs as uid 1001, not root.** `apt-get` fails with `Permission denied`, so a workflow step cannot install system packages: whatever the image lacks, it lacks. The image's `CARGO_HOME` (`/usr/local/cargo`) and `RUSTUP_HOME` belong to uid 1001, which the hub's consumer-image contract requires (row 2 of `third_party/ANTfrastructure/docs/consumer-image-contract.md`): `find /usr/local/cargo /usr/local/rustup ! -uid 1001` finds nothing in `:latest`. The lane jobs set `-e CARGO_HOME=/tmp/cargo-home` only because their cache mount keeps the registry there between steps.
- **The Windows x64 lane pins its cargo tools** (the arm64 cross build runs no audit/deny). `scripts/windows/Build-Windows.ps1` installs cargo-audit and cargo-deny with `--version`, read from `$env:CARGO_AUDIT_VERSION` / `$env:CARGO_DENY_VERSION` (baked into the image) and falling back to the submodule's `versions.env` through `ConvertFrom-VersionsEnv`; unresolvable throws. Unpinned, `cargo install` takes whatever crates.io serves that minute, so a new advisory-db schema turns the lane red with no commit to bisect. No try/catch wraps the install any more either: a swallowed failure left both gates running whatever was on PATH.
- **`deny.toml` `[graph].targets` lists every target this repo builds**: Linux x64, arm64 and riscv64, Windows x64 and arm64 (`x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`), Android (`aarch64-linux-android`, Cargokit's only ABI here) and `wasm32-unknown-unknown`. cargo-deny checks only the dependencies of the targets listed, so a `cfg(windows)`, Android or wasm crate is otherwise never audited. A new build target joins the list in the same change; a finding on it is fixed by an upgrade or removal, not a new ignore, skip, exception or license.
- **`cargo_security_checks.sh` is a gating step, not an advisory one.** The *Security checks (cargo audit + cargo deny)* step in `reusable-linux.yml` (so in both Linux lanes) runs ANTfrastructure's `third_party/ANTfrastructure/linux/scripts/02-toolchain/rust/cargo_security_checks.sh`, and a finding fails the lane. It reads **two** ignore lists: `.cargo/audit.toml` (cargo-audit) and `deny.toml` `[advisories].ignore` (cargo-deny). For a crate that is built they hold the same ids, since an id on one list only leaves the other tool reporting it; ttf-parser is the exception, built but not reported by cargo-deny, so `audit.toml` alone lists it. Cargo-audit also reads optional dependencies that no workspace feature enables. The documented `burn-dispatch` patch removes the unused Torch/ZIP/Zstd branch entirely from `Cargo.lock`; keep it out until upstream offers an equally safe graph. Prefer an upgrade or removal over an ignore: `chacha20` 0.10.1 (yanked) and `stable-vec` 0.4.2 (unsound) both had one, so neither is on either list.

The `lint-gates.yml` script-test job must run `test-burn-lock-graph.sh`: it rejects reintroduced
Torch/ZIP/old Zstd packages from `Cargo.lock` and mutates the lock to prove the verdict can fail.
Keep Burn's exact root version, the vendored dispatch version and Renovate's review rule together;
the local Renovate wrapper rechecks the graph after `--apply`.

`code-quality-report.yml` runs `bash scripts/linux/quality-report.sh` in the nightly run, after its lanes. It uploads
`code-quality-measurements` with `quality-report-mode: auto`, grading declared remote artifact rows. The caller follows
the hub workflow at `@develop`. Hosted use needs a hub `develop` with the mode and capability probe. The
`quality-report.toml` declares the lane outputs and metrics it reads: coverage,
rustdoc warnings, and the tests passed and skipped from the `cargo-test` JUnit, all from the x64 lane's
`lane-reports-ubuntu-26.04-x64` artifact. Those rows name `nightly.yml`, since a called lane's artifacts belong to the
caller's run. `--compare <file>` or `--compare previous-develop` grades a run:
hub `third_party/ANTfrastructure/docs/code-quality-tooling.md` § quality-report. The x64 and arm64 lanes set every
`KATAGLYPHIS_REQUIRE_*` variable of [testing.md](testing.md#the-whole-suite); the riscv64 lane requires fewer.

Lint the workflows locally with the submodule's pinned, SHA-verified actionlint (works from Git Bash on Windows):

```bash
bash third_party/ANTfrastructure/linux/scripts/lint-workflows.sh .
```

The trailing `.` is load-bearing: without it the script lints ANTfrastructure's own workflows instead of this repo's, and reports green either way.
