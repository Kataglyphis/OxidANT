# Backlog

For the ANTfrastructure agentic loop (`shared/agentic-loop/`), once this repo adopts it
(see *Not adopted yet*). The file was once zero bytes, which read as "the protocol exists
and the backlog is empty"; it was neither.

## Protocol

- `- [ ]` actionable — the planner may pick it up
- `- [b]` blocked — skipped, and excluded from the pending count, so a
  backlog containing only blocked items still lets the planner run again
- `- [x]` completed — pruned on sight; the history lives in git

Entries are sorted by priority, and the executor takes the first `- [ ]` in file order:
**P0** broken or blocking, **P1** high value, **P2** medium, **P3** ideas, chores and blocked work.
The renderer's feature status per row is
[`crates/webgpu_renderer/docs/webgpu-renderer-roadmap.md`](crates/webgpu_renderer/docs/webgpu-renderer-roadmap.md);
its open work is here.

## P0 — broken or blocking

- [ ] **The NVIDIA packages have not run on a GPU they support** (S, ★★★). The Linux and Windows packages are built and
      passed on the CPU, and hosted runners have no GPU. Done on an RTX 30xx or newer when
      `compare_detector_parity.py` passes against the CPU and the profile shows the provider; the hub's
      `docs/gpu-artifact-receipts.md` has the commands. DirectML on an NVIDIA card is unproven too.
      The owner runs this on a machine with an NVIDIA GPU. No release until this and the Linux AMD check are done.

