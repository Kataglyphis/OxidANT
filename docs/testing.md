# Tests

## The whole suite

Unit + integration + proptest fuzz + doc tests at the debug profile, as the x64 and arm64
Linux lanes run them (`bash scripts/linux/ci-container-steps.sh test`):

```bash
scripts/linux/fetch-models.sh
scripts/linux/fetch-models.sh --frames
scripts/linux/fetch-models.sh --llm
scripts/linux/fetch-models.sh --meaning
KATAGLYPHIS_REQUIRE_GPU=1 KATAGLYPHIS_REQUIRE_MODEL=1 KATAGLYPHIS_REQUIRE_GST=1 \
  KATAGLYPHIS_REQUIRE_GTK=1 KATAGLYPHIS_REQUIRE_GENAI=1 xvfb-run -a cargo test --workspace --locked
```

For one crate, run the same line with `-p <package>` in place of `--workspace`; the package names are
in [crates.md](crates.md). The `test` step always tests the whole workspace, since the hub's
`cargo_test.sh` passes `--all`.

There are no features to add: the capture tests, the ORT loader, the webcam engine and the
burn demos compile wherever the target runs them, so GStreamer's development files and the
chain ORT must be present ([crates.md § System dependencies](crates.md#system-dependencies)).

Each `KATAGLYPHIS_REQUIRE_*` turns a self-skip (no GPU, no model, a missing GStreamer
element, no chain GenAI) into a failure, since `cargo test` hides a passing test's `SKIP:` line.
The Windows x64 container and CI lane (`Invoke-DebugTests.ps1`) require GenAI too; the riscv64 and Windows arm64 lanes do not yet, so
the text suites' GenAI cases skip there ([text.md](text.md#tests)).
`fetch-models.sh` puts the model the real-model tests need in place; `--llm` unpacks the language
model the text contract replays ([text.md](text.md#tests)). `--meaning` unpacks the one for the
[search by meaning](knowledge.md#the-model-for-meaning-inside-the-program).

The Linux test and coverage steps require GTK under Xvfb. The GTK lifecycle test posts a real EOS
message and checks that the retained bus watch stops the pipeline, then verifies
session shutdown. `gui-gtk --help` is covered by the CLI integration suite.
A missing display fails coverage rather than silently leaving the GTK lifecycle out of the
measurement; the floors: [§ Coverage and mutation testing](#coverage-and-mutation-testing). The coverage job uploads `cobertura.xml`. The build job uploads the `rustdoc-log` step's
`logs/code-quality/rustdoc.txt`, written without colours so its `warning:` lines count, and the
`test` step's `logs/test-results/cargo-test.xml` as `lane-reports-<suffix>`, which quality-report reads.
The hub's `cargo_test.sh` (its `cargo-test-junit.py`) writes that JUnit from the step's log, also after a failed run:
one case per test with its outcome, an ignored test's reason and a failed test's captured output, and
one failed case `(binary ended early)` with the signal for a binary that died before its summary.
Stable libtest prints no per-test time, so each suite carries its binary's total only.
Before it fetches anything, the `test` step runs `scripts/linux/check-genai-signatures.py`: `crates/text/src/genai.rs`
types GenAI's C functions by hand, so the declarations of every symbol it binds are taken from the image's
`ort_genai_c.h` and compared with `crates/text/genai-signatures.txt`; a GenAI bump that changes one fails the step and
prints the changed lines. After checking `genai.rs` against the header, `--write` in the image renews the snapshot.
At its end a full run builds `crates/inference/tests/package_device.rs` with `KATAGLYPHIS_PACKAGE_ORT_DEVICE=cuda`. A
package's device is a build value, so no other test sees it.

The CLI suite's `gui_finishes_its_first_frame` starts `kataglyphis_cli gui` under the same display with no
model and waits for its `First GUI frame finished` line. That first frame uploads the font atlas, so a
texture delta left undrained fails it, through epaint's debug-only drop check. With
`KATAGLYPHIS_REQUIRE_GPU` and `KATAGLYPHIS_REQUIRE_GST` set, a GUI that cannot start fails; otherwise it
prints `SKIP:`. It does not cover a failed surface acquire, later frames or a real camera, and proves
nothing under a release profile, where the check is compiled out.

`a_frame_before_the_first_camera_sample_passes_validation` holds the race its window test cannot force: with
no camera frame yet the GUI must skip the quad's draw, since a draw without its bind group fails wgpu validation.

The CI script keeps a parent shell while `xvfb-run` starts. Replacing that shell
with `exec xvfb-run` can make the launcher PID 1 in the container; Xvfb then
omits the readiness signal and the launcher waits before starting Cargo.
The script regression checks both handoffs, forwarded arguments, failure status and
the coverage report's per-crate floor check.

Inference preprocessing and decode live in `crates/vision_core`, whose `crates/vision_core/tests/contract.rs` reads ModelANT's
pinned `third_party/ModelANT/contracts/inference-v1.json`, a submodule: each tensor case's raw bytes, stride and plane
offset included, go through `preprocess_frame_into` as the camera hands them over; the four full-size frames match
their SHA-256 bit for bit, and so do their RGB frames read as BGR with red and blue swapped; the decode cases go in
as raw rows with the contract's class count and come out as detections in row order, under the five rules for
end-to-end rows. The raw-head cases go through `decode` and come out by score.
AccelerANTgine runs this crate too. The Python implementation uses the same cases. `crates/vision_core/tests/preprocess_proptest.rs` is
AccelerANTgine's [`preprocess_fuzz.cpp`](https://github.com/Kataglyphis/AccelerANTgine/blob/develop/Test/fuzz/preprocess_fuzz.cpp) as a proptest: 2048 frames of any claimed geometry, none read
outside its buffer, and what the entry point accepts equals the slow nearest-floor sampler bit for bit. The text
contract is compiled in from the same pin ([text.md](text.md#tests)).
`crates/inference/tests/fixtures/two_cats.jpg` stays here, as the original ModelANT's copy cites
and the path OmniAccelerANT reads; `the_photo_is_byte_for_byte_the_one_modelant_holds` in
`real_model.rs` compares it with `third_party/ModelANT/contracts/fixtures/two_cats.jpg`. Both
files are compiled into the test binary, so the test needs no staged input on the cross lanes.
The bounded model cache test deliberately replaces the cache on another thread and
asserts the first request keeps its original model reference.

`scripts/generate-texture-abi.py --check` rejects drift between `abi/texture.json`,
the generated C header and Rust types. A tiny loaded shared library with a mismatched
ABI version must fail before `knt_push_frame` is looked up, without a model or camera.

**Both ONNX backends meet the real model.** `crates/inference/tests/real_model.rs` checks that
the chain ORT is the backend on Linux and Windows and that tract finds both cats too;
`ort_fallback.rs` points `ORT_DYLIB_PATH` at nothing and checks that the detector warns with
ORT's reason and falls back to tract; `model_errors.rs` checks each backend's error, and that
a model neither loads names both reasons.

`stopped_run.rs` ends runs in flight with `RunStopper`. The next run on the same detector must work.
Its model is written out by hand in `crates/inference/tests/common/endless.rs`. The helpers are in
`crates/ort/tests/common/onnx.rs`, for the session tests of `crates/ort` and `crates/accel_bridge` too.
It loops for centuries on a bright frame and answers a dark one at once.
So no test has to catch a real run in the middle.
ObservANT and the webcam engine use the same model to test a device change and a stop.

One session test needs a graphics card. No CI runner has one, so `a_graphics_card_computes_the_model_for_every_thread`
is ignored by default. It uses DirectML on Windows and MIGraphX on Linux. Eight threads share the session, and the
profile must name the provider. `ORT_DYLIB_PATH` names a chain ONNX Runtime with that provider, such as a GPU package's:

```bash
cargo test -p kataglyphis_ort --test model_session a_graphics_card -- --ignored
```

**After the tests, the test step compares the backends on ModelANT's photo.**
`scripts/linux/check-backend-parity.sh LAUNCHER FIXTURE` runs `kataglyphis_cli onnx-detect`
on `third_party/ModelANT/contracts/fixtures/two_cats.jpg` with ORT on the CPU provider, with
`--tract`, with `KATAGLYPHIS_ORT_DEVICE=xnnpack` and with `dnnl`, and compares each against the
ORT CPU result with the hub's `third_party/ANTfrastructure/shared/python/compare_detector_parity.py` (IoU at least 0.90,
score difference at most 0.05). Each ORT run's profile must name its provider through the hub's
`verify_ort_profile.py`, so an XNNPACK request that ran on the CPU provider fails. DNNL must run on
x86_64. Elsewhere it must fail with `ProviderUnavailable: DnnlExecutionProvider`.
`crates/inference/tests/cpu_accelerators.rs` checks the same providers in-process, on Windows x86_64 too, and that a missing GPU provider is `ProviderUnavailable`. `plugin_ep.rs` runs AMD's
plugin path where it cannot run, against the image's ONNX Runtime: no module, a file that does
not load, and (on arm64, with Qualcomm's module as the stand-in) a module that registers and
lists no device. Each makes a named `migraphx` fail with `ProviderUnavailable: MIGraphX` and
its reason, and lets `auto` run on the CPU. No test here loads `libmigraphx-ep.so`; an advertised root
without the module must fail without naming the module beside ONNX Runtime. On an AMD card,
`check-gpu-detector-parity.sh` with a launcher that sets `ORT_AMDGPU_EP_ROOT` runs the real plugin. The parity check does not
cover GPU providers or packaged launchers. A tract-only channel swap fails it; a channel swap in
the shared preprocessing does not, since both backends then see the same image and still find
both cats.

**Both C++ bridges keep one contract.** `crates/cxx_bridge/src/contract.rs` and
`crates/accel_bridge/src/contract.rs` read their crate's bridge files with the checks in
`kataglyphis_bridge_support::contract`: one bridge per file in its area's namespace, every bridged
function one `guarded()` call, no cxx `Result`, text from C++ as bytes and no call into C++. Each
pins its own files and functions and the unwinding `[profile.bridge]`. BeschleunigerBallett's bridge
checks that every workspace crate it links forbids unsafe code and denies the panic lints.
AccelerANTgine's bridge denies unsafe code itself, allows it only on the glue cxx generates for each
bridge module, and may link crates with unsafe FFI. Its `crates/accel_bridge/tests/text.rs` drives the tiny GenAI model
through the bridge's own calls ([text.md](text.md#tests)). Nothing here compiles the C++ half of a
bridge; the consumers' builds do.

## Formatting and lints

CI gates on both, as hard failures. Run them before pushing:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

That is the scope of the lanes' `fmt-clippy` step (`CARGO_CLIPPY_ARGS` in
`scripts/linux/ci-container-steps.sh`), which then lints the crates that run in a browser for wasm32 too: the bridge
crate `oxidant`, the renderer, and the vision, text and ESP32 modules. The bridge crate is linted with `-A dead-code`,
because helpers of its native-only functions have no caller there.
`bash scripts/linux/ci-container-steps.sh fmt-clippy`
inside the image reproduces the step itself. The shell, workflow, secret and config gates
are `bash scripts/linux/run-lint-gates.sh`. With the hub's hook pair switched on ([AGENTS.md § 5](../AGENTS.md#5-build-run-test)) a push
runs them. It then runs `scripts/linux/pre-push-checks.sh`, the script suites of the lint lane.
[The hub's rules](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/test-tiers.md#a-consumers-script-suites)
say what a suite is. On Git Bash they run in the CI image.

**Function size is a hard gate in every crate.** `crates/observant`, `crates/ort`, `crates/inference`,
`crates/media`, the root crate `src`, `crates/text`, `crates/core`, `crates/esp32`, `crates/esp32-protocol`,
`crates/cli`, `crates/telemetry`, `crates/gui`, `crates/burn_demos`, `crates/cxx_bridge`, `crates/bridge_support`, `crates/accel_bridge`, `crates/py_bridge`, `crates/assets`, `crates/render_core`, `crates/vision_core`, `crates/vision_core_web`, `crates/knowledge`, `crates/knowledge_cli` and `crates/webgpu_renderer` set `#![warn(clippy::too_many_lines)]`, and `clippy.toml`
holds the limit, 80 lines in clippy's count (code lines only), so `-D warnings` fails a new long
function there. Those over it carry `#[expect(clippy::too_many_lines)]` where clippy's count passes 80. An
`#[expect]` does not stop a function from growing, so `scripts/linux/check-rust-function-sizes.sh`,
run by `pre-push-checks.sh`, holds every function over 80 lines in those crates to its row in
`rust-function-size.allow` (the hub's count, comments included): one that grew, or a new one,
fails. Shrink a frozen function and lower its row; split it and drop the row and the `#[expect]`.
On a small host check one crate at a time:
`cargo clippy -p kataglyphis_observant --all-targets -- -D warnings`.

**A dead Slang `import` fails the lint lane.** `scripts/check-slang-imports.py`, run by
`pre-push-checks.sh`, fails an `import` under `shaders/` when the importing file names nothing the module
declares at top level (function, struct, interface, constant, global, `#define`); an `__exported import`
counts for its importers. Slang compiles such an import silently. Its fixture suite is `scripts/linux/tests/test-slang-imports.sh`.

**A private copy of a shared leaf module fails the lint lane.** `scripts/check-shared-shader-copies.py`,
run by `pre-push-checks.sh`, fails a file under `shaders/` that redeclares or retypes what
`shaders/common/constants.slang`, `hdr_safe.slang`, `trace_constants.slang`, `aces.slang`, `fullscreen.slang` or
`camera_ray.slang` own ([shaders.md](shaders.md)), comments excluded. Its fixture suite is
`scripts/linux/tests/test-shared-shader-copies.sh`.

The `lint-gates.yml` script-test job also runs `test-burn-lock-graph.sh` with Python 3.11+
`tomllib`: it checks the real `Cargo.lock` and seven synthetic Torch/ZIP/Zstd reintroductions.
The gate is also run after local Renovate `--apply`. Cargo audit and deny remain the security
verdicts; the lock-graph check does not exercise Burn at runtime.

## The bridge bindings

`src/frb_generated.rs` is generated code, and the `fmt-clippy` step fails when it is stale.
`scripts/linux/frb-codegen.sh` holds the one flutter_rust_bridge input (`crate::api`) and flag
set. OmniAccelerANT's [`generate-frb-bindings.sh`](https://github.com/Kataglyphis/OmniAccelerANT/blob/develop/scripts/linux/generate-frb-bindings.sh) calls the same script with its
own Rust root and Dart output, so neither repository carries a second copy.

`frb-codegen.sh check --hub <ANTfrastructure>` is what the step runs:

1. The generator must report the hub's `FLUTTER_RUST_BRIDGE_VERSION`, and the workspace's exact
   `flutter_rust_bridge` pin must equal it.
2. Full cross-target `cargo metadata --locked` must succeed. The generator reads every target's
   dependencies and silently writes the Dart loader stem `UNKNOWN` when that fails.
3. cargo-expand 1.0.129 is installed from its checksummed crate when another version is found;
   the generator would otherwise install whatever is newest.
4. Both sides are regenerated, the Dart side into a temporary package named `omni_accelerant`:
   that name prefixes every exported Rust symbol.
5. `verify-frb-bindings.py` requires the loader stem to equal `[lib] name` and both sides to carry
   the same generator version and content hash; then `git diff --exit-code src/frb_generated.rs`
   must pass.

After a change under `src/api`, run OmniAccelerANT's `bash scripts/linux/generate-frb-bindings.sh`
in the image: it writes both sides. Commit and push OxidANT first, then move the app's gitlink.
In this repository alone, the check above, run in the image, rewrites `src/frb_generated.rs`.
The first run needs the network for cargo-expand and for the crate archives full metadata reads.
The check does not show that the Dart side compiles or that the library loads; OmniAccelerANT's
tests do.

## The GPU tests must render

The `crates/webgpu_renderer` headless golden tests (about 180) need a GPU adapter and
**silently skip without one**: `GpuContext::headless_or_skip()` returns `None`.
`KATAGLYPHIS_REQUIRE_GPU=1` makes it panic instead, so a green run means they rendered.
Every CI lane that renders sets it: the Linux lanes render on the image's software Vulkan
device (lavapipe), the Windows lanes on the runners' software Direct3D 12 adapter (WARP).
Each GPU test binary writes one `ADAPTER:` line straight to stderr, past libtest's
capture, when it first gets a device: the adapter, and whether it offers BC textures and
timestamp queries. Every CI adapter reports `bc=true timestamps=true`, so under the flag
`ktx2::uploads_bc1_when_supported` and
`gpu_timing::every_pass_reports_a_finite_non_negative_duration` fail instead of skipping
without them.

**On arm64 llvmpipe runs at 128-bit vectors, or the tests refuse it.** The image sets
`LP_NATIVE_VECTOR_WIDTH=256`, twice NEON's width, and at 256 bits LLVM 21's AArch64 backend
corrupts the heap while it compiles llvmpipe's shaders. At 256 a run dies with a SIGSEGV in `llvm::SelectionDAG::createOperands` under MCJIT on an
llvmpipe thread, or with glibc's `double free or corruption` or `free(): invalid size` when a
test thread exits and frees its arena. Serially, 25 runs each of `deferred` and `occlusion` at
256 passed, so it takes concurrent shader compiles at 256 bits, which points at a race in LLVM's
AArch64 backend; the same concurrency at 128 never crashed. `GpuContext::headless_or_skip` therefore
refuses llvmpipe wider than 128 bits on aarch64 (`check_test_adapter`), so the GPU tests fail at
once naming `LP_NATIVE_VECTOR_WIDTH=128`, or skip without `KATAGLYPHIS_REQUIRE_GPU`, instead of
crashing one run in a few; the app does not refuse it. `scripts/linux/ci-container-steps.sh`
exports 128 on an aarch64 host, so only a bare `cargo test` in the image needs it by hand:

```bash
LP_NATIVE_VECTOR_WIDTH=128 KATAGLYPHIS_REQUIRE_GPU=1 cargo test -p kataglyphis_webgpu_renderer
```

No amd64 crash has been reproduced. A binary that dies in CI is named by the JUnit record
(above), and its `ADAPTER:` line gives the vector width.

**They render under the browser's limits.** `GpuContext` requests `wgpu::Limits::default()`,
WebGPU's defaults, on native too: a browser grants no more whatever the adapter offers, so a
layout the web demo would reject (a fifth bind group, say) fails these tests. The two buffer
sizes are the exception natively, so the tracer can bind a large scene; its own tests check
its buffers against the defaults ([tracer.md](../crates/webgpu_renderer/docs/tracer.md#limits)).
`crates/webgpu_renderer/tests/shader_export.rs` checks the WGSL without a GPU. No `@group` may be past 3, and none
skipped: Safari's pipeline layouts refuse the gap. No struct may repeat a `@location`: naga accepts that, but Tint, the
browsers' WGSL compiler, rejects it. Every entry point must translate to HLSL and MSL too, which Direct3D 12 and Metal get.

**The full Colosseum traces only on request.** `crates/webgpu_renderer/tests/tracer.rs`'s
`the_full_colosseum_traces_on_this_device` is ignored by default: it needs the scene
(`bash scripts/linux/fetch-models.sh --scenes`), about 3 GiB of memory and a minute and a half
unoptimised. It builds the 5.9 M-triangle scene, checks that every tracer buffer fits the
device (lavapipe binds 128 MiB; the largest buffer is 90 MiB), traces 1600 rays on the GPU
against the CPU traversal and draws one ray-traced frame. Run it alone, since lavapipe holds
about 850 MiB of the scene:

```bash
cargo test -p kataglyphis_webgpu_renderer --test tracer the_full_colosseum -- --ignored --nocapture
```

## The web demo in a browser

`bash scripts/linux/webgpu-demo-site.sh <site dir>` builds the demo and writes its whole site into a new or empty
folder. BeschleunigerBallett's docs build publishes what it writes, and the check below opens the same. The site holds:

- the module: the locked release build, bound by `Cargo.lock`'s `wasm-bindgen`, then made smaller by the hub's pinned
  `wasm-opt -Oz`;
- the notices of the fonts in the module and of its crates, by the hub's `stage-cargo-licenses.py` under
  `packaging/cargo-license-policy.json`;
- `Colosseum-web.glb` and the C++ engine's sky from `resources/scenes/scenes.lock`, each with its attribution and
  licence texts;
- the page and what it loads, staged last by `webgpu-demo-stage.sh`. It stamps the page with the module's size and with
  one hash over every file of the site.

The published module may have at most 12 MiB (`max_bytes`); the script prints its size before and after `wasm-opt`.
A larger module, a crate without a reviewed licence or a file that cannot be fetched fails the script, and the folder
then has no page.

`bash scripts/linux/ci-container-steps.sh web-browser [--frames DIR] [--mobile-only]` in the family image builds that
site and runs `scripts/linux/webgpu-demo-browser.js` against it: the image's headless Chrome on SwiftShader's
WebGPU (the hub's `webgpu-canvas-readback.js` flags and read-back, `check-docs-sidebars.js`'s launcher).
A page counts as open once it draws the sky beside it (`demo_view().skybox`), not the procedural one that stands in
until then. The check turns the camera to 5° so half the scene is sky and fixes the render scale at 1 (the browser
presets steer it down to a quarter on SwiftShader). Then it sets six views: forward, deferred, deferred with
clouds, forward with the effects, ray traced and path traced (2 samples at least). The effects are what no default
draws: the computed sky, height fog and temporal AA. The demo exports `set_demo_view(mode, path, clouds)`,
`set_demo_effects(on)`, `set_demo_camera(yaw, pitch)` and `set_demo_render_scale(scale)` for this. They are test
hooks in `crates/webgpu_renderer/src/wasm_demo.rs`, which the page never calls. Each step waits until `demo_view()`
reports that mode drawn and reads the second frame back. It fails when:

- the frame drew another mode than asked (`drawn_mode`, the chip's), or the tracer failed;
- the scene viewport, 2 % in from its edges, has fewer than 256 colours or one colour over 90 %;
- clouds change under 1 % of pixels against deferred, or the effects under 20 % against forward;
- the frame with the effects ran FXAA, whose place the temporal mean takes;
- the forward or the deferred frame ran no FXAA, whose default, Always, filters both (`demo_view().fxaa`);
- the ray-traced frame lacks its own shadow: the cube's sun shadow, where its brightest channel is under
  0.75 of forward's (the cascades keep 35 % of the sun at strength 0.65, the shadow ray none), covers
  under 0.05 % of the viewport, or the ambient term leaves it black (mean brightest channel under 48);
- in that shadow the path-traced frame is not lit by the sky (mean brightest channel under 80) or not
  tinted by the cube's red bounce and the blue sky (mean (r + b) / 2 − g under 10, forward's is about −5);
- the page logged any console error or warning, a browser log error or warning (WebGPU's
  validation messages arrive there) or an uncaught exception; Chrome's favicon 404 alone is let pass.

After the six views the same page, at the same 960x600:

- loads the library's Colosseum row in the raster forward path (10 min at most): it fails when another model is
  loaded, the page's picker names another, a load error shows, the frame has the cleared target's colours, or under
  20 % of its pixels differ from the cube's forward frame;
- reads the PWA: Chrome's own manifest errors (`Page.getAppManifest`), `display: standalone`, `start_url` and `scope`
  inside the demo's folder, a PNG icon of 192 px or more that decodes at its declared size and no icon that fails to
  load, the worker's scope (the demo's folder), that it is active and controls the page, a 16-digit hash in the page's
  `demo-version`, and the cache `webgpu-demo-<hash>` holding the page, the `?v=<hash>` module and wasm and the
  Colosseum, with no older release's cache left.

Then a phone, 390x844 and 844x390 CSS pixels at three device pixels each, `mobile` and touch emulated, opens the page
on `?scene=cube_textured`. It fails unless:

- that scene is on screen once the start screen has gone;
- `demo_view()` reports the compact editor, finger-sized (its Menu button laid out 44 points high or more) and with Auto
  render scale;
- the frame has colours, the page scrolls no wider than the screen, and the canvas's `touch-action` is `none`;
- a 60 px swipe turns the orbit 5° or more, two fingers dragged 60 px together move the target 0.02 radii or more and
  the radius under 2 %, and two fingers spread from 60 to 180 px take the radius under 0.9 of its start.

After both, a file given to the page's chooser must load, and the picker name it. This step comes last: once DevTools
has set a file, Chrome 157 hands no later page a touch, not even an empty one.

With `--frames` each phone leaves a screenshot of the page over its read-back. Last, the server is closed and the page
reloaded: the worker must control it, and the frame have colours and the sky. Offline, only the browser's failed update
check of `sw.js` is let pass. `--mobile-only` runs the phones alone.

The traced modes are judged by those shadows, not by a share of changed pixels: a traced frame differs
from forward by only 2.6 to 3.2 %, too close to any floor.

Every DevTools call into the page waits up to 3 min (`CALL_TIMEOUT_MS`), not the hub's default 30 s: on a
slow runner one path-traced frame held the page's main thread longer, and an unpolled call failed on
`develop` and on a branch alike.

`--frames DIR` keeps each read-back as a PNG (the Colosseum's too) and each phone's screenshot. `web-browser.yml` runs it every night and on request (`[ci web]`,
`[ci browser]`) and by hand, and uploads the frames. `scripts/linux/tests/test-webgpu-demo-browser.sh`
checks the verdicts (the modes', the Colosseum's, the PWA's, the phones' and the offline reload's) and the console
filter without a browser. `test-webgpu-demo-site.sh` checks what the site holds, what stops it and that the check opens
it, with stand-ins for cargo, `wasm-bindgen`, `wasm-opt` and the fetcher.

## vision_core in the browser

`bash scripts/linux/ci-container-steps.sh vision-web` in the family image builds `crates/vision_core_web` for
wasm32 (release, `wasm-bindgen --target web` pinned to `Cargo.lock`) and runs
`scripts/linux/vision-core-web-contract.mjs` on the module in node. The script:

1. Replays ModelANT's `inference-v1.json` through the module's exports: the tensor cases within 1e-6, the
   full-size frames by their samples and SHA-256 (the RGB ones also as BGR). The decode cases run through `decodeRows`,
   the raw-head cases through `decodeLayout`, both within the contract's tolerances. A page draws what `decode` gives, so
   that must drop the second box on one of two cats. `decodeLayout` must too.
2. Provokes a refusal of each kind and checks that each throws an `Error` named by its kind.
3. Compares every result with the native report of `crates/vision_core_web/examples/contract_report.rs`, which
   runs the same cases through the same exports on the host. Tensors, mappings and detections compare by their
   bits, refusals by kind and text, the class names by their hash. One difference fails the step.

Both Linux lanes run it after the tests. It needs `node`, which the image has, and installs the
pinned `wasm-bindgen-cli` into `CARGO_HOME` when it is missing. `cargo test -p kataglyphis_vision_core_web`
checks the exports against `vision_core` on the host, and the class names against `kataglyphis_core::coco::NAMES`.

## The ESP32 protocol in the browser

`bash scripts/linux/ci-container-steps.sh esp32-web` in the family image builds `crates/esp32-protocol-web` for
wasm32 and runs `scripts/linux/esp32-protocol-web.mjs` on the module in node. Its input is the native report of
`crates/esp32-protocol-web/examples/replay_report.rs`. That report holds every message variant at its smallest and
largest values, encoded. It also holds one stream with boot noise, a lone magic byte, broken frames and a cut tail,
read in three split patterns. The CRCs, the refusals and the link's numbers complete it. The script feeds the same
inputs to the module. Every frame must match byte for byte, every decoded frame and its event as JSON, and every
refusal by its `Error` name.
Both Linux lanes run it after `vision-web`.

## The tokenizer in the browser

`bash scripts/linux/ci-container-steps.sh text-web` in the family image builds `crates/text_web` for wasm32 the
same way and runs `scripts/linux/text-web-contract.mjs` on it in node. `kataglyphis_text_web` wraps HF
`tokenizers` 1 (its readers, without threads) and renders the model's own `chat_template.jinja` with minijinja, as GenAI
does. Qwen3's template calls Python's string methods; minijinja-contrib's pycompat has them. `tojson` keeps Python's
spacing and key order. `ToolSpec::to_openai` sorts a tool's keys. On wasm32 serde_json keeps source order
(llguidance's `preserve_order`). `chatIds` takes OpenAI-style tools as a third argument. The step:

1. Fetches `llm.lock`'s models (`fetch-models.sh --llm`).
2. Writes the native report of `crates/text_web/examples/contract_report.rs`: for each case of ModelANT's
   `text-generation-v1.json` whose model directory is present, the chat prompt's ids and the decode of its
   expected ids. A case whose model this repository does not lock is listed as skipped, and the script prints it.
3. Writes GenAI's own prompt ids per model with the hub's `genai-contract-fixture.py` (hub d101bf16 or later).
4. Fails unless the wasm module's ids equal both, its decode equals native's, and that decode holds the case's
   `must_contain`.

`cargo test -p kataglyphis_text_web` covers the template, the encode without extra special tokens, the decode with
and without them, and each refusal kind (`Tokenizer`, `Template`, `Messages`, `Tools`) on a word-level fixture. It
also renders tools as Python's `json.dumps` prints them.

Then the step runs the browser's turn and agent loop ([text.md](text.md#the-browser)) on the hub's tiny model:

1. `cargo test --lib` on wasm32 runs llguidance's mask suite in node: a one-value enum, compact JSON, a refused `$ref`.
2. `scripts/linux/text-web-agent.mjs` drives the wasm module over the hub's loop and a fake decoder of the tiny model:
   the schema case, the tool cases, the refusals, a stop string and a template that opens the thinking, then the agent
   with a read tool, an approved and a denied act, a cancel, a host past its timeout, plain words and a failed turn.
3. `scripts/linux/text-web-chrome.sh` stages the image's ORT Web and replays the tiny model's fixture and tool cases
   in Chrome, through the hub's `ort-web-loader-check.js --chat scripts/linux/text-web-chat.mjs`. Every case must
   answer as the fixture says (`ort-web-fixture-verdict.js`).
   The arm64 image has no `ort.*.mjs` bundles, so there the step skips unless `ORT_WEB_JS_DIR` names them, as the hub's suite does.

## Tests that read source text

Some tests pin code by its text. Update them in the change that moves the code:

- `crates/webgpu_renderer/tests/buffer_desc_single_definition.rs` pins the two `BufferDescriptor` outliers in
  `crates/webgpu_renderer/src/render/occlusion.rs` and `crates/webgpu_renderer/src/render/histogram.rs` by line number; update its `assert_eq!`.
- `TEXTURE_2D_SHAPE_OK` stays on the first line of its `wgpu::TextureDescriptor {` body
  (`crates/webgpu_renderer/tests/texture_desc_single_definition.rs`).
- `scripts/linux/check-ort-chain-only.sh --help` prints lines 2 to 10 of the file.

## Where the suites live

- Unit tests inside the workspace crates (`kataglyphis_telemetry`, `kataglyphis_inference`,
  and the renderer's own suite). The ESP32 link's run over an in-memory serial line
  (`Link::start`), so they need no board.
- Integration tests: `tests/integration/integration.rs`, which run the CLI and are
  compiled as `kataglyphis_cli`'s `integration` test (`crates/cli/tests/integration.rs`);
  `crates/media/tests/capture_test.rs` (a `videotestsrc` pipeline and camera
  enumeration); `crates/inference/tests/` (the real model on both backends, the fallback,
  the load errors); `crates/burn_demos/tests/` (each demo's result, the detector demo on the
  real model); and the renderer's binaries under `crates/webgpu_renderer/tests/`, where
  `shader_vectors.rs` runs the shared Slang modules' vector kernels ([shaders.md](shaders.md#vector-kernels)),
  `feature_matrix.rs` runs the shadow settings, the cube skybox, the clouds, the model transform and
  frustum culling on both raster paths and in both traced modes. `settings_sweep.rs`, BeschleunigerBallett's twin,
  renders every setting at its maximum at 1200x768 (3 cascades at 4096, PCF 5, 128/128 cloud steps, 64 spp at 16
  bounces, 4 shadowed point and spot lights) and 16 seeded random settings over the 3 modes and 2 raster paths inside
  a validation scope; it skips unless `KATAGLYPHIS_SETTINGS_SWEEP=1` and runs weekly in `settings-sweep.yml` (2.5 min
  on lavapipe on a Pi 5).
- Scenario replays: `crates/observant/tests/scenarios.rs` drives the model runs in
  `crates/observant/tests/scenarios/*.jsonl` through ObservANT's visit rules and asserts each
  scenario's visits and stays ([observant.md](observant.md)); a retuned rule fails the scenario
  that holds it.
- Property-based (fuzz) tests: [proptest](https://proptest-rs.github.io/proptest/)
  properties on ObservANT's network-facing parsers (Range header, query, Host/Origin
  check, request path, camera spec, config file), 256 random inputs per property and run,
  in the `mod properties` of `web.rs`, `static_files.rs`, `camera.rs` and `config.rs`;
  and on the ESP32 frame codec (any split into reads, noise before a frame, a single bit
  error) in `crates/esp32-protocol/tests/framing.rs`; and on `load_flat`, the glTF loader
  BeschleunigerBallett's engine calls, over mutated copies of ten self-contained renderer
  assets (512 per run, `crates/assets/tests/flat.rs`), and in a second property over the five meshopt fixtures
  below: a mutant is an error or consistent arrays. Another one mutates `instanced_props.gltf`, its meshes shared or copied. There is no `cargo-fuzz`/libFuzzer target.
- Instancing: `instanced_props.gltf` has `EXT_mesh_gpu_instancing` nodes, still and under a clip, and meshes that two
  nodes use. `copied_props.gltf` is its twin, whose every copy is a node and a mesh of its own. Both loaders must draw the
  two alike (`crates/assets/tests/instancing.rs`), and so must every mode of the renderer
  (`crates/webgpu_renderer/tests/animation.rs`). Change one of the files only together with the other.
- `EXT_` and `KHR_meshopt_compression`: `crates/assets/tests/meshopt.rs` reads gltfpack 1.3's output, built from
  `meshoptimizer-1.3.tar.gz` (SHA-256 `d50a0b5e1323ba4379cdb32f89436c20652b7393445f8e18c88ae64445b67b77`) with
  `-ffp-contract=off`, next to its original: `gltfpack -i cube.gltf -o cube_meshopt.glb -noq -kv -c`,
  `gltfpack -i cube.gltf -o cube_meshopt_filters.glb -kv -cc -vpf`,
  `gltfpack -i skinned_bar.gltf -o skinned_bar_meshopt.glb -kv -cc`,
  `gltfpack -i cube.gltf -o cube_meshopt_khr.glb -noq -kv -cz` and
  `gltfpack -i cube_colors.gltf -o cube_colors_meshopt_khr.glb -kv -cz -vpf` (`-kv` keeps every attribute;
  `cube_colors.gltf` is `cube.gltf` with a `COLOR_0` of 0.1 + 0.8 times each corner's position plus 0.5, and an
  alpha per face). `meshopt_codec_reference.json` holds the same release's own streams over fixed inputs, written by
  `python3 crates/assets/tests/assets/meshopt_codec_reference.py meshoptimizer-1.3.tar.gz`: index buffers and
  sequences at index versions 0 and 1, attributes at vertex codec versions 0 and 1 (levels 1 and 3, every control
  and channel mode), and the COLOR filter at 6, 8, 12 and 16 bits, each with what the scalar decoder returns (the
  SIMD one agrees on the codecs and filters within a unit). Neither gltfpack nor meshoptimizer is committed.

- Script suites: `scripts/linux/tests/test-*.sh`. A harness suite sources `lib-suite.sh`
  (`tests_dir`, `work`, `suite_run`); the GPU check suites source `lib-fake-gpu.sh`
  for their fake launchers and refusal checks.

- Benchmarks (Criterion): `crates/observant/benches/frame_stages.rs` times what a frame pays before the model
  (I420 to RGBA, the privacy blocks, a box, the snapshot JPEG, the motion thumbnail);
  `crates/inference/benches/detector.rs` a whole detection on the real model at ObservANT's two threads;
  `crates/assets/benches/load_flat.rs` the bridge's glTF load from a file (`cube.glb`, and a generated grid of
  294,912 triangles); `crates/webgpu_renderer/benches/cpu_passes.rs` the renderer's CPU passes the bridge is to
  share: QEM taking a 32,768-triangle height field to a quarter, the tile-light grid of 256 point lights at 1080p,
  the cascade fit, and a BVH over 262,088 triangles.

The Linux lanes' *Run benchmarks* step (`ci-container-steps.sh bench`) fetches the model and runs only the
`[[bench]]` targets: `cargo bench --workspace --locked --bench '*'`, since `--benches` also runs every library's
unit tests. It runs in the *Benchmarks* job, on its own runner with its own sccache key (`<arch>-bench`). The
bench profile builds every dependency with `panic=unwind`, unlike the release build's `abort`, and the build
job's cache evicted those entries. The hub's `bench-history` action then puts the table in the run's
summary, each mean against the median of the default branch's last 20 runs on that arch. Its keys are
`criterion-x64` and `criterion-arm64` (artifacts `bench-history-criterion-<arch>`, kept 90 days). More than
25 % slower warns. A gated mean that doubles fails the lane once 3 earlier runs exist, and such a run is
stored as failed, never as a yardstick. The gated means are the detector, I420 to RGBA, the privacy blocks,
the snapshot JPEG, the motion thumbnail, the grid's `load_flat`, QEM, the tile grid and the BVH, all from
100 µs. `draw_box` (1 µs), `load_flat/cube_glb` and the cascade fit (0.25 µs) only warn. Locally, `cargo bench
--workspace --bench '*'` compares against your last local run. A bench needs a library: the `main.rs` of
`kataglyphis_observant` only wires its modules into the service.

The detector meets its real model in every lane. `crates/inference/tests/real_model.rs` runs DEIM-D-FINE-N
on `crates/inference/tests/fixtures/two_cats.jpg` and checks that both cats are found once each, where they are, and taken for no
dog or person. Without the model it skips. The `test` and `coverage` steps of `scripts/linux/ci-container-steps.sh`
fetch it first (`scripts/linux/fetch-models.sh`) and set `KATAGLYPHIS_REQUIRE_MODEL=1`, so there a missing
model fails. On Windows `Invoke-DebugTests.ps1`, `Test-RustAll.ps1` and the *Unit Tests* of
`Build-Windows.ps1` fetch every test model and require it (`Get-TestModels.ps1`), and `Stage-CrossTests.ps1` stages it for
the arm64 device.

`crates/inference/tests/detection_frames.rs` measures how good the detector is, on 50 photos from Wikimedia
Commons (CC0, public domain or CC BY). 29 show 47 cats: in the dark, against the light, far away, half hidden,
in groups. 21 show none: dogs, foxes, hedgehogs, other garden animals, empty gardens and rooms. A cat is found when a cat box
of score 0.25 or more overlaps its label by half (IoU 0.5). Every other cat box is false, a second one on the same cat
too. DEIM-D-FINE-N finds 30 cats with 12 false boxes on ORT and on tract, so the budget is 29 found or more and 13
false or fewer. It misses the eight small cats of one photo, and takes foxes, a squirrel and a raccoon for
cats. For a cat behind a pillar the label spans the pillar, as in COCO, and the model boxes only the visible part.

DEIM-D-FINE-M has a budget of its own at score 0.5: 34 found or more, 6 false or fewer (measured: 35 and 5). Its two tests run
only after `fetch-models.sh --detector-m`, never in CI ([running.md](running.md#the-larger-detector)).

`manifest.json` in the set holds each photo's source, author, licence, SHA-256 and boxes. `crates/inference/tests/frames/frames.lock`
pins AssetANT's archive `detection-frames-v1`, and `fetch-models.sh --frames` (Windows: `Get-Models.ps1 -Frames`) unpacks it
beside the lock. The photos stay outside `resources/`, which the Windows bundle, MSIX and MSI copy whole. Without them the
test skips, or fails under `KATAGLYPHIS_REQUIRE_MODEL=1`. The riscv64 lane always skips it: it does not fetch the photos.
`cargo test -p kataglyphis_inference --test detection_frames -- --nocapture` prints one line per photo. A better model
tightens the budget in the same change.

Coverage floors and mutation testing:
[§ Coverage and mutation testing](#coverage-and-mutation-testing); the riscv64
lane's QEMU run: [§ The riscv64 lane](ci.md#the-riscv64-lane).

## On Windows the renderer's tests run outside the container

Every renderer test binary links wgpu, whose `gles` backend makes the executable import
`opengl32.dll` at load time. Windows Server Core does not ship that DLL, so the process
dies with `0xc0000135` (`STATUS_DLL_NOT_FOUND`) before `main`. The loader resolves the
import, so no runtime flag avoids it, and letting it run turned the whole
`cargo test --workspace` into a crash with no results. `gles` stays on purpose: it is the
OpenGL fallback for machines without Vulkan/DX12. The camera GUI turns it off (its
`GpuBackend` picks Vulkan, DX12 or Metal only), so `kataglyphis_gui` and the CLI test and run
in Server Core as long as the renderer is not in the same build. Run the renderer's tests on
a desktop Windows host, where the DLL exists:

```pwsh
$env:KATAGLYPHIS_REQUIRE_GPU = '1'; cargo test -p kataglyphis_webgpu_renderer --locked
```

CI splits the same way: `windows-x64.yml` builds the renderer's tests in the container and
runs them on the runner, a desktop Windows Server with `opengl32.dll`;
`windows-arm64-cross.yml` runs the whole workspace's tests on `windows-11-arm`. Its staged
artifact includes `shaders/forward` for the renderer's shader-constant tests, which read `forward_lighting.slang`.
The lane's build and run sequence is in [ci.md](ci.md#lanes).

## Coverage and mutation testing

- **Coverage measures the workspace.** The `coverage` step runs the hub's `cargo_coverage.sh` with `--workspace` (without it tarpaulin measures only the root package), `KATAGLYPHIS_REQUIRE_GPU=1` like the `test` step, and tarpaulin `--timeout 900` (its 60 s default is too short on the Pi for an instrumented ObservANT). It fails below 70 % of the workspace's lines (`--fail-under`), with the vendored crates under `third_party/` and flutter_rust_bridge's `src/frb_generated.rs` left out (`--exclude-files`). `scripts/linux/check-crate-coverage.py` then holds each crate and `src/` to its own floor in `COVERAGE_FLOORS`, read from `cobertura.xml`: a crate with no floor fails the step, and `--max-slack 3` prints a `warning: floor slack` line, without failing, for a crate more than 3 points above its floor; raise that floor. Raise the floors as tests are added. Measured figures: [CHANGELOG.md](../CHANGELOG.md).
- **Every module counts.** Tarpaulin leaves out every module behind `#[cfg(feature = …)]`; with no features, every crate is in the report with a floor of its own.
- **A test binary must not see the distro's `libstdc++` first.** Tarpaulin puts every `rustc-link-search` path a build script prints on `LD_LIBRARY_PATH`; font-kit's fontconfig and freetype printed `/usr/lib/x86_64-linux-gnu`, its `libstdc++` (GCC 15) won over GCC 16.2's, and the chain ORT failed to `dlopen` there alone, which `real_model.rs`'s backend check caught. The burn demos' plots use plotters' `ab_glyph` instead; a new system library linked through pkg-config brings the same trap back.
- **Mutation testing measures whether the tests notice a change.** `cargo mutants -p kataglyphis_observant --file crates/observant/src/web.rs --file crates/observant/src/static_files.rs --jobs 1 -- --lib` (cargo-mutants 27.1.0, installed with `cargo install --locked cargo-mutants`) plants small bugs in ObservANT's code, one at a time; that command covers its network-facing code. Run it after changing the files below. Caught, of the mutants that compile:

  | Files | At first | After tests for each gap | The gaps | Left, and why | Weekly, run 46508210070 (caught / missed / timeout / unviable), and what is left since the tests of 2026-12-25 |
  | --- | --- | --- | --- | --- | --- |
  | `web.rs`, `static_files.rs` (163 mutants) | about 84 % | 142 of 145 | content types, the gzip cache, route resolution, peer CORS, the signalling proxy's leftover bytes, split and endless response heads, re-framing a refusal | 3 change nothing a client can see (HEAD and 304 bodies hyper drops anyway, a log line's throttle, `>` against `>=` at a 16 KiB limit) | 156 / 4 / 1 / 41, 3 left |
  | `motion.rs`, `presence.rs`, `status.rs` and its parts in `status/`, the arrival logic (393 mutants) | about 92 % of the 379 that compile | 375 | exact box margins, the change and motion thresholds, an IoU of exactly 0.5, the visits file's fallback, the settings' limits, a stale frame at 21 s, the failure count | 3 only change a log line, and one walks past the grid, where no block is | 402 / 6 / 6 / 18, 4 left |
  | `camera.rs`, `config.rs`, `notify.rs` | about 90 % of 145 | 134 | a webcam by driver or bus, a format it can decode, rpicam-vid without a sensor, a configured `/dev/video` path, each config limit taken itself, a short webhook host | 5 read real camera devices, which no CI host has, and 8 change a log line or an exact moment | 157 / 20 / 0 / 9, 13 left |
  | `clip.rs`, `frame.rs`, `stats.rs`, `output.rs`, `precompress.rs` | 376 of 412 | 400 | the privacy filter's margin, block mean and chroma planes, the box outline's exact pixels, the clip's frame counts, a pixel's own luma and chroma, and the stats sampler | 11 only change the privacy filter's whole-block shortcut, whose per-pixel path gives the same picture; 6 need a live stream; 2 change a log line or an encoder error no test can raise | 374 / 22 / 18 / 8, 19 left |
  | `capture.rs`, the capture loop around a real camera, and `crates/observant/src/capture/logic.rs`, its part that needs none (the weakest) | 87 of 124 | 98 | the arrival photo's privacy filter (decoded, so a swapped filter fails too), the bus's error and end of stream, the restart pause and a zero width | 18 need a Pi camera, a V4L2 device or a loaded model; 4 change a log line or an exact moment; 3 are the scenarios' own size and rate, which are the defaults | 100 / 29 / 4 / 38, 25 left |
  | `src/session_slot.rs` (the root crate) | first score with this run | | a look at a running, an ended and no session | | 9 / 0 / 0 / 6, 0 left |

  `rust-mutants.yml` runs these commands on Sundays and by hand, one job per row (five ObservANT groups and the root `session`: `bash scripts/linux/run-mutants.sh <network|arrival|camera|media|capture|session>` in the image), and uploads each group's `mutants.out`; it gates nothing, and an image without cargo-mutants (pinned since hub CON238) fails the job.

  The webhook tests fail after 10 s instead of hanging when no event comes, which a mutant that sends nothing first showed: each one cost the run its 300 s timeout. Keep `--jobs 1` or give each job its own target dir: two jobs sharing `CARGO_TARGET_DIR` overwrite each other's test binary and misreport, and so do two runs at once (a check run beside a long one reported caught mutants as missed on 2026-10-15), so each run gets a target dir of its own. The three arrival files take about 75 minutes on a Pi 5, a `--re` over the changed functions minutes. The capture loop's two files: `--file crates/observant/src/capture.rs --file crates/observant/src/capture/logic.rs`; their group also runs the recorded scenarios (`--test scenarios`). `crates/observant/src/capture/logic.rs` alone grades `Visits`, `counted`, `Backoff` and the frame geometry without a camera. The `session` group grades the root crate's `src/session_slot.rs` against its five unit tests: `cargo mutants -p oxidant --file src/session_slot.rs --jobs 1 -- --lib`; its first score, 9 caught and none missed, came with run 46508210070. `quality-report.toml` counts each group's `missed.txt` as `mutants_missed_<group>`, read from that week's `mutants-<group>` artifact, so a report at any other commit says `not-collected` for them.

## Latency on a quiet host

`bash scripts/linux/quality-report.sh --perf-host` times `kataglyphis_cli detect-latency` per CPU
provider and `chat` through `crates/text` in the CI image, against `perf/baseline-<cpu>.json`:
hub `third_party/ANTfrastructure/docs/fleet-health.md` § perf-host. `detect-latency --image FILE --runs N` prints warm p50 and p95
as one JSON line, or `not_collected` for a provider the runtime cannot load. It is not run in CI, whose
hosted wall time varies too much to grade. It grades two-cats p50 and p95 per CPU provider (CPU, XNNPACK
and, on x86_64, DNNL; `not_collected` elsewhere), and SmolLM2-135M's time to first token
and decode rate. It refuses a dirty tree, a loaded host or a running image chain, so run it as a
`systemd-run --user` unit. `--update-baseline` rewrites the baseline. On a host under 12 GB RAM the setup links the CLI with thin LTO and 16
codegen units: the release profile's fat-LTO link needs more than 6 GB, and that host's figures go to its
own CPU's baseline file.