- [ ] **AMD's MIGraphX plugin has not run on a card** (S, ★★★). Hub CON231 step 2.
      Since 2026-11-12 `migraphx` registers `libmigraphx-ep.so` by path (`crates/inference/src/ort_plugin.rs`) and the
      AMD package carries the module and its texts. Proved on arm64 only: the search for the module, the option keys,
      the registration guard, and that a missing or unloadable module and a module without a device fail a named request
      and leave `auto` the CPU. Seen in `:latest-rocm` on a runner without a card (run 43345664993, 2026-11-13): the
      packaged module is found beside the packaged ONNX Runtime and registered, AMD's factory answers `HIP failure 100:
      no ROCm-capable device is detected`, the request by name is refused with that text and `auto` runs on the CPU.
      Since hub bebbfd33 the tarball, the DEB and the AppImage build and pass the package check and the clean-host job
      (run 45969846071, 2026-11-27). Never run: a session on the module, and anything on a card. Next: under native
      Ubuntu on the RX 9070 XT (under WSL even a plain HIP copy does not return, hub CON202), run
      `scripts/linux/profile-gpu-packages.sh <dir> migraphx crates/inference/tests/fixtures/two_cats.jpg`.
      The hub's `shared/python/verify_ort_profile.py`, which that parity run uses, expects `MIGraphX` since hub
      366b8259; the pin here is past it. Done when `compare_detector_parity.py` passes against the
      CPU for the tar, the deb and the AppImage and each run's profile has model operators on the provider `MIGraphX`;
      the hub's `docs/gpu-artifact-receipts.md` has the commands.

## P1 — high value

- [ ] **Detection quality has no labelled frame set** (M, ★★★). Audit 2026-11-12
      (not double-checked): `crates/inference/tests/fixtures` holds one photo, checked loosely
      (two cats, one at 0.8 or more). Since 2026-11-16 the visit rules replay five scenarios in
      the `test` step (`crates/observant/tests/scenarios`), synthesised from the hand
      observations in `docs/observant.md`; the owner replaces each with a `--record-scenario`
      run from the Pi. Next: a labelled set of 20 to 50 frames as a checksum-locked fetched file
      like `models.lock`, never tracked; the owner supplies own or free pictures. Guard: the frame
      set under `KATAGLYPHIS_REQUIRE_MODEL` with a budget (cats found, false boxes at 0.25) for
      ORT and tract, so a new model passes it before it reaches a camera.

## P2 — medium

- [x] **The pre-push suites stop a Git Bash push** (S, ★★). Done 2026-12-02: the four image-only suites call the
      hub's `t_skip_unless` (`dpkg-deb`; glibc's loader for `test-gpu-clean-host-env.sh`), `pre-push-checks.sh` takes
      exit 77 as a listed `SKIPPED` only on Git Bash, and the shader-vector and Slang-import reports print POSIX paths.
      Proof: Git Bash `pre-push-checks.sh` exit 0 with four `SKIPPED` lines; in `:latest` exit 0, no skip; mutants in
      the image: a missing prerequisite fails (rc 1), an exit-77 suite fails the script (rc 77); this push went
      through the hook from Git Bash.
- [ ] **Close the mutation gaps the first weekly run found** (M, ★★). Run 46508210070 (2026-11-30, `:latest` with
      cargo-mutants 27.1.0) scored all six groups and `docs/testing.md` holds its counts. Missed against the
      2026-10-15 table: camera 20 (was 11), media 22 (was 12), capture 29, arrival 6 (was 4), network 4 (was 3),
      session 0. Done when each new miss has a test or a reason in the table's "Left, and why" column.

- [ ] **No packaged ObservANT has answered 502 to a panicking question yet** (S, ★★). Since 2026-11-14 every
      ObservANT build uses its own profile (`[profile.observant]`, release with `panic = "unwind"`, owner decision of
      2026-11-13): OxidANT's producer helper (790f8bb) and OmniAccelerANT's three package paths (8108bd6). Left: the
      proof in the field. Done when a packaged service answers 502 to a question whose answer panics and keeps
      streaming (`crates/observant/src/ask.rs`, the poisoned-lock recovery and the failed-task reply).

The renderer entries below come from BeschleunigerBallett's bridge and feature plan (2026-11-18; the ids are the
plan's). Its C++ and bridge work is in BB's `BACKLOG.md`.

### Quality queue

The top 5 of `logs/code-quality/queue.md` (`bash scripts/linux/quality-report.sh`), leaving out `doc-dupes-hub.allow`, which the owner keeps in every AGENTS.md,
and two rows the owner kept on 2026-11-17: `large-files.allow`'s `images/Rust.webp` (lossy VP8 already; smaller is a visibly worse hero image)
and `rust-function-size.allow`'s burn_demos `main` (the subcommand dispatch alone). Re-sync when it moves.

- [ ] **`a_changed_archive_ends_in_a_hash_mismatch_after_its_progress` failed once in four runs** (S, ★★). In
      `:latest` on 2026-12-01, `cargo test -p oxidant --lib api::` failed it at `src/api/text_models.rs:277` (the
      last event's failure kind) and passed it three times after; again on 2026-12-02, once in two full
      `-p oxidant --lib` runs, passing alone. Done when the cause is found and a parallel run cannot reach it.

- [ ] **WMI probably never finds the graphics card's memory** (S, ★). `crates/telemetry/src/gpu_wmi.rs` asks
      `Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapter`. Windows calls the counter set *GPU Adapter Memory*,
      so the class should end in `GPUAdapterMemory`, and a failed query is silent. It matters only without an NVIDIA
      card. Done when a Windows with an AMD or Intel card shows the memory, and a failed query warns once.
## P3 — ideas, chores and blocked work

- [ ] **The GPU package scripts take the hub's single-artifact helper** (S). `gpu_check_one_package` in
      `scripts/linux/lib/gpu-check-common.sh` does what the hub's `app_packaging_single_artifact` does (hub #364).
      It stays until a GPU round proves the switch: its two callers, `verify-gpu-packages.sh` and
      `profile-gpu-packages.sh`, run only in the dispatch-only GPU lanes on the self-hosted `gpu-amd-rocm` and
      `gpu-nvidia-cuda` runners, and `profile-gpu-packages.sh` loads no hub yet. `gpu_check_one_profile` keeps
      `gpu_check_one_match`. Done when both callers use the hub helper and an AMD and an NVIDIA round pass.

- [ ] **chrono is lockfile-only: drop the last RUSTSEC-2026-0543 ignore** (S). Since 2026-11-18 `kataglyphis_core`
      and `observant` use `jiff` and `wmi` runs without its chrono default, so nothing built needs chrono and
      `deny.toml` ignores nothing. `Cargo.lock` still holds it through `cubecl-environment`'s optional `turso`
      (`turso_core` 0.8.3), which this workspace never builds, so `cargo audit` (lockfile) still needs the ignore in
      `.cargo/audit.toml`. Done when a cubecl or turso release drops chrono and that ignore goes.

- [b] **An audit ignore waits for basisu to move to ruzstd 0.9.1** (S, ★). Since 2026-11-16 `.cargo/audit.toml`
      ignores RUSTSEC-2026-0344 (owner decision): `ruzstd` 0.7.3 has a decompression bomb, fixed in 0.9.1, and
      `basisu` 0.1.0, the only release, requires `^0.7` (upstream issue marcogomez/basisu#1). The renderer enables
      `basisu` without its `zstd` feature, so `ruzstd` is locked but not built, and cargo-deny never meets it.
      Blocked on a basisu release. Then: `cargo update -p basisu` and delete the ignore. Done when the ignore is gone.

- [ ] **Texture streaming past the mip tail** (L, ★). BeschleunigerBallett's "[P3] Bindless material textures".
      Since 2026-11-16 the renderer streams material mips by screen-space need (roadmap, *Texture streaming*), a
      step copies the resident levels on the GPU (the GL backend keeps the CPU path for compressed textures), and a
      texture drops levels it has not needed for a while; the CPU chains fit a budget and rebuild from the scene's
      images past it. Open: (4) bindless material textures for scenes with thousands of materials. Blocked on the
      image's slangc, measured 2026-11-16: 2026.17 can neither emit nor index a WGSL texture array, so
      `shaders/forward/forward.slang` cannot index one as is; 2026.22 can, and its output validates in naga 30 once
      the shader build prepends `enable wgpu_binding_array;`. The hub's CON287 owns that slangc
      (`third_party/ANTfrastructure/BACKLOG.md`). The work:
      (a) a bindless variant of the eight `forward.slang` entry points (`vs_main`/`fs_main`,
      `vs_shadow_masked`/`fs_shadow_masked`, `fs_gbuffer`, ...;
      group 0 bindings 3-12 become one texture and one sampler array in their own group plus a per-primitive
      material index in `PrimUniforms`), emitted as a second WGSL map entry and rewritten to `binding_array` by the
      shader build, with `scripts/check-slang-imports.py` and the generated-WGSL check covering it; (b) runtime
      detection of `TEXTURE_BINDING_ARRAY` and `SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING` in
      `context.rs` (never in a browser: WebGPU has neither), the per-primitive groups staying the fallback; (c) the
      main, G-buffer, masked-shadow and mirrored pipelines in both layouts; (d) streaming swapping one array slot
      per step instead of rebuilding each user's group 0 (`rebind_primitives`); (e) a GPU test that the two paths
      render identical frames. Guard: `tests/texture_streaming.rs`.

- [ ] **Persist a pipeline cache in the native viewer, if it pays** (S, ★). Plan X16. Measure a cold against a warm
      start on Vulkan first (RX 9070 XT, lavapipe): drivers keep their own shader caches, and naga's parse and SPIR-V
      emission run at every start regardless. If it pays: `wgpu::Features::PIPELINE_CACHE` where offered, one
      `PipelineCache` from `pipeline_cache/<pipeline_cache_key(&adapter_info)>` with `fallback: true` through the 15
      `cache: None` sites, written on a graceful exit; the windowed native viewer only (not `new_headless`, so
      `cargo test` never writes it), and `pipeline_cache/` in `.gitignore`.

- [ ] **A wall beside a tall cloud box keeps too much sky** (S, ★). `cloud_ambient_transmittance` takes the box as a level
  sheet overhead. For a wall facing a box 10 high at its own height it keeps up to 0.42 more of the sky than the path
  tracer (2026-12-22); overhead they agree within 0.05. Summing the box's visible faces would close it, at up to three
  times the rays.
- [ ] **Vertex streams by use** (L, ★). Plan X12. Every primitive uploads the 104-byte `Vertex`, 32 bytes of it
      joints and weights that static meshes leave zero, and the shadow passes read 44 bytes of that stride. Split at
      upload into a 72-byte base stream (C++'s layout) and a 12-byte position stream for opaque casters; skinned
      primitives read joints and weights from a per-primitive storage buffer by vertex index, which avoids doubling
      every pipeline set. The morph re-blend, the tracer's CPU deformation and the LOD levels keep the CPU `Vertex`.

- [ ] **An amd64 crash of the GPU tests is unreproduced** (S). On 2026-10-19 the headless tests segfaulted now and
      then in parallel on the Ryzen 9950X dev host. The arm64 crash has its cause, llvmpipe at 256-bit vectors, which
      the tests now refuse ([testing.md](docs/testing.md#the-gpu-tests-must-render)); amd64 has none. When one dies,
      the JUnit record names the binary and its `ADAPTER:` line the width: loop that binary at `--test-threads 4`
      under `gdb -batch -ex run -ex "thread apply all bt"` and record the stack here.

- [ ] **A model run that hangs cannot be ended** (S, ★). A run in flight for over 20 s shows in `/healthz`, its
      boxes are dropped and a start in the app gives up after 10 s, but the run itself goes on: nothing calls
      `RunOptions::terminate`. Leave it until a GPU provider ships; on the CPU no hung run is on record.

- [ ] **`status.rs` holds 34 fields** (S, ★). Audit 2026-11-12; `capture.rs` is split since 2026-11-16 (the camera
      half and `capture/logic.rs`). Split `crates/observant/src/status.rs` when the next feature adds a field. Guard: the
      tests move unchanged, and the file names in the `cargo mutants` commands of `docs/testing.md` change in the same
      commit.

- [b] **CUDA still loads the old way; move it to the plugin row when the hub publishes its new NVIDIA image** (S, ★★).
      Owner, 2026-11-12: only AMD now. The hub's contract (`docs/consumer-image-contract.md`, *The CUDA plugin EP*)
      says a Rust consumer of the new `:latest-nvidia` registers `libonnxruntime_providers_cuda.so` by path under the
      name `CUDAExecutionProvider`: the module there has no `GetProvider` bridge, and `ort`'s `CUDA::default()`
      appends in the in-tree form (`SessionOptionsAppendExecutionProvider_CUDA_V2`). Not run against that image.
      Blocked: the hub records its runtime wrappers and receipts as open. Then: one more row in
      `crates/inference/src/ort_plugin.rs` (the name, the variable that names its root, the module's file name), that
      row in `providers_for_device` in place of `CUDA::default()`, `cuda_probe` taking the row's provider, and `ort`'s
      `cuda` feature dropped if nothing else needs it. The module lies beside the GPU ONNX Runtime library, in the
      image and in the NVIDIA package, which the search's second step finds; the hub names no root variable for it.

- [b] **RVV `MatMulNBits` segfaults on a 4-bit model in the chain's ORT 1.31.0** (M, ★★). Crash:
      `kataglyphis_text --test contract`, `signal: 11, SIGSEGV`, run 41463196239 and locally on
      image `7d4d4129`. Under QEMU, intra-op workers fault in `libonnxruntime.so.1.31.0` at vaddr
      `0x150150c`, `flw fa5, 0x0(s10)`, in stripped code matching `SQ4BitGemmKernel_CompInt8_Impl`, with
      `si_addr = RangeStartN * 18 * 4` (for example `0x1f80`), so `QuantBScale` is null. The
      reachable cause, from the v1.31.0 source: `UseSharedPrePackedBuffers` narrows
      `shared_packed_b_finalized` under `MLAS_TARGET_ARM64` while `PrePack` uses
      `!MLAS_TARGET_AMD64_IX86`, so riscv64 sets `scales_are_packed_`. ORT `main` carries the same
      guard (checked 2026-11-02). `RUST_MIN_STACK`, `QEMU_STACK_SIZE` and `vlen=256/512` still crash;
      `ORT_MLAS_RISCV_FORCE_SCALAR=1` passes with the exact ids. Fix: a hub ORT patch or an upstream
      fix, which needs an image chain; then drop the scalar run from `riscv64-test`. Until then a
      riscv64 process that loads a 4-bit `accuracy_level=4` model on RVV crashes: the override covers
      this test, not a shipped riscv64 binary. Real silicon is untested, and the guard theory has no
      patched-build proof yet.

- [b] **Accept DNNL on amd64 once `:latest` ships oneDNN** (S). The chain ORT's
      `libonnxruntime_providers_dnnl.so` needs `libdnnl.so.3`, which the image lacks, so
      `KATAGLYPHIS_ORT_DEVICE=dnnl` is `ProviderUnavailable` on amd64 too. Blocked on hub
      BACKLOG CON191 (an image chain). Then `cpu_accelerators.rs` and `check-backend-parity.sh`
      require DNNL to run and match the CPU provider on amd64; nothing here changes.

- [b] **A push type-checks Rust for the host target only** (L, ★★). Audit 2026-11-12: the
      `fmt-clippy` step lints the host target, and no workflow or step calls
      `scripts/linux/clippy-windows.sh`. Code that fails on Windows alone is first compiled when
      a commit asks for the Windows lane; the recorded case is `I420Layout`, a struct nothing
      used on Windows (run 38496162066). Of 43 commits to the Windows lane's paths since
      2026-10-16, 24 carried no Windows token; each was built by a later commit, after about a
      day in the median, so the cost is a late find. Blocked on hub CON239: the script
      installs mingw and adds the `x86_64-pc-windows-gnu` target as root, and the lane
      container runs as uid 1001; both are in the image's source since 2026-11-17, not yet
      in a published chain. Once the image carries both: one `clippy-windows` step for
      `kataglyphis_observant`, `kataglyphis_text` and the root package, with the added minutes
      measured (about 5 a package, `docs/observant.md`) before it runs on every push.

## Recorded probes

- **llguidance accepts the hub tiny model's tokenizer** (GenAI 0.17.0 in `:latest`, index
  `7d4d4129`, amd64). `GeneratorParams.set_guidance("json_schema", ...)` on the tiny model decodes
  `abc` under
  `{"type":"object","properties":{"a":{"type":"string","maxLength":3}},"required":["a"],"additionalProperties":false,"x-guidance":{"whitespace_flexible":false}}`
  to the ids `[123, 34, 97, 34, 58, 34, 35, 36, 37, 34, 125, 256]`, `{"a":"#$%"}` then the end
  token 256. A schema that allows whitespace makes the successor rule loop on `\t\n` until the
  budget ends, so the schema test keeps the tight form. No SmolLM2-135M fallback is needed for
  schema tests; SmolLM2-135M runs the ModelANT contract (`crates/text/tests/contract.rs`).
  Sampling at temperature 1 over the full vocabulary gives seed 1 a different 24-token answer
  from seeds 2 to 4. The Windows chain builds GenAI with llguidance too since `254b7ea`
  (`CHANGELOG.md`).

## Not adopted yet

The loop itself (config, runner wrappers, `scripts/agentic-loop/`) is not set up.
Copy-and-edit templates live in ANTfrastructure's `shared/agentic-loop/templates/`; a
consumer supplies this file, a config JSON, thin runner wrappers, and optionally
per-engine system prompts.

## Target parity (OmniAccelerANT owner plan 2026-11-30)

The OxidANT half of OmniAccelerANT's target-parity plan: same feature IDs on every target, an agentic LLM, a clean
frontend. The owner's decisions and the app's rows: [OmniAccelerANT's BACKLOG](https://github.com/Kataglyphis/OmniAccelerANT/blob/develop/BACKLOG.md) § Open — target parity; the IDs
match. Owner decisions that bind here: the agent loop lives in Rust here, shared by the app, ObservANT `/ask` and
the browser; read tools run freely and every action asks first; Qwen3-0.6B is the baseline model; no MCP; a named
device never falls back to the CPU. TP-W3.6 (CUDA as the plugin EP) is the P3 row *CUDA still loads the old way*.

- [x] **TP-W4.1: the devices this package and host can load, and a `device` on `WebcamStreamConfig`** (M, ★★★).
      Done 2026-12-02: `inference_devices()` runs one `Relu` per registered ORT device, no model, once per process;
      `WebcamStreamConfig.device` (default `auto`: the package's `KATAGLYPHIS_ORT_DEVICE`, else DirectML then the CPU
      on Windows, the CPU elsewhere); `text_providers()` comes from the same list. Proof on `:latest` amd64:
      `the_probe_tries_every_named_device_and_the_cpu_loads`, `device_request.rs` (a refused device fails by name, `cpu`
      falls back to tract), `auto_keeps_the_package_s_device_and_is_directml_then_the_cpu_on_windows`. Unproven: the
      GPU rows on a card (the owner's receipts). OmniAccelerANT's half (regenerate `lib/src/rust`, the picker) is its TP-W4.1.
- [ ] **GenAI on MIGraphX, for OmniAccelerANT TP-W1.5's AMD Linux decode** (M, ★★). Code landed 2026-12-02
      (`CHANGELOG.md`): `genai::Provider::MigraphX` appends `MIGraphX` with `device_id` 0 after the host registers
      `libmigraphx-ep.so` through `ort_plugin::register` (`genai::set_plugin_registrar`; src/api, ObservANT and the
      Python bridge set it), and `text_providers_of` offers `migraphx` when its device loads. Proof on `:latest` amd64
      (no AMD module): `migraphx_without_its_module_is_refused_and_never_runs_on_the_cpu` (refused naming
      `libmigraphx-ep.so`), `migraphx_without_a_registered_module_is_refused` (GenAI: "MIGraphX execution provider is
      not supported in this build"), the mapping tests; ten mutants killed. Left, on the AMD card (the owner's hand
      run): `migraphx` decodes the tiny model's `defg` through the packaged `libmigraphx-ep.so`, and the decode's ORT
      profile names `MIGraphX` nodes. GenAI appends every `MIGraphX` device it lists, which AMD's factory refuses past
      one: a host with two AMD cards needs GenAI's device filter.
- [ ] **TP-W6.8: an agentic `/ask`** (S, ★★). The loop, the four read tools, `/ask/approve`, local first with the
      endpoint second and `answered_by` landed 2026-12-01; the settings act `set_observant_settings` (OmniAccelerANT's
      web act by name and arguments) and thinking off for every agent turn landed 2026-12-02 (`CHANGELOG.md`):
      Qwen3-0.6B int4 CPU answers `/ask` at the default `llm_max_new_tokens` of 128 with `thinking_chars` 0
      (`qwen3_answers_at_the_default_budget`). Left: a packaged ObservANT doing the same (no package carries GenAI, so
      through an endpoint). The Stream page's `answered_by` and `approval_needed` are OmniAccelerANT's (its TP-W6.12).
- [x] **The browser's agent loop on an endpoint** (S, ★★). Done 2026-12-02 for OmniAccelerANT TP-W6.11: `agentRun`
      takes the hub's `endpointGen` (hub CON339) through `WebAgent.advanceMessages`, `piece` and `replied`. Proof:
      `text-web.sh` in the image, the node suite's `endpoint` case (a read call, an approved act, words, and a 503 as
      `endpoint_status`) and `an_endpoint_turn_carries_messages_tools_and_options`,
      `an_endpoint_reply_is_the_loops_result` natively.
- [ ] **TP-W2.4: local text on Android** (L, ★★). `text_local_available` and the GenAI path are
      `cfg(any(target_os = "linux", windows))` (`src/api/text.rs`); widen them to Android once the image builds
      GenAI for Android (hub LAI-H6). Done when the APK on the emulator decodes the tiny model locally.
- [ ] **TP-W5.3: Android detection on the chain ORT with XNNPACK** (L, ★★). The image's Android ORT in the Rust
      core, `DetectionEvent`s to the plugin's appsink tee (OmniAccelerANT TP-W5.3); tract runs today. Done when the
      emulator check reports the ORT backend on a test-pattern frame. The Rust side is in feat/tp-w5.3-android-chain-ort
      (ORT beside the module, `auto` = XNNPACK then the CPU); left is the emulator run.
- [x] **TP-W5.4: move ObservANT's libcamerasrc capture into `crates/media`** (M, ★★). `crates/observant/src/capture.rs`
      already builds `libcamerasrc` with caps and device discovery (`capture/logic.rs`); move it, do not rewrite it,
      so the app's webcam engine opens a Pi CSI camera. Done when ObservANT and the webcam engine share that source
      and its tests move with it. Done 2026-12-07: `crates/media/src/libcamera.rs` holds the source's caps and name,
      the webcam engine wraps a listed libcamera device with them, and ObservANT's capture and plan use both; the
      caps test moved too. A Pi 5 run is OmniAccelerANT's TP-W5.4.
- [x] **TP-W8.5: the ESP32 protocol crate as wasm for Web Serial** (M, ★★). `crates/esp32-protocol` is `no_std`;
      build it for wasm32 with a JS binding, so the browser frames and parses the same messages as the desktop
      bridge. Done when its cases replay in node bit for bit against native. Done 2026-12-07: `crates/esp32-protocol-web`
      and the gating `esp32-web` step (`docs/testing.md`).
- [b] **TP-W3.7: a `tensorrt` device** (M, ★★). A `tensorrt` row beside `cuda` in the device parse
      (`crates/inference/src/person_detection/ort_backend.rs`) and `crates/inference/src/ort_plugin.rs`, on the hub's
      TensorRT plugin EP. Blocked on TP-W3.6. Done when a request by name registers it or fails by name, and a
      receipt on the owner's RTX 2080 shows the detector's operators on `TensorrtExecutionProvider`.
- [b] **TP-W7.2: a Hailo backend through libhailort** (L, ★). libhailort directly, not GStreamer `hailonet`, which
      Windows lacks: a verified library path, `/dev/hailo0`, the HEF, decoding through `vision_core`. A `hailo` device
      is opt-in, labelled "Hailo (experimental, unverified)" on x64, offered only when a device is found, never chosen
      by `auto`, and a failing device errors instead of falling back. Blocked on the HEF (hub CON315). Done when the
      Pi 5 AI HAT+ 2 (Hailo-10H) matches the CPU's cats on `two_cats.jpg`.
- [ ] **TP-W11.1: a `qnn` device** (M, ★). Snapdragon X on Windows arm64; the hub's Linux arm64 `:latest` ships the
      QNN plugin EP too, so one row serves both. Needs a QDQ model (ModelANT). Done when a Snapdragon receipt shows
      the detector on QNN.
- [ ] **TP-W11.3: a `migraphx` device on Windows** (M, ★). `migraphx` parses on Linux only today; register the
      `:winamd64-rocm` plugin module (hub CON314) on Windows for win-x64-amd parity. Done when a receipt on the
      RX 9070 XT under Windows shows the detector on MIGraphX.
