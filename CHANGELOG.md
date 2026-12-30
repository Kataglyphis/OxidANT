# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

It also carries the **dated engineering history** that used to sit in `AGENTS.md`:
measured baselines and the post-mortems of three migrations. Those are records of
what happened on a date, not guidance about what to do now, and keeping them in
`AGENTS.md` is what made that file 490 lines over 19 headings. They were moved here
on 2026-09-15, verbatim. Nothing was deleted.

## [Unreleased]

### Changed (2026-12-30, your own files: a fitting name counts as much as the words)

- The files whose name fits are a third list beside words and meaning; before, they took turns with the passages. More
  questions find the right file among the five ([figures](docs/knowledge.md#why-the-names-are-a-third-list)).
- `knowledge measure --ranking` keeps the weights and the damping, and a saved result names them all. The orders that lost are
  gone.

### Changed (2026-12-30, your own files for the app)

- `knowledge_ask` is synchronous in Dart and answers on a thread of its own, so a stop right after a question counts.
- `knowledge_model` gives a silent server ten seconds instead of five minutes.
- `CancelToken::for_one_answer` keeps a cancel that came before the answer began.
- `Knowledge::change_source` alters the settings of a source, and two changes at the same time both count.

### Fixed (2026-12-30, your own files for the app)

- **A folder just left out could be read after all.** A rename at the same moment wrote the old settings back.
- Two folders added at the same time could overlap.
- A stop waited for a network drive that slept or for a silent model, and a stopped question still loaded its model.
- A short write of another program ended a job with `IndexBusy`.
- An answer nobody listened to ran on to its end.
- A file the system refused was counted once per try, and a folder that went away was not named when only one or two files waited.
- What was taken out just before the app ended stayed in the index file. The next start erases it.

### Added (2026-12-29, your own files for the app)

- `src/api/knowledge.rs` gives OmniAccelerANT the questions about the user's own files: folders to add and to choose parts of,
  a job with progress, pause and stop, what is not read and why, and an answer that shows its sources first
  ([docs/knowledge.md](docs/knowledge.md#for-a-host)). Linux and Windows; elsewhere each call says `Unsupported`.
- `Knowledge` can answer from passages found before (`answer`), search by words alone, list folders and unread files, show the
  page behind a source, and stand aside for a question. `Control` can pause a reading.
- `rust-function-size.allow` has a row for the dispatcher in `src/frb_generated.rs`, which is generated.

### Changed (2026-12-29, your own files)

- `Source::held` and `Found::words_only` are types instead of texts.
- `Knowledge::sources`, `status` and `file` no longer wait for a job that writes.

### Fixed (2026-12-29, your own files)

- A stop that came before the model began was forgotten, and the whole answer was written.
- A look hung for ever when one of its threads fell over.

### Fixed (2026-12-30, the licence list's versions)

- `THIRD-PARTY-NOTICES.txt` names the ONNX Runtime and libvpl that the package holds. It took both versions from the pinned
  recipe, which is ahead of today's images: 1.32.0 for a shipped 1.31.1.

### Added (2026-12-29, one ONNX Runtime session for the detector and AccelerANTgine)

- `crates/ort` (`kataglyphis_ort`) holds everything about ONNX Runtime that the detector had: loading it, the devices, the
  plugin modules, the CUDA and HIP checks. `ModelSession` there runs any model of float inputs by name, from several
  threads at once. `kataglyphis_inference` re-exports the old paths.
- `kataglyphis_accel_bridge` has a `session` area, so AccelerANTgine drops its own C++ session, plugin and probe code.
- `kataglyphis_core::ort_dylib::host_links` names the ONNX Runtime a host program links itself. It goes before the search,
  for `ort` and GenAI alike, so a process never holds two. Its path is then a debug line in
  the log, not an info line on every start.
- A session on MIGraphX takes one run at a time, as on DirectML. Two threads crashed it in the first run of a model
  with dynamic sides, found on an RX 9070 XT.
- `Device::Migraphx` takes a card's number, for a host that has one. The device names still take none for `migraphx`.

### Changed (2026-12-29, one ONNX Runtime session for the detector and AccelerANTgine)

- The `dnnl` device computes with `KATAGLYPHIS_ORT_THREADS` threads, as every other device does. oneDNN has a pool of its
  own and took one thread per physical core before.
- A device this system never has (`directml` off Windows, `dnnl` off x86_64) is `ProviderUnavailable` on every path, as a
  missing provider is.
- A refused graphics card, and now a missing plugin module too, ends with "The cpu device runs on the CPU". It named
  `KATAGLYPHIS_ORT_DEVICE=cpu` before, which a program that links the crate does not read.

### Added (2026-12-29, the Python bridge on Android)

- `kataglyphis_py_bridge` has its detector on ONNX Runtime, its language models and its agent on Android too, as OrchestrANT's
  app there needs them. It took tract alone before, although `devices()` named `cpu` and `xnnpack`.
- `picture::read` gives a photo's pixels, turned the way the phone was held. Python has no OpenCV on Android that could do it.

### Added (2026-12-29, one detector for AccelerANTgine and the browser)

- `kataglyphis_vision_core::decode` reads all three output layouts ModelANT names, not only end-to-end rows, and suppresses
  a raw head's overlaps. `crates/vision_core/tests/contract.rs` replays the contract's `raw_decode` cases.
- `preprocess_frame_to_slice` and `tensor_len` preprocess into a buffer the caller owns.
- `kataglyphis_accel_bridge` has a `vision` area, so AccelerANTgine drops its own C++ preprocessing, decoding and COCO list.
- `kataglyphis_vision_core_web` exports `decodeLayout`, `decode` for a model of any layout.
- `kataglyphis_vision_core::decode_objects` is `decode` with one box per object; the bridge offers both.

### Changed (2026-12-29)

- A `tool` message without a `tool_call_id` is accepted where no message names a call, as in the chats AccelerANTgine's C ABI
  gives. The endpoint backend still refuses it, since a server needs the id.
- A box that a mapping without a scale turns into no number becomes the frame's near edge, never NaN.
- `DecodeError::TooFewColumns` says how many columns its layout needs. New: `ClassCount`, `LongerThanShape`, `NoFrame`.

### Fixed (2026-12-30, a thinking model for your own files)

- **`knowledge` got no answer from a thinking model in Ollama.** The request did not switch thinking off, and the model
  spent its whole budget on it: seven hours of `measure --write` ended without one question. `LocalModel` now sends
  both switches, and the writing ends after five files without a word.

### Fixed (2026-12-29, one box per animal)

- **The detector drew several boxes round one animal.** A box now goes when it overlaps a better box of its class by more
  than half ([how it was chosen](docs/running.md#one-box-per-object)). OmniAccelerANT's example picture gets 2 boxes for its
  two cats, not 5. On the 50 labelled photos DEIM-D-FINE-N still finds 30 cats, with 12 false boxes instead of 16.
- `infer_rgba` does it for the app, the CLI, the GUI and the Python bridge, `decode` for the browser. The decode itself keeps
  every row, as ModelANT's contract asks. The browser module has it as `decodeRows`, which the contract check replays.
- ObservANT does it after its own box rules, on the rows of the new `infer_every_box`. A false box over nearly the whole
  picture or on a spot marked "not a cat" is dropped first, so it takes no cat's box with it.

### Added (2026-12-29, the assistant for OrchestrANT)

- `crates/py_bridge` offers what OmniAccelerANT's assistant is made of: a server as the source of an answer, the agent
  loop with the caller's own tools, and the model list with its checked download. OrchestrANT's window uses all three.
- A failed model download carries its kind, so an app words it without reading the text.
- GenAI is also found as the chain's wheel in the Python environment that loads OxidANT, after every other place. A wheel
  from PyPI is refused there as anywhere.

### Changed (2026-12-29, two modules on their way to the bridge)

- The detection history moved from the app crate to `kataglyphis_core::detection_history`, and the agent's tool
  definitions to `kataglyphis_text::app_tools`. The app crate uses both from there; what it does is the same.

### Fixed (2026-12-29, the renderer tests crashed on Windows x64)

- The nightly lane lost a renderer test program on Microsoft's software renderer WARP in four of eight nights. The lane now
  runs 21 programs there, one test at a time, for DirectX. The others, all that trace rays among them, and every test
  that reloads a shader run on Mesa's lavapipe, as on arm64 ([why](docs/ci.md)).

### Fixed (2026-12-29, two path tracer tests on a slow run)

- The test that a mode switch keeps the path tracer's mean waits for the sky visibility's bake first. The bake restarts the
  mean once when it arrives, and in the nightly coverage run it arrived in the middle of the test.
- The test that the shadow maps stay until the traced scene is ready uploads one piece a frame. Its small scene could be
  built within the frame that asked for it.

### Fixed (2026-12-29, your own files)

- A passage that gives orders to the model is withheld wherever in it they stand. The shorter excerpt for a small model could
  come from a part that nobody had checked.
- An answer of Ollama that breaks off no longer makes a model count as one of this computer.
- Two programs that start on a new index at the same time no longer find half of its tables.

### 2026-12-29 — Your own files: two searches compared fairly

- `knowledge measure` reads its questions from a file, one a line as JSON. A person writes it by hand, or `--write 100` has a
  model on this computer write it, every fourth question by a file's name
  ([how](docs/knowledge.md#measuring-the-search)).
- It tells where the right file stands down to the fiftieth place and whether the excerpt holds the answer.
- `--save` and `--against` compare two measurements question by question, with an exact sign test. `--details` replaces
  `--show` and writes to a file.
- `--ranking` measures another order of the passages.

### 2026-12-29 — Your own files: search by meaning

- `knowledge --meaning bge-m3 understand` gives each passage a point from a model on this computer. With `--meaning`, `ask`
  and `measure` then also find passages that say the same in other words ([how](docs/knowledge.md#search-by-meaning)).
  An index from before keeps all it has read.
- A passage has a point for each stretch of at most 1,200 letters, so an answer in the second half of a page is found. A page
  that only its meaning found is shown there.
- Papers, library and hidden files do not take each other's places among the nearest passages.
- `understand` waits for a server that starts again, stops at one that only fails, and skips a passage the model breaks on.
  `status` names the reasons, and `understand --again` tries those passages once more.
- The index refuses a model that was updated or is asked in another way than the one that understood it.
- A model that takes longer than ten seconds costs a question the search by meaning, not the answer.
- `Endpoint::digest` in `crates/text` names the digest an Ollama server lists for a model.
- `Start-KnowledgeTask.ps1` lies beside `knowledge.exe` in the arm64 artifact. It runs a command in the session of the person
  who is signed in, which alone sees their network drives.

### 2026-12-29 — A release is built once

- `release.yml` with `candidate=true` builds a release on `develop` and keeps its files. `main` then publishes them for
  exactly that commit and builds nothing again ([how](docs/ci.md)). The candidate publishes the docs site too.

### Changed (2026-12-28, the shaders are ready for slangc 2026.24.2)

- `sky_grid` and `cloud_unpack` copy a uniform before a function takes it. slangc 2026.24.2 passed a pointer into the
  uniform, and naga refused it in `forward`, `fog_volume`, `cloud_march` and `traced`. Now naga 30 and 31 take all 85
  WGSL files from both 2026.23.1 and 2026.24.2.
- The vertex positions carry `[vk::invariant]`, which 2026.24.2 honours in SPIR-V and 2026.23.1 ignores with a warning.

### Fixed (2026-12-28, two rounding errors on an AMD card)

- The clouds had a seam at every wrap of the noise volume: `wrap_cell` took `floor(3 / 3)` as 0 where the GPU divides to
  just below 1. It now divides `cell + 0.5`, which gives the same cells and never lands on the edge.
- A path that is reflected in full inside glass sent about 8 % of its samples through the surface. Rounding left a share
  above 0, and every lobe with a share gets at least one sample in ten. `lobe_chance` takes a share up to 1e-6 as none.
- Both tests failed on a Radeon RX 9070 XT and pass there now. A new reference case holds the second one on every GPU.

### 2026-12-28 — The nightly coverage run gets the time it needs

- tarpaulin's limit counts for a whole test program, not for one test. `sky_visibility` renders on the CPU with the path
  tracer and passed its 300 s, so the limit is 900 s.

### 2026-12-28 — Capability-driven quality reports

- The ANTfrastructure pin moves to `7e87d09b3` and the report caller selects `quality-report-mode: auto` for declared
  remote artifacts. Hosted CI needs the compatible hub workflow on `develop` first.

### 2026-12-28 — Questions about your own files

- `crates/knowledge` reads the folders a user names into an index on this computer, and a model on this computer answers
  from the passages that fit, with their numbers ([docs/knowledge.md](docs/knowledge.md)). The program is `knowledge`.
- `Endpoint` has `local_only` (no proxy, no redirect) and `passes_on_to` (names the host of an Ollama cloud model). An
  endpoint's refusal of a prompt past its context is now `ContextLengthExceeded` instead of `EndpointStatus(400)`.
- The workspace needs Rust 1.98, because `mail-parser` does.
- `knowledge measure` tells in numbers how often a question finds its file. A model on this computer writes the questions from
  files of the index ([docs/knowledge.md](docs/knowledge.md#measuring-the-search)).

### 2026-12-28 — More kinds of your own files are read

- `knowledge` reads `doc`, `dot`, `ppt`, `pps`, `rtf`, `odt`, `odp`, `xlsb`, `msg`, `mbox` and `epub`. An index that holds such
  files as `unsupported` takes them in at the next `look` and `read`. Checked against 924 public files of other programs
  beside Apache Tika's text.
- `may_open` refuses every format that can carry macros under its usual name; `doc`, `xls` and `ods` passed before.
- A workbook in which a million cells share one long text no longer fills the memory, and the text of an `eml` names who
  got a copy.

### Fixed (2026-12-28)

- A stream of GenAI or of the browser's engine no longer shows the thinking as answer text where the chat template opens
  the `<think>` block in the prompt, as QwQ's does. Such a reply starts inside the block
  (`ReplyStream::to_prompt`). One that never closes it has no answer and says that it only thought. Before, its thinking
  was the answer. An endpoint does not show its prompt, so there the thinking is still taken back when `</think>` comes
  ([docs/text.md](docs/text.md#generating)).
- `kataglyphis_cli chat` says on stderr why a reply has no words, such as a budget spent on thinking. It printed a blank line.
- The advice for a reply that only thought says `switch thinking off`, no longer `at the endpoint`: a local model has none.
- A profile's share of the processor never exceeds 100 percent. On a full machine it came out at 100.6, since the
  program's time and the clock are read a moment apart.
- Two tests failed only on Windows arm64: that share, and the list of devices, which names `qnn` there.

### 2026-12-27 — A `qnn` device: the NPU of a Snapdragon

- `KATAGLYPHIS_ORT_DEVICE=qnn` runs a model on a Snapdragon's NPU, on arm64 Windows and Linux. `auto` times it on Windows. The
  first load compiles the model and keeps the result in the user's cache folder.
- Measured on a Snapdragon X with the float32 detector: 22 ms a picture against 34 ms on the CPU and 55 ms on DirectML.
- A session without a named device stays on the CPU. The `ort` crate moves it to an NPU as soon as a plugin for one is
  registered, so `cpu` ran on the NPU after `auto` had looked at it.

### Fixed (2026-12-27, the nightly runs)

- Coverage has a job of its own beside the Linux build. It runs every test a second time, and the two together took
  longer than the job's 150 minutes.
- The web demo draws its traced modes again in a browser without a GPU. Scenes without glass have a ray-tracing kernel of
  their own, and scenes without textures and material layers a path-tracing one: Chrome's software renderer compiles
  them in 2 s and 13 s, and the full ones not within 5 minutes. The pictures are the same to the bit.
- A renderer test that crashes inside Microsoft's software renderer runs once more on Windows. A second crash is an error.

### 2026-12-27 — The agent answers in its last turn

- A model that kept calling tools used up its turns and gave no answer. The last turn after a tool's answer now offers no
  tools. Tried with LFM2.5 8B on a K3 and 26 questions, a stand-in before the model server leaving them out: 7
  questions without an answer became none, and 15 instead of 11 were right. In 2 of the 7 the model still wrote its call, as text.

### 2026-12-27 — Qwen3 loads on DirectML

- `llm.lock` takes release 2 of `qwen3_0_6b-dml`. Release 1 loaded on no graphics card: DirectML has no kernel for its
  `GatherBlockQuantized` node, so GenAI refused graph capture. Release 2 has none, loads and decodes on an RTX 2080 and an RX 9070 XT,
  and grows from 310 to 526 MB. The ModelANT pin moves with it, since its contract holds the new expected ids.

### 2026-12-27 — The same badges as every repository

- The badges follow the hub's one set: the same names in the same order in every repository, and the rest behind
  `All workflows`. A badge turns red only for a run on the default branch.

### 2026-12-27 — A release page says which file you need

- The page of a release opens with a table of the downloads, as OmniAccelerANT's does.

### Changed (2026-12-26, quick tests on a pull request, all tests every night)

- The check of a package's built-in device runs with the full tests only, because a pull request makes no package.
- A pull request and a push to `develop` leave out the slow tests that `scripts/nightly-tests.txt` names. The nightly run
  and a release run every test.
- A push to `develop` skips its Linux x64 build when the merged pull request was green with exactly the same files.

### Fixed (2026-12-26, `auto` on Android)

- **On Android `auto` takes XNNPACK without timing it.** The runs that compare devices took over two minutes in the
  emulator, and no frame came. A very slow device elsewhere now runs twice instead of four times.

### Added (2026-12-26, a larger detector on request)

- **DEIM-D-FINE-M can take the place of the packaged DEIM-D-FINE-N.** `fetch-models.sh --detector-m` (Windows: `Get-Models.ps1
  -DetectorM`) fetches it, and `KATAGLYPHIS_ONNX_MODEL` or ObservANT's `model` names it. N stays the default, and no package grows.
- At score 0.5 it notices the cat in all 29 cat photos of the labelled set and raises one false alarm in 21 others; N notices 22
  and raises 4. It needs about six times the computing time ([docs/running.md](docs/running.md#the-larger-detector)).
- `detection_frames.rs` holds M to a budget of its own when the model is there.

### Added (2026-12-26, GPU particles)

- **Sparks and smoke, simulated and sorted on the GPU.** The Model tab's PARTICLES section adds up to 4 emitters with up
  to 16384 particles each: rate, life, speed, spread, gravity, drag, size and color over life, additive or blended.
- They fade where they meet a surface, are sorted together from the back, and take fog, exposure and bloom.
- The same seed and the same steps give the same picture. The clock pauses, steps and restarts.
- They are drawn over the temporal mean, so they leave no trails. Ray and path tracing draw them over their picture. No
  mirror and no shadow shows them.
- A scene without an emitter has no particle pass, no buffer and the same picture as before. See
  [`particles.md`](crates/webgpu_renderer/docs/particles.md).

### Added (2026-12-26, the detector is measured on labelled photos)

- `crates/inference/tests/detection_frames.rs` runs the real model on 50 free photos, 29 with cats and 21 without. It counts
  the cats found and the false cat boxes at score 0.25, for ORT and tract. A new model must stay within the budget.
- DEIM-D-FINE-N finds 30 of the 47 cats and draws 16 false boxes, the same on both backends.
- `crates/inference/tests/frames/frames.lock` names AssetANT's `detection-frames-v1` by SHA-256, and `fetch-models.sh --frames`
  (Windows: `Get-Models.ps1 -Frames`) fetches it. Under `KATAGLYPHIS_REQUIRE_MODEL=1` a missing set fails the test.

### Changed (2026-12-26, AMD's compiled model is kept)

- **MIGraphX keeps the compiled detector** in `kataglyphis/migraphx` in the user's cache directory, one folder per model
  content, so only the first start on an AMD card compiles it. On an RX 9070 XT that
  start took 473 s and the next one 2.6 s. `ORT_MIGRAPHX_CACHE_DIR` still names another place.

### Changed (2026-12-26, `auto` measures)

- **`auto` takes the fastest device instead of the first that loads.** Each one runs the model on an empty picture once,
  and the answer is kept until the cards, the model, ONNX Runtime or the version changes. A slow graphics card no longer
  beats a fast CPU, and a card that loads but cannot run is left out. A named device behaves as before.

### Added (2026-12-26, glass casts coloured shadows in the traced modes)

- **Light goes through glass to what lies behind it, in the ray tracer and the path tracer.** A shadow ray that meets a
  `KHR_materials_transmission` surface goes straight on. It keeps what the glass lets through: transmission, base colour,
  film, Fresnel, and what a volume absorbs on the way inside. Up to eight surfaces pass, and there are no caustics.
- That holds for the Sun, point and spot lights, and in the path tracer for the sky, glowing triangles and the Sun in the fog.
- **The path tracer finds small lamps and bright patches of sky through clear panes in every sample.** Before, only a bounce
  found them there. The mean stays what bounces alone find.
- Blended surfaces keep their whole shadow in every mode. Raster keeps the whole shadow of glass too, also where the
  deferred path traces its shadows.
- For a renderer over `path_integrator.slang`: `blocker` takes the place of `visible`. It is an interface of its own,
  `IShadowScene`, so a ray tracer that walks no paths can use `light_left` too.

### Fixed (2026-12-26, every write to the HDR target is clamped)

- **A mirrored light past the half float's reach, or a broken one, no longer spreads as Inf or NaN.** `fs_reflections`, the light
  seen through glass and the denoised picture now go through `hdr_safe`, as the other writes did. Finite pictures do not change.
  A test in `shader_export.rs` reads the shaders for a write without it.

### Changed (2026-12-25, ObservANT's agent reads less)

- The `visits` tool answers with one line per day instead of one object per visit. Qwen3 reads 50 visits as 890 tokens
  instead of 1430.
- It lists 20 visits unless the model asks for more, up to 50. The count still covers all of them.
- On a K3 the question about the last 30 days takes Qwen3 4B 15 s instead of 33 s. Each model answered 26 questions twice, with
  at least as many right as before: 52 and 52, 41 and 43, 20 and 27 of 52. Most questions read no long list and take as long.

### Added (2026-12-25, the C++ engine gets the glowing surfaces)

- **The C++ bridge brings what its path tracer needs to sample glowing surfaces.** Each parse has the cells of its glowing
  triangles (`GltfModel::emitter_cells`, `range_emitters`), and `emitters::place_emitters` makes the ones of their places.
- Both renderers now estimate a triangle's light by the same rules, in `kataglyphis_assets::glowing`. No picture of the
  WebGPU renderer changes.

### Fixed (2026-12-25, a card without a CUDA kernel is named again)

- CUDA's plugin leaves the name `cudaErrorNoKernelImageForDevice` out of its error, and the check looked for nothing
  else. So `auto` stayed on such a card instead of moving on. The texts now come from the hub's `lacks_cuda_kernel`.

### Changed (2026-12-25, the plugins' names come from ANTfrastructure)

- The hub's `ort_plugin_eps.rs` names CUDA's and SpacemiT's plugins beside AMD's, so `ort_plugin.rs` keeps no row of its
  own. The names, files and variables are the same, and so is what `cuda`, `migraphx` and `spacemit` do.

### Changed (2026-12-25, a GPU package ships only after a run on a GPU)

- A release took every GPU package that started on a runner without a GPU. It now ships one only with two receipts for
  its exact bytes: the clean runner's, and one from the owner's machine, where ANTfrastructure's `gpu_hand_run.py` runs
  the check. `release.yml` waits for the owner's approval and fails without them. The Linux arm64 packages for NVIDIA no
  longer ship, because nobody has a machine to check them on, and a release no longer builds them.
- `linux-gpu-candidates.yml` replaces `linux-nvidia-gpu.yml`, `linux-nvidia-gpu-build.yml` and `linux-x64-amd-gpu.yml`.
  `.github/gpu-packages.json` names the packages and their checks once, and `gpu-receipt.yml` files a receipt. The jobs
  for self-hosted runners are gone, with the inputs `verify-gpu`, `promote-verified`, `architecture` and
  `amd-device-index`.
- `ci-gpu-candidate.sh` builds and checks a vendor's Linux packages in the container, and `Test-GpuPackage.ps1` checks
  the Windows ZIP for both receipts. Those steps stood in the workflows. A Linux clean host starts each package with
  ANTfrastructure's `check-packaged-ort.sh`, which also proves that it loads its own ONNX Runtime.
- The detector's parity check is part of the run on a GPU, so the promotion is no longer switched off for want of it.
- The first job now runs the clean host's commands with stand-ins, and fails when one checks nothing. It also asks whether
  the pinned ANTfrastructure has what we call; the list in `.github/gpu-packages.json` replaces our own checks.

### Tests (2026-12-25, AMD's message changes from call to call)

- `device_request` failed in the rocm image on a host without an AMD card. AMD's plugin prints an uninitialised `GPU=`
  number, so two calls never gave the same text. The test compares the text before that number.

### Added (2026-12-25, iridescence)

- **`KHR_materials_iridescence` is drawn in every render mode.** A thin film on a metal, a dielectric or glass gives the
  highlight and the mirrored sky the colours of soap and oil, which turn with the view.
- The Model tab has the rows Iridescence, Film IOR and Film where the file has them.
- The textures are not read. A film is as thick as the file's maximum says everywhere, as the extension asks without one.

### Added (2026-12-25, glass)

- **`KHR_materials_transmission` and `KHR_materials_volume` are drawn in every render mode.** Clear and frosted panes show
  what lies behind them in their own colour. Bodies bend light by their index and absorb it by its way inside.
- The path tracer follows light through glass whole. A white ball in an evenly lit room vanishes, so no light is lost.
- The ray tracer sends its rays on through up to eight glass or blended surfaces, and eight rays through a frosted one.
- A BLEND material keeps to its alpha, and its transmission is not drawn. The log says so.
- Raster draws glass over a copy of the lit picture, with a smaller copy for each step of roughness. Behind glass it shows
  opaque surfaces and the sky. Other glass, blended surfaces and what lies beyond the picture's edge are missing there.
- The Model tab has the rows Transmission, Thickness, Attenuation and Att. distance where the file has them.
- The path tracer finds lamps and lights inside a body, dimmed by the body's way to them. No light counts twice.
- Screen-space reflections show no glass, and glass has none of its own. Behind glass their picture is whole.
- The extensions' textures are not read. The log names the files that have some.
- A scene without glass has the same passes and the same picture as before.

### Tests (2026-12-25, the denoiser on Direct3D 12)

- `the_last_views_help_the_next_one` failed the Windows run: the error fell to 0.72 of a fresh start, and the limit was 0.7.
  Mesa measures 0.70, just inside. The limit is 0.8 now; a view without the ones before it is at 1.

### Added (2026-12-25, screen-space reflections)

- **Smooth surfaces can mirror what the picture shows** on the deferred path (`ForwardRenderer::reflections`, the Renderer
  tab's Reflections and Mirror roughness rows, `headless_render --reflections`). A ray walks over a pyramid of the nearest
  depths. What it meets takes the place of the sky's reflection, blurred as the roughness spreads it.
- Off by default. Against the path tracer the error (rms) of a courtyard falls by 9 to 15 % with a steel floor and by 1 %
  with a varnished one. Where every surface is steel it falls by 8 % in one view and grows by 4 % in another: the picture
  holds the light a second mirror sends to the eye, not to the first.
- `common/screen_reflection.slang` holds the walk for both renderers, with vectors. The timer names it `Reflections`.
- The preferences keep both settings and the bent normals. The bridge's `PictureSettings` has them too, for a C++ engine
  that draws none of it yet.

### Added (2026-12-25, bent normals)

- **SSAO can also find where the sky is open** (`ForwardRenderer::bent_normals`, the Renderer tab's Bent normals row,
  `headless_render --bent-normals`), on the forward and the deferred path. The sky's diffuse light then comes from there.
  Against the path tracer the error (rms) of a courtyard falls by 3 % in plaster and varnish. Steel stays as it was.
- Off by default: it costs a second half-size target. What a surface mirrors keeps SSAO's plain factor.
- While rays find the occlusion they change nothing, and the row is greyed. A ray's share says how much of the sky is
  hidden, not where.
- `gtao.slang` returns the light's way (`gtao_visible_way`, `gtao_end_way`) and `ambient.slang`'s `bent_normal` takes it
  off the sky's, with vectors. `layered_ambient` gained an overload that takes the bent normal; callers without one keep
  theirs.

### Fixed (2026-12-26, rays between two triangles)

- **No ray slips through the seam of two triangles any more** in the traced modes, the traced shadows and the C++ engine's
  compute tracer, which all share `common/bvh_walk.slang`. Aimed at the seams of a turned quad, 3610 of 60000 rays
  went through it, and 16325 met both of its triangles. A pixel inside a card could so show what stands behind it.
- The triangle test is Woop, Benthin and Wald's now. Both triangles compute a shared edge from the same end, so that they
  never disagree on the ray's side. A ray right on an edge or a corner meets one triangle, not two or none.
- The box test's margin covers the new test's rounding too (`TRACE_EXIT_SCALE`). The walk takes as long as before.
- The traced pictures differ where a ray passes an edge within rounding. Distances and barycentrics move by rounding too.
- `TraceDebugPass::count_surfaces` counts what a ray meets, for the tests.

### Added (2026-12-25, traced shadows and occlusion on the deferred path)

- **Rays can find the deferred path's sun shadows and ambient occlusion**, as in the C++ engine. The Sun tab's "Shadows" row
  picks "Maps" or "Traced", the Renderer tab's "AO" row "GTAO" or "Traced". "Rays" casts 1 to 8 a pixel. Both picks are off
  by default, and no picture changes without them.
- They walk the BVH of the traced modes (`tracer/occlusion_rays.slang`), so they need no ray query and are meant for the
  browser too. A pick builds that scene. Until it is ready, the maps and SSAO stay, and the editor says how far it is.
- A shadow's edge is as soft as the sun's size makes it. Its noise settles over the frames of a still view. Glass, fog and
  lamps keep their maps.
- `ForwardRenderer::traced_occlusion` is the setting, the profiler's "Traced shadows + AO" the time. The settings file
  holds it as `traced_occlusion`, which the C++ engine reads too.

### Added (2026-12-25, the path tracer samples glowing surfaces)

- **A small lamp no longer speckles the path tracer's picture.** Every surface now asks one glowing triangle for light,
  drawn by how much it sends, and shares it with the bounces by the power heuristic (the shared `emitters.slang`,
  `kataglyphis_assets::emitter_table`). The mean stays the same, and a scene without a glowing surface looks the same to
  the bit. PATH TRACING has "Sample glowing surfaces" (`TraceSettings::sample_emitters`), on by default.
- The 262144 strongest triangles take part. The bounces alone find the rest, and lamps whose front and back are two
  triangles in one place. So they do a part that glows by an inspector's edit alone.
- The preferences and the bridge's `TraceSettings` hold `sample_emitters` too.
- `ITracedScene` is an `IEmitters` too and has `emitter_surface`, and `TracedSurface` holds an `emitter_density`. A scene
  whose `emitter_instances` is 0 draws the numbers it did before. `power_heuristic` holds for densities whose squares a
  float cannot.

### Added (2026-12-25, levels of detail by their error on the screen)

- **The Renderer tab's "LEVELS OF DETAIL" switch draws a far mesh with fewer triangles** where that changes less than
  a pixel. It is off by default, as `lod_enabled` was. A scene gets its levels as it loads, so load it again after
  switching it on.
- Each level knows its error: how far its surface strays from the full mesh, and how far a texture, a normal, a
  colour, a material or a skin's weights shift on it. `kataglyphis_render_core::lod` picks the level by that error,
  the distance, the lens and the scale. `lod_switch_distances` is gone, whose two distances fitted no scene in
  particular.
- `kataglyphis_assets::qem` holds the simplifier now. It keeps each triangle's material. An index past the vertices,
  or a position that is no number, is an error and no panic. Such a mesh is drawn in full, with a warning in the log.
- `LoadOptions::level_chains` builds the levels into a flat model (`kataglyphis_assets::mesh_levels`). The bridge
  hands them and the rule (`lod.rs`) to the C++ engine.
- The temporal mean starts anew when the switch changes. "Save as my defaults" and undo cover it.

### Fixed (2026-12-25, relief that was upside down)

- **A normal map on a model without tangents of its own no longer has its relief upside down.** The loader's tangents took
  the bitangent down the picture, where glTF has a map's green point up it: in Khronos' NormalTangentMirrorTest every
  triangle's own tangent has the other sign. Both ways of making them are right now, for glTF and OBJ, and so is a
  stretched highlight's turn. The C++ engine takes the same tangents over the bridge.

### Fixed (2026-12-25, an instance without a finite inverse)

- A shared mesh no longer stands at a place whose inverse overflows, such as a tiny copy very far away. Vulkan refuses
  such an instance. The mesh is copied there instead, as at a place without an inverse.

### Added (2026-12-25, the sky's cells for the C++ engine)

- The bridge hands the C++ path tracer the cells it draws the sky by, from the same `kataglyphis_assets::sky_table`:
  `SkyBaker::sky_cells` for the computed sky and `PhotoLight::sky_cells` for a photo. `read_photo` reads a photo's faces once
  and replaces `find_photo_sun`; `PhotoLight::sun` gives the sun.

### Added (2026-12-25, glass in the traced modes)

- **The ray tracer and the path tracer show what lies behind a BLEND surface.** Until now both drew glass solid. The ray
  tracer lays up to eight surfaces over each other, as raster blends them. A path meets a surface as often as it covers
  what lies behind (`common/blend_chance.slang`), so its mean is the same picture.
- The back of glass that has one side covers nothing, as in raster. The sun and the lights still cast the whole shadow of
  a BLEND surface in every mode (owner, 2026-11-19).
- `kataglyphis_assets::trace_bvh` marks a BLEND triangle as it marks a MASK one, so the C++ engine's compute tracer asks its
  alpha too.

### Added (2026-12-25, undo for the C++ editor)

- The bridge's `SettingsHistory` lends the C++ editor `render_core::history`, the steps this editor takes too. C++ says what
  each frame shows, the shared settings and beside them the scene's and the moment's, and gets back the state to show.
- `RenderScale::steered_as` is the one rule that Auto's render scale is no step, for both editors.
- The settings file keeps the C++ engine's four samples on the forward path as `msaa`, and its traced shadows and AO as
  `traced_occlusion`. Each renderer saves its settings over what the file held (`PreferenceBook::kept`), so neither loses
  what only the other one has.

### Added (2026-12-25, inspectors and an outline)

- **The Model tab edits the picked part's material**: base colour and alpha, metallic, roughness, the glow, IOR and
  specular. Occlusion strength, normal scale, clearcoat, sheen and anisotropy have rows where the file has them. An edit
  reaches every part of that material, and the traced modes too. The alpha mode and the textures are shown only.
- **Below it are the scene's lights**: colour, intensity, range and a spot's two cone angles. A clip that moves a light
  goes on moving it.
- "Reset" brings the file's values back bit for bit. Undo and redo cover the edits, a load drops them, and nothing
  writes to the model's file.
- **A line of two points round the picked part takes the place of its box**, at any distance, through what stands before
  it and in every render mode. Screenshots, `headless_render` and saved views have none.
- `kataglyphis_assets::edits` holds the rules: what an edit may hold, its limits, which parts share a material, the reset.
  The C++ engine does not call it yet and still draws the box.

### Changed (2026-12-25, inspectors and an outline)

- A material that states an IOR of 1.5 and nothing else has exactly the plain material's reflectance. It was one
  rounding step off.

### Changed (2026-12-25, mip levels for the traced modes)

- **Traced pictures no longer sparkle on far textures.** Both traced modes read every texture at its finest level. A ray now
  carries a cone (`common/ray_cone.slang`), which gives the level and the anisotropy that raster takes from its derivatives.
  Without ambient occlusion and bloom, the ray tracer's textured floor is raster's.
- The path tracer reads a quarter of a pixel, and after a rough bounce a part of the lobe. Fine textures seen by a bounce
  need fewer samples. A mirror still shows what it reflects sharply.
- The shaders work out the level and up to 16 points along the footprint themselves (`cone_taps`). A sampler's answer to
  given gradients depends on the driver: llvmpipe ignores them and blurred a wall seen from the front.

### Added (2026-12-24, preferences)

- **Your settings survive a restart when you ask for it.** The View menu has "Save as my defaults" and "Forget my
  defaults". The next start takes every setting of how a picture is made and shown, the docks and the UI's scale from there.
  Nothing is saved by itself.
- A scene's and a moment's settings are left out: the model's place, its clip, the render mode, the debug view, the
  camera, the shadows' distance and the white furnace. A scene that brings its own sun still sets it.
- One file serves both renderers: `kataglyphis/preferences.json` in the user's configuration folder, the page's storage in
  a browser. It reads whatever an older or newer build wrote, as far as it knows it. A file that does not read is reported
  and replaced only when asked twice.
- `viewer --no-preferences` starts as shipped. `headless_render` and the tests never read the file.
- `kataglyphis_render_core` holds the schema (`preferences`), the book that keeps it (`preference_book`) and the store it
  shares with the saved views (`text_store`, before `view_book::ViewStore`). `Tonemapper` and the tracers' settings moved
  there too, re-exported under their old paths, and every default has one place now.
- The bridge's `SceneSettings` is that whole schema: it gained the skybox, the picture, HDR, how a frame is drawn, the
  render scale, the tracers and the layout. `PreferenceBook` and `user_folder` keep it for the C++ engine.

### Added (2026-12-24, traced shadows and AO for a raster frame)

- `common/traced_occlusion.slang` casts a pixel's rays to the sun's disk and into the sky, joins what they find with the last
  frame's and packs both shares. `tracer/occlusion_passes.slang` steadies them with the denoiser. The C++ engine's deferred
  path draws with both; this renderer has no pass for them yet.
- `gtao_normal`, `gtao_depth_slope` and `cosine_direction` are functions of their modules now, and `denoise_begun` takes how
  many samples a pixel may keep. No picture changes.

### Added (2026-12-25, debug lines)

- **Four kinds of lines over the scene**, each with a switch in the Renderer tab's DEBUG section, all off by default: the
  scene's and each part's box, how far the lights reach, what the shadow cascades cover, and the culling frustum.
- The culling frustum's switch holds the view that culls. The camera moves on, and what that view leaves out is gone.
- A line keeps its colour before the scene and a fifth of it behind, in every render mode. It has the same brightness at
  any exposure. Off, not a byte of the picture changes, and the path tracer's mean never holds a line.
- `kataglyphis_render_core::debug_lines` collects them for both renderers, and the bridge's `debug_lines` hands them to the
  C++ engine. `shaders/debug_lines` draws them.

### Changed (2026-12-25, one name for a scene)

- **A scene goes by its file's folder and name in both renderers**, in the editor's title and for its views:
  `kataglyphis_render_core::views::scene_name`. A file in `Models/` itself was `plane` and is `Models/plane`. One nested
  deeper was `A/B/c` and is `B/c`. Views saved under such an old name need their file renamed.

### Added (2026-12-24, the tracer's hierarchy for the C++ engine)

- **The C++ engine can trace without ray-tracing hardware, over this renderer's BVH.** `common/bvh_walk.slang` holds the walk
  that `tracer/bvh_traverse.slang` had, for both renderers. The traced pictures here are unchanged.
- The bridge's `GltfLoadOptions::trace_bvh` builds a model's hierarchies, `TraceMesh::follow_pose` refits the moving one, and
  `trace_scene::build_top_level` puts a scene's models under one root. `kataglyphis_assets::trace_bvh` holds the code.

### Changed (2026-12-24, vertex streams by use)

- **A mesh uploads what its passes read.** Every pass took the CPU's 104 bytes a vertex, and a static mesh left 32 of them
  zero. Now there are three streams (`scene::streams`). The base stream has the C++ engine's 72 bytes. An opaque shadow
  caster reads 12 bytes of position alone. A skinned mesh has its joints and weights in a storage buffer.
- A static mesh takes 84 bytes a vertex on the GPU, one with an alpha mask 72. A skinned one takes 116, 12 more than before.
- The levels of detail lie in the mesh's own buffers, one behind the other. A level that no longer fits the device's largest
  buffer is left out, which the log says.
- The pictures are the same to the byte. A vertex stage reads two storage buffers, of the four that WebGPU's downlevel
  limits allow.
- Fixed: a mesh with weights, on a node without a skin, now follows its node in the raster paths. glTF asks for that, and the
  traced modes did it already.

### Added (2026-12-25, occlusion culling for each place of a shared mesh)

- `kataglyphis_render_core::occlusion::plan_draws` gives a mesh with several places one draw a place, over one copy of its
  geometry, so the C++ engine can skip the places that a wall hides. Mirrored places have a state of their own. A mesh with
  more places than the caller's limit stays one instanced draw of the CPU. The WebGPU renderer culls by its own
  `draw_cull.slang` and does not use this plan.

### Fixed (2026-12-25, a restart on one of two identical cards)

- **"Use" in the adapter list starts the viewer on the card you picked, also when the driver has changed its order.** Two
  identical cards are still `#1` and `#2` in the list. The restart now names the card by its PCI bus id, as in
  `--adapter "NVIDIA GeForce RTX 4090 (Vulkan) [0000:41:00.0]"`. Old names with `#2` still work, and so does the bus id alone.
- If the named card is gone, an identical one takes its place, with a warning in the log. Before, the choice was automatic.
- `kataglyphis_render_core::adapter_list` holds the rule, and the bridge's `adapters` hands it to the C++ engine. In
  `kataglyphis_webgpu_renderer`, `adapter::adapter_rows` replaces `entry_labels` and `distinguish_entries`, and
  `GpuContext::adapter_rows` replaces `adapter_entries`.

### Added (2026-12-24, the path tracer samples the sky)

- **A small bright part of the sky no longer speckles the path tracer's picture.** Every surface now asks the sky for
  light where it outshines three times its mean, from an alias table over a cube map (`kataglyphis_assets::sky_table`,
  the shared `sky_table.slang`), and shares it with the bounces by the power heuristic. The mean stays the same, and an
  even sky's picture does to the bit. The Sun is in no table, as it already has its own shadow ray. PATH TRACING has
  "Sample the sky" (`TraceSettings::sample_sky`), on by default. `ITracedScene` has three new members; an edge of 0 is a
  scene without a table.
- A coat, a sheen and a stretched metal take the table's light through every lobe: `layered_towards` gives the light and
  the density for any direction, and `layered_bounce` uses it too.
- **Fixed: a rough coat over a normal map was slightly too dark in the path tracer**, by half a percent in the case
  measured. Its density counted directions that no lobe draws.

### Changed (2026-12-25, sharper edges from a smaller forward scene)

- **Below a render scale of 1 a still picture's edges are as smooth in the forward path as in the deferred one.** Where an
  edge runs between a pixel's four MSAA samples, the temporal mean reads each at its own place, not their average over a
  larger pixel. At half size the edges lie 0.06 of a side off the exact ones, not 0.19. Textures stay as sharp.
- Such a frame keeps its MSAA colour for the resolve instead of discarding it; at half of 1080p that is 16 MiB written
  and read. At full scale, without temporal anti-aliasing and in the other modes nothing changes.

### Security (2026-12-25, one audit exception less)

- `cargo audit` no longer ignores RUSTSEC-2026-0344. `basisu` 0.1.1 takes the repaired `ruzstd` 0.9.1, so the old one has
  left `Cargo.lock`.

### Fixed (2026-12-25, a media test that failed now and then)

- The test of the bundled GStreamer's paths copies its program with `cp`. Written by the test itself, the copy was at
  times still open in another test's child, and the start failed with "Text file busy".

### Fixed (2026-12-25, the web demo's app icon)

- An installed demo fills Android's icon shape: `icon-maskable-512.png` has a full tile with the gear inside the safe
  circle. The 512 px icon is drawn from the SVG now and no longer blown up from 256 px.

### Fixed (2026-12-24, a graphics card with a long name)

- The Renderer tab's adapter list no longer pushes the inspector over the scene. A long name ends in "…" and shows whole
  under the pointer.

### Added (2026-12-24, scene tools)

- **A click on the picture picks a part of the model.** A box marks it, and three arrows and three rings on it move and
  turn the whole model. A click beside the model takes them away again.
- **The settings can be taken back and made again**, up to 200 steps: Edit menu, Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z. All of
  one drag is one step. The camera, a playing clip and Auto's render scale are no steps, and a load starts anew.
- Picking works without the GPU, on what the CPU knows of the geometry, in the pose on screen (`kataglyphis_assets::pick`).
  A hole that a texture cuts counts as its surface.
- `kataglyphis_render_core` holds the rest: `scene_tools`, `gizmo`, `screen_view`, `ray` and `history`. The bridge hands
  the C++ engine the same through `scene_tools` and `GltfModel::picker`.

### Fixed (2026-12-24, a GTK test that hung)

- `gtk_window_keeps_bus_watch_until_session_shutdown` could wait for ever and take a CI job's 150 minutes with it. It
  started GTK while another test of the process started GStreamer, and both took the same GObject type number. It now
  waits for GStreamer first.

### Fixed (2026-12-24, sky visibility of long scenes)

- **A scene many times as long as it is thick no longer fails once its sky visibility is baked.** Its grid could grow past
  the 2048 texels that WebGPU promises along one side of a 3D texture. Such a scene now gets larger cells.

### Added (2026-12-24, saved views)

- **The Camera tab saves views of a scene and flies through them.** A view is the camera, the sun and the render mode. A
  click shows it, "Fly through" moves the camera smoothly from one to the next, and moving the camera ends the flight.
- They are kept as one JSON file a scene: in `views/` beside the program, in the page's storage in a browser. A file that
  does not read is reported and never written over.
- `--view FILE#NAME` starts the viewer at a saved view, and `headless_render` draws one. Later options change it.
- `kataglyphis_render_core` holds the file (`views`), the flight (`flight`) and the book of them (`view_book`), and the
  bridge's `views` hands all three to the C++ engine, so both renderers read the same files.

### Added (2026-12-24, anisotropy)

- **A glTF material's `KHR_materials_anisotropy` is drawn** in every render mode: brushed metal, whose highlights stretch
  along the mesh's tangent, turned by the material's rotation. Its texture is not read yet, which the log says.
- `common/anisotropy.slang` holds the lobe, its energy and its sampling. `ambient.slang`'s `sky_light` gives the sky's light
  before the material, so a stretched lobe can mirror another direction.
- `lobes` carries the strength and the rotation in its last two numbers. `material_layers` takes the vertex tangent.

### Added (2026-12-24, sheen)

- **A glTF material's `KHR_materials_sheen` is drawn** in every render mode: the soft rim of velvet and other cloth, by
  its colour and roughness. The surface below loses what the fibres return. Its textures are not read yet, which the log
  says.
- `common/sheen.slang` holds the lobe and a fit to its energy. The path tracers sample it evenly over the hemisphere.
- `material_layers` takes a second row, `sheen`. The same `float4` joins `GltfMaterial`, `PrimUniforms` and the tracer's
  material, which has 17 records now.

### Added (2026-12-24, clearcoat)

- **A glTF material's `KHR_materials_clearcoat` is drawn**, in both raster paths and both traced modes: a smooth layer
  of lacquer with its own roughness over any surface. What it reflects it takes from the surface below and from its glow.
  It ignores the material's normal map. Its textures are not read yet, which the log says.
- The path tracer's denoiser counts what the layers return, so a texture below them stays sharp.
- `common/layered_brdf.slang` and `common/layered_bounce.slang` hold it for both renderers. `SurfacePoint` and
  `TracedSurface` gained `layers`, which a caller without any fills with `no_layers()`.
- The material rows grew by a `float4`, `lobes`: `GltfMaterial` in the bridge, `PrimUniforms`, and the tracer's material,
  which has 16 records now.

### Changed (2026-12-24, cut-out textures in the distance)

- **Leaves, grass and fences no longer thin out or vanish with distance.** The mips of a MASK material's texture are scaled
  until as much of each passes the cut as of the full image. Both renderers get it: the C++ engine through the bridge, an
  OBJ's `map_d` too. A texture that an opaque material uses as well is then held twice.
- Block-compressed levels a file brings along (BC7 from a KTX2) stay as they are stored. The path tracer reads level 0 and
  does not change.

### Added (2026-12-24, a depth pyramid for occlusion culling)

- `shaders/common/box_cull.slang` tells whether a box can show: the frustum's test, which `draw_cull.slang` now takes from
  it, and a test against a pyramid of the farthest depths. The pyramid keeps every pixel of an odd side, so nothing that
  shows is ever called hidden. `tests/vectors/box_cull.json` holds its cases.
- `kataglyphis_render_core::occlusion` has the pyramid's sizes and lays a scene's draws out as runs of one pipeline state
  without changing their order. A mesh past the vertex, index or run limit it is given is left to the CPU or starts a new
  run. The bridge offers both to the C++ engine, the first to bind them.
- The Occlusion row's tooltip says what both renderers do: "Skips what nearer surfaces hide".

### Added (2026-12-24, glTF instancing)

- **`EXT_mesh_gpu_instancing` loads**, also as a required extension, in the WebGPU renderer and over the bridge. A file
  that required it was refused. A file that only used it drew each mesh once.
- The WebGPU renderer's scene holds one primitive per instance, so its raster paths still store a copy each. The tracer
  shares equal ones as before. Under a node that a clip moves, a copy's place is baked into its vertices.
- **`LoadOptions::share_meshes`**, off by default, lets `load_flat` store a still mesh once however often it is drawn.
  `FlatModel::instances` then has its places, and `FlatRange` names its run. The bridge carries both to the C++ engine as
  `GltfInstance` rows. Off, every array is what it was.
- Skinned meshes, meshes a clip moves and places without an inverse are never shared. A skinned node ignores the extension,
  with a warning.
- A malformed instance attribute fails the load with its reason. So do more than 67 million copied vertices of one mesh.
- The bridge finds a model's box from every vertex at every place up to 67 million of them, and from the meshes' boxes past
  that. A forest of a hundred thousand trees no longer waits for billions of points.

### Added (2026-12-24, tests for the mutation gaps)

- Each miss of the weekly mutation run of 2026-12-20 has a test now, or a reason in `docs/testing.md`. New are
  a replay, a recording, the score, the kinds of webcam a source is built for, the viewers' ICE ports, a failed clip
  encode, the privacy block's size, a slow or stuck camera probe and a look at the app's session slot.

### Added (2026-12-24, a model run can be ended)

- `RunStopper` ends the ONNX Runtime run in flight of the detector it was given to
  (`PersonDetector::stopped_by`), through `RunOptions::terminate`. The run fails with `RunStopped`; the next one works.
- **ObservANT**: a device picked on the page ends the run on the old one, so a run that hangs no longer keeps the new
  device from loading. A stop of the service ends the run instead of waiting for it.
- **The app's webcam session**: a stop ends the run in flight, so the camera is free sooner. The result is lost.
- A run stuck inside one operator still cannot be ended, nor can one on tract.

### Changed (2026-12-24, ObservANT's status in parts)

- `status.rs` held 35 fields in one struct. The page's settings, the model, the visits, the files kept per arrival and
  the picture now have a file each under `crates/observant/src/status/`, and `Status` holds 18 fields. `/healthz` and the
  public paths are the same; the 45 tests moved unchanged.
- The weekly mutation run's `arrival` group names the new files, and `test-run-mutants.sh` fails for a file that is gone.

### Added (2026-12-24, debug views, wireframe and GPU memory)

- **Debug views** in both raster paths, off by default. The Renderer tab's DEBUG section shows one value of the surfaces
  in place of the lit picture: base colour, normal, roughness, metallic, emissive, occlusion, dielectric reflectance,
  depth or shadow cascade. A pixel holds the value itself: no light, sky, clouds, fog, bloom, exposure, tonemapper or
  anti-aliasing after the tonemap touches it. A traced mode rasters meanwhile, and the editor says so.
- **Wireframe** draws every triangle edge once over dark faces, as lines, so it needs no optional GPU feature. The edge
  lists are made the first time it is chosen. Blended surfaces have edges and no faces, so what lies behind them shows.
- `DebugView` is `kataglyphis_render_core`'s and crosses the bridge (`debug_view.rs`), as do the edge lists. The colours
  are `shaders/common/debug_view.slang`'s. The C++ engine does not draw them yet.
- `headless_render --debug-view NAME` writes one to a file.
- **The profiler's Memory tab** shows what wgpu's allocator holds, on Vulkan and Direct3D 12, and its largest labels. It
  does not know the card's size or what other programs hold. A browser and Metal report nothing.

### Changed (2026-12-25, the browser's tokenizer is `tokenizers` 1)

- `crates/text_web` moves from 0.23 to 1.0.1, a rewrite with a new API. The module is 2 % smaller.
- Old and new gave the same ids and the same text for 653342 pieces of code, prose and odd characters, with each of
  the four models here. The step `text-web` still equals GenAI.
- It brings `prefetch-index`, which declares MIT and publishes no licence text. By owner decision we ship SPDX's standard
  MIT text for it, and the file says so at its top.
- `fxhash` ships no licence text either, but its source names the Rust project's. By owner decision we ship that notice
  and Rust's original texts. `fxhash` is unmaintained (RUSTSEC-2025-0057), no known
  hole; by owner decision `osv-scanner.toml` lets that one advisory pass the audit gate.
- `wgpu` 31 waits for an `egui-wgpu` that takes it; 0.38.1, the newest, wants 30.

### Fixed (2026-12-25, the nightly's coverage step)

- `cxx_bridge` was at 99.6 % of its 100 % floor since 2026-12-24: the sky bake's answer after a panic had no test. It is
  the type's default now, with a test.
- Eleven coverage floors rise to just under what x86_64 and arm64 measure, such as `src` from 65 to 76 % and
  `crates/media` from 72 to 82 %. They had fallen up to 13 points behind.

### Added (2026-12-25, the native libraries of the Linux packages)

- Every Linux package lists its native libraries in `licenses/THIRD-PARTY-NOTICES.txt` and carries their license texts:
  GStreamer and its GTK 4 plugin, GTK, GLib, FFmpeg, glibc and the GCC runtime among them. None had a list before.
- For a library under a GNU or Mozilla license the list names the source of exactly the shipped version, on Windows too.
  A library without a license or that address stops the package.

### Added (2026-12-25, licenses of the native libraries on Windows)

- Every Windows package lists its native libraries in `licenses/THIRD-PARTY-NOTICES.txt` and carries their license texts.
  GStreamer, GLib, proxy-libintl, libffi, zlib and DirectML shipped without one before.
- The licenses come from the hub's catalogue; `packaging/third-party/components.json` only names the files. A DLL that it
  does not name fails the build.
- ONNX Runtime also gets the texts of pthreadpool, FXdiv, FP16 and others, which its own notices leave out.

### Changed (2026-12-25, packaging takes more from the hub)

- `package-linux.sh` no longer lists glibc's libraries and no longer rewrites the GPU launcher. The hub's
  `elf-closure.sh --glibc-system` and `bundle-loader.sh --external-library-path --default-env` do both. A GPU package still
  asks for its own card, unless `KATAGLYPHIS_ORT_DEVICE` is set.
- The Windows build and the arm64 test stage take their plugins through the hub's `Copy-GStreamerPlugin`. A plugin built for
  another machine now stops the build, as a missing one does. `Build.GStreamerPluginDir` is gone; `GSTREAMER_PLUGIN_DIR` still
  works.
- `Get-ModelLockFile.ps1` and `Get-Models.ps1` read a lock through the hub's `Get-DataLockFile`. It refuses the rows that the
  fetcher refuses.

### Changed (2026-12-25, the web demo is checked every night)

- The nightly run draws the web demo in Chrome and weighs its module. Until now only a request or a release did.

### Changed (2026-12-25, the benchmark's load comes from the hub)

- `quality-report.sh --perf-host` takes the prompt, the reply's length, the follow-up questions and the run counts from
  ANTfrastructure's `perf-host.json`, as the other repositories do. The values are the same, so the baselines stay.

### Tests (2026-12-25, what nothing noticed)

- The weekly mutation run listed 84 changes to ObservANT and the session slot that no test noticed. 20 have a test now,
  and `docs/testing.md` names the reason for each of the other 64.
- The one that mattered: the privacy filter could have used blocks a quarter as wide, and shown the room, unseen. The
  filter was right, but nothing held its block size.
- The `capture` group also runs the recorded scenarios.
- A packaged ObservANT whose first answer panics replies 502, answers the next question and keeps streaming at 30
  pictures per second, in the same process. Tried by hand with a build that panics once.

### Added (2026-12-25, the AI cores of a SpacemiT K3)

- `KATAGLYPHIS_ORT_DEVICE=spacemit` runs a model on a K3's AI cores through SpacemiT's plugin, on riscv64 Linux.
  ObservANT's `device` takes the name too. `auto` never picks it. `GET /devices` lists it as an `npu`.
- Not run on a K3 yet: the image with the plugin is not published.

### Changed (2026-12-25, the web demo's site has one build)

- **`scripts/linux/webgpu-demo-site.sh` builds the whole site of the web demo**: the locked module, the notices of its
  fonts and crates, the Colosseum and the sky with their licence texts, and the page last. BeschleunigerBallett's docs
  build made that site a second time, without `--locked`. With its next pin it publishes this one.
- The module is published after `wasm-opt -Oz`, so a visitor downloads less. Its 12 MiB limit came here from
  BeschleunigerBallett and weighs the published file.
- The browser check opens that same site. A missing sky fails it now, online and offline. It was let pass before.
- `resources/scenes/scenes.lock` names the sky too, and `fetch-models.sh --scenes` fetches it with the two Colosseums
  (0.6 MB more).

### Changed (2026-12-25, one settings clamp and one cancelled result)

- `render_core`'s settings share one clamp (`clamp.rs`), and `GenerationResult::cancelled()` is the result of a run that
  was cancelled before its first word. Each had copies. No setting and no answer changes.

### Changed (2026-12-25, one ring for the renderer's readbacks)

- **A GPU buffer that cannot be read back no longer stops the renderer.** Both occlusion cullings and the GPU timings
  panicked there. They now keep their last value, as the exposure and the draw counts already did.
- `render/readback_ring.rs` holds the states of a mapped buffer once, for all five passes. The two cullings and the
  timings each had a copy.

### Changed (2026-12-25, a package names its own device)

- **`KATAGLYPHIS_PACKAGE_ORT_DEVICE` at build time names the device of a package with one provider, such as `cuda`.** It
  replaces the default of `KATAGLYPHIS_ORT_DEVICE`, which then takes only this device, a card of it, `cpu` and `auto`.
- `check_ort_device()` is new for apps: it says at the start why a package refuses the value, and loads no library.
- A bundled model is also found in `data/resources/models` beside the exe, where a Flutter bundle on Linux keeps it.
- OmniAccelerANT had the device rule in C++, once for Linux and once for Windows. Without the build-time value the device
  rules stay as they were.

### Changed (2026-12-25, dependency updates)

- `jiff` 1.1, `minijinja` and `minijinja-contrib` 3.1, `windows` and `windows-sys` 0.101, `wasm-bindgen` 0.2.131.
  `jiff` renamed `Zoned` to `ZonedDateTime`, and minijinja dropped its `deserialization` feature.
- The three wasm modules still match native on ModelANT's contracts, and clippy passes for Windows.
- Left out: `naga` 31, until `wgpu` uses it, `llguidance` 1.11, until GenAI does, and `chrono`, which nothing builds. Renovate now proposes `naga` with `wgpu`, and
  the two minijinja crates together.

### Changed (2026-12-25, oneDNN is required on x86_64)

- `cpu_accelerators.rs` and `check-backend-parity.sh` fail when `dnnl` is unavailable on Linux x86_64. The image ships
  `libdnnl.so.3` since 2026-12-23, and a lost library used to pass.
- Measured on a Ryzen 9 5950X, one picture: CPU 30 ms, XNNPACK 76 ms, oneDNN 788 ms. `cpu` stays the default.

### Fixed (2026-12-25, text runs on CUDA again)

- **Text generation on `cuda` works again.** GenAI asked the CUDA module for `GetProvider`, which the plugin lacks. The host now
  registers the plugin first, on Linux and Windows, in the app, in ObservANT and in the Python bridge.
- Checked on an RTX 2080: OmniAccelerANT's NVIDIA package decodes the test model on the card once it carries
  `libonnxruntime-genai-cuda.so`. Windows is not checked yet.

### Fixed (2026-12-25, CUDA runs again)

- **`cuda` works with the images of November 2026 and later.** Their CUDA provider is a plugin without the old
  `GetProvider` entry, so every NVIDIA package failed on every card. `ort_plugin.rs` registers it by path, as AMD's.
- `cuda:N` takes the card CUDA counts as N; the plugin lists the cards in the system's order.
- Checked on an RTX 2080 with the CUDA libraries of `:latest-nvidia`: every operator ran on the card, with the CPU's boxes.
- `check-missing-gpu-runtime.sh` demands that the package's own module was refused. Before, a machine without CUDA
  hid the fault, because both ways fail there for the same missing library.

### Fixed (2026-12-24, the forward shader compiles for Direct3D 12 again)

- The clouds' loss of ambient light wrote a direction by a component picked at run time. Direct3D's FXC refuses that in a
  loop, so on Windows no scene drew with Direct3D 12. The direction is picked whole now, with the same values.
- `shader_export.rs` refuses such a write in every shader, on any system.

### Added (2026-12-24, HDR output)

- **The studio shows highlights brighter than white on an HDR display.** POST has a new "HDR" switch, off by default, with
  "Paper white" and "Peak" in nits. It is greyed where the surface offers no HDR. Up to half of white the picture is the SDR
  one, whatever the tonemapper or colour table; above that it runs up to the display's peak.
- Natively the surface is linear scRGB, in a browser extended sRGB. Screenshots stay SDR. Nobody has seen it on an HDR
  display yet: the tests check the numbers in a sixteen-bit target.
- `hdr_display.slang`, `hdr_present.slang` and the bridge's `hdr_display` are there for the C++ engine too.

### Added (2026-12-24, path-tracing denoiser)

- **"Denoise" in the PATH TRACING section filters a young path-traced picture along its surfaces** (SVGF), and a moving
  camera keeps the light it has already found. A grown mean passes nearly unchanged. Off by default; `--denoise` for
  `headless_render`.
- `common/denoise.slang` holds the filter for both renderers, `kataglyphis_render_core::denoise` which view's light goes on.
  `ShaderSources` gains `denoise_passes` (16 files).

### Added (2026-12-24, temporal upscaling)

- **A render scale below 1 with temporal anti-aliasing now fills the output's own pixels over the frames.** Before, the
  mean was as small as the scene and the tonemap stretched it. Auto scale profits as well, and changing the scale keeps
  the mean.
- `temporal_resolve` takes the scene's size beside the picture's. `mip_bias` keeps the textures as fine as the output
  shows them. `TemporalCamera` in the bridge grew by the picture's size.

### Added (2026-12-24, colour tables)

- **A `.cube` file grades the picture.** `KATAGLYPHIS_COLOR_LUT` names it for the viewer, `--lut` for `headless_render`.
  The POST panel's new "Grade" slider mixes it in. It works on the tonemapped, display-encoded picture, before the dither.
- `common/color_lut.slang` blends a colour's nearest four neighbours in the table, on both renderers. The file reader is
  `kataglyphis_assets::color_lut`, bridged to C++ as `color_lut::load_color_table`. It takes 3D tables over 0 to 1.
- Moving the Sky tab's "Distance" no longer leaves the old picture fading out under temporal anti-aliasing.

### Added (2026-12-24, the air before a distant scene)

- **What stands far away fades into the computed sky**, in every render mode. The Sky tab's new "Distance" says how many
  kilometres of air the scene's size stands for. 0, the default, leaves every picture as it was. The far ground pales,
  turns blue, glows towards the Sun and reddens as the Sun sinks.
- `Atmosphere::far_air` gives the air at the sky's own eye. `fog.slang`'s `seen_at` draws it, before the height fog.
- `FogParams` grew by four rows. The bridge's `SkyBaker::far_air` and `AtmosphereSettings::distance` carry it to C++.
- `headless_render` takes `--distance KM`.

### Changed (2026-12-24, ModelANT and clipboard-win)

- The ModelANT pin moves to 90f3e50 and `clipboard-win` to 5.5.1, with the same licence text. `chrono` stays at 0.4.45 and
  `llguidance` at 1.10.1: the first is under RUSTSEC-2026-0543, the second must match the image's GenAI.

### Changed (2026-12-25, the MSI comes from the family's one WiX source)

- `wix/` is gone. `Build-Windows.ps1` hands ANTfrastructure's WiX source OxidANT's names, icon and shortcut, and a new MSI
  still replaces an installed one. `Msi.UpgradeCode` in `Build-Windows.config.psd1` is the code the setup reads too.
- Both Windows lanes install the MSI of the latest release first, and the new one must replace it.

### Changed (2026-12-25, the patched crates' folders carry no version)

- **Breaking for OrchestrANT:** `third_party/tract-linalg-0.23.11` is `third_party/tract-linalg` now. OrchestrANT's
  `native/Cargo.toml` names the folder, so every tract update broke its build. It changes the path once more, with its
  next OxidANT pin.
- `third_party/burn-dispatch` and `third_party/instant` follow. `PATCHED.md` holds the version, and
  `check-cargo-patches-used.py` fails a folder that is not named for its crate.

### Fixed (2026-12-25, a push to develop lets the running pins check finish)

- `submodule-pins.yml` cancelled its running check on `develop` at the next push, so a commit could stay without a
  verdict. It has the family's concurrency block now, as every other gate here.

### Fixed (2026-12-25, the MSI replaces a build of its own version)

- A second build of one version would install beside the first, with two entries in Add/Remove Programs. The MSI removes
  the first one now, as OmniAccelerANT's installers do.

### Fixed (2026-12-25, `renovate.json` names who opens the pull requests)

- Its note said that the Renovate App is not installed here. The App opens the pull requests, and the local CLI reads
  the same file. No setting changed.

### Fixed (2026-12-25, an endpoint's thinking in the browser's agent)

- **The browser's agent no longer shows an endpoint's `<think>` block as the answer**, nor sends it back with the next
  turn. An endpoint's words go through `ReplyStream` now, as a local model's do.
- **An agent run whose last reply has no words fails as `no_answer`** and says why, in the app and in the browser, as the
  chat does. It ended as `done` with nothing to read. ObservANT's `/ask` is as before.
- `agentRun(...).done` gives the last reply with its token counts, finish reason and times, so a chat page can run the
  loop without tools. `chatGenerate` now returns the reasoning too (`thinking`), which it left out.
- The browser's loop sent `"tool_calls": null` with every message that calls nothing, which a strict server refuses. It
  leaves the key out now, as the native client does.
- A stream line over 1 MiB ends a run in the browser as `stream_line_too_long`, as natively, no longer as
  `generation_failed`.
- A chat that offers no tools fails as `no_answer` when the model only calls one, in the app and in the browser. The app
  showed an empty answer.
- An empty answer names the server's own finish reason, such as `content_filter`, instead of `stop`.

### Changed (2026-12-25, one ESP32 event for the app, Python and the browser)

- `kataglyphis_esp32::Event` holds a board message's fields side by side. The app's `Esp32Event` and `py_bridge`'s event
  are made from it, and neither interface changes. `kataglyphis_esp32::rules` holds the link's numbers.
- The browser's module gives the same event: `nextFrame()` adds `event` to a frame, `disconnected(reason)` makes the last
  one, and `linkRules()` gives the baud rate, the hello interval, the silence that ends a link and Espressif's USB vendor.
  A page needs no copy of them. `esp32-protocol-web.mjs` compares all of it with native.

### Changed (2026-12-25, one shared half for both bridges' diagnostics)

- `bridge_support`'s `bridge_log_records!` maps the log records onto a bridge's own C++ type and brings the tests. Both
  `diagnostics.rs` files had a copy. The generated C++ is the same, byte for byte.

### Changed (2026-12-25, one cache action for the Linux container jobs)

- `.github/actions/cargo-cache` restores, trims and saves the cargo home and sccache for five jobs, which repeated its
  steps. It passes `CARGO_HOME` to the container itself. The cache keys are the same, so no cache starts empty.

### Changed (2026-12-25, more from the hub)

- `quality-report.toml`'s `[lint-gates]` table holds the lint gates' flags. The hooks, `lint-gates.yml` and
  `run-lint-gates.sh` read them there, so they no longer have to match by hand. The refactor preview reads them too, so it
  now checks AGENTS.md and the SHA pins as well.
- The Pester job on Linux is the hub's. `windows-gpu-candidates.yml` installs the Python that the hub pins, and the GPU
  lanes take the images' package name from `ci-image-ref.sh --repository`.
- The documents no longer say that AccelerANTgine builds this repository already. Its text pilot will.
- `.github/FUNDING.yml` is gone. GitHub shows the one in the account's public `.github` repository.

### Changed (2026-12-25, the GPU packaging follows the hub)

- Six steps of `linux-nvidia-gpu.yml` and `linux-x64-amd-gpu.yml` called ANTfrastructure's GPU actions at a commit of
  31 October and missed every later fix. They now call them at `develop`, as all other steps do.

### Added (2026-12-24, choose what the model runs on)

- **Each graphics card is a device of its own.** `inference_devices()` lists the plain name for the default card and
  `cuda:1` or `directml:0` for another one, and every place that takes a device name takes these.
- **A device says what it is**: `InferenceDevice` has a `kind` (`cpu` or `gpu`; `npu` waits for a provider that runs on
  one) and the card's name in `adapter`. The Dart bindings need regenerating.
- **ObservANT runs on the device you choose**: `device` in its config, `--device`, or the settings page, where it switches
  while the camera streams. A device that does not load leaves the old one at work, with the reason in `device_error`.
- ObservANT's `GET /devices` lists the choices. `GET /settings` adds `device`, `device_switching` and `device_error`.

### Changed (2026-12-24, ObservANT takes the GPU on Windows)

- A picture's `auto` in the app is the stream's too (`detect_rgba_on`): DirectML before the CPU on Windows, where an
  empty name took the CPU.
- **ObservANT's `auto` is the app's rule now**: without `KATAGLYPHIS_ORT_DEVICE`, Windows takes DirectML before the CPU.
  It took the CPU until now; `device = "cpu"` keeps that. `KATAGLYPHIS_ONNX_BACKEND=tract` still means tract for `auto`,
  in ObservANT and in the app's stream on Windows.

### Changed (2026-12-24, one look with the family)

- **The editor, the WebGPU demo's page and the camera overlay wear the kataglyphis-theme**: the brand's dark greens and
  square corners, as on the slides, the websites and in the apps. Only status dots, drawn icons and the colour picker's
  handle stay round.
- `ui/palette.rs` names the brand's roles and mixes the steps between them, the same bytes as in BeschleunigerBallett. A
  test holds the roles to `web/brand.css`, so a new brand colour fails until the editor follows.
- Menus, tooltips, the About window and the scroll bars take the C++ editor's colours too, and a menu ticks its current
  option instead of drawing a radio button. Disabled text is brighter.
- The camera overlay stays dark when the system is in light mode.
- ANTfrastructure pin f8fa9019, for the brand's square buttons.

### Changed (2026-12-24, crate updates)

- `sysinfo` 0.40, `sha2` 0.11, `tokenizers` 0.23 for the browser's text, and the lock's compatible updates. Where
  sysinfo cannot read the system, the overlay shows no CPU and memory use, the resource monitor stops with a warning,
  and `inference = "auto"` tries the model. `llguidance` and `toktrie` stay at 1.10.1, which GenAI's build uses.

### Fixed (2026-12-24, ObservANT's start on a Windows PC with an NVIDIA card)

- ObservANT could crash in its first seconds, in NVIDIA's video encoder. It now prefers another H.264 encoder and keeps
  NVIDIA's as the last resort (`docs/observant.md` § *Windows encoders*).

### Fixed (2026-12-24, ObservANT keeps its visits on Windows)

- The Windows service cut its state folder at the drive's colon and wrote visits, zones and pictures to a folder `C`
  under the directory it was started in, or lost them where that is not writable. It uses the whole path now. Nothing
  is moved: the files in such a `C` folder can be copied to `%LOCALAPPDATA%\omni-observant` by hand.

### Changed (2026-12-24, ObservANT asks one camera provider after the other)

- The probe stops at the first provider that lists the camera to use. On Windows, kernel streaming no longer opens a
  webcam that Media Foundation already listed. The camera chosen is the same on every platform.

### Added (2026-12-24, ObservANT's exe names itself on Windows)

- `kataglyphis_observant.exe` carries an icon and a version: product ObservANT, company Kataglyphis, version
  `OBSERVANT_VERSION`. `OBSERVANT_ICON` names a packager's own ICO.

### Changed (2026-12-24, a camera frame's detection takes a device)

- **Breaking for the bridge:** `detect_frame` takes `device` first, as `detect_rgba_on` does, and a named device loads on
  Android too (`cpu`, `xnnpack`). OmniAccelerANT regenerates its bindings and passes the device.
- The accelerator tests run on Windows x86_64 too, where no test had opened an XNNPACK session. The docs no longer say
  that the image lacks oneDNN.

### Added (2026-12-24, sky visibility)

- **Courtyards, arcades and rooms no longer glow in the raster modes.** The sky and the sunlit ground lit every surface
  as if nothing stood around it. A grid over the scene now says how much of the sky, of the ground and of lit surfaces
  each place sees, and the ambient light is scaled by it. The Sky panel's "Occluded" turns it off, `--open-sky` does in
  `headless_render`.
- The bake is Rust on the CPU, `kataglyphis_assets::sky_visibility`: rays against a hierarchy over the scene's still
  triangles. It runs on a thread beside the frames, in the browser a little each frame. The scene is drawn as before
  until it ends. A surface sends back as much light as its colour leaves, over up to three bounces; a block-compressed
  texture counts as 0.4. Every place of a shared mesh hides the sky; a scene of more than eight million triangles bakes
  nothing. `common/sky_visibility.slang` reads the grid. The tracer's BVH builder moved to `kataglyphis_assets::bvh`.

### Added (2026-12-24, specular anti-aliasing)

- **Highlights no longer sparkle on small or distant round and bumpy surfaces** in the raster paths. The roughness rises
  with the normals a pixel spans, by the shared `specular_aa.slang`. Flat surfaces look as before.

### Changed (2026-12-24, ObservANT's agent looks everything up)

- **The model gets no summary of the last days any more**, only the camera's name, its classes and the dates of today
  and yesterday. It took the seven days for the whole log and answered "no data" for the others without a look. `facts`
  in `/ask`'s reply is that one line now.
- With Qwen3 4B on the K3 the agent answers 26 of 26 questions, 19 before. LFM2.5 8B-A1B gets worse with it.
- `day_summary` tells the model `first_visit_began` and `last_visit_began`, because it read `last` as the first. An empty
  day or list names the latest visit before it. `GET /summary` is unchanged.
- `visits` lists at most 50 visits, not 200. Its count covers all of them, and the K3 read 178 entries for three minutes.

### Fixed (2026-12-24, ObservANT without a camera)

- **The model rests while no camera is found.** The moving test pattern passed the motion gate, so a board without its
  webcam spent two cores on it all night. A visit that was open when the camera went away still ends.

### Added (2026-12-24, contact shadows)

- **Contact shadows**, off by default: SHADOWS has "Contact", how far off a caster may stand. A short walk over the depth
  towards the sun darkens what the shadow maps' texels are too coarse for, in both raster paths. It runs in the SSAO pass
  and shares its blur. `ShadowSettings::contact` reaches the C++ engine over the bridge.

### Added (2026-12-24, glTF's index of refraction and specular factors)

- **`KHR_materials_ior` and `KHR_materials_specular` shade** in every mode of the WebGPU renderer. A dielectric used to
  reflect 4 % whatever its file said. `scene::dielectric_reflectance` folds both into four numbers a material.
- `brdf.slang` takes that reflectance (rgb head on, a at grazing angles) where it took f0. `surface_reflectance` replaces
  `surface_f0`. The G-buffer has a fourth target for it, `Rgba8Unorm`: 32 bytes a sample, WebGPU's limit.
- The extension's two textures are not read; the loader warns about them.
- `FlatMaterial` and the bridge's `GltfMaterial` carry `dielectric` for the C++ engine.

### Fixed (2026-12-24, joints that mirror)

- **A joint that a clip mirrors no longer turns its part of the skin inside out**, in every render mode. While only some
  of a skin's joints mirror, both sides of its triangles are drawn and the normals say which one shows.

### Added (2026-12-24, depth of field in the path tracer)

- **The path tracer has a lens.** PATH TRACING's "Lens radius" and "Focus distance" blur what lies off the focus. 0, the
  default, is the pinhole of before, sample for sample (`common/thin_lens.slang`, `TraceSettings::lens_radius`).

### Added (2026-12-24, the adapted exposure)

- **The editor shows the EV that auto exposure settled on**, in the POST panel's Adapted row, as the C++ editor does. The
  value comes back a few frames late and never stalls a frame (`ForwardRenderer::adapted_ev`).

### Fixed (2026-12-24, the graphics card's memory on Windows)

- Without an NVIDIA card the app asked WMI for a class that does not exist, so it never showed the card's memory. It asks
  for `…_GPUAdapterMemory` and takes the adapter that holds the most. A failed query warns once.

### Changed (2026-12-24, the camera's agent reads its rules once and learns what a list leaves out)

- `POST /ask` tells the model the current minute with the question, no longer in the system message. So a model server
  reuses the rules, the facts and the tools from its prompt cache instead of reading them at every question.
- The agent's `visits` tool counts whole local days, today included, as its description says; it counted back 24 hours
  per day before. Its answer names the first day and how many visits of the log it leaves out.

### Added (2026-12-24, reference pictures from the path tracer)

- **A path-traced picture can end.** PATH TRACING has "Stop at": the mean stops at that many samples a pixel and the GPU
  rests while the picture stays. 0, the default, goes on for ever (`render_core::path_target`).
- **A firefly clamp**, off by default: a sample brighter than the limit keeps its colour and drops to it
  (`hdr_safe.slang`'s `clamp_sample`).
- **"Save as .hdr"** writes the view's radiance before exposure and tonemap, and so does `headless_render` for an output
  named `*.hdr`. `kataglyphis_assets::hdr_export` encodes it; the bridge hands both to the C++ engine (`reference.rs`).

### Fixed (2026-12-24, the Windows setup passes its licence check)

- The hub's check hands 7-Zip its members in a list file. The setup carries 863 licence texts, and their paths exceeded
  Windows' command line, so the Windows lane failed at its last step.

### Added (2026-12-24, temporal anti-aliasing follows what moves by itself)

- **A mesh that moves keeps smooth edges** under temporal anti-aliasing. Before the resolve, `motion.slang` draws how far
  each moved instance, animated node, skinned or morphed mesh went since the last resolved frame. Until now such a mesh
  relied on the clip of its history alone. A frame in which nothing moves by itself draws nothing.
- `TemporalResolve` hands the C++ engine the last frame's view and projection, and `motion.slang`'s fragment builds to
  SPIR-V for it.

### Fixed (2026-12-23, the shaders keep their line ends on Windows)

- Git checks `*.slang` and `*.wgsl` out with LF everywhere. A Windows checkout gave them CRLF, so the test that compares
  `scene_depth.slang` with the Rust depth constants failed in the Windows lane.

### Fixed (2026-12-24, every crate meets its coverage floor again)

- Five crates were under their floors and `crates/etc2_decode` had none, so the nightly coverage step had to fail. It had
  gone unseen: the step before it stopped every night. New tests cover the refusals of a browser chat request, reading
  a WAV file, a shadow map too small for its padding, a projection that overflows, and the C++ bridge's photo sky.
- `kataglyphis_probes::in_frame` exists once instead of once per build kind. The cascade fit loses a guard that could
  not act: at coordinates where both paddings round away, the 1 it added rounds away too.

### Fixed (2026-12-23, the dead Slang import check reads generic declarations)

- `check-slang-imports.py` took the type parameter of `cascaded_visibility<M : ICascadeMap>` for its name, so an import
  used only through a generic function or struct counted as dead.

### Added (2026-12-23, the shaders' Direct3D and Metal translation is tested)

- `shader_export.rs` puts every entry point through naga's HLSL and MSL writers. No lane draws with Metal, and the Windows
  lanes run on request only.

### Added (2026-12-23, light off the ground under a photo sky)

- **A photo sky stands over a sunlit ground**, as the computed one does: albedo 0.3 under the scene's Sun, scaled by
  Ambient with the rest of the sky (`render_core::photo_sun::ground_light`, `ambient.slang`'s `share_below_horizon`).
  Undersides were nearly black, since a photo's own ground is dark. Every mode takes it.
- `skybox::photo_sky_ground` hands it to the C++ engine.

### Fixed (2026-12-23, the riscv64 lane has time to finish)

- The riscv64 lane gets 120 minutes instead of 60, and its weekly GPU run 180 instead of 120. Both had outgrown their
  limit, so every run since the beginning of December was cancelled before its end.

### Fixed (2026-12-23, the process's CPU share under QEMU)

- The page's process CPU share comes from the kernel's process clock instead of `/proc/self/stat`. QEMU's user mode
  shows 0 there, so two tests failed in the riscv64 lane. The clock also counts finer than the file's 10 ms steps.

### Changed (2026-12-23, one place for the crates' license texts)

- OmniAccelerANT's licence list reads `packaging/cargo-license-policy.json` now, instead of a second copy of it. The
  policy gains the five crates that only stood there, and `zune-inflate`'s own texts with their copyright line.
- Its test covers the app, ObservANT and the browser modules too, so a new crate without a text fails here and not in
  OmniAccelerANT's next update.

### Changed (2026-12-23, one run for all script suites)

- The lint workflow and the push hook run the script suites through ANTfrastructure's shared runner, side by side. A
  new suite needs no entry anywhere. Two jobs of our own are gone. Between them they ran three of the six Python suites.

### Changed (2026-12-23, the container-guard test is one assertion)

- The test that the build, package and lint entry points refuse a host run uses ANTfrastructure's
  `t_assert_container_only`. The guard itself is tested there.

### Changed (2026-12-22, every package reads back every text)

- The Windows bundle, MSIX, MSI and setup are compared with every text below their `licenses` folder, through
  ANTfrastructure's `Assert-PackageLicenses`. Before, the MSI and the MSIX were searched for the crate manifest only,
  not for the texts of the crates. The GPU archive gets the same check; there only ONNX Runtime's texts were compared.
- `package-linux.sh` packs and checks each format in one `pack_format`, through ANTfrastructure's
  `verify-package-licenses.sh`. The AppImage is now searched for every crate, ONNX Runtime and plugin text. Before, the
  crate manifest and the plugin's provenance stood in for the rest, because each text unpacked the image again.
- `test-package-license-wiring.sh` packs a stand-in bundle and drops each text once. Before, it searched the script's source.

### Changed (2026-12-22, the Windows detector parity check is the hub's)

- `check_gpu_detector_parity.py` names the CLI and its command line. ANTfrastructure's `check_detector_parity.py`
  checks the ZIP's model files, photo, runtime and adapter and makes the runs. A run that hangs now fails after three
  minutes; before, it had no limit.

### Changed (2026-12-22, CI installs the MSI too)

- Both Windows lanes install the MSI and the setup on a runner without the image, start the CLI's `onnx-runtime` and
  `media-check` from each and uninstall them. No lane installed an MSI before.
- The MSI now lands in `dist\windows-<x64|arm64>\packages`, beside the setup. The `msi` folder is gone.
- `Test-NsisSetup.ps1` installs through ANTfrastructure's shared check and keeps its own: the signature, the upgrade,
  the shortcut and the uninstall key. Its `-InstallDir` is gone.

### Changed (2026-12-22, the GPU package checks run on the hub's functions)

- ANTfrastructure's `verify-gpu-packages.sh` checks the finished Linux packages. Our script of that name only says
  where the files lie. The AppImage now gets the same proof as the tarball and the DEB; links and dangling ONNX
  Runtime entries in it were not refused before.
- `profile-gpu-packages.sh`, `profile-gpu-bundle.sh` and `check-gpu-detector-parity.sh` open the packages with the
  hub's functions.
- A packaged launcher sees no inherited `KATAGLYPHIS_*`, `ORT_*`, `MIGRAPHX_*` or `GST_*` setting at all. Before, lists
  named the ones to clear.
- The Windows GPU scripts prove the ONNX Runtime of the image and of the package with the hub's
  `Assert-ChainOrtGpuRuntime`. Their own wheel matches and two scratch folders are gone.
- The finished Windows archive is compared with its bundle through the hub's `Assert-PackagePayload`.
- Fixed: the next Windows GPU package would have been refused. Since 2026-12-02 the hub adds the chain's DNNL provider
  to every x64 bundle, and `Test-GpuCandidateArchive.ps1` did not know the file. It now expects it, with `dnnl.dll` and
  oneDNN's two texts. The tests run the hub's real staging, so the next such change fails a pull request.
- Fixed: the AMD and NVIDIA candidate workflows stopped in their first job since 2026-12-07. Two of their tests still
  looked for the old form of two workflow lines. `lint-gates.yml` now runs both tests on every pull request.

### Changed (2026-12-22, the container scripts, the text medians and Pester come from the hub)

- `scripts/linux/lib/container-guard.sh` now sources ANTfrastructure's `linux/scripts/lib/container-guard.sh`, so
  `require_container_run` is the hub's and this repo's copy is gone. The hub pin moves from `4b72485` to `041bc05`.
- `scripts/linux/run-in-container.sh` is the hub's `run-in-container-sh` template, declared in the manifest. Only its
  `RUN_IN_CONTAINER_ARGS` line, the three `ox-*` volumes and `CARGO_HOME`, is this repository's.
- `perf-host.sh text` takes its medians from the hub's `perf_text_median`.
- The hub's `stage_plugin_ep_notices` and `verify_plugin_ep_notices` stage and check the AMD plugin's licence texts. In
  an AMD package the texts sit in `licenses/onnxruntime-ep-amdgpu/licenses/`, beside `provenance.txt`.
- `lint-gates.yml`, `linux-x64.yml` and `windows-gpu-candidates.yml` run Pester at the hub's `PESTER_VERSION`. They
  had copied 6.2.0, and the hub has been at 6.3.0 since 2026-12-07.
- The fake hub in `test-ci-container-steps.sh` carries the guard and the `log-bootstrap.sh` it sources.

### Fixed (2026-12-23, the shaders compile with slangc 2026.23.1)

- The CI image's new slangc refuses to sample a plain texture with a comparison, so `forward.slang` no longer compiled.
  Every depth texture is now declared as one. The manifest's text patches that did this after the fact are gone.
- All WGSL is regenerated: the new compiler words the same shaders differently, and the shader check compares text.

### Fixed (2026-12-22, a wall beside a tall cloud loses its sky)

- `cloud_ambient_transmittance` sums the cloud box's faces a point sees, instead of taking the box as a level sheet
  overhead. A wall facing a tall box at its own height kept up to 0.42 too much of the sky in the raster and ray-traced
  modes; against 1,500 random rays the largest error is now 0.05 outside the box and 0.08 inside it. Below a cloud layer
  it still takes nine rays.

### Changed (2026-12-22, the Linux Pester run needs no image)

- Nightly's Pester run on Linux checks out the repository on the bare runner instead of pulling the 39 GB family image
  first. It runs the same suites, at the Pester version the hub pins.

### Fixed (2026-12-22, the Linux lane tests again)

- The Linux lane runs the unit, integration and doc tests before the browser's wasm checks. The tokenizer check fails
  on the published image, which had kept every run since 2026-12-07 from reaching the tests.

### Changed (2026-12-22, the browser demo gets a page of its own)

- **One bar over the editor**: the scenes by name, "Open your own model" (a file chooser, so a phone can open one too),
  the controls, full screen and the way back to the docs. The editor's own picker is unchanged, and both stay in step.
- **A start screen that counts**: a sky compass whose sun climbs with the bytes of the download, then of the scene. A
  browser without WebGPU, a failed start and a lost graphics card each get one sentence and the next step.
- **`?scene=Colosseum` opens on that scene**, and the address follows the picker, so a view can be linked. The bare address
  still opens the small start scene and offers the Colosseum.
- **The page wears the editor's colours and font.** `brand.css` and `sky-compass.js` are ANTfrastructure's shared web
  parts; a test holds the page and its manifest to `palette.rs`, and `editor_font()` hands the page the wasm's own Roboto.
- `DemoReport` gains `progress`; the page's hook `webgpuDemoScene` replaces `webgpuDemoDropped` and names the model on
  screen after every load. `webgpu-demo-stage.sh` stamps the wasm's size, since the server sends no length for it.
- The browser check also opens a model through the file chooser and holds the picker to the model on screen.

### Fixed (2026-12-22, the app's web build and the API docs' logo)

- `use_app_model` called code that wasm32 leaves out, so the app's web build failed. In the browser, which has no native
  detector, it now returns that as its error. The lint lane's `fmt-clippy` builds the bridge crate for wasm32, so the
  next such call fails there.
- The browser check's phone gestures wait for drawn frames instead of 200 ms, which a loaded machine missed.
- The API reference's logo pointed to an address that answers 404.
- The API reference wears the family theme's `rustdoc.css`, light and dark. `resources/web/rustdoc-mapping.css` is gone.

### Added (2026-12-22, glTF animation for the C++ engine too)

- **One animator for both renderers.** `kataglyphis_assets::animator` samples a file's clips into node matrices, morph
  weights and lights; it was part of `ForwardRenderer`. `rig` turns a pose into what the C++ engine needs: three matrix
  rows per joint, the non-zero morph weights, and each moved mesh's box and winding. The bounds helpers moved to
  `kataglyphis_assets::bounds`, whose `PoseBounds` replaces `primitive_local_aabb` and `widen_bounds_for_skin`. A skin's
  box is now tight per joint.
- `load_gltf_flat` returns a file's clips, the unposed vertices and morph deltas of the meshes they move and a
  `SceneAnimator`; `cxx_bridge::animation` is the clock (`render_core::playback`).
- **The editor plays clips.** The Model tab's ANIMATION section lists them with their lengths, starts the one pressed,
  holds the pose and sets the time and the speed.
- `shaders/common/vertex_pose.slang` poses a vertex for both renderers, with a vector kernel on both targets.

### Changed (2026-12-22, animation)

- An animation channel whose target or key format does not fit is dropped with a warning, and the model still loads.
- A clip shows its last key before it starts over.

### Changed (2026-12-22, ground-truth ambient occlusion)

- **SSAO is ground-truth AO in both renderers.** `gtao.slang` walks one slice a pixel, turned over a 4x4 tile, and
  adds up the light each newly raised horizon hides, instead of counting which of 12 hemisphere taps lie behind the
  depth. A sample counts by its height over the surface, so a flat surface stays at 1 at every angle and the bias is
  gone. An occluder fades with its distance by the light it hides, as a ray that meets it would. Where a sample leaps
  over what hides the light, as over a floor seen from walking height, the next ones search the gap.
- The floor stays dark deep under a car. Three samples in a row before a point are a body that goes on behind the front
  the image shows, and its light counts by how low it hangs. One or two may be a wire.
- **Occlusion no longer crosses a silhouette.** Both half-size targets are `Rg16Float` and hold the surface's nearness
  beside the occlusion. The blur (5x5) and the lit passes' upsample weigh each texel by whether it lies on the pixel's
  own surface, where a 3x3 box and a bilinear sampler drew a corner's darkness over the edge in front of it. SSAO's pair
  takes 2 bytes per frame pixel instead of 0.5. A wire too thin to show its plane, or to meet a half-size texel, keeps
  its light instead of taking the wall's.
- `ForwardRenderer::ssao_radius` and the Renderer tab's "SSAO radius" (0.1 to 5 scene units, 0.6 as before).
- `ambient_occlusion.rs` holds the occlusion to rays cast from each point, on both raster paths, with a shifted lens and
  down to three degrees over the floor; the `gtao` vector kernel checks each function on both targets. `noise.slang` gains `bayer_rank`,
  the dither's 8x8 tile, which also turns the slices.

### Added (2026-12-22, a sun with a size)

- **Shadows soften with the distance to what casts them**, in both renderers and every mode. `SunSettings::angular_size`
  is the sun's diameter in degrees: 0.53 by default, the real one, up to 10; 0 gives the hard sun as before. The Sun tab's
  Size row sets it, and `cxx_bridge::frame_math::sun_tan_radius` hands it to the C++ engine.
- `soft_shadow.slang` searches the cascades for blockers and fills a disk as wide as their penumbra. The PCF radius is
  now the least an edge is softened. A point nothing shadows costs 24 reads, about the 25 of the default radius before.
- `ShadowSettings::soft_edges` leaves the size out of the shadow maps' filter, which then reads them (2r+1)² times a pixel
  instead of 24 to 56 times. The Low and Medium presets switch it off, so a phone's browser reads them nine times, as
  before; traced rays always go by the size.
- `sun_disk.slang`: the ray-traced mode sends 5 shadow rays at the sun instead of 1, and 11 more where they disagree. The
  path tracer aims each shadow ray at a random point of the disk, so its highlights take the sun's size too.
- `sun_size.rs` compares each mode's penumbra with the closed form for a straight edge; both modules have vector kernels.

### Added (2026-12-22, a sky computed from the air)

- **A third sky beside the photo and the gradient: a clear day's, after Hillaire (2020).** The Sky tab's Sky row picks it
  and Haze sets the dust and water in the air (0 to 10 times a clear day's). It follows the Sun: blue at noon, red at the
  horizon, dark once it has set. The air dims and reddens the Sun's own light too. Every mode draws it, a mirror shows it
  and it lights the scene and the clouds. The photo sky stays the default.
- `kataglyphis_render_core::atmosphere` computes it on the CPU and bakes only what changed. `cxx_bridge::atmosphere` hands
  the table to the C++ engine. `sky_view.slang` reads it in the sky pass, the path tracers and `ibl.slang`, with a vector
  kernel on both targets.
- `computed_sky.rs` compares each mode's sky, mirror image, white wall and sunlight with the crate's own.
- `headless_render` takes `--atmosphere HAZE`, `--sun X,Y,Z` and `--sun-size DEG`, and draws a scene's directional light
  as the app does (`ForwardRenderer::adopt_sun`), not at its glTF intensity in lux.

### Added (2026-12-22, temporal anti-aliasing)

- **An edge shows each side's exact share of its pixels**, in both renderers. `ForwardRenderer::temporal` and the Renderer
  tab's Temporal AA average the last frames, each sampled at another place in its pixels: 64 while the picture stands
  still, 16 while something in it changes, 10 while the camera moves. Forward, deferred and ray traced; it runs in FXAA's
  place, off by default and on in the Ultra preset. The path tracer keeps its own mean.
- `kataglyphis_render_core::temporal` decides a frame's sample, the reprojection and the weight; `cxx_bridge::temporal`
  hands it to the C++ engine. `temporal.slang` resolves a pixel, with a vector kernel on both targets, and `taa.slang` is
  the pass.
- `ForwardRenderer::render_shot` draws F12's picture: a mean of 16 frames of its own, after which the screen's goes on. It
  takes no time, so the exposure no longer moves with a shot.
- The clouds march before the exposure and bloom rows on every frame, as in the C++ engine.
- `temporal.rs` holds still, panned and moved edges to their exact coverage. `headless_render` takes `--temporal N`.

### Added (2026-12-22, height fog)

- **Fog lies over the scene's bottom, and the Sun's shafts stand in it**, in both renderers and every mode. The Sky tab's
  FOG section sets `ForwardRenderer::fog`: how much it hides, how high it reaches and how much brighter it is towards the
  Sun, all measured in the scene's own size. Off by default.
- `fog.slang` has a closed form for the air along a ray, with a vector kernel on both targets, and the new `FogVolume`
  pass, with its own row in the timing panel, fills a volume with how much of it the Sun reaches past the cascades and
  the clouds. Ray-traced frames draw the cascades for it. The path tracer draws a point of the fog and asks a ray there.
- `kataglyphis_render_core::fog` packs what the passes read; `cxx_bridge::frame_math::fog_params` hands it to the C++ engine.
- `fog.rs` holds each mode to the closed form and the volume's shafts to the path tracer's. `headless_render` takes
  `--fog DENSITY`.
- The web demo's browser check draws a sixth view, with the computed sky, fog and temporal AA on, so Chrome compiles what
  no default shows.

### Fixed (2026-12-22, glTF clips)

- **A file with an animation channel that targets no node loads**, as `KHR_animation_pointer` writes them. Only that
  channel is lost, with a warning.
- A STEP channel changes at its key's own time, not a frame later. A rotation stored in bytes is brought to unit length;
  it stretched its node by up to 2.6 %.
- The traced modes draw what the file's pose hides with a zero scale once a clip opens it, and a morphed mesh follows its
  node.
- A clip that holds still, or that moves nothing drawn, uploads nothing and lets the temporal mean go on.

### Fixed (2026-12-22, F12 beside the screen)

- **A shot shows what the screen's camera cannot see.** Both shared one occlusion measurement, so with occlusion culling
  on, the shot's first frame left out what was hidden on the screen, and the screen's next one what was hidden from the
  shot. It also stays in the mode it began in, and the automatic render scale no longer counts its time.

### Fixed (2026-12-22, path-traced shots)

- **F12 saved one noisy frame of a path-traced scene and started the screen's mean over.** `ForwardRenderer::render_shot` now
  takes as many samples a pixel as the screen's mean holds, in at most 64 frames, and sets that mean aside meanwhile.
  `kataglyphis_render_core::shot` holds the size and the frame count for both renderers; `cxx_bridge::frame_math::shot`
  hands them to the C++ engine. A shot at the screen's size equals the screen byte for byte
  (`a_path_traced_shot_is_as_clean_as_the_screen_and_leaves_its_mean`).

### Changed (2026-12-22, reversed depth)

- **The camera's depth runs from 1 on the near plane to 0 on the far one**, in both renderers at once, since a float is
  finest near 0, where the projection crowds the distance. It ran from 0 to 1. `render_core::lens` swaps the planes and
  names both ends, `NEAR_DEPTH` and `FAR_DEPTH`; `scene_depth.slang` names them for the shaders, and
  `check-shared-shader-copies.py` refuses a comparison with their literals. Every pass that reads the depth follows: the
  sky, the G-buffer's lighting, the MSAA resolve, SSAO, the clouds, both occlusion cullers and the traced resolve. Shadow
  maps keep 0 at the light.
- The deferred path rebuilds a position 150 m away in an 8 km scene to a tenth of the error it had. In a scene framed
  20 m deep, shadows no longer stripe the lit faces 11 m away (`tests/deferred.rs`), and two surfaces 4 m apart at 8 km
  keep their order (`tests/depth_ties.rs`).

### Added (2026-12-22, better shared lighting for both renderers)

- **The clouds dim the sky's light too**, in every mode. `cloud_shadow.slang` gains `cloud_sky_transmittance`, a ray's
  loss read from the sun's map, and `cloud_ambient_transmittance`, the box's share of a surface's sky in closed form
  times that loss along nine rays, each weighted by the surface's cosine. `ITracedScene::bounce_sky` takes the ray's
  origin. An empty box, or one behind the surface, changes no pixel.
- **Shadow cascades fade into each other** over the last `CASCADE_FADE_PERCENT` (10) of a slice, so the coarser map's
  softer edge no longer starts at a line. `cascaded_visibility` over an `ICascadeMap` is the one lookup both renderers
  call, and `render_core::cascades` widens each later box to hold the band.
- `headless_render` takes `--mode forward|deferred|raytraced|pathtraced`, `--bounces` and `--samples`, which accumulates
  over as many frames as it takes, so a converged reference is one command.

### Added (2026-12-22, timing spans for the app's profiling page)

- **`crates/probes` times each camera frame**: capture, texture push, preprocess, model, postprocess and publish.
  It records only in a debug build or `--profile profile`; a release build compiles it to nothing.
- `--profile profile` keeps line tables instead of full debug info: enough for a profiler, and `liboxidant.so`
  is 214 MB with them.
- The bridge gains `profiling_marker`, `profiling_set_recording`, `profiling_clock_us` and `profiling_drain`
  (`src/api/profiling.rs`), which OmniAccelerANT's Profiling page calls. The marker is empty in a release build.

### Added (2026-12-22, the app's load for its profiling page)

- **`crates/telemetry` samples on a thread of its own** (`Sampling`): CPU, memory and graphics card, for `--resource-log`
  and for the app. `ThreadTimes` adds up the CPU time of this process's threads by name, on Linux, Android and Windows.
- The app's CPU share comes from the process's own times. sysinfo needs the machine's totals, which Android keeps to
  itself, and its first figure on Windows was the average since boot.
- Without an NVIDIA card, Windows adds up what all programs use of an engine instead of naming the busiest program.
- After a sleep of the machine the sampling goes on at its pace. On Windows it caught up on every missed second at once.
- **NVIDIA and AMD cards on Linux report their load**, and NVIDIA's on Windows no longer needs WMI: NVML comes with
  the driver, amdgpu keeps files. On Windows the machine's CPU share no longer needs the performance counters either,
  which are missing on some machines.
- The bridge gains `profiling_drain_load` and `profiling_threads`. A release build samples nothing for them.
- `--resource-log` writes its first line after 200 ms, with a true CPU share instead of 0 %, and says why it cannot
  open its file.

### Added (2026-12-22, what each operator of the detector costs)

- **`profiling_operators` times the operators inside the detector's model** for the app's Profiling page: ONNX Runtime
  profiles a session of its own over three warm-up runs and up to 20 counted ones, on any device a camera session
  takes. The app gets the time per run of each kind of operator and the ten slowest nodes. A release build refuses.
  ONNX Runtime's file lies in a folder of its own, which always goes; on Android it is next to the model.
- The Linux test step also tests `crates/probes` in a release build, where they must record nothing.
- `crates/probes` records only on a thread that works on a camera frame, so another page's detection no longer counts
  as frame 0.

### Changed (2026-12-22, Android's frames step by step)

- **`detect_frame` takes the caller's frame number**, so the Profiling page finds the preprocessing, model and
  postprocessing of the frames that Android's camera page hands in. `kataglyphis_probes::in_frame` holds the number for
  that one call, as the bridge's threads serve other pages too.

### Changed (2026-12-22, the path tracers' sampler)

- **An Owen-scrambled Sobol sequence replaces the PCG stream** in `path_estimator.slang`: `PathRng` holds a pixel's
  seed, sample index and dimension, and `rng_next_pair` draws two stratified numbers; one pair picks a bounce's lobe and
  its direction. On Dinosaurs (360x240, 6 bounces, two unrelated seeds each) the noise variance falls by 24 % at 4 samples
  per pixel, 28 % at 16 and 33 % at 64, and is the same at 1024; a frame costs the same time.
- **Punctual lights are picked by what each would add unshadowed** (resampled importance sampling over at most 16
  candidates) instead of uniformly, so a dim far light no longer takes the bright near one's samples.
- `cxx_bridge::parity` is `frame_math`: the C++ engine now calls it for its lens, viewport remap, model transform and
  the clouds' drift (`cloud_wind_offset`) instead of testing copies against it.

### Fixed (2026-12-22, the photo sky's light follows the sun)

- The photo sky turns with the sun's azimuth, but the light and reflections baked from it kept the azimuth the sun had at
  load. `sky_ambient` takes the yaw and turns its lookups, and so do the path tracer's bounce misses, so the bake keeps the
  photo's own frame and one bake serves every sun (`photo_sky.rs`). `EquirectImage::from_cubemap_turned` is gone.

### Fixed (2026-12-22, two gaps the bridge work found)

- The bridge contract's checker split declarations at the `;` inside an array type, so a bridged function with an
  `[f32; 3]` parameter was never checked.
- `CloudSettings::wind_offset` could return -0 or the full period; both are now 0, as the C++ engine had it.

### Fixed (2026-12-22, a yes to an act outlives a busy model)

- `/ask/approve` no longer drops the run when another answer, such as a summary, holds the model. The 503 stays, and
  the act waits for the next yes or no. Before, a second press got 409.

### Fixed (2026-12-21, the local Windows container build uses sccache)

- `Build-RustAll.ps1` and `Test-RustAll.ps1` never set `RUSTC_WRAPPER`, so a local build in the Windows
  container compiled everything again although the driver forwarded both cache levels. `RustCompilerCache.ps1`
  now sets it for both and waits for the S3 uploads.

### Changed (2026-12-17, tract 0.23.11)

- **The tract family moves from 0.23.8 to 0.23.11** (`tract-onnx`, exact, in `crates/inference/Cargo.toml`).
- **The clang-cl patch moves with it.** tract pins `tract-linalg` exactly, so the 0.23.8 copy fell out of the
  graph (`[[patch.unused]]`) and the registry crate came back, whose `build.rs` still hands clang-cl MASM for
  the AVX-512 VNNI kernels. `third_party/tract-linalg-0.23.11` is the published 0.23.11 crate (sha256
  `5fd17d85…6972`) with the same one-line `build.rs` change; `PATCHED.md`, the root `[patch.crates-io]`,
  `.gitattributes`, the Renovate rule and the docs name the new directory.
- `packaging/cargo-license-policy.json` moves `tract-extra` and `tract-transformers` to 0.23.11. Both ship no
  license file and name tract commit e0b59803; its `LICENSE`, `LICENSE-APACHE` and `LICENSE-MIT` are byte for
  byte the texts reviewed at 248335349c0f, so the vendored directory moves to `sonos-tract-e0b5980363b8`.

### Fixed (2026-12-22, the Linux lane needs less of the runner's disk)

- `reusable-linux.yml` builds with line tables instead of full debug info and without incremental
  caches. All tests passed, and the build after them had no space left (run 51123040261). Only the
  coverage build keeps full debug info, because tarpaulin sets it.
- The backend parity check runs the CLI that the tests built. Building it alone compiled over a
  hundred crates a second time, with other features.
- The full lane deletes the test and coverage builds before the release build instead of after it. The
  last green full run had 1 GB left there (run 47928956542).
- `ci-container-steps.sh` prints the free disk before each step.

### Changed (2026-12-17, hooks by absolute path)

- `AGENTS.md` sets `core.hooksPath` by absolute path, `"$(git rev-parse --show-toplevel)/…"`: the hub's lint gates warn that a relative one runs no hook in a linked worktree.

### Changed (2026-12-17, ureq 3.6 and aws-lc-rs as the TLS provider)

- **ureq moves from 3.5.0 to 3.6.0** (lockfile; `ureq-proto` 0.7.2, `rustls` 0.23.49). 3.6 makes aws-lc-rs the
  provider behind its `rustls` feature, and rustls 0.23.49 deprecates `crypto::ring::default_provider`, which
  failed clippy on the page's TLS. The owner chose aws-lc-rs over allowing the deprecation (2026-12-17).
- **aws-lc-rs is the one rustls provider.** `kataglyphis_text` and `kataglyphis_observant` keep ureq's `rustls`
  feature, so the endpoint, the model download and the webhook use aws-lc-rs; the page's TLS
  (`tokio-rustls` with `aws_lc_rs`, `tls::acceptor`) and `tests/web_tls.rs` use it too. ring left the
  workspace's graph. `aws-lc-sys` 0.48.0 builds AWS-LC's C on every native target, with its pregenerated
  bindings and, on Windows x64, its prebuilt NASM objects; no target in the wasm32 graph pulls it.
- A test in each crate sends a request to an `https://` URL: without a provider ureq 3.6 panics there.
- `packaging/cargo-license-policy.json` reviews `aws-lc-rs` 1.20.0 and `aws-lc-sys` 0.48.0 over the license
  files their crates.io archives ship: AWS-LC's license map with its copyright lines and full texts, and
  fiat-crypto's MIT text.
- The archive's license map points to s2n-bignum's and Jitter Entropy's own license files, which it does not
  ship; both are compiled in. `packaging/licenses/cargo/aws-aws-lc-aadfbaa4c5d9/` holds them from aws-lc v5.16.0
  (aadfbaa4), the commit aws-lc-sys 0.48.0 vendors, and the policy's aws-lc-sys entry names them (owner decision).
- `scripts/linux/clippy-windows.sh` installs mingw for aws-lc-sys's C now, not ring's.

### Fixed (2026-12-08, the Windows lint uses the image's mingw and target: ANTfrastructure CON239)

- `scripts/linux/clippy-windows.sh` installs nothing any more. It no longer runs apt or `rustup target add`, which its
  lane container (uid 1001, no apt) could not do. `:latest` carries `gcc-mingw-w64-x86-64` and the
  `x86_64-pc-windows-gnu` target, and the script stops with a message when either is missing.
  `scripts/linux/tests/test-clippy-windows.sh` pins the three cases on stubs.
- The x64 lane runs it on every push as the *Type-check the Windows target* step (`ci-container-steps.sh clippy-windows`);
  the arm64 lane skips it.

### Changed (2026-12-17, egui 0.38)

- **The egui family moves from 0.37 to 0.38.1** (`egui`, `egui-winit`, `egui-wgpu` in `crates/gui` and
  `crates/webgpu_renderer`), in one change because the three must agree; wgpu stays at 30. 0.38 moves
  `Visuals::code_bg_color` into `Visuals::code` (`CodeVisuals::bg_color`); the renderer's theme sets it there.
  The About modal names egui 0.38 (`EGUI_VERSION`, held to the manifest by a test).
  The lock moves `vello_cpu`, `vello_common`, `glifo`, `harfrust`, `read-fonts`, `skrifa` and `fearless_simd`,
  and gains `fearless_simd_macros`.
- **The license policy follows.** The seven egui crates at 0.38.1 publish no license file; their entries in
  `packaging/cargo-license-policy.json` take the originals from egui's commit 4c9460b6, which the crates name
  and which is the 0.38.1 release on GitHub. Both texts are byte for byte the ones reviewed for 0.37.0, so
  `packaging/licenses/cargo/emilk-egui-841a328ba2dd/` moves to `emilk-egui-4c9460b644b2/`.

### Changed (2026-12-16, CI runs in three tiers)

- Tier 1: a PR or a `develop` push runs Linux x64 as one build: debug build, clippy, the wasm parity checks
  and the tests. Coverage, the release build, the packages, the clean-host check, the benchmarks and the Linux
  Pester run moved to the full lane. It measured about 42 job-minutes per PR.
- Tier 2: the new `nightly.yml` runs at 01:23 UTC when `develop` moved. It runs the full Linux x64 lane,
  `ort-license-mutations.yml`, Windows x64, the docs site and its publish, then `code-quality-report.yml`.
  A PR or a `develop` push skips both reports' job; a push to `main` runs it. `quality-report.toml` reads its lane rows from `nightly.yml`.
- `docs.yml` builds the guides without rustdoc on a PR and publishes from the nightly run and from `main`.
- `codeql.yml` replaces GitHub's default setup, about 244 job-minutes a day: Sundays and on a push to `main`.
- `release.yml` runs `web-browser.yml` as well.
- `on-request.yml` has a group per run that never cancels, so each lane's own group still decides which request wins.
- `docs.yml` has a group per ref that never cancels, so a publish never stops half-way.

### Changed (2026-12-16, CI runs a commit once and drops superseded runs)

- `code-quality-report.yml` and `ort-license-mutations.yml` run on a push only to `main` and `develop`; a PR
  branch runs through `pull_request`. Before, every PR commit ran both twice.
- `code-quality-report.yml`, `ort-license-mutations.yml`, `lint-gates.yml`, `powershell-quality.yml`,
  `python-static.yml`, `security-audit.yml` and `renovate-entrypoint.yml` group on the ref and cancel a
  superseded run, except on `develop`, as `linux-x64.yml` does.

### Added (2026-12-16, speech to text reaches the app through the bridge)

- `src/api/speech.rs`: `transcribe_wav(path, language)` runs `kataglyphis_speech`'s Whisper base on the CPU over a 16-bit
  PCM mono WAV and returns the transcript. The model loads once and stays loaded. Desktop only; elsewhere it returns an error.
- `kataglyphis_speech` is a desktop-only dependency of the root package. The test in `src/api/speech.rs` reads
  `STT_TEST_WAV` and passes with SKIP when it is not set.

### Added (2026-12-16, a CPU speech-to-text proof: Whisper base on candle)

- `crates/speech` (`kataglyphis_speech`): a 16-bit PCM mono WAV reader, a windowed-sinc resampler to 16 kHz, the Whisper log-mel front end (candle's `pcm_to_mel` with librosa's Slaney filters) and greedy decoding of Whisper base on the CPU. The `transcribe` binary prints a file's transcript.
- The model stays out of the repository: `crates/speech/README.md` downloads the three `openai/whisper-base` files to the cache and checks them.
- `scripts/linux/record-test-sentence.sh` records a test sentence with arecord. The recording test runs only when `STT_TEST_WAV` is set, and skips otherwise.

### Added (2026-12-16, ETC2 RGB8 and RGB8A1 and every ASTC footprint load as stored and decode on the CPU)

- `ktx2_loader` takes vkFormats 147 to 150 (ETC2 RGB8 and RGB8A1) and 157 to 184 (every ASTC footprint, UNORM and SRGB)
  as stored blocks. They decode to RGBA8 on the CPU on every adapter: `BlockSupport::samples` keeps them off the block
  path until a device that samples them verifies their native upload. ASTC 4x4 keeps its native path.
- `CompressedFormat` gains `Etc2Rgb8Unorm`, `Etc2Rgb8A1Unorm` and `Astc(AstcBlock)`, which replaces `Astc4x4RgbaUnorm`.
  `AstcBlock` names the 14 footprints, `block_extent` gives a format's block size, and `decode_level` and the level
  arithmetic use it. The wgpu mapping covers the new formats, so a later native upload needs no new mapping.
- `etc2_decode` decodes RGB8 (`etc2_rgb8_block`) and RGB8A1 (`etc2_rgb8a1_block`). A punch-through block has no individual
  mode, because bit 33 is its opaque bit. Unset, that bit selects the specification's Table 136 and Table 138 and makes
  index 2 transparent black (in T and H mode, paint colour 2). Planar ignores it. The tests use the specification's
  worked example and the T, H and planar vectors with bit 33 changed.
- ASTC blocks of every footprint decode through basisu's ASTC decoder, which takes the footprint as an argument.
  The `bc_decode` tests check a void-extent block in every footprint, with a partial block at the edge.

### Fixed (2026-12-16, the split-frame test traces a frame the planner still splits)

- `path_tracing_splits_a_frame_without_changing_its_mean` renders 192 pixels a side. At 64 the frame's eight
  samples fit one dispatch since the planner traces such a frame whole, so the test failed on every adapter.

### Changed (2026-12-16, the ETC2 decoder is its own crate)

- `etc2_decode` moves from `kataglyphis_assets` to `crates/etc2_decode` (`kataglyphis_etc2_decode`), which has no dependencies.
  `assets` depends on it and `bc_decode::decode_level` calls it as before. The bridge links it through `assets`: one runtime
  package more, so the consumer's runtime package budget goes from 62 to 63.
- The stored-level test moves to `bc_decode`; the mode and layout tests stay with the decoder. This reverses the
  2026-12-05 choice to keep the decoder in `assets` without a new crate, by the owner's decision.

### Fixed (2026-12-16, the MSI and the MSIX carry the VC++ runtime's notice: ANTfrastructure CON302)

- The MSI and the MSIX ship `licenses\msvc-runtime\` as the bundle and the NSIS setup do, and the build reads each
  package back for `Redist.txt` (`Assert-PackageMsvcRuntimeNotice`). Until now only the bundle and the setup carried
  the notice. `NsisSetupWiring.Tests.ps1` pins the wiring.

### Changed (2026-12-16, the path tracer traces a frame that fits the segment budget in one dispatch)

- `dispatch::plan` returns one whole-frame dispatch when every sample of every pixel fits `DISPATCH_SEGMENTS`
  (4,194,304 segments). A bigger frame still splits into tiles. The C++ engine's planner decides alike.

### Changed (2026-12-15, the docs site looks like its family)

- The README shows the newest release in its Release row, by the
  [family's versioning rule](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/versioning.md).
- The hub's markdown builder makes the docs site (`builder: markdown`, `api: rustdoc`). The README is the start page, its
  documentation table the cards and the sidebar. The API reference moves from `/<crate>/` to `/api/<crate>/`, a guide
  from `/oxidant/guide-<name>.html` to `/docs/<name>.html`.

### Fixed (2026-12-15, the renderer's depth tie rule)

- A depth tie between opaque draws went to the first draw: the scene pipelines tested `Less`. They now test
  `LessEqual`, so the last draw wins, as in the C++ renderer. This covers the forward pass, the SSAO depth prepass
  and the G-buffer pass. BLEND keeps `Less`. `tests/depth_ties.rs` draws two coplanar quads, red before green, on
  both raster paths.

### Changed (2026-12-15, unused dependencies)

- Dropped dependencies no code reads: `clap` from the root package `oxidant`, `tokio` from `kataglyphis_gui`, and
  `kataglyphis_core` from `kataglyphis_text` on wasm32 and macOS: it now sits with the GenAI dependencies, since
  only `genai` reads it. `env_logger` moves to `kataglyphis_webgpu_renderer`'s dev-dependencies: only its examples set
  up logging.

### Fixed (2026-12-15, the TLS tests on the Windows lane)

- The `web_tls` tests failed on the Windows lane with `openssl req failed: exit code: 1`: the image's openssl finds
  no config file, and `req` needs one. The test pair now writes its own minimal config and passes it with `-config`,
  and a failing `req` reports its stderr.

### Fixed (2026-12-15, Rust 1.100.1 in the new Windows images)

- Clippy 1.100's `needless_range_loop` failed `--workspace --all-targets -D warnings` on the renderer: the shadow
  cascades' passes and a streamed texture's resident levels now walk their slices with `iter().enumerate()`, same
  order, same bounds; so do two normal checks in `crates/assets/tests/obj_to_gltf.rs`. `kataglyphis_cli` inherits `[workspace.lints]`, which cargo 1.100 warned it did not.
- `/ask` against a silent endpoint was a 502 (`the model gave no answer before its budget ended`) when the turn's
  `max_millis` ended the stream before the endpoint's own `llm_timeout_s` timer fired, and a 504 otherwise. A run
  whose time ran out before any words is now always the 504; `Agent::ran_out_of_time` (`kataglyphis_text`) says
  whether time ended a `budget` run, judged at its end. A run the steps or tokens end without words stays a 502.

### Changed (2026-12-14, local runs in the CI container with both sccache levels)

- `scripts/linux/run-in-container.sh` runs a command in the CI image through the hub's `run-in-ci-image.sh`, with
  `target/`, the cargo home and sccache's disk level on the volumes `ox-target`, `ox-cargo-home` and `ox-sccache`.
  The runner adds the S3 level from the host's key file, `RUSTC_WRAPPER` and `KATAGLYPHIS_IN_CONTAINER=1`. It
  replaces the raw `nerdctl run` recipe in `docs/getting-started.md` and the host `cargo` block in `AGENTS.md`.
- `ci-container-steps.sh`, `package-linux.sh` and `clippy-windows.sh` refuse a host run without
  `KATAGLYPHIS_IN_CONTAINER=1` (`scripts/linux/lib/container-guard.sh`, `test-container-guard.sh`). In CI the hub's
  `run-in-linux-container` action sets it; the two GPU packaging workflows, which start their own `docker run`, set it
  on the `package-linux.sh` call.
- `AGENTS.md` links the hub's `docs/sccache-standard.md`. ANTfrastructure moves from `485ee30e8` to `0aa933283`,
  whose git hooks run the lint gates through `scripts/linux/run-in-container.sh`.
- Every backticked path in `AGENTS.md` and `docs/` resolves from the repo root, as the hub's agents-drift gate now
  checks: a crate's file names its crate (`crates/cxx_bridge/src/contract.rs`), a shader its `shaders/` directory, a
  hub file its `third_party/ANTfrastructure/` prefix, and a file of another repository is a link to it.

### Added (2026-12-13, the clouds cast a shadow on the sun's light)

- `shaders/common/cloud_shadow.slang` bakes the cloud box's optical depth along the sun into a 512x512 r32float map,
  at most 16 light steps a texel, and reads it back with a hand-blended bilinear: 1 off the box's shadow, a broken
  texel lit. Vector file `cloud_shadow.json`; `path_integrator.json` gains `sun_light_sample`.
- `ITracedScene::sun_transmittance` dims the sun in both path tracers' next-event estimate and the ray-traced mode's
  sun before their shadow ray; raster multiplies the cascades' visibility, so the shadow-strength slider lightens both.
- The webgpu renderer bakes the map in its own `cloud_shadow` frame-graph pass (`TimedPass::CloudShadow`). It
  rebakes every frame the wind blows (the default), and once for still clouds under a still sun. A change of the
  clouds' shape, density, the sun or the switch also rebakes; the light steps, powder and march steps past 16,
  which the bake ignores, do not. The path tracer's accumulation key holds the clouds at time 0, so the wind
  averages the moving shadow instead of restarting the mean.
- `CloudSettings::shadows` (render_core and the bridge's struct, default on) and the CLOUDS section's Cloud shadows
  row switch it off.

### Changed (2026-12-13, the tile-light grid moves to render_core and is bridged, so the C++ consumer tiles its lights)

- `kataglyphis_render_core::tile_grid` holds the punctual lights' tile binning, moved from the webgpu renderer, which
  re-exports it under `render::tile_grid`. It takes the packed rows as a slice, and its scratch exposes `grid()`,
  `indices()` and `tiles()`.
- More than `MAX_LIGHTS_PER_TILE` lights that reach every tile return no tiles, which shades every light, as each
  overflowing tile did, without visiting every tile. The renderer now bins before it writes the frame uniforms, so
  that empty grid reaches `cascade_splits.zw`.
- `limits.slang` holds `LIGHT_TILE_SIZE`, `MAX_LIGHTS_PER_TILE` and `MAX_PUNCTUAL_LIGHTS`, read through
  `shader_limits`; `forward_lighting.slang`'s copies and the two tests that parsed them are gone.
- `shaders/common/light_tiles.slang` holds the grid lookup (`tile_lights`, `tile_light_index`) behind an
  `ITileLightGrid`; the forward and deferred passes loop through it, and its vector kernel checks both targets.
- `cxx_bridge/src/light_tiles.rs` bridges the binning: an opaque `TileLightBinner` with `bin` and `write_grid` into
  the caller's slices.
- `tiled_lights_match_the_all_lights_loop` renders a lattice, an overflowing cluster and an unbounded light tiled and
  with the hidden `set_untiled_lights` switch, and requires the same pixels.

### Added (2026-12-05, a stored ETC2 RGBA8 or ASTC 4x4 KTX2 loads, and decodes on the CPU where the adapter lacks it)

- `ktx2_loader` takes vkFormats 151/152 (ETC2 RGBA8) and 157/158 (ASTC 4x4) as stored blocks. Where the adapter samples
  them they upload as they are, as BCn always did. Elsewhere, most desktop GPUs, `bc_decode::decode_level` decodes
  them, so both renderers and the C++ engine's chain take them without a new crate.
- `etc2_decode` decodes ETC2 RGB in the individual, differential, T, H and planar modes, and EAC alpha. It replaces
  `basis.rs`'s test-only decoder, which panicked on T, H and planar. Its bit layouts were checked against Ericsson's
  ETCPACK reference decoder. ETC1S retargeted to ETC2 still decodes exactly as basisu's RGBA32.
- ASTC 4x4 decodes through basisu's ASTC decoder, which the build already carries.
- ETC2 RGB8 and its punch-through alpha (8-byte blocks) are still refused; no `CompressedFormat` holds them.

### Changed (2026-12-12, the cloud ambient's cube average and navy move to render_core, for every renderer)

- `render_core::color` holds the ACES tonemap pair and `srgb_to_linear`, moved from the webgpu renderer's `tonemap.rs`
  and `assets::levels`; both re-export them under their old paths.
- `render_core::clouds::CloudAmbient::of_cubemap` averages six square cube faces per hemisphere, reading at most 64
  texels an edge; `sky_off` is the navy the switched-off sky shows. The webgpu renderer's cloud ambient calls both.
- `kataglyphis_assets::skybox` decodes the six skybox faces, moved from the webgpu renderer, which re-exports them.
  The cxx bridge's `skybox` module hands the decoded faces to BeschleunigerBallett's C++ engine, and its
  `cloud_ambient` module hands both averages over.
- The shadow-cascade fit moves from the webgpu renderer into `render_core::cascades`, which the webgpu renderer
  re-exports. The cxx bridge's `cascades` module runs the same fit once a frame into a caller's buffer, with no
  allocation, so the C++ engine's cascades reach the nearest caster as the webgpu renderer's do.

### Changed (2026-12-07, the Pi's CSI camera in the webcam engine, TP-W5.4)

- `kataglyphis_media::libcamera` holds ObservANT's `libcamerasrc` caps (RGB from the ISP at the asked size and
  rate), moved, not rewritten. A camera the device monitor lists through libcamera's provider now opens in the
  webcam engine with those caps, as one bin, so `CameraSource::Device` reaches a Pi's CSI camera. ObservANT takes
  the caps and the element name from there; its choice between rpicam, libcamera and v4l2 stays its own.

### Changed (2026-12-05, the irradiance bake takes a quarter of its taps)

- `ibl.slang`'s `fs_irradiance` integrates on a 64 x 32 grid instead of 128 x 64. Each tap already reads the mip that
  matches its patch, so the coarser grid only reads coarser mips. Against the old bake, a procedural sky moves by 0.18%
  (median) and 1.5% at most. A hard edge between a bright and an 80 times darker half moves by 0.14% (median) and 7%
  at most, in the dark texels beside the edge. A 32 x 16 grid moved that edge by 13%, so it was left out.
- The result is the weighted sum over the weights' own sum, not over their integral, so a uniform sky stays exact on
  the coarser grid. Both renderers bake from this file, so both goldens move with it.
- Why: Phase 16's bake cost 1.6 s per renderer on llvmpipe, 1.24 s of it irradiance, and far more under QEMU. On the
  weekly riscv64 lane the 74 raster tests that ran before and after it each grew by a median of 247 s (BeschleunigerBallett
  BACKLOG, "The IBL bake's cost on emulated lanes").
- `tests/ibl.rs`: the two constant-sky tests compare with the radiance the half-float environment holds, not the
  value before it was stored. llvmpipe truncates the half-float result, so an exact result can still land one step
  below the stored input. The 0.001 tolerance is unchanged.

### Added (2026-12-07, the ESP32 protocol in the browser, TP-W8.5)

- `crates/esp32-protocol-web` (`kataglyphis_esp32_proto_web`) exports `encode`, `crc16`, `protocolVersion` and a
  `Decoder` over `kataglyphis_esp32_proto` for wasm32, so a Web Serial page frames and parses the same bytes as the
  desktop bridge. A message crosses as the shared enum's serde JSON; a refusal is an `Error` named by its kind.
- `ci-container-steps.sh esp32-web` (gating on both Linux lanes) replays the native report's 24 frames, three split
  streams with noise and broken frames, the CRCs and the refusals through the module in node, bit for bit.

### Added (2026-12-07, ObservANT serves its page over HTTPS: TP-W8.10)

- `web_cert` and `web_key` (`--web-cert`, `--web-key`) put the web server on TLS (rustls with ring, through the new
  direct dependency `tokio-rustls`). A LAN browser then gets the secure context that the web build's verified
  model loader needs. A handshake gets the header-read deadline.
- Tests: `tests/web_tls.rs`: HTTPS `/healthz`, no page for plain http, and the acceptor's refusals.
  The tests make their certificate per run with the image's `openssl`, so no key is committed.

### Added (2026-12-07, Android detection on the chain ORT: TP-W5.3)

- `kataglyphis_inference` builds its ORT backend for Android. `kataglyphis_core::ort_dylib` looks for
  `libonnxruntime.so` beside the module that holds this code, which is the APK's extracted native-library directory. It
  accepts only a build embedding the hub's Android checkout path, `/opt/onnxruntime-android/onnxruntime/core/`.
- `use_app_model(path)` (bridge, sync) names the detector model an app ships itself, once. An APK copies it from its
  assets, because Android has no exe directory to look beside. `resolve_model_path` takes it after
  `KATAGLYPHIS_ONNX_MODEL`. A second call may repeat the path but never change it.
- `detect_frame(rgba, width, height)` is `detect_rgba_on` on the default device, async on Dart's side. It runs on the
  bridge's worker pool, so a frame per tick leaves the UI thread free.
- On Android `KATAGLYPHIS_ORT_DEVICE` defaults to `auto`, which tries XNNPACK, then ORT's CPU, then tract. Those are
  also the only names it takes there besides `cpu`. An APK without the chain ORT runs tract as before, with ORT's
  reason in `fallback`.
- Checked: `clippy -D warnings --all-targets` for `aarch64-linux-android`, and host tests for core and inference.
  Checked on 2026-12-22 on the emulator of OmniAccelerANT's Android lane (its run 51187118110): `ort on xnnpack` on a
  test-pattern frame.

### Added (2026-12-07, local text on Android: OmniAccelerANT TP-W2.4)

- `kataglyphis_text` builds `genai`, `download` and `loaded_module` on Android as well. `text_local_available`, the
  local chat and the model download now run there. They load `libonnxruntime-genai.so` from beside `liboxidant.so`
  in the extracted APK, which the hub builds for Android under LAI-H6. With no library, `text_local_available` is
  false, as before.
- `loaded_module.rs` follows the hub's `loaded-module-rust` copy (ANTfrastructure #589), and the hub pin moves to it.
- Checked: `cargo check` and `clippy -D warnings` for `aarch64-linux-android` in the cross image; the text crate's
  87 and `api::text`'s 17 host tests.

### Fixed (2026-12-07, serde_json 1.0.157)

- `serde_json` 1.0.154 → 1.0.157 for RUSTSEC-2026-0649 (a `RawValue` from a map skipped validation) and
  RUSTSEC-2026-0650 (stack overflow on untrusted input). `cargo audit` is clean again.

### Changed (2026-12-05, the README keeps to the family's README rule)

- The *GPU package candidates* section moves to `docs/packaging.md` § GPU package candidates, with how to
  download one; the README links it from its documentation table. The Renovate and Burn-patch paragraph
  leaves the front page for `docs/updates.md`, which already held both. Highlights stay at six. The badge
  note (which runs a requested lane's badge shows) moves to `docs/ci.md`.

### Fixed (2026-12-05, the Windows x64 lane fetches the DirectML model its text contract replays)

- `Invoke-DebugTests.ps1` passes `-IncludeDirectML` to `Get-Models.ps1`. Since 2026-12-01 the lane had left llm.lock's
  310 MB `qwen3_0_6b-dml` archive out, and the ModelANT bump of 2026-12-03 (#51) added a contract case for it, which
  runs on the CPU. Once the py_bridge failure above no longer stopped cargo first, `windows-x64` failed on the missing
  model. The owner chose to fetch it (2026-12-05), not to skip the case.

### Fixed (2026-12-05, a plugin provider off Linux is refused before GenAI loads)

- `py_bridge`'s `Generator::load` refuses `migraphx` off Linux with `provider_unavailable` before GenAI loads. Only
  Linux installs the plugin registrar, so elsewhere the load went on and failed reading the model as
  `model_load_failed`, which `a_provider_without_a_route_is_refused_before_the_library_loads` caught on both
  Windows lanes.

### Added (2026-12-03, the ObservANT engine names its model: OmniAccelerANT TP-W4.2)

- `/healthz` reports `model`, the file name of the model the camera runs (`yolov8n.onnx`), next to `backend` and
  `execution_provider`; `null` without a model. The name is `person_detection::model_file_name` of the resolved model.

### Fixed (2026-12-03, the dither's sRGB encode rounds to a whole code, so every device writes the code it chose)

- `common/tonemappers.slang`'s `encode_display` rounds a dithered encode to a whole code after the Bayer offset,
  `floor(255 x + 1/2) / 255`, so the code is the `round(exact + offset)` the CPU model computes. A target that takes
  the value through fp16 truncates it, and on the RX a dithered code landed one step low (about -0.04 steps on
  average). A whole code survives that truncation, which stays under an eighth of a code below 1.
- The vector expectations of the dithered `encode_display` rows are whole codes now; the undithered rows are
  unchanged. `scripts/shader_model_post.py` models the round, and its edges count as branch margins under the
  generator's 1e-5. The tolerances are unchanged.

### Added (2026-12-02, the Images page on a named device: OmniAccelerANT TP-W4.2)

- `detect_rgba_on(device, rgba, width, height, classes)`: `detect_rgba` on a device `inference_devices()` names. It
  returns the boxes, the engine that ran them (`backend`, `execution_provider`) and the model's file name (`model`). An
  empty device keeps the default path; a device that cannot load fails with its name and never falls back to the CPU.
  `detect_rgba` is unchanged.
- `DetectionEvent.model` and `WebcamStatus.model` (`Option`, `None` without a session): the running stream's model file
  name, from the resolved path that `person_detection::model_file_name` names. The Stream page's chip shows it.

### Added (2026-12-02, GenAI on MIGraphX: OmniAccelerANT TP-W1.5's AMD Linux decode)

- `genai::Provider::MigraphX` (`migraphx`): GenAI 0.19.0 appends AMD's plugin by its registered name `MIGraphX`, with
  `device_id` 0. The host registers `libmigraphx-ep.so` first through `ort_plugin::register`, the detector's registry
  and HIP probe, set with `genai::set_plugin_registrar`; a missing module refuses the provider, never the CPU instead.
  `text_providers()` offers `migraphx` when its device loads; AccelerANTgine's bridge maps its `MigraphX`, and
  ObservANT's `llm_provider` takes it. GenAI and ORT stay at their pins.

### Added (2026-12-02, orbit and wheel zoom in the C++ editor: BeschleunigerBallett's BACKLOG, plan C9)

- `kataglyphis_render_core::orbit_controls`: the orbit's drag (`ROTATE_DEG_PER_POINT`), the wheel's step and power-law
  zoom (`ZOOM_STEP`, `zoomed_radius`) and the radius clamp (`DEFAULT_RADIUS_RANGE`, `clamp_radius`), moved from the
  renderer's `OrbitController`, which now uses them. `framing::orbit_reach` gives a camera's orbit on a scene: an
  authored camera's target, ahead at the depth of the scene's centre, and the framing's radius range. `cxx_bridge`'s
  new `camera.rs` bridges them as `orbit_controls`, `zoomed_radius` and `orbit_reach`, so the C++ editor orbits and
  zooms with the same values.

### Added (2026-12-02, the devices a package and host can load: TP-W4.1)

- `inference_devices()` probes each ORT device this target registers with one `Relu` and no model, and says why one
  does not load; `text_providers()` offers GenAI only those. `WebcamStreamConfig.device` (Dart default `auto`)
  picks one for the stream; `PersonDetector::on_device` loads on a device without the environment.
- `auto` is DirectML alone before the CPU on Windows (owner, M2); it tried CUDA first before.

### Added (2026-12-02, the browser's agent loop on an endpoint: OmniAccelerANT TP-W6.11, hub CON339)

- `agentRun` runs on the hub's `endpoint-generate.mjs` when its `gen` is of kind `endpoint`: `WebAgent` gains
  `advanceMessages`, `piece` and `replied`, so the turn goes out as messages and tools and its reply comes back as
  text and calls. The hub pin moves to 33b5d4d63 for the endpoint module.

### Added (2026-12-02, `/ask`'s settings act and agent turns without thinking: TP-W6.8, owner decisions 1 and 2)

- ObservANT's `/ask` offers `set_observant_settings` (`rotate`, `score`, `name`, `classes`), OmniAccelerANT's web act
  by name and arguments. It waits for `/ask/approve` and changes the camera through `POST /settings`' checks.
- `GenerationOptions::enable_thinking` sets the chat template's variable for GenAI and the browser's minijinja; the
  agent loop sets it `false` unless its host chose. GenAI gets a template that reads it with a leading `set`.
  Qwen3-0.6B int4 answers `/ask` at the default `llm_max_new_tokens` of 128.
- `ToolSpec::to_openai` sorts a tool's keys, so a template prints tools alike natively and on wasm32, where
  llguidance turns on serde_json's `preserve_order`.

### Added (2026-12-01, a failed load and load progress on the C++ notice line: BeschleunigerBallett's BACKLOG ideas)

- `kataglyphis_render_core::load_notice`: `LoadStage` (moved from the renderer, re-exported at `app::loader`),
  `progress_text` (`Loading Colosseum  ·  42 %`) and `failed_text` (`Could not load Colosseum: HTTP 404`), which the
  renderer's `LoadProgress::text` and failed load use. `cxx_bridge`'s `gltf.rs` bridges both as `load_progress_text`
  and `load_failed_text`, so the C++ status bar shows the same lines.

### Added (2026-12-01, llguidance and the agent loop in the browser: TP-W6.7, hub CON316)

- `kataglyphis_text_web` builds llguidance 1.2.0, GenAI's version, for wasm32. `WebChat` masks each draw of the hub's
  `ort-web-generate.mjs` and runs one chat turn with tools; `WebAgent` runs `kataglyphis_text::agent` with that turn as
  its model. `crates/text_web/js/text-web-agent.mjs` drives both (`chatGenerate`, `agentRun`). The browser answers a
  JSON schema and a forced tool call instead of `json_schema_unsupported`.
- `Agent::next`, `generated`, `tool_done` and `piece` let an async host run the model and the tools; `advance` is
  built on them. `ReplyStream` is GenAI's think split, stop strings and call reading, shared with the browser.
- `text-web.sh` runs the mask suite on wasm32, the turn and agent in node and the tiny model's fixture and tool
  cases in Chrome through the hub's loader check (16 of 16). `third_party/instant-0.1.13` stands in for the
  unmaintained `instant`; `deny.toml` allows MIT-0 for `borrow-or-share`. The hub pin moves to 264567ee3.

### Added (2026-12-01, an agentic `/ask`: TP-W6.8)

- ObservANT's `/ask` runs `kataglyphis_text::agent`'s loop over four read tools,
  `crates/observant/src/ask_tools.rs`: `camera_status`, `visits`, `day_summary` and `detection_history`. A question
  gets 4 turns, 4 x `llm_max_new_tokens` tokens and `llm_timeout_s`. The reply adds `answered_by` (`local` or
  `endpoint`), `model`, `steps` and `tool_calls`; the stream adds `step`, `tool_call` and `tool_result` lines.
- An act waits: `/ask` answers 202 with `approval_needed`, and `POST /ask/approve` runs or denies it and the run goes
  on. One run waits at a time; a new question drops it. No act is offered yet.
- `llm_model_dir` and an endpoint may both be set: the local model answers first, the endpoint when it does not load
  or fails before its first word (owner decision, 2026-11-30).
- `kataglyphis_text::tools` gains `ToolSpec::new`, `no_parameters`, `call_arguments` and `whole_number`, moved out of
  `src/agent_tools.rs` so ObservANT's tools read arguments the same way; the text suites' `FakeServer::script` plays
  one answer per request.
- Measured in `:latest` (amd64, CPU) with Qwen3-0.6B int4: "How many visits were there in the last 3 days, and how
  long did the longest stay today last?" called `visits` and `day_summary` and answered in 2 turns, 1067 tokens at
  55 tokens/s, with `llm_max_new_tokens` 2048; at 768 the thinking spent the budget (502).

### Changed (2026-12-01, the DirectML Qwen3 archive only on request; the detection history is per app run)

- `Get-Models.ps1` leaves a lock's `-dml` rows out unless `-IncludeDirectML` asks for them, and
  `Invoke-DebugTests.ps1` passes the switch on, so the Windows lane no longer fetches the ~310 MB
  `qwen3_0_6b-dml` archive no test loads. `GetModels.Tests.ps1` covers both ways.
- `docs/running.md`, `docs/text.md` and the `detection_history` tool's description say the history lives in
  memory within one app run, up to 1 h; a restart starts it empty.

### Fixed (2026-12-01, a bridge doc comment names no `docs/` path: OmniAccelerANT TP-W6.4)

- `AgentEventItem`'s comment pointed at `docs/text.md`, which frb copies into OmniAccelerANT's `lib/src/rust/`,
  where the hub's doc-links gate found no such page. It names the guide's heading instead.

### Fixed (2026-12-01, a scene's credit from its ATTRIBUTION.txt: BeschleunigerBallett's BACKLOG P3)

- The renderer credited from `asset.copyright` alone, so an OBJ scene, which has no such field, showed no credit in
  the library's tooltip, the status bar or About. `kataglyphis_assets::scene_meta::file_credit` reads a file's credit
  before a load (a glTF's copyright, else the `ATTRIBUTION.txt` beside it); the library scan and a drop take it, and a
  file load's `LoadedScene::credit` takes `scene_meta::credit`, as the C++ engine's loader does.
- `cxx_bridge`'s `gltf.rs` bridges `model_credit`, which the C++ library row's tooltip shows before a load.

### Added (2026-12-01, the agent's read tools in Rust and its time budget per generation: TP-W6.4 follow-ups)

- `src/agent_tools.rs`: `detection_history`, `webcam_status`, `image_detection_status` and `esp32_status`, which every
  `agent_run` offers and answers in Rust; a target without the data answers `available: false`. Dart hosts only the
  acts. New bridge calls: `agent_read_tools()`, `agent_clear_detection_history_tool()`, `webcam_status()` and
  `clear_detection_history()` ([text.md](docs/text.md#tool-calls-and-the-agent-loop)).
- `GenerationOptions.max_millis`: GenAI and the endpoint end a generation there with `length`. The agent passes each
  generation the time left, and natively a timer cancels one past it; the run ends with `budget`.
- A `-dml` model in `llm.lock` is listed and fetched only on Windows (`LockedModel::runs_here`, `fetch-models.sh`).

### Added (2026-12-01, tools in the browser's chat template: part of TP-W6.7)

- `kataglyphis_text_web`'s `chatIds(messages, addGenerationPrompt, tools?)` renders OpenAI-style tools through the
  model's template. Python's string methods come from minijinja-contrib's pycompat, and `tojson` keeps Python's
  spacing and key order. Qwen3-0.6B's prompt ids now equal GenAI's in wasm: 24 for the Paris case, 239 with the
  tool-calling-v1 tools ([testing.md](docs/testing.md#the-tokenizer-in-the-browser)).

### Added (2026-12-01, a detection history the agent's tools read: TP-W6.4)

- `detection_history(window_ms, max_recent)` in `src/api/webcam.rs`: per-class counts and peaks over a window of up to
  an hour, the latest boxes with their time, and the backend and execution provider that ran them, kept by the webcam
  engine's inference worker in `src/detection_history.rs` (3600 one-second buckets, 256 boxes; about 0.1 µs a frame
  in release) ([running.md](docs/running.md)).

### Added (2026-12-01, tool calls and the agent loop: OmniAccelerANT TP-W6.2 and TP-W6.3)

- `kataglyphis_text::tools`: `ToolSpec`, `ToolChoice` and `ToolCall` on `GenerationOptions`, `ChatMessage` and
  `GenerationResult`, and `FinishReason::ToolCalls`. The endpoint sends tools and keeps a `tool_calls` finish, which
  it read as `stop`; GenAI passes tools to the chat template, forces a call with llguidance and reads Qwen's template
  calls. `tests/tool_calls.rs` replays the hub's `openai-tool-calls.json` (hub CON308), `tests/genai.rs` its tiny
  model's `tool_cases` ([text.md](docs/text.md#tool-calls-and-the-agent-loop)).
- `kataglyphis_text::agent`: the agent loop, with step, token and time budgets, approval for tools that act, cancel
  from any thread, a per-tool timeout, the shared event stream and a trace, on native and wasm32. The bridge:
  `src/api/agent.rs`; `TextMessage`, `TextOptions`, `TextEvent` and `TextFinishReason` gain the tool fields, so
  OmniAccelerANT regenerates `lib/src/rust` at its next pin. `text-web.sh` runs `tests/agent.rs` in node through
  `wasm-bindgen-test`, a new dev-dependency at the locked wasm-bindgen's version.

### Added (2026-12-01, the in-app model download: OmniAccelerANT TP-W2.2)

- `kataglyphis_text::download`: the archive rows of `llm.lock`, compiled in, fetched into an app's directory with
  progress, checked by SHA-256 before unpacking, unpacked through a scratch directory and one rename, refusing
  entries outside `<name>/` and links; a stamped directory is reused. The bridge: `src/api/text_models.rs`
  ([text.md](docs/text.md#downloading-a-model)). `crates/text` now depends on `sha2`, `tar`, `liblzma` (static) and
  `flate2`, all already in `Cargo.lock`.

### Fixed (2026-12-01, twin adapters, the relaunch's `--` and the path tracer's seed: BeschleunigerBallett's BACKLOG P3)

- `adapter::entry_labels` numbers the entries that repeat another one, `name (API) #1` and `#2` in the order wgpu lists
  them, and `choose` takes a request that is a whole entry before one it is a part of: two identical GPUs mapped back
  to the first listed, and a relaunch on `Radeon Graphics (Vulkan)` picked a discrete `AMD Radeon Graphics`. `GpuContext::adapter_entries` holds the Renderer tab's rows,
  numbered over every adapter listed, which the viewer relaunches with.
- `relaunch_args` puts `--adapter` before a `--`, where it read as two positionals; `split_adapter_arg` keeps
  everything from a `--` on, and the viewer's scene is `first_positional`, past it.
- `traced.slang` seeds each path sample from its index in the mean (`path_rng_seed(pixel, accumulated + i)`), as the
  C++ kernel does: it seeded a dispatch from its first sample and continued that stream, so the chunk size changed which
  samples a pixel drew. `path_tracing_splits_a_frame_without_changing_its_mean` (`tests/traced_modes.rs`) is the twin
  of the C++ `GoldenRender.PathTracingSplitsAFrameWithoutChangingItsMean`.

### Changed (2026-12-01, the startup preset crosses the bridge: BeschleunigerBallett's adapter quality presets)

- `AdapterClass` moved, unchanged, from `webgpu_renderer`'s `adapter.rs` to `kataglyphis_render_core::adapter_class`,
  and `quality::for_adapter` to `kataglyphis_render_core::quality`; the renderer re-exports both under their old paths.
- `cxx_bridge`'s `quality.rs` bridges `AdapterClass` and `native_startup_preset`: `for_adapter` outside a browser, so the
  C++ editor starts at the preset this renderer starts at natively (High on every class today); a stray class is
  Unknown, a panic High.
- `bridge_support`'s contract rejects a bridged parameter named after a C++ keyword (`is_cpp_keyword`): cxx copies the
  name into the generated header, and `native_startup_preset(class: AdapterClass)` passed `cargo test` but broke the
  engine's C++ compile.

### Added (2026-11-30, the web demo on a phone, installable and offline: BeschleunigerBallett's mobile-view and PWA items)

- The compact editor (`ui/editor/compact.rs`): a window under 520 points, or under 480 points high beneath a finger
  (`layout::is_compact`), folds the menu bar into one Menu (the Scene, Inspector and Profiler sheets, then File, View,
  Render and Help) and opens a dock as a sheet over the scene's left part, up to 430 points, instead of dropping it; the
  scene keeps the whole room between the bars. A row picked on the Scene sheet opens its Inspector sheet.
- `HostCaps::touch`: the browser sets it from `(pointer: coarse)`, and the editor takes `theme::touch_style`, every
  frame-height row, button and menu entry 44 points high. `StudioIcon::Menu` and `StudioIcon::Close`.
- Two fingers dragged together pan the orbit's target with their midpoint (`OrbitController::apply_pan`, 0.0015 radii per
  point); a pinch now measures from the spread at which the second finger landed, so the first move pinches too.
- A canvas over two device pixels per CSS pixel, a phone's, starts with Auto render scale on whatever the preset.
- egui lays out over the surface's asked size, not winit's: under Chrome's device emulation winit reported a phone's
  canvas in the host's pixels, and the editor sat in the top left third of its three-times backing store.
- The page: `touch-action: none` on the canvas (winit sets none, so a finger scrolled the page), one short header row on
  a phone, the touch hints in the status, a web app manifest (`display: standalone`, icons of 192 and 512 px from
  `images/logo.png`, and `images/logo.svg`) and a service worker, `web/sw.js`: it precaches the page, the manifest, the
  icons, the module and the wasm under the build's content hash (`?v=<hash>`, cache `webgpu-demo-<hash>`), the sky where
  it is staged, caches a `.glb` when it loads, serves the page from the network first and from the cache offline, and
  deletes an older release's cache. `scripts/linux/webgpu-demo-stage.sh <pkg dir> <site dir>` stages the page as a site
  serves it and stamps the hash, which covers what the caller staged beside it first (a scene, the sky), so a
  scene-only release is a new cache too; the unstaged page registers no worker.
- `demo_view()` reports `model`, `loading`, `notice`, `layout`, `touch`, `menu_height` (the compact Menu button as laid
  out), `auto_scale`, `scale` and the orbit `camera`;
  `editor_snapshot` takes `phone` and `sheet=NAME`.
- `web-browser.yml` checks the staged site: after the five modes it loads the Colosseum (Colosseum-web v2, meshopt) and
  checks its frame, the manifest (Chrome's own errors too), the icons, the worker's scope and control and what its cache
  holds, then a phone at 390x844 and 844x390 CSS pixels at three device pixels each with touch (the compact,
  finger-sized editor with a Menu button laid out 44 points high, auto scale, no sideways scroll, a swipe, a two-finger pan and a pinch, a screenshot each), then a
  reload with the server gone.

### Changed (2026-11-30, the browser's Colosseum is AssetANT's Colosseum-web v2)

- `resources/scenes/scenes.lock` pins `Colosseum-web-v2`: gltfpack's `EXT_meshopt_compression`, 25.1 MB against v1's
  61.2. The page's picker says so.

### Added (2026-11-30, `crates/py_bridge`: OmniAccelerANT's devices and tasks for OrchestrANT's Python)

- `kataglyphis_py_bridge`, the plain Rust behind OrchestrANT's PyO3 module: the detector on `auto`, every ORT device
  this target parses (`cpu`, `cuda`, `migraphx` or `directml`, `xnnpack`, `dnnl`) and `tract`, the chain GenAI
  pulled piece by piece, and the ESP32-S3-EYE link with its events queued for polling. A named device runs or fails;
  only `auto` falls back to tract, with ORT's reason. In `:winamd64` the module OrchestrANT builds over it finds both
  cats on `auto`, `cpu` and `tract` and loads the chain GenAI, under Python 3.15.

### Changed (2026-11-30, GenAI runs on the chain ORT outside the image: OmniAccelerANT TP-W2.1)

- GenAI opens ORT by bare name (`dlopen("libonnxruntime.so")`), so an installed package would find no ORT or a
  foreign one. `kataglyphis_text` now loads the verified chain ORT by path before GenAI, and GenAI reuses it
  (checked in `:latest` with `LD_DEBUG=files`: no second ORT is opened).
- The chain-ORT search and its source-path check move from `kataglyphis_inference::ort_runtime` to
  `kataglyphis_core::ort_dylib`, with `chain_ort_path()`; `ort_runtime` keeps its API over them.

### Changed (2026-11-30, the cross-renderer rules: BeschleunigerBallett plan C11)

- **`cascade_visibility.slang`'s `find_cascade<S : ICascadeSpaces>`** is both renderers' cascade search: the
  selected cascade, else the first coarser one whose box holds the point; a point no box holds counts as lit.
  `forward_lighting.slang`'s `shadow_visibility` calls it over `FrameCascadeSpaces` in place of its own loop, and the
  C++ engine's `cascaded_shadow.slang`, which took the selected cascade only, over its scene UBO. The vector kernel
  checks it over three scaled boxes (`find_cascade.cascade_plus_one`, four new cases), and
  `check-shared-shader-copies.py` fails a private copy.
- **A BLEND primitive casts the opaque shadow in the raster modes too** (owner rule 2026-11-19), into the cascades and
  the punctual cubes, through the unmasked shadow pipeline, as the tracers already treated it. It cast none.
  `traced_modes::a_blend_card_casts_the_opaque_shadow_in_every_mode` (forward, deferred, ray and path traced) and
  `punctual_shadows::a_blend_card_shadows_the_point_light_onto_the_ground_in_{forward,deferred}`.

### Added (2026-11-30, `KHR_meshopt_compression`: BeschleunigerBallett's BACKLOG item)

- **`kataglyphis_assets` reads `KHR_meshopt_compression`**, gltfpack's `-cz` output, for both renderers and as a
  required extension, with no new crate. `meshopt_codec.rs` decodes the attribute codec's version 1 beside version 0:
  per-block control modes (bit widths 0/1/2/4 or 1/2/4/8, all-zero, literal), 1-bit groups least significant bit
  first, and per-channel byte, 16-bit and rotated 32-bit XOR deltas from the tail; a channel mode of 3 or above, or a
  rotation on a byte or 16-bit channel, is refused as the specification says. `filter_color` is the COLOR filter
  (YCoCg-R with alpha's top bit as the scale, 8 or 16 bits), rounded as meshoptimizer's scalar decoder rounds. Each
  view is held to the extension it names: EXT reads attribute version 0 and no COLOR, KHR attribute versions 0 and 1
  and triangles and sequences at index version 1 only; a view under both is refused, and a stream's length is
  checked against the shorter of the two attribute versions under KHR. `min_vertex_stream_bytes` takes the version.
- Fixtures from gltfpack 1.3: `cube_meshopt_khr.glb` (`cube.gltf`, `-noq -kv -cz`, every float exact) and
  `cube_colors_meshopt_khr.glb` (the new `cube_colors.gltf`, `-kv -cz -vpf`: EXPONENTIAL positions, OCTAHEDRAL
  normals, COLOR colours). `meshopt_codec_reference.json` is regenerated by the new `meshopt_codec_reference.py`, which
  builds meshoptimizer 1.3's codecs from its source release scalar and SIMD and fails on any case they disagree on or
  any decoder path the streams leave unexercised: 17 cases, version 1 attributes with every control and channel mode
  and the COLOR filter at 6 to 16 bits among them ([testing.md](docs/testing.md#where-the-suites-live)).
  `tests/meshopt.rs` matches both cubes' triangles with their originals' (colours within 1.5 steps), decodes every
  reference stream to meshoptimizer's bytes, round-trips version 1 through a test encoder over random channel,
  control and group choices, holds COLOR to the specification within a unit, and refuses eight broken KHR views;
  `load_flat`'s meshopt fuzz target runs over both new fixtures. Negative controls, each failing its test and
  restored byte for byte: 1-bit groups read from the top, XOR rotated left, alpha not expanded, a rotated byte
  channel accepted, version 1 refused, index version 0 under KHR, COLOR under EXT, KHR not accepted as required.

### Added (2026-11-30, `headless_render` draws another renderer's view: BeschleunigerBallett's brightness item)

- `examples/headless_render.rs` takes `--eye X,Y,Z --yaw DEG --pitch DEG` (a fly camera's angles, yaw -90 looking
  along -Z) with `--fov`, `--near` and `--far`, `--skybox DIR` (the six faces as the sky and the image-based light,
  as the app loads them) and `--plain-post` (bloom, SSAO, dither and FXAA off, a fixed 0 EV). BeschleunigerBallett's
  pixel comparison draws its golden's view with them: its Rust frame read 1.87 times the C++ mean because the
  example orbited among the skeletons under the procedural sky, and the two means now agree within 0.2 %.
  An `--eye` with a component that is no number, or `--yaw`/`--pitch` without `--eye`, is refused; the example's
  unit tests (`test = true`) hold that and the orbit that returns the camera to the eye.

### Changed (2026-11-30, the quality presets cross the bridge: BeschleunigerBallett's Renderer tab)

- `QualityPreset` and `QualityKnobs` moved, unchanged, from `webgpu_renderer`'s `render/quality.rs` to
  `kataglyphis_render_core::quality`, with the `RasterPath` and `FxaaMode` they set (`raster_path`, `fxaa_mode`); the
  renderer re-exports all four under their old paths and keeps `quality::for_adapter`, which reads the wgpu adapter.
- `cxx_bridge`'s new `quality.rs` (`kataglyphis::oxidant::quality`): `quality_presets` (each preset's label and
  knobs, the editor's order) and `matching_preset` (the preset a set of knobs is at, Custom for an edit, an enum value
  outside the bridge's or a panic), so the C++ editor shows Rust's Low, Medium, High, Ultra and Custom.

### Added (2026-11-28, the browser's tokenizer: OmniAccelerANT browser port step 11)

- `crates/text_web` (`kataglyphis_text_web`): a wasm-bindgen `ChatTokenizer` over HF `tokenizers` 0.22
  (`unstable_wasm`, no onig) and minijinja 2.24, built from a GenAI model directory's `tokenizer.json` and
  `chat_template.jinja`: `chatIds` (the template rendered, encoded without extra special tokens, as GenAI does),
  `prompt`, `encode` and `decode`. Refusals throw an `Error` named `Tokenizer`, `Template` or `Messages`.
- `scripts/linux/text-web.sh`, the gating CI step *The tokenizer on wasm32 against native and GenAI* (action
  `text-web`): ModelANT's `text-generation-v1` prompt ids in node equal to native and to GenAI's, and the expected
  ids' decode holding `must_contain`. Cases for models `llm.lock` does not pin are skipped and printed. The
  wasm32 clippy of `fmt-clippy` covers the crate. It needs the hub's `genai-contract-fixture.py` (d101bf16).

### Added (2026-11-28, a tonemapper choice and dither: BeschleunigerBallett plan N2)

- **`shaders/common/tonemappers.slang`**: ACES, Khronos PBR Neutral and AgX (Wrensch's sixth-order fit of the default
  look) behind `apply_tonemapper`, and `encode_display`, the sRGB encode with an 8x8 Bayer dither under half a code,
  whose every aligned tile sums to zero. `tonemap.slang` picks both from `TonemapUniforms.display` (now 32 bytes);
  on an sRGB target it decodes the dithered code back to linear (`srgb_to_linear`). BeschleunigerBallett's post pass
  imports the same module. `ForwardRenderer::tonemapper` (ACES) and `dither` (on), and the Renderer tab's POST rows
  Tonemapper and Dither, as in the C++ editor. The photo skybox stays ACES's inverse under every pick, so a switch
  re-bakes nothing. `tests/tonemappers_test.slang` checks every function per case of `vectors/tonemappers.json`
  (27 cases), what each pick shows of the photo sky included; `tests/tonemappers.rs` ramps a grey card from black
  to white under each, holds PBR Neutral's identity below its compression, pales a bright red under Neutral and AgX,
  and shows the dither mixing a shallow ramp's bands without moving its mean.

### Added (2026-11-28, ObservANT `read_origins`: a read-only origin list, owner decision)

- **`read_origins` in ObservANT's config** lists origins, such as the hosted web app's, that may read
  `/healthz`, `/visits` and the pictures through CORS, as `peers` may, but are not listed as cameras in
  `/healthz`'s `peers`. Writing endpoints (`POST /settings`, `/ask`, `/webrtc-ws`) stay own-page only. Both
  lists share one origin check (`validate_origins`). A new web test covers the CORS pair on both reads, the
  empty `peers`, no CORS on the page and none for an unlisted origin; it fails when the handler ignores the
  list. 272 observant tests and clippy are green.

### Fixed (2026-11-28, texture ingest's last renderer differences: BeschleunigerBallett's BACKLOG)

- **Both renderers build a KTX2's chain the same way.** `render::texture::material_chain` takes the adapter as a
  `levels::BlockSupport`, as `levels::ktx2_chain` does for the C++ engine, and
  `a_ktx2_chain_is_the_one_the_cpp_engine_s_loader_builds` compares the two for every KTX2 fixture under six support
  sets and both colour spaces, the colour space the engine uploads in included. Two differences went the C++
  engine's way, one the WebGPU renderer's:
  - A Basis base of partial blocks keeps the file's levels, the encoder's mips, transcoded straight to RGBA8; the
    WebGPU renderer box-filtered its level 0. `KHR_texture_basisu` requires whole blocks, but both loaders accept
    such a file. `basis::transcode_basis` now keeps BC7 and the source for any base, and the upload sends a
    partial-block base straight to RGBA8 on every adapter, never as BC7.
  - A decoded chain shorter than full (BCn on an adapter without BC, a short Basis payload transcoded straight) is
    completed to 1x1 by halving its last level, as glTF asks of a texture a mipmapping sampler reads; the WebGPU
    renderer kept it short. `levels::completed_levels` is `complete_chain` with its levels kept apart, over the new
    `levels::halvings_below`. A block chain keeps the file's levels in both. A decoded BC chain past the device's
    side starts at its first level that fits, as the C++ engine's does, instead of halving level 0.
  - A BC5 in a colour slot reads linear where it is decoded too, as its blocks do on a device that samples them:
    BC5 has no sRGB variant (`CompressedFormat::has_srgb`). The C++ engine's chain halved it in sRGB and uploaded
    it sRGB, so the texture looked different on a device without BC; `levels::rgba8_chain` now halves it linearly
    and `levels::reads_srgb` labels the bridge's slot linear.
- **An animated WebP is its first frame** in both loaders, on a transparent canvas, as `image-webp` composites it and
  a browser's `createImageBitmap` takes it; `image_decode` logs a warning, since `EXT_texture_webp` asks for no
  `ANIM` chunk. A refusal would lose the texture wherever the file has no fallback.
- **The WebGPU renderer's CPU chain budget counts only what a chain built itself** (`LevelChain::owned_bytes`): a
  level it shares with the scene's image, an RGBA8 base or stored blocks, is the scene's, so `cpu_bytes`, the budget
  and a dropped chain's rebuild cost leave it out. Sixteen 256-texel RGBA8 chains count 1.3 MiB, not 5.3; a stored
  BC chain counts nothing and is never dropped (`a_chain_s_shared_levels_cost_the_cpu_budget_nothing`).
- Fixtures: `rgb_levels_6x6_uastc.ktx2` (6x6, red, green and blue levels; `basis.rs`'s `uastc_ktx2`, which a test
  checks byte for byte), `animated_two_frames.webp` (16x16, lossless, a red and blue first frame then green; ffmpeg
  8.0.1's libwebp_anim, `-lossless 1 -loop 0`), `rg_two_levels_bc5.ktx2` (8x8 BC5, two of four levels, a red
  checker over green 64, then over green 192, so no level is a box filter of the one above; written by hand, its
  blocks checked by `ktx2_loader`'s tests), and the cubes `cube_basisu_partial_blocks.gltf`,
  `cube_ktx2_bc1_one_level.gltf` (`red_bc1.ktx2`'s one level), `cube_ktx2_bc5_base_colour.gltf` and
  `cube_webp_animated.gltf`.

### Changed (2026-11-28, the Pester suites run on Linux too)

- **Linux x64's `pester-linux` job runs `scripts/windows/tests` in the image** through the hub's
  `Invoke-PesterSuite.ps1` under Pester 6.2.0, as AccelerANTgine and OmniAccelerANT do. `CargoTarget`'s cases
  build their roots under `$TestDrive` with `Join-Path` instead of `C:\` literals, and `Get-CargoTargetLayout`
  joins `dist` and `windows-<arch>` as two segments (the same path on Windows). Six cases skip off Windows: the
  three DirectML and CUDA launcher cases (cmd scripts), the two icon cases that read the PNG through
  System.Drawing's GDI+, and the stage case whose `invalid<stage>` is a valid name elsewhere. Under WSL pwsh 7.6
  and Pester 6.2.0 the 11 suites pass with those skipped; before, 9 of 42 failed.

### Changed (2026-11-28, the render scale crosses the bridge: BeschleunigerBallett plan C6 step 2)

- **`render_scale` moved to `kataglyphis_render_core`**, wgpu-free as it was, so the C++ engine steers its render
  scale with the same `AutoScaler`; the renderer re-exports it as `render::render_scale`, its tests moved with it.
- **`kataglyphis_cxx_bridge` bridges it in `render_scale.rs`** (C++ namespace `kataglyphis::oxidant::render_scale`):
  `default_render_scale`, `render_scale_ranges`, `render_scale_extent` (the scene extent and the clamped scale it
  took) and an opaque `AutoScaler` the C++ app holds between frames (`new_auto_scaler`, `update`). No new crate.

### Added (2026-11-28, `EXT_meshopt_compression`: BeschleunigerBallett plan N4)

- **`kataglyphis_assets` reads `EXT_meshopt_compression`**, gltfpack's `-c` and `-cc` output, for both renderers and
  with no new crate. `meshopt_codec.rs` decodes the extension's three bitstreams (attributes, vertex codec version 0;
  triangles, index codec versions 0 and 1; index sequences) and three filters (octahedral, quaternion, exponential)
  in safe Rust, as meshoptimizer's scalar decoder does, whose MIT text `packaging/cargo-license-policy.json` now ships
  with the crate. `meshopt.rs` checks every compressed view against the extension's layout rules before anything is
  read or allocated, then `files::import_buffers` decodes each in place into its parent's range: of a `fallback`
  buffer, which it never reads, of a URI-less placeholder (after the GLB chunk), or of a buffer with data, which it
  overwrites. A stream too short for its elements, one that ends early or runs on, a fallback read uncompressed or
  used as a stream, and a placeholder declaring more than its views decode (each rounded up to 16 bytes) fail the
  load; one file's views decode to at most 1 GiB, held once.
- Fixtures from gltfpack 1.3, every one with `-kv`: `cube_meshopt.glb` (`cube.gltf`, `-noq -kv -c`),
  `cube_meshopt_filters.glb` (`-kv -cc -vpf`) and `skinned_bar_meshopt.glb` (`skinned_bar.gltf`, `-kv -cc`); and
  `meshopt_codec_reference.json`, meshoptimizer 1.3's own streams for both index codec versions, index sequences in
  both versions and widths, and attribute streams over several blocks, with what its decoder makes of them
  ([testing.md](docs/testing.md#where-the-suites-live)). `tests/meshopt.rs` matches each triangle with the original's
  (floats exactly, the filters within their steps) and the keyframes with its rotations, decodes every reference
  stream to meshoptimizer's bytes, round-trips the attribute and sequence codecs through a test encoder, holds the
  filters to the specification's pseudo-code within a unit, loads the cube with its views decoded into the buffer
  that holds their streams and with its indices as a sequence, refuses twelve broken views, and fuzzes the decoders
  and the fixtures' streams; `load_flat`'s fuzz target runs over the three fixtures too.

### Added (2026-11-28, the hub's usable-CPU cases replayed)

- `crates/core/tests/usable_cpus.rs` replays the hub's `shared/contracts/usable-cpus.json` (hub CON304) through
  `quota_along` and `usable_of`, each case's `cpu_max` list read as a cgroup path up to the root. All 11 cases pass;
  without the floor of one CPU, "a quota under one CPU still gives one" fails, and with the last quota read winning
  instead of the tightest, "a child tighter than its parent" does. `serde_json` is a dev-dependency of
  `kataglyphis_core`.

### Fixed (2026-11-28, a short frame never reaches the texture plugin)

- `TexturePusher::push` handed `knt_push_frame` a pointer and a size, and the plugin reads `width * height * 4`
  bytes through it, so a slice shorter than its frame was read past its end from safe code. It now refuses such a
  slice, and a size past `usize`, before the call (`holds_frame`). `a_slice_shorter_than_its_frame_never_reaches_the_plugin`
  checks it against a stub plugin that counts calls, and
  `a_frame_holds_width_times_height_times_four_bytes_and_an_overflowing_size_holds_none` the size math.

### Changed (2026-11-28, the Pester suites speak Pester 6)

- **The 11 suites under `scripts/windows/tests` run under Pester 6.2.0**, the hub's `:latest` copy, and
  `lint-gates.yml` and `windows-gpu-candidates.yml` pin it instead of 3.4.0, the latter through the hub's pinned
  installer. `Should Be` and its kin take their dashed forms. Block- and file-level setup moved into `BeforeAll`,
  which Pester 5 and 6 run after discovering a file, and what it sets for the tests is a `$script:` variable, as in
  the hub's suites. `CrossTestSources`' cases stay at block level, where discovery reads them for `-TestCases`. All
  42 tests pass under 6.2.0 locally, three runs in a row, as under 3.4.0 before; the GPU guard step still counts
  exactly 8. The hub's lint gate finds no trap and no analyzer warning, as before.

### Changed (2026-11-28, the IBL bake feathers its sun mask: BeschleunigerBallett's backlog)

- **`sun_masked` fades the bake's cap out from 10 to 12 degrees.** Inside the sun's 10 degrees every channel still
  comes down to the 12-degree ring's; from there a smoothstep in the cosine (`SUN_MASK_RING_COS` to
  `SUN_MASK_COS_RADIUS`) blends the capped tap back to its own radiance by the ring. The cap used to end at 10 degrees,
  so a photo's green and blue glow, which outshines the ring, came back there in one texel, and a near-mirror facing
  the sun showed a circle. A sky whose ring is its own radiance there bakes as before, and a sky without a sun is
  untouched: its zero direction puts every tap past the feather.
- **`sun_mask.json`** gains six feather cases: taps at 10.5, 11 and 11.5 degrees, one at 12.5 past the feather, one
  whose channels straddle the ring and one darker than it. `sun_masked` takes `find_sun.dir`'s tolerance (1e-4,
  1e-3): the feather spans 0.0067 of the cosine, so the found direction's f32 rounding moves a tap at 10.5 degrees by
  1e-4, five times the generator's f32 margin (an eighth of the old budget). The looser tolerance covers every
  `sun_masked` case, so a kept tap of 7.242 may now miss by 7e-3 where 7e-4 held; the cases inside and past the feather
  are an exact `min()` or pass-through, which the tighter one held. `smoothstep` moved from `shader_model_path.py` to
  `shader_model.py`.
- **`tests/ibl.rs`**: `the_mask_fades_into_a_photo_skys_glow_across_its_feather` walks the glow below the photo's sun
  from 8.5 to 14 degrees in the baked environment: the ring's green to 9.5, the glow's from 13, partly lifted at 11 and
  never dipping. `a_photo_skys_glow_does_not_pull_the_search_off_its_sun` reads its kept glow at 13 degrees, past the
  feather, and the glow reaches 16, so the tap's filter footprint stays in it.
- **Mutation recipe** `consumer.oxidant-sun-mask-hard-edge`: the model's hard edge back fails
  `test-shader-vectors.sh`.

### Added (2026-11-28, a mutation group for the session slot, and the missed mutants in the quality report)

- **`run-mutants.sh session`** grades the root crate's `src/session_slot.rs` against its five unit tests
  (`cargo mutants -p oxidant --file src/session_slot.rs`). The script now takes each group's package and source
  directory, and `rust-mutants.yml` runs the sixth group with the other five on Sundays. `test-run-mutants.sh` pins
  the package and the path.
- **`quality-report.toml` counts each group's `missed.txt`** as `mutants_missed_<group>`, lower is better, from that
  week's `mutants-<group>` artifact. A report at any other commit says `not-collected`, never 0.

### Changed (2026-11-28, the docs site links its dependencies to docs.rs: hub 84c5eec00)

- **61 of the 62 `docs/site-links.allow` keys go.** The hub's `cargo_build_doc.sh` now documents with its pinned
  nightly and `-Zrustdoc-map`, which maps crates.io dependencies to docs.rs. The links rustdoc copies from tracing's
  `WithSubscriber` (59 `<module>/dispatcher` keys) and burn's `Module` (2 keys) resolve there instead of on our
  pages. tracing 0.1.44 was never wrong: its link resolves wherever its docs are built. The hub's link gate now also
  reports a Rust-path `href` (`super::Subscriber`), which it had skipped as a URL scheme. Measured in WSL on 18 of
  the 20 crates: 69 findings before, none after. `RuntimeBinding`'s key stays. The docs lane takes the hub's develop;
  the pin follows once that commit is green.

### Changed (2026-11-27, the GPU archive check uses the hub's provider-set assert: ANTfrastructure #364)

- **`Test-GpuCandidateArchive.ps1` checks the finished archive's ORT providers with the hub's
  `Assert-PackageOrtProviderSet`**, the one check the other consumers share, instead of its own `Compare-Object`.
  The hub pin moves to 5f8bc07ae, and `Test-GpuCandidateInputs.ps1` asks the pinned hub for that function.

### Changed (2026-11-27, fewer copied blocks and dead doc links: ANTfrastructure #364)

- **Another crate's module or type re-exported by the renderer is linked, not copied, on the docs site.** The six
  `pub use` of `kataglyphis_assets` and `kataglyphis_render_core` items (`asset::{obj_to_gltf, gltf_loader,
  ktx2_loader}`, `scene::viewport`, `scene::camera::OrbitCamera`, `app::framing`'s four, `app::scene_meta::SceneMeta`)
  carry `#[doc(no_inline)]`. rustdoc's copies of those pages carried tracing 0.1.44's dead `dispatcher` link, so
  six `docs/site-links.allow` keys go (68 to 62; 64 on 2026-11-16), `asset/gltf_loader` among them.
  Paths and code are unchanged.
- **`scripts/linux/lib/cargo-target.sh`** holds `cargo_target_dir` and `wasm_web_build`, which `vision-core-web.sh`,
  `webgpu-demo-browser.sh` and `ci-container-steps.sh` copied; those two and `check-docs-site.sh` take the repository
  root from `lib/antfrastructure.sh`. `test-cargo-target.sh` and two `consumer.oxidant-wasm-build-*` recipes guard it.
- `CrossTestSources.Tests.ps1` runs one table-driven case per staged tree, its copy-loop mutant inside it, and
  `test-shader-vectors.sh` makes each edit through one `check_edited` helper.
- `duplicated_blocks` falls from 32 to 25 (24 on 2026-11-23, whose two new pairs are among the seven folded).

### Fixed (2026-11-27, the Linux x64 build on the larger x86-64-v3 image)

- **The Linux x64 build job runs the full disk cleanup** (`free-disk-space: 'true'`). The first `:latest` built for
  x86-64-v3 is larger: with 91 GB free before the pull the fast cleanup was chosen, and the debug test binaries then
  filled the disk, where lld died of `signal 7 [Bus error]`. The GPU workflows already run the full cleanup.

### Changed (2026-11-27, SSAO on the ambient light only: BeschleunigerBallett plans C5 and C11)

- **SSAO darkens the ambient and IBL light, never the direct light** (the owner's rule for both renderers). It ran
  after the scene and the tonemap multiplied it into the whole HDR colour; now its row runs before the pass that lights
  the scene, after the G-buffer on the deferred path and after a new single-sample depth prepass on the forward one
  (`fs_depth_prepass`: the opaque and MASK primitives through the forward pass's draw loop and indirect arguments,
  into the transient `PrepassDepth`), and the lighting samples the blurred occlusion at its pixel through group 2
  (`FrameUniforms::ambient_occlusion`: strength and 1 / size) and multiplies `surface_lighting.slang`'s new
  `screen_space_occlusion` into `ibl_ambient` alone; a BLEND surface takes none, as its texel lies behind it. The
  tonemap lost its AO input (binding 4 and `params.y`). `TimedPass::Ssao` nests in `Main` and covers the prepass,
  occlusion and blur; `TimedPass::ALL` lists `GBuffer` and `Ssao` before `Forward`, their record order.
- `ssao_darkens_the_ambient_light_and_never_the_direct_light` (headless): under the Sun alone the frame is the same
  with SSAO on both paths, under the sky alone it darkens; `surface_lighting.json` checks the new function (4 cases).

### Changed (2026-11-27, bloom in both renderers: BeschleunigerBallett plan C5)

- **Bloom's threshold and taps are one module.** `shaders/common/bloom_filter.slang` holds `bloom_bright` (the
  exposed radiance less 1 per channel) and `bloom_tap_weight` (the 9-tap Gaussian's weights, which sum to one);
  `bloom/bloom.slang` uses them, its blur unrolled into the straight-line sum in the order it had
  (`bloom_adds_energy_around_bright_sources` and the clouds' tests pass as they did; `post_reload.rs` edits the bright
  pass's new call).
  `tests/bloom_filter_test.slang` checks both, and the weights' sum, per case of `vectors/bloom_filter.json` (17).
- `bloom.slang`'s three fragment entries get SPIR-V rows: BeschleunigerBallett draws the same bright pass and blurs.

### Changed (2026-11-27, exposure in both renderers: BeschleunigerBallett plan C5)

- **One exposure module for both renderers.** `shaders/common/exposure.slang` holds the histogram's constants,
  `exposure_luminance`, `histogram_bin`, `bin_luminance`, `exposure_target_ev`, `adapt_exposure_ev` and
  `exposure_scale`, which `histogram/histogram.slang`, `tonemap.slang` and `bloom.slang` import instead of their own
  copies; the WGSL computes what it did (`tests/histogram.rs`, and `tests/histogram_constants.rs`, which reads the
  constants from the module now, pass unchanged). `tests/exposure_test.slang` runs every function once per case of
  `vectors/exposure.json` (22 cases, `scripts/shader_model_post.py` and `shader_vectors_post.py`), on lavapipe here
  and as SPIR-V in BeschleunigerBallett, and the copy gate owns the module's names.
- `histogram.slang`'s three kernels get SPIR-V rows: BeschleunigerBallett's auto exposure binds them as they are, with
  the two-float `[adapted EV, target EV]` buffer its post pass reads.

### Added (2026-11-27, the NSIS setup pilot: ANTfrastructure CON302)

- **A per-machine NSIS setup beside the MSI and the MSIX**, `kataglyphis_cli-<VERSION>-<x64|arm64>-setup.exe`, built
  from the portable bundle by the hub's `Invoke-NsisPackage` (`Build-Windows.ps1 -SkipNsis` turns it off; the GPU
  candidates do). Its Start-menu shortcut starts `gui`, and so do the MSI's (`Arguments='gui'`) and the MSIX's
  (`uap10:Parameters="gui"`) from now on. The x64 setup refuses ARM64, an installed MSI of OxidANT stops it, and an
  upgrade replaces the old install in place.
- **The setups are signed by a throwaway test certificate made for each build**, so Windows names an unknown
  publisher until the real certificate exists. The password stays in the environment.
- The bundle, and with it the portable zip and the setup, ships the VC++ runtime's notice in
  `licenses\msvc-runtime\`, and the setup's licence page names it. The MSI and the MSIX do not carry it yet.
- The build grades the setup with the licence, ONNX Runtime and MSVC runtime gates; the x64 lane installs, upgrades,
  runs and uninstalls it on the bare runner (`Test-NsisSetup.ps1`), and the hub's arm64 device job does the same for
  the arm64 setup. The release collects `*-setup.exe`. `NsisSetupWiring.Tests.ps1` pins the wiring.

### Added (2026-11-27, WebP textures: BeschleunigerBallett plan B5)

- **Both renderers read WebP.** `kataglyphis_assets` turns on `image`'s `webp` feature (pure Rust: `image-webp` 0.2.4
  and `quick-error` 2.0.1, both already in `Cargo.lock`), so `image_decode` reads lossy and lossless WebP, alpha
  included, told by its `RIFF....WEBP` signature, else the MIME type `image/webp`, else the extension, and expanded to
  RGBA8 as the other formats are (RGB to RGB1). glTF's `EXT_texture_webp` is accepted as required and as a texture's
  only source; its image is preferred over the core `source`, after a `KHR_texture_basisu` one
  (`gltf_images::ImageExtension::PREFERRED`), and one that does not decode falls back to the next with a warning, in
  `load_flat` and the WebGPU renderer's import alike. gltf 1.4.1 has no type for the extension (its
  `allow_empty_texture` feature only allowlists the name), so its JSON is read as basisu's is. An OBJ's `.webp` map
  decodes too, and `obj_to_glb` packs it as `image/webp`.
- Fixtures: `ramp.webp` (`basis.rs`'s 32x32 ramp, lossless, 126 bytes) and `ramp_alpha_lossy.webp` (quality 80 with
  an alpha ramp, 228 bytes), which `.gitignore` names, `cube_webp.gltf` (the WebP the only source) and
  `cube_webp_fallback.gltf` (the WebP over a red PNG).
- The C++ bridge's runtime graph grows from 60 to 62 packages on all five bridge targets, which BeschleunigerBallett's
  budget follows. The wasm32 renderer, with both crates, grows by 231,082 bytes after `wasm-opt -Oz` (10,749,340 to
  10,980,422, 2.1 %, against BeschleunigerBallett's 12 MiB budget).

### Changed (2026-11-26, texture ingest step 3, native blocks: BeschleunigerBallett plan B5)

- **`load_flat` hands a KTX2 over as the blocks the engine's device samples.** `LoadOptions::blocks`
  (`levels::BlockSupport`: BC, ETC2, ASTC 4x4 and the device's longest side; the default samples none, so every chain
  stays RGBA8) arrives from the bridge's new `GltfLoadOptions::blocks`. A Basis payload transcodes once to BC7, else
  ETC2, else ASTC 4x4 (`basis::levels_of_ktx2`, the WebGPU renderer's order), and a stored BCn KTX2 keeps its blocks
  (`levels::ktx2_chain`), where the base is whole 4x4 blocks and a level of whole blocks fits the side
  (`levels::first_block_base`, the rule of the renderer's `base_candidates`); otherwise either decodes to RGBA8 as
  before. A block chain keeps the levels the file has. PNG, JPEG and the other decoded formats stay RGBA8, and a stored
  ETC2 or ASTC KTX2 is still refused, so its core `source` loads: no CPU decoder for ETC2 exists here. A decode leases
  its block chain's bytes from the 1 GiB budget when it keeps blocks. `levels::Rgba8Chain` is `levels::TextureChain`,
  tagged with its `ChainFormat`, its `texels` now `bytes`; the bridge's `GltfTexture` gains `format`
  (`GltfTextureFormat`, 0 to 6 in `ChainFormat`'s order) and its `rgba8` is `data`.
- Measured in release on an aarch64 WSL host with 6 CPUs, three runs each: `Colosseum-gltf` (69 PNG and JPEG images)
  is unchanged, 760 MiB of RGBA8 chains and a 1287-1296 MiB peak in 0.69-0.81 s. The same images as UASTC KTX2 (a
  local measurement build, 191 MB of files) made 760 MiB of RGBA8 chains and peaked at 1363-1416 MiB in 0.66-0.71 s;
  for a device sampling BC, ETC2 or ASTC they are 190 MiB of blocks and the load peaks at 711-714 MiB in 0.66-0.90 s.
- **The WebGPU renderer shares a texture's base and stored blocks instead of copying them.** A `LevelChain`'s levels
  are `texture_stream::LevelBytes`: the chain's own, or the image's RGBA8 base or one of its stored mips behind the
  `Arc` the scene holds. `levels::mips_below_base` replaces `generate_mips` and leaves the base to the caller.
- **Both renderers decide a block upload alike.** A block payload whose base is over the device's side uploads from its
  first level that fits as whole blocks, as the C++ engine's does, and decodes on the CPU only when none fits; any base
  over the side decoded before. A Basis payload on an adapter with no BC, ETC2 or ASTC transcodes straight to RGBA8
  (`straight_basis_chain`), as the C++ engine's loader does, instead of decoding its BC7.

### Changed (2026-11-26, the IBL bake leaves the sky's sun out: BeschleunigerBallett's owner decision of 2026-11-25)

- **Both renderers' bake leaves a sky's own sun out, so the directional Sun alone lights with it.** A photo sky's
  saturated disk (BeschleunigerBallett's `kloofendal_43d_clear_puresky`: 4 degrees at `aces_tonemap_inverse(1)`, 7.24,
  in a glow to 10) lit the scene a second time: a mirror facing it showed the disk, and since the path tracers'
  bounce misses read the prefiltered map, they counted it twice too. `shaders/common/sun_mask.slang`'s `find_sun`
  searches the environment's mips for the sun (the brightest 10-degree cell, centred on what outshines half of it,
  a sun only if it outshines the ring at 12 degrees three times, all in a texel's dimmest channel: the photo's
  glow saturates green and blue, and luminance put the search 7 degrees off its white disk), and `sun_masked`
  brings every channel within 10 degrees down to that ring's. `ibl.slang` draws the environment twice around the
  new `fs_find_sun`, whose 2x1 result the second `fs_equirect_to_cube` or `fs_skybox_to_cube` reads at binding 4
  (`source_resolution.y` 1). It searches the sky, not the Sun's direction: that photo's sun sits 11 degrees from the
  default Sun. A clamp would have cut the two sunlit clouds below it, which saturate alike. An `.hdr`'s sun is left
  out the same way, and the gradient, a constant sky or a bright half keep everything. The drawn sky keeps its sun.
  On that photo the search lands on the disk with a contrast of 12.5, a mirror facing it reads a luminance of 1.34
  for 7.24, and an upward surface loses about a sixth of its sky light (the Rust bake's irradiance: 0.291 to 0.240).
- **`IblEnvironment::read_sun_mask()`** reads the direction and ring a bake left out; `tests/ibl.rs` checks a photo's
  disk, its glow, an HDR sun at 5e4 and four skies without one, and `traced_modes.rs` a mirror facing a photo's sun
  in every mode. `a_small_sun_gives_the_same_irradiance_at_any_sub_texel_offset` became
  `a_small_sun_is_found_and_left_out_at_any_sub_texel_offset`: the supersampling it guarded now decides whether the
  search finds the sun.
- **A vector kernel for `sun_mask`**: `tests/sun_mask_test.slang`'s sky is one radiance with one disk, so `find_sun`
  and `sun_masked` meet `scripts/shader_model_sun.py` on both targets. `check-shared-shader-copies.py` fails a
  private search, mask or `SunMask`.
- **The ray tracer's miss returns black at depth 1**, which the sky pass draws over as before; `sky_with_sun` is
  gone. `cs_ray_trace` falls from 6832 to 6782 SPIR-V instructions (6805 to 6755 fully inlined) and from 61028 to
  60489 bytes of WGSL; `cs_path_trace` keeps its 7443 and 73549.

### Fixed (2026-11-26, the browser lane on a slow runner)

- **`webgpu-demo-browser.js` bounds its page calls itself** (`CALL_TIMEOUT_MS`, 3 min) through the hub's new
  `send(method, params, timeoutMs)`: one path-traced frame on SwiftShader held the page past the default 30 s, and
  the lane failed with "Runtime.evaluate got no answer from Chrome in 30 s" on `d38dc45` as on a branch.
  `test-webgpu-demo-browser.sh` checks the bound.

### Changed (2026-11-25, one path tracer for both renderers: BeschleunigerBallett plan I11)

- **`shaders/common/path_integrator.slang` walks both renderers' paths.** `trace_path<S : ITracedScene>` takes
  the scene's closest hit, shadow rays, skies, sun, punctual lights and furnace from an interface; `TracerScene`
  (`trace_shading.slang`) implements it over `bvh_traverse`, the engine's path tracer over ray queries. NEE
  (`next_event`, `sun_sample`, `punctual_sample`, `shadowed`) is shared with the ray tracer.
- **A camera ray that misses sees the drawn sky**: `shaders/common/drawn_sky.slang`, which `sky.slang` now draws
  through, with the sky pass's cube at the lights group's binding 1 in place of the IBL environment and the sky's
  mode in `TraceFrame::lights.w`; the accumulation restarts on a new cube or mode. The procedural sky was shown
  whatever the sky pass drew. A bounce that misses reads the prefiltered map's sharpest level (the environment's
  mip 0 before), else the gradient, times the ambient strength.
- **The clouds' depth ray takes the path loop's first pass** (`PathDepth`), so `cs_path_trace` inlines one
  traversal: 7443 SPIR-V instructions instead of 8640 (7416 instead of 8601 fully inlined); its WGSL text
  grew from 69402 to 73549 bytes with the drawn sky and the integrator's small functions. `tests/tracer.rs`
  counts its one call path to `trace_closest`. The furnace traces no NEE in either renderer.
- **`IblEnvironment::environment_view()` is gone**: no bounce reads the environment cube any more.
- **The face normal shades where the shading normal turns from the viewer in the path tracers alone**: the rule moved
  from `shade_hit` into `trace_path`, so the ray-traced mode shades the authored normal as raster does, as the C++
  engine's closest-hit shader does.
- **Vector kernels for `drawn_sky` and `path_integrator`**: `tests/path_integrator_test.slang`'s scene is a floor
  under a sky, so `trace_path`, NEE and the misses meet `scripts/shader_model_path.py`'s paths on both targets.
- `check-shared-shader-copies.py` fails a private `trace_path`, NEE step, drawn sky or their records.

### Changed (2026-11-25, IBL and the occlusion map for BeschleunigerBallett's engine)

- **`ambient.slang`'s `sky_ambient<M : IAmbientMaps>` is the ambient term of every raster and ray-traced mode.** It
  takes the split sum from a renderer's baked maps when it has them, else `analytic_ambient`; `forward_lighting.slang`'s
  `ibl_ambient` and `trace_shading.slang`'s `traced_ambient` call it over their own bindings, and the engine calls it
  over its own bake. `ambient_test.slang` checks it over maps that echo their arguments, so the vectors hold which
  lookups it makes.
- **`gltf_material.slang`'s `material_occlusion`** is the occlusion rule both renderers' raster passes and tracers take.
- **The occlusion slot reaches the engine**: `FlatMaterial` and the bridge's `GltfMaterial` carry `occlusion_texture`
  (linear, sharing an ORM image's metallic-roughness slot), `occlusion_strength` and its transform rows, and uv1 bit 4.
- **`ibl.slang` is the engine's bake too**: `fs_skybox_to_cube` untonemaps a drawn skybox's cube as `sky.slang` draws
  it, one tap per source texel; it, `vs_vulkan_fullscreen` and the downsample, irradiance, prefilter and table
  entries are SPIR-V as well.

### Fixed (2026-11-25, the GGX energy fit evaluates only its cell)

- **`ggx_energy_fit` evaluates the 4 x 4 basis functions nonzero at its coordinates, not all 14 x 14.** The fit
  wrote the whole tensor product out: 28 branchy basis calls and 196 float2 multiply-adds at every call site. Since
  801b719 the web demo's path tracer in headless Chrome on SwiftShader lost its device after the ray-traced mode
  (`[ci web]`, green at 5adf124, red from d0433b1 on). `brdf_energy_fit.slang` now holds the same coefficients as
  `GGX_ENERGY_COEFFICIENTS`, indexed by the clamped cell, with `ggx_energy_weights`' four exact cubic weights; the
  function shrinks from 14,160 to 1,228 bytes of WGSL. The old basis rounded its 2/3 to f32, so `brdf.json` and
  `path_estimator.json` move by at most 1.1e-7 relative. `brdf_energy.rs` writes the new form, and two tests hold
  it: the checked-in file is the generator's output, and the cell evaluation equals the whole tensor product within
  1e-12 at every knot and between. `scripts/shader_model.py` reads the table and mirrors the cell form.

### Changed (2026-11-25, the analytic ambient in the ray-traced mode)

- **The ray tracer adds the raster's ambient term, as the C++ mode does.** `trace_shading.slang`'s `traced_ambient`
  takes `ambient.slang`'s pair: `ambient_split_sum` over the baked IBL maps, which the lights group now binds
  (irradiance, prefiltered, BRDF LUT and a clamping sampler; the 1x1 stand-ins without an environment), or
  `analytic_ambient` without one, times the ambient strength and the occlusion map, which `shade_hit` now samples.
  A ray-traced shadow is sky-lit instead of black. `TraceFrame.lights.z` carries the prefiltered map's top mip.
  `traced_lights.rs`' `the_ray_traced_ambient_is_the_rasters_with_and_without_an_environment` holds the card to the
  raster's radiance within 3 % either way; `ray_traced_shadows_land_where_the_raster_shadows_are_and_take_its_ambient`
  replaces the black-shadow assertion, and the browser check marks the ray tracer's shadow as darker than forward's
  (whose cascades keep 35 % of the sun) and not black.

### Changed (2026-11-25, shared shadow and lighting Slang: BeschleunigerBallett plan I10)

- **Both renderers' shadows, lighting composition, G-buffer and cloud upsample are shared Slang under
  `shaders/common/`**:
  - `cascade_visibility.slang`: `select_cascade`, `cascade_hit`, `cascade_bias`, `cascade_depth_slope` and
    `cascade_visibility` over `shadow_pcf.slang`. The WebGPU pass keeps its retry of coarser cascades.
  - `punctual_shadow.slang`: `punctual_shadow_visibility`, the five-tap cube shadow behind `IPunctualShadowTaps`,
    and `punctual_shadow_face_coord` for this renderer's 2D face array.
  - `surface_lighting.slang`: `SurfacePoint`, `surface_f0` and `surface_lighting`, which shadows the sun by
    strength and adds the punctual, ambient and emissive terms.
  - `gbuffer.slang`: `gbuffer_pack`, `gbuffer_unlit` and `gbuffer_unpack`. The C++ engine now writes this layout
    (owner rule 2026-11-19).
  - `cloud_upsample.slang`: `half_texel_depth` and `cloud_upsample` behind `ICloudUpsampleTexels`.
- **The shadow maps' NDC-to-uv conversions follow the target**: `forward_lighting.slang` takes both through
  `fullscreen_ndc_to_uv` and the depth slope's y sign from the new `fullscreen_ndc_uv_y_sign`. The emitted WGSL
  computes what it did.
- **Five new vector kernels and one extended**: `tests/<module>_test.slang` and `tests/vectors/<module>.json` for
  `cascade_visibility`, `punctual_shadow`, `surface_lighting`, `gbuffer` and `cloud_upsample`. Each generic runs
  over a kernel-local stand-in for its interface. `fullscreen`'s kernel checks the new sign against its mapping.
  `shader_vectors.rs` reads a generic's name before its `<T : I>`.
- **`check-shared-shader-copies.py` covers the new modules**: a private NDC-to-uv conversion (`0.5 - p.y * 0.5`,
  `p.xy * 0.5 + 0.5`), the cascades' depth bias, a `PunctualShadow` or `SurfacePoint` record, a dielectric f0
  (`trace_shading.slang` and `path_estimator.slang` now call `surface_f0`), the G-buffer's unlit sign, or a second
  definition, generic ones included.

### Changed (2026-11-25, shared material Slang: BeschleunigerBallett plan I9)

- **`shaders/common/gltf_material.slang` holds the glTF material rules both renderers sample with**: `transform_uv`
  (KHR_texture_transform), `normalize_or`, `tangent_space_normal` (z rebuilt from xy for a two-channel BC5 map),
  `apply_normal_map`, `mirror_sign`, `normal_transform` (the cofactor, so the C++ push constants carry only the
  model matrix), `material_metallic` (held in [0, 1]), `material_roughness` and `alpha_masked_out`. `forward.slang`,
  `bvh_traverse.slang` and `trace_shading.slang` call it; their copies went (the tracer's MASK test is
  `hit_masked_out`). Its vector kernel `tests/gltf_material_test.slang` checks every function on both targets, and
  `check-shared-shader-copies.py` fails a private copy, a BC5 rebuild, a texture transform or a tangent frame.
- **MASK is an explicit alpha mode plus cutoff in every pass** (owner rule 2026-11-19): `shaders/common/alpha_mode.slang`
  holds `ALPHA_OPAQUE`, `ALPHA_MASK` and `ALPHA_BLEND` as `static const int` lines, which
  `kataglyphis_render_core::shader_limits` reads at compile time and the C++ engine includes; the tracer's flags
  re-export them, the forward pass packs the mode into `material_flags.z`, `FlatMaterial::alpha_mode` carries the
  `AlphaMode` (it replaces `alpha_blend`) and the bridge's `GltfMaterial::alpha_mode` its code.

- **AMD's MIGraphX plugin registers through the hub's shared policy** (ANTfrastructure CON231). The exact
  `ort_plugin_eps.rs` asset decides the module path and the once-per-process registration;
  `ort_plugin.rs` only binds it to ort rc.15 (typed `GetEpDevices`, `AppendExecutionProvider_V2`). A
  registration another library of the process made is still used. Changed: an `ORT_AMDGPU_EP_ROOT` without
  the module now fails instead of falling back to a module beside ONNX Runtime. On the RX 9070 XT the
  detector runs on `MIGraphX` with detector parity against the CPU.

### Added (2026-11-25, single-source limits and complete layout gates: BeschleunigerBallett plan I7)

- **`shaders/common/limits.slang` is the one home of the cascade count and the PCF radius.** It holds only
  `static const int` lines, so `forward_lighting.slang` imports it, `kataglyphis_render_core::shader_limits` reads
  it at compile time (`CASCADE_COUNT`, `MAX_PCF_RADIUS`; `shadow_settings` re-exports them) and the C++ engine
  includes it. A test fails a shader or a Rust constant that gives either a literal value of its own.
- **Every GPU-bound `Pod` struct is checked against the struct naga lays out from its generated WGSL**: offsets and
  sizes of its fields, padding aside, and its total size against the span (`render::pod_layout`, one `wgsl_layout`
  test beside each struct). `every_pod_struct_is_checked_against_its_wgsl` fails a `Pod` struct of any crate, its derive
  wrapped, behind `cfg_attr` or an `unsafe impl`, with neither a check nor a named reason (vertex attributes, `u32`
  records, atomic counters); `BvhNode`'s two halves are pinned against `bvh_traverse.slang`'s `load_node`.

### Fixed (2026-11-25, found by the layout table: BeschleunigerBallett plan I7)

- `gpu_occlusion`'s `CullParams` was 152 bytes against the shader's 144 B `CullParams` (eight bytes of padding too
  many after `primitive_count`); it ends at the span now.

### Added (2026-11-24, glTF cameras and scene framing through the bridge: BeschleunigerBallett plan B9)

- **The framing moved into `kataglyphis_render_core`, and the engine frames through it.** `framing.rs` (with
  `orbit_camera::OrbitCamera` and `fly_speed`, which `scene::camera` and `scene::fly` re-export) takes
  `SceneCamera`s posed in world space instead of a `CpuScene` and `SceneMeta`, so it no longer reaches winit; the
  renderer's `app::framing::frame` adapts its scene to it and frames as before. `frame_for_cpp` is the engine's
  owner rule: a scene with a camera starts at it, one the engine's fixed pose would need a far plane past
  `NEAR_FAR_RATIO` near planes for is fitted to its bounds, and every other scene keeps the fixed pose; `CppPose` is
  the C++ camera's convention (the orbit's yaw + 180 and -pitch, clamped to its 89 degrees).
- **`flat::FlatModel` carries the file's cameras, the active one and its credit.** `FlatCamera` is a camera at its
  node's world pose; `active_camera` indexes the one `scenes[scene].extras.active_camera` names; `credit` is
  `asset.copyright`, else the `Attribution:` and `License:` lines of AssetANT's `ATTRIBUTION.txt` beside the model
  (`scene_meta::credit`: a regular file, its first 64 KiB, a byte-order mark dropped), which credits an OBJ too; a
  GLB's JSON length no longer overflows `20 + length` on wasm32. `SceneMeta` moved to `kataglyphis_assets::scene_meta`.
- **The bridge's `GltfModel` has `cameras`, `active_camera`, `credit` and the vertices' `bounds`, and `frame_scene`
  answers with a `SceneFraming`** (eye, yaw, pitch, field of view, clip planes, fly speed and shadow distance);
  `CameraPose` names its planes `near_plane` and `far_plane`, since windows.h defines `near` and `far`.

### Changed (2026-11-24, texture ingest in Rust: BeschleunigerBallett plan B5)

- **The engine gets every texture as a full RGBA8 mip chain, decoded here.** `flat::FlatTexture` carries a
  `levels::Rgba8Chain` (level 0 first, packed back to back, each level halving down to 1x1) instead of the file's
  bytes, and the bridge's `GltfTexture` its `width`, `height`, `level_count` and `rgba8`. A glTF slot prefers its
  `KHR_texture_basisu` KTX2, transcoded level by level straight to RGBA8 (`basis::rgba8_chain_of_ktx2`, not through
  BC7), with the core `source` as the fallback when it fails; a BCn KTX2 is decoded (`bc_decode`), and a KTX2 chain
  shorter than full is completed by halving its last level (`levels::complete_chain`). A basisu-only texture, which
  had no slot because the engine's stb reads no KTX2, now draws textured there. Decoded images box-filter with the
  filter the WebGPU renderer always used, now `levels::generate_mips` over one shared `halve` (sRGB averaged in
  linear space, alpha and data rounded half up), so the two renderers' chains are the same bytes; the chain is built
  in one allocation sized for every level.
- **`image_decode` is the one decoder of both renderers**: PNG, JPEG, BMP, TGA, GIF, PNM and Radiance HDR (`image`'s
  `gif`, `pnm` and `hdr` features are new), told by the bytes' signature, then the MIME type, then the name's
  extension (TGA has no signature). Channels expand as stb's `STBI_rgb_alpha` does: grey fills RGB, grey with alpha
  is grey with alpha (it was red-green before), 16-bit channels keep their high byte, HDR colour is gamma-encoded
  with 1/2.2 and its alpha kept linear (`stbi__hdr_to_ldr`). `gltf_images::import_images` decodes every non-KTX2
  image through it, embedded ones included.
- **Sizes are capped before anything is allocated**: an image whose header names more than 16384x16384 pixels
  (`image_decode::MAX_PIXELS`), a KTX2 or Basis payload over it, or one declaring more levels than its size allows,
  is an error. PSD and PIC, which only the engine's stb reads, keep the file's bytes in `encoded` with an empty chain
  after the same check of their header; anything else that does not decode gets no slot, and the materials' ids are
  renumbered (`flat::renumber_slots`), instead of reaching stb.
- **Slots decode on up to eight cores** (`parallel::map`, scoped threads; in order on wasm32) under a 1 GiB budget of
  bytes in flight (`parallel::Budget`, a decode leasing its image and chain), after the scene walk, with the
  document's buffers already dropped. One image under two samplers is decoded once. `Colosseum-gltf` (69 images:
  25 at 2048², 42 at 1024², 2 at 512²) makes 760 MB of chains; `load_flat` takes 1.44-1.49 s and peaks at 1.28-1.30 GiB resident in
  release on an aarch64 WSL host with 8 cores, against 0.79-1.14 s and 745-752 MiB when it handed over the encoded
  files (three runs each), which the engine then decoded with stb on its render thread.
- **The OBJ GLB packs BMP, TGA and the other formats as stored** with their MIME type (`image/bmp`, `image/x-tga`,
  ...), which `image_decode` reads back, instead of decoding and re-encoding them as PNG; a file whose header does not
  read is left out with a warning. The `map_d` composite is still a PNG.

### Done (2026-11-24, the oxidation roadmap)

- BACKLOG's *Oxidation roadmap: this repo's steps* is closed: steps 1 to 4 are on develop, and every lane ran green
  on step 4 (f675e25), Windows and arm64 included. The shared case file for D16's CPU count is the hub's.

### Added (2026-11-24, `vision_core` for the browser: OmniAccelerANT's browser port, step 3)

- **`crates/vision_core_web` (`kataglyphis_vision_core_web`)** wraps `kataglyphis_vision_core` with wasm-bindgen for
  the browser's inference worker. `Preprocessor` takes an RGBA, RGB or BGR frame with its row stride and plane
  offset to the NCHW tensor and keeps its buffer from frame to frame; `decode` turns the model's rows into six
  numbers per detection with the class count per call; `classNames()` gives the 80 COCO names of `crates/core`'s
  synced list, so the app labels boxes without the optional flutter_rust_bridge core. A refusal throws an `Error`
  named by its kind. `vision_core` stays without dependencies and unsafe code; the wrapper denies unsafe code, with
  wasm-bindgen's export glue as its one allowance.
- **The `vision-web` step** (`scripts/linux/vision-core-web.sh`, after `fmt-clippy` in both Linux lanes) builds the
  module for wasm32 in release, replays ModelANT's `inference-v1.json` on it in node and compares every result
  with the native report of `examples/contract_report.rs`, bit for bit: the tensors, the full-size frames as RGB,
  RGBA and BGR, the decode cases, a refusal of each kind and the class names.
- `fmt-clippy` lints `kataglyphis_vision_core` and `kataglyphis_vision_core_web` for wasm32 beside the renderer. The
  crate joins the function-size scopes, the coverage floors, the CI-steps test, the licence policy and its
  staging test, `AGENTS.md` and the docs; four mutation recipes guard the BGR order, the refusal's name, the class
  and the native comparison.

### Added (2026-11-24, a second C++ bridge for AccelerANTgine's text pilot: roadmap step 4)

- **`crates/bridge_support` (`kataglyphis_bridge_support`)** holds what both C++ bridges share: `guarded()`,
  `nothing`, the per-thread log collector (`log_records`) and the bridge contract's source checks (`contract`). It
  forbids unsafe code and denies the panic lints. `kataglyphis_cxx_bridge` takes all of it from there; its bridge
  files, functions and C++ names are unchanged. The note on dropped records now names
  `kataglyphis_bridge_support::log_records` as its target.
- **`crates/accel_bridge` (`kataglyphis_accel_bridge`)**, a staticlib for AccelerANTgine, one area per file in
  `kataglyphis::oxidant::accel::<file stem>`: `text.rs` drives the GenAI generator as a pull (`new_text_generator`,
  `initialize`, `start`, `next_piece`, `cancel_handle`, `cancel`, `genai_available`, `text_intra_op_threads`),
  `diagnostics.rs` has `oxidant_version` and `take_log_records`. The last piece carries the whole answer, which is
  shorter than the pieces after a late `</think>`, for the engine's `GenerationResult::text`. A status is the C ABI's
  number, so the engine's adapters map it one to one, and `NotInitialized` is the bridge's own. The engine's
  `ExecutionProvider` values MIGraphX, XNNPACK and DNNL are refused before the library loads, and a failed load keeps
  the model loaded before, as `TextGenerator::initialize` does. Owner D3: the crate denies unsafe code and the panic
  lints, the glue cxx generates on each bridge module is its one allowance (cxx's macro cannot build under `forbid`),
  and the crates it links may hold unsafe FFI. Its own `contract.rs` holds all of this. A C++ driver built with
  `-fno-exceptions` by clang and GCC 16.2 against the staticlib and `cxxbridge` 1.0.205's output ran the tiny model
  through it on the Pi; GCC warns `maybe-uninitialized` inside cxx's generated `rust::Vec<LogRecord>` glue, as for
  BeschleunigerBallett's identical diagnostics bridge.
- **`GenaiGenerator::start` and `pull`** decode on the caller's thread for a caller without a callback. `generate`
  runs the same steps (`begin`, `step`, `end`), so both give the same tokens. A cancel ends the generation at the
  next pull, before its next token: the lock step of AccelerANTgine's `CancelFromTheCallbackEndsAfterTheCurrentToken`.
- **Parity with AccelerANTgine's engine.** `Api::check` logs each GenAI failure at error level and keeps GenAI's
  own words per thread (`genai::take_genai_failure`), so a bridge reports them apart from OxidANT's refusals, which
  leave them empty. A NUL byte in a stop string stays `InvalidOptions`, and the `<think>` split stays the one that
  replays hub CON288's cases. `ContextLengthExceeded` is refused on every path, sampled turns included (owner D7);
  before, only a greedy turn checked it.
- **The usable CPUs** (owner D16): `kataglyphis_core::config::usable_cpus` is the smaller of the affinity mask and
  the cgroup v2 CPU quota (`cpu.max`, the tightest from the process's cgroup up to the root, in whole CPUs rounded
  down, at least 1). The ORT and the text thread rules count it. A container with `--cpus 3` on a Pi 5 gives 3.
- **The GenAI search adds the loaded library's own directory** (owner D17), after the executable's and before
  `ONNX_GENAI_ROOT`, through the hub's `loaded_module.rs` (`loaded-module-rust`, an exact copy at
  `crates/text/src/loaded_module.rs`). A host such as Python finds the GenAI that ships beside its package's
  library.
- **The lists follow the new crates**: the function-size scopes, the coverage floors, the CI-steps test, the
  licence policy and its staging test, `AGENTS.md` and the docs. Eight mutation recipes guard the glue-only unsafe
  allowance, the records' bound, the early provider refusal, status 11, the seed, the loaded library's directory
  and the quota's minimum and tightest level.

### Changed (2026-11-23, one OBJ reader for both renderers: BeschleunigerBallett plan B6)

- **`kataglyphis_assets::obj` is the OBJ reader both renderers load through.** `obj_to_gltf` and `obj_glb` moved
  from the renderer into the assets crate (re-exported as `asset::obj_to_gltf`). The parser is tolerant like
  tinyobjloader, whose C++ copy BeschleunigerBallett deletes: a malformed or unsupported line is skipped and
  logged (the first eight by number, then a count, `ObjMesh::skipped_lines`), a number that does not parse or is
  not finite reads 0 so later indices keep their meaning, relative (negative) indices resolve, a bad texcoord or
  normal index drops only that attribute, and `l`/`p` lines draw nothing. A face over 2048 corners is skipped
  (the largest in any known scene has 1429), and the ear clipper gives up on a face after 64 fruitless tries per
  corner, so one hostile face cannot hang a load. Only a file without a drawable face is an error.
- **One mesh per `usemtl` run** (owner 2026-11-24): a run ends where its `o`/`g` group or its material does, and
  runs of one material are no longer merged, so Sponza keeps 385 meshes (tinyobjloader's `ObjLoader` drew 373, one per group) and its culling granularity; the WebGPU
  renderer's GLB gets the same primitives. A corner without `vn` is never shared between faces, so each face
  keeps its own flat normal, as glTF unindexes such a primitive.
- **Paths are confined like a glTF's** (owner 2026-11-24): every `mtllib` and texture goes through
  `files::confined_path`, the rule `confined_file` now shares: no drive or scheme, no root, no UNC name, no `..`
  out of the OBJ's folder, regular files only. A texture resolves beside its `.mtl`, else in that folder's
  `textures/`, as the OBJ/MTL format and tinyobjloader have it; anything else is refused with a warning. The
  GLB reads textures as regular files only, and `convert_file` copies a texture only to a place inside its
  output folder.
- **Polygons split as tinyobjloader splits them** (`obj/triangulate.rs`): a quad along its shorter diagonal, a
  larger polygon through its ear clipper, quirks included, so no scene changes its triangles. Was a fan.
- **One rule set for OBJ materials** (`obj/material.rs`, owner 2026-11-19): `d` below 1 or `Tr` above 0 is BLEND,
  a `map_Ke` without any `Ke` glows at factor 1 (an authored `Ke 0 0 0` stays dark, `ObjMaterial::emissive` is an
  `Option`), no `Kd` is white, no `Pr` and no `Ns` is roughness 1, a `map_d` is a MASK at 0.5. A `d` wins over a
  `Tr` of the same material, and only the winning bump directive's `-bm` counts.
- **`obj::load_obj_flat`**: an OBJ as `flat::FlatModel`, one range per run with its own vertices and generated
  tangents, every texture as the file's bytes (no re-encode: the engine's stb reads BMP and TGA), and `map_d` in
  the new `FlatMaterial::alpha_texture`. The bridge's `load_gltf_flat` dispatches `.obj` to it by extension, in
  any case, and carries `alpha_texture` (-1 for glTF). `tests/obj_flat.rs` fuzzes it with proptest over mutated
  card, cube and hostile seeds (not-finite numbers, paths out of the folder, 40 materials, a 300-gon) and polygons
  around the corner cap: the successor of BeschleunigerBallett's `obj_parsing_fuzz_test`.

### Fixed (2026-11-24, the docs match the tree, and no host name)

- **The docs audit's stale and wrong facts are fixed.** The CLI runs with `-p kataglyphis_cli`, the x64 and arm64
  lanes set five `KATAGLYPHIS_REQUIRE_*` flags, counts that went stale are gone, the README's complexity workflow
  gates, `windows.md` and `ci.md` agree on `Invoke-WindowsLane.ps1`, and `packaging.md` runs `Build-Windows.ps1` in
  the image. `text.md` lists every `TextError` and how to add a kind.
- **No tracked file names the test machine.** The docs say "the test Pi", the ObservANT tests use `catcam`, and
  `synthesise.py` still writes its scenarios byte for byte.

### Added (2026-11-24, a preprocess and decode crate without ORT: roadmap step 1)

- **`crates/vision_core` (`kataglyphis_vision_core`)**, without dependencies, ORT, tract or environment reads, takes
  `preprocess.rs`, `postprocess.rs`, `ImageMapping` and `Detection` out of `kataglyphis_inference` and
  `kataglyphis_core`, which re-export them under their old paths (`person_detection::preprocess`,
  `person_detection::postprocess`, `detection::Detection`). It forbids unsafe code and denies the clippy panic lints,
  as `kataglyphis_render_core` does, so a bridge can link it for AccelerANTgine's detector.
- **`preprocess_frame_into`** takes a strided RGB, BGR or RGBA `Frame` (row stride, 0 for packed rows, and plane
  offset) and refuses what `yolo_math.cpp:331-346` refuses: a zero-size frame or input, a stride shorter than a row,
  a last row past the buffer and every size past `checked_mul`, each a variant of the typed `PreprocessError`. The
  packed-RGBA functions the detector calls stay, on top of it.
- **`parse_yolo_like_detections` takes the class count per call** (the detector passes the 80 COCO names) and fails
  with the typed `DecodeError`; a value count past `usize` is an error, no longer an unchecked product.
- **The contract cases replay on their raw bytes.** `tests/contract.rs` hands each tensor case's bytes, stride and
  offset included, to `preprocess_frame_into` instead of a repacked RGBA copy; the four full-size frames match their
  SHA-256 bit for bit, and so do their RGB frames read as BGR with red and blue swapped; the decode cases take the
  class count from the contract's `class_range`.
- **`tests/preprocess_proptest.rs`** is AccelerANTgine's `Test/fuzz/preprocess_fuzz.cpp` as a proptest: 2048 frames of
  any claimed geometry, and whatever the entry point accepts equals the slow nearest-floor sampler bit for bit.
- The five `consumer.oxidant-inference-*` mutation recipes follow the code into the new crate, and four new ones
  guard the BGR swap, the last-row bound, the stride bound and the class count. The crate joins the function-size
  scopes, the coverage floors (90 %, measured 180 of 199 lines; inference stays at 90.6 %), the licence policy, `AGENTS.md`, `docs/crates.md` and `docs/testing.md`;
  `kataglyphis_inference` drops its `serde_json` and `sha2` dev-dependencies with the tests that moved.

### Changed (2026-11-24, typed text events for the bundled regeneration: roadmap step 3)

- **`TextEvent` is typed** (owner D12 to D14). `kind` is `TextEventKind` (`piece`, `done`, `failed`) and
  `finish_reason` is `TextFinishReason`; `done` carries `thinking_chars`. A failed turn, the wordless reply's
  `no_answer` included, ends the stream with a `failed` event whose `TextFailure` holds a `TextFailureKind` (one
  variant per `TextError::kind`, plus `NoAnswer`), the English message and the HTTP status of `endpoint_status`,
  instead of an `AnyhowException` reading `kind: text`. **A Dart caller reads `event.failure`**; `text_embed` keeps
  its `kind: text` error.
- **`default_score_threshold()`** gives the bridge the 0.25 of hub CON235, where OmniAccelerANT's webcam slider
  starts, and **`detector_latency_json(rgba, width, height, runs)`** times `detect_rgba` after five warm-up runs and
  returns the `{"p50_ms":..,"p95_ms":..}` line of the app's `--detect-latency`, which loses its Dart loop.

### Changed (2026-11-23, one sentence for a reply without words: roadmap step 2)

- `GenerationResult::no_answer(budget_knob)` in `kataglyphis_text` words a reply that has no words: "the model gave
  no answer (finish_reason ...)", with the thinking count and the ways out when it only thought, the budget setting
  named only when the budget cut it. A cancelled run owes no answer and gets `None`. ObservANT answers through it
  with `llm_max_new_tokens`, byte for byte as before (502 whole, the `error` line streamed). The app's
  `text_generate` ends such a stream with the error kind `no_answer` instead of a blank `done`, which
  OmniAccelerANT words in English and German at its next regeneration (owner D13).

### Fixed (2026-11-23, the analytic ambient counted the sun twice)

- **`analytic_ambient` takes no sun disk** (BeschleunigerBallett review of the Phase 7 ambient term). Its reflection
  added `sun_disk` on top of `brdf_direct`'s GGX lobe, which already carries the sun, and after the shadow, so a glossy
  surface inside the sun's shadow kept the sun's glint and halo; the smooth gold vector case read 0.778 in red, 0.184
  without the disk. The function drops its `towardsSun` and `sunIntensity` arguments, `ibl_ambient` calls it so, and
  `ambient.json` loses those two inputs. The procedural sky's IBL bake (`EquirectImage::sky`) never held the disk.
  `forward_ambient.rs`' `the_analytic_ambient_adds_the_sky_and_no_sun`: a smooth white metal card mirroring the sun,
  without an environment, gains no more from the Ambient than the brightest sky radiance.

### Changed (2026-11-23, one set of defaults: the Sun's ranges and sanitize)

- **`kataglyphis_render_core::sun`** has the Sun's editor ranges (`DIRECTION_RANGE` per axis of the way the light
  travels, `COLOR_RANGE`, `RADIANCE_RANGE` 0-50, `AMBIENT_RANGE` 0-2), which the Sun and Sky tabs read, and
  `SunSettings::sanitized`: each field clamped, a NaN or infinity at its default, a direction that clamps to zero
  straight up (BeschleunigerBallett BACKLOG "One set of defaults: the Sun, the wind and F5", owner 2026-11-20).
- **The bridge**: `setting_ranges()` reports them (`SunRanges`), `sanitize` applies `sanitized` to the Sun, which it
  passed through before. `SunSettings::direction` points towards the Sun in both engines now: the C++ editor's field
  took that convention, and both editors still show the way the light travels.

### Added (2026-11-23, the analytic ambient term shared with the C++ engine)

- **`shaders/common/ambient.slang`** (BeschleunigerBallett BACKLOG "An analytic ambient term with an Ambient slider",
  plan C4 stage 1): `ambient_split_sum`, the split sum's combine of an irradiance and a reflection by `brdf_direct`'s
  compensated albedo, and `analytic_ambient`, the procedural sky's hemisphere irradiance and its reflected gradient and
  sun disk blurred towards it by roughness squared. They are `forward_lighting.slang`'s former `ibl_ambient` body,
  which now calls them (`forward.wgsl` computes the same values), and the C++ forward, deferred and closest-hit
  shaders call `analytic_ambient` from the pin that carries it. The tracer's ray-traced mode, which the C++ mode
  lights, takes no ambient term yet.
- `tests/ambient_test.slang` and `tests/vectors/ambient.json` (15 cases, both functions, both sides of the sky's
  horizon and the gain's floor), with `sky_model.slang`'s three functions in `scripts/shader_model.py`;
  `shader_vectors.rs`' `ambient_kernel_meets_its_vectors`.
- `scripts/check-shared-shader-copies.py` fails a second definition of `ambient_split_sum` or `analytic_ambient`.

### Fixed (2026-11-22, a skin mirrored by its joints keeps its triangles' fronts out)

- **A skinned triangle whose joints mirror space is reversed at load** (BeschleunigerBallett BACKLOG "A skin mirrored by
  its joints keeps its triangle winding"). Since the rest-pose bake only the tangent sign flipped, so such a skin drew
  inside out wherever back faces are culled. `skin::rewind_mirrored_triangles` reverses a triangle when the blended
  joint matrix has a negative determinant at two or three of its corners, at the joints' rest pose; a triangle split
  one to two follows the majority, as each corner's tangent sign follows its own. `load_gltf` winds every skinned
  primitive so, which the raster's upright pipelines and the tracer read, and `load_flat` before it bakes the pose, so
  the C++ engine gets it too. An animation that turns a joint's mirror on or off keeps the rest pose's winding.
- `crates/assets/tests/assets/skinned_mirrored.gltf`: two single-sided cards facing +Z, the left one placed by a joint
  scaled -1 in X. Tested in `tests/flat.rs` (the bake and the scene), `skin.rs` (the majority), the tracer's
  `tests/cpu.rs` (merged and animated) and `tests/mirrored.rs`, where the raster culled the left card as a back face.

### Added (2026-11-22, a VSync switch in the Rust renderer)

- **The Renderer tab's DISPLAY section and the Render menu switch VSync** (BeschleunigerBallett BACKLOG "A VSync
  switch in the Rust renderer", plan X15's remainder), as the C++ engine's do since BeschleunigerBallett 86589d6c: on,
  the default, presents Fifo; off picks Mailbox, then Immediate, else Fifo from the surface's capabilities
  (`context::present_mode`). `RendererSettings::vsync` is the context's (`GpuContext::vsync`, `set_vsync`), so
  `RendererSettings::of` and `apply` take the `GpuContext` beside the renderer. A switch reconfigures the surface once
  the frame in flight is presented, as a suboptimal acquire does, since configuring a held surface fails. A browser
  canvas offers Fifo alone: `HostCaps::vsync` is off there and the switch stays on, disabled. The camera GUI
  (`crates/gui`) keeps its fixed Fifo.
- VSync stays out of the bridged `SceneSettings`, which carries the scene sections both editors share field for field;
  the C++ engine keeps it in its renderer settings, on by default as here.

### Changed (2026-11-23, target-neutral WebGPU passes and a Slang histogram)

- **The IBL bake takes `fullscreen_vs`** (BeschleunigerBallett BACKLOG "Make OxidANT's WGSL-only passes
  target-neutral, and probe workgroup atomics", plan I12): its own triangle mapped uv (0, 0) to clip y +1, the top row
  in WebGPU and the bottom row in Vulkan, so a SPIR-V build would have mirrored every cube face and the BRDF LUT. The
  WGSL interpolates the same uv as before. `ssao.slang` and `gpu_cull.slang` took `fullscreen_ndc_to_uv` with the
  leaf modules. Only the forward pass's two shadow lookups still convert NDC by hand, which the shared shadow Slang
  replaces.
- **`histogram.wgsl` is generated** from the new `shaders/histogram/histogram.slang`: the bins and their per-workgroup
  copy are `Atomic<uint>`, which slangc 2026.17 emits as `atomic<u32>` (`InterlockedAdd` does not compile for WGSL).
  The kernels keep their names, bindings, workgroup sizes and arithmetic; `tests/histogram.rs`,
  `tests/histogram_constants.rs` (now reading the Slang constants) and the auto-exposure tests pass on wgpu, and
  `shader_export.rs` no longer exempts the file from the hand-edit check. Every WGSL file under `src/shaders/` is
  Slang-emitted now. The current EV's NaN check, `x == x` in the hand-written WGSL, is `hdr_safe.slang`'s new
  `is_finite` (the exponent bits, which a compiler assuming finite floats cannot fold away); the vector kernel checks
  it on NaN, both infinities and the largest finite float, and the copy gate fails a self-comparison.

### Changed (2026-11-23, one camera ray for both renderers)

- **`common/camera_ray.slang`** (BeschleunigerBallett BACKLOG "`camera_ray.slang` for the seven camera-ray copies",
  plan I8): `camera_ray(clip_to_world, ndc)` returns the ray from the near plane to the far plane (origin, unit
  direction, length) and `camera_ray_through_pixel` the one through a pixel. It replaces `trace_shading.slang`'s
  `camera_ray` (now `pixel_ray`, a thin wrapper), and the near/far unprojections in `sky.slang` and
  `cloud_march.slang`; BeschleunigerBallett's ray-generation shader, path tracer (camera and cloud-depth rays) and
  cloud compute pass take it too, so its traced camera rays start at the near plane (owner 2026-11-19). The Rust
  arithmetic is the same, so no frame moves here. A vector kernel (`tests/camera_ray_test.slang`, SPIR-V and WGSL)
  checks it on Vulkan-style perspective, lens-shifted and orthographic cameras, its pixel ray against an NDC of the
  kernel's own per target; the copy gate fails a hand-written unprojection, also one split over two statements.

### Changed (2026-11-23, shared Slang leaf modules)

- **Five leaf modules own what the shaders used to copy** (BeschleunigerBallett BACKLOG "Shared Slang leaf modules",
  plan I8): new `common/constants.slang` (`PI`, `MIN_ROUGHNESS`), `common/hdr_safe.slang` (`HDR_MAX` and `hdr_safe` with
  the bit-test NaN check) and `common/trace_constants.slang` (`TRACE_TMIN`, `TRACE_TMAX`, `TRACE_SURFACE_OFFSET`,
  `TRACE_LIGHT_SPAN`); `aces.slang` gains the coefficients as `ACES_A` to `ACES_E` and `aces_tonemap_inverse`, which
  replaces `sky.slang`'s `untonemapped`; `fullscreen.slang` gains `fullscreen_ndc_to_uv`. Copies replaced: `brdf.slang`'s
  `PI` and `MIN_ROUGHNESS`, `ibl.slang`'s `PI`, `volumetric_clouds.slang`'s `CLOUD_PI`, `forward.slang`'s 0.045,
  `HDR_MAX` in `forward_lighting.slang`, `sky.slang` and `bloom.slang` (each now ends in `hdr_safe`, which adds the NaN
  and negative clamps), `trace_shading.slang`'s `TRACE_*` and private `hdr_safe`, its `1 - 1e-4` light span, and the
  hand-written WebGPU NDC-to-uv in `ssao.slang` and `gpu_cull.slang`. Every value stayed: `traced.wgsl`, `ibl.wgsl`
  and `cloud_march.wgsl` emit byte for byte as before, and no golden or headless test changed.
- **Vector kernels for `hdr_safe`, `aces` and `fullscreen`** (`tests/<module>_test.slang`, SPIR-V and WGSL rows,
  `shader_model.py`, the generator, `shader_vectors.rs`), and `tests/constants_test.slang`, the SPIR-V guard of the two
  constant-only modules. `hdr_safe.json` feeds NaN, both infinities, fp16's 65504 and subnormals as bits.
- **`scripts/check-shared-shader-copies.py`**, in `pre-push-checks.sh` with the fixture suite
  `test-shared-shader-copies.sh`, fails a private copy of any of them.
- **`render::tonemap::{ACES_COEFFICIENTS, aces_tonemap, aces_tonemap_inverse}`** are the CPU twins; `clouds.rs` drops its
  `untonemapped`, and `ibl.rs`, `tests/clouds.rs` and `tests/traced_modes.rs` use them. A unit test reads the
  coefficients from `aces.slang`.

### Changed (2026-11-23, ModelANT's full-size frames replay bit for bit)

- The ModelANT pin moves to f845b60, whose `inference-v1.json` adds `digest_cases` (ANTfrastructure CON288 (e)).
  `full_size_frames_match_their_digest` builds each frame byte by byte, padding and offset included, runs the
  production stretch or letterbox and matches the tensor's samples and SHA-256 bit for bit: a 2304x1296 frame both
  ways, a frame 1279 pixels wide with rows padded to 3840 bytes, and an RGBA frame 64 bytes into its buffer. The
  `raw_decode` section is not this repo's: its detector decodes no raw head. `sha2` joins the dev-dependencies.

### Changed (2026-11-23, the think split and the fixture's refusals)

- The hub pin moves to 7b1e32d2 (ANTfrastructure CON288 (b), (c)). A late `</think>` hides the answer before it in its
  own piece (owner D5): `Answer::push` turns that text into thinking unless a stop string in it ends the reply first,
  as it would piece by piece. `answer.rs` replays the 11 cases of `think-split.json` (shown, answer, thinking, late
  closes), and two recipes guard the hiding and the stop's precedence.
- `check_request` refuses a role outside system, user, assistant and tool, a NaN or infinite `temperature` or
  `top_p`, and a NUL byte in a message or a stop string. The GenAI backend refuses a prompt plus budget past the
  model's context as `TextError::ContextLengthExceeded` (kind `context_length_exceeded`, owner D7), which ObservANT
  answers with 400. The fixture replay passes `temperature` (the hub's `"NaN"` as a float NaN) and `stop`.

### Changed (2026-11-22, the endpoint reader follows owner decision D8)

- The hub pin moves to 44d37673, whose `openai-stream-lines.json` holds 22 cases (ANTfrastructure CON288).
  `parse_stream_line` fails the stream on any non-null `error`, `false`, `""` and `{}` among them, with the
  message or else the error's JSON, and on a chunk that is not an object; `StreamEvent::Finish` keeps the raw
  `finish_reason` beside the mapped `FinishReason`; a usage event needs both counts as whole, non-negative numbers,
  a whole-number float among them. The endpoint backend stops reading at `[DONE]`, so a late line no longer fails
  a finished reply (`nothing_after_done_is_read_so_a_late_line_cannot_fail_a_finished_reply`), and three recipes
  guard the falsy error, the chunk that is not an object and the stop at `[DONE]`.

### Security (2026-11-22, url 2.5.9 for RUSTSEC-2026-0592)

- `url` 2.5.8 overflowed its stack in `Url::origin()` on nested `blob:` URLs (RUSTSEC-2026-0592, 2026-11-20), and
  `cargo audit` failed every lane from then on (run 45014244922). `Cargo.lock` takes 2.5.9; nothing else moves.

### Added (2026-11-22, Criterion benchmarks for the renderer's CPU passes)

- **`crates/webgpu_renderer/benches/cpu_passes.rs`** (BeschleunigerBallett BACKLOG "Criterion benchmarks for the
  renderer code behind the bridge", plan X7): QEM taking a 32,768-triangle height field to a quarter, the tile-light
  grid of 256 point lights at 1080p, the cascade fit, and a binned-SAH BVH over 262,088 triangle boxes, each on a
  generated input whose result the bench checks first. One `[[bench]]` target, so the bench job links one more fat-LTO
  binary. `fit_cascades`, `CascadeLens`, `CascadeFit`, `build_tile_light_grid`, `TileLightGridScratch` and
  `pack_punctual_lights` are public for it. `reusable-linux.yml`'s bench history gates QEM, the tile grid and the BVH,
  which take over 100 µs; the cascade fit only warns.
- Measured once in `:latest` on the aarch64 WSL2 host (bench profile, fat LTO, one job): QEM 42.8 ms, the tile grid
  369 µs, the cascade fit 0.23 µs, the BVH 83.3 ms; the bench profile built the workspace crates in 5 min 54 s from
  warm dependencies, and the four ran in 35 s.

### Changed (2026-11-22, a skin's rest pose, baked for the C++ engine)

- **`load_flat` bakes each skinned mesh at its joints' rest pose** (BeschleunigerBallett BACKLOG "Bake the skin's
  rest pose in `flat.rs`", plan B2): a weighted vertex goes through joint world times inverse bind at the file's node
  transforms, the pose the Rust renderer uploads, so a skin whose rest pose is not its bind pose, and a gltfpack skin,
  whose inverse binds carry the dequantization, arrive where that renderer draws them; an unweighted vertex keeps the
  mesh's space. The skinned node's own transform stays ignored (owner rule 2026-11-19;
  `a_skinned_node_keeps_its_bind_pose_and_a_plain_one_moves` unchanged); its light, which glTF does not exempt,
  follows that transform now. `joint_matrices`, `skin_vertex`, `Pose` and `normal_matrix_of` moved from the tracer and
  `render::bounds` into `kataglyphis_assets::skin`. `load_flat` reads inverse binds now, so `accessor_check` refuses
  one that is not a float MAT4 inside its view.
- **The Rust renderer stops applying a skinned node's transform to unweighted vertices.** The loader gives a skinned
  `CpuPrimitive` the identity transform, the raster's animation no longer moves a skinned primitive's model to its
  node, and the tracer poses a deformed skin's unweighted vertices by the primitive's own transform, not the animated
  node's. A fully weighted skin is bounded by its joints' boxes alone; the model's box, which a gltfpack skin's integer
  positions make 16,383 units wide, joins them only for a primitive with an unweighted vertex.
- Tests: `tests/flat.rs` bakes a skinned triangle through a turned, lifted joint over a doubling inverse bind and
  through a mirroring one, keeps its unweighted vertex and its node's light, gives the scene's skinned primitive no
  node transform, loads `skinned_bar_quantized.gltf` (gltfpack's skin: u16 positions, the dequantization in the
  inverse binds) within the quantization step of `skinned_bar.gltf`, and refuses four malformed inverse-bind
  accessors; `skinned_bounds.rs` and the tracer's CPU tests move a skinned node over unweighted vertices and nothing
  follows, and `skinned_bounds.rs` bounds a fully weighted cube by its joint, at upload and animated. The fixture joins
  the fuzz seeds.

### Added (2026-11-22, KHR_mesh_quantization)

- **gltfpack's output loads in both loaders** (BeschleunigerBallett BACKLOG "KHR_mesh_quantization", plan N4).
  `KHR_mesh_quantization` is accepted as required, and POSITION, NORMAL, TANGENT, TEXCOORD_n and the morph POSITION,
  NORMAL and TANGENT deltas are read in every integer format it allows by `attributes::read_f32`, which honours
  `normalized` (c / max, the signed minimum clamped to -1) and reads any other integer as its value; gltf 1.4.1's
  readers took them for floats. `accessor_check.rs` admits those formats whether or not a file declares the
  extension, and still refuses an unnormalized integer normal or tangent, an unsigned one and u32 attributes. A file
  that does not use the extension reads a u8 or u16 TEXCOORD normalized whatever its flag, as gltf's reader did (core
  glTF allows them only normalized; `a_core_file_reads_unsigned_texcoords_normalized_whatever_their_flag`). The
  C++ engine reads them through `load_gltf_flat` unchanged.
- Tests (`tests/flat.rs`, `mod quantization`): `cube_quantized.gltf`, `cube.gltf` in gltfpack's layout (u16 positions
  under a dequantizing node scale and translation, i8 normals and u16 texcoords normalized, strides 8 and 4), matches
  its float twin within the quantization step through `load_gltf` and `load_flat`; each integer type decodes,
  normalized and not, as positions and texcoords, and i8 and i16 as normals, tangents and morph deltas; the formats
  the extension does not list fail. The fixture joins the fuzz seeds.

### Fixed (2026-11-22, the arm64 lane is green again: the renderer tests run on lavapipe)

- On windows-11-arm the first traced test exited `0xC0000409` since wgpu 30 (2026-10-15), with no panic and no WER
  record. The image's `cdb`, which the hub's `windows-arm-debugger-probe.yml` found, named it: four first-chance access
  violations in WARP's arm64 pixel JIT (`d3d10warp!PixelJITProcessor::ExecuteJIT`), then a fail-fast with subcode
  0x49, `FAST_FAIL_POINTER_AUTH_INVALID_RETURN_ADDRESS` (runs 44938484144 and 44948200119, WARP 10.0.26100.9818):
  Microsoft's driver, not this repo. Owner decision 2026-11-22: the renderer's entries run in a `lavapipe-renderer`
  job through Vulkan on Mesa 26.3.0's llvmpipe, provisioned by the hub's `Install-LavapipeHost.ps1`, with
  `WGPU_BACKEND=vulkan`; WARP keeps the rest. Run 44966862117: 776 passed on WARP and 847 on lavapipe, `traced_modes`,
  `traced_lights` and `ktx2` among them, 0 failed. The `parallel-renderer-tests` input goes, as WARP runs no renderer
  test now; `debugger-stack` stays for the next question to WARP.

### Changed (2026-11-22, the timed scopes are the C++ engine's)

- **`render::gpu_timing::TimedPass` scopes a frame as BeschleunigerBallett's `GpuTimedPass`**, so its
  `Compare-RendererTimings.ps1` compares like with like: the point and spot light cubes time as the new
  `PunctualShadows`, no longer inside `ShadowCascades`; the new `Main` spans whichever of `Forward`, `GBuffer` +
  `DeferredLighting`, `RayTrace` or `PathTrace` drew, from the first one's begin stamp to the last one's end, and
  takes no queries of its own; the traced kernels' scopes run through their resolve, as the C++ `RayTrace` spans its
  sky fill, so `TraceResolve` is gone. `TimedPass::nested_in()` is the C++ `GPU_TIMED_PASS_PARENTS`; the profiler
  indents a nested scope under `Main`, `dump_gpu_timings` writes the C++ export's `nested_in` object, and the auto
  render scale steers by `ForwardRenderer::gpu_frame_ms()`, the top level only (a plain sum would count `Main` and its
  scope twice). A switch of mode or raster path restarts `Main` with the scope it dropped; a
  switch that drops only scopes the frames never ran, such as an FXAA toggle, keeps it. 17 passes outgrow the
  32-bit written-stamp mask, so it is a `u64`.
- Tests: `gpu_timing`'s unit tests pin each C++ scope's twin and parent, `Main`'s span and the frame sum;
  `tests/gpu_timing.rs` times a lit cube, so every raster pass reports, checks `Main` against its nested scopes and
  times the light cubes apart from the cascades with either switch off; `traced_modes.rs` expects `Main` equal to the
  kernel's scope and no `TraceResolve`; `feature_matrix.rs` adds a point light; the frame graph's rows name every scope
  they open.

### Changed (2026-11-21, the GGX energy once per shading point)

- **`brdf_smith_k`, `brdf_direct` and `brdf_sampled` (`brdf.slang`) and `sample_bounce` (`path_estimator.slang`) take
  `energy`** (BeschleunigerBallett BACKLOG "Evaluate the GGX energy once per surface"): `ggx_energy(dot(n, v),
  roughness)`, which `brdf_smith_k` evaluated on every call, 28 basis functions and 196 float2 FMAs per light.
  `shade_surface` evaluates it once per fragment for the sun, every punctual light (`punctual_lighting` takes it) and
  `ibl_ambient`; the ray tracer once per hit, the path tracer once per path vertex for both NEE lights and the bounce.
  It is the value `brdf_smith_k` computed (`ggx_energy_coordinates` clamps n.v to [1e-4, 1] and roughness to
  [0.045, 1], as `brdf_smith_k` floored them), so `brdf.json` and `path_estimator.json` are byte-identical; the two
  kernels pass it. `ibl_ambient` branches on the environment flag, a uniform, instead of sampling the environment and
  evaluating the analytic sky for every fragment and picking by ternary. `forward.wgsl`, `traced.wgsl` and both
  kernels' WGSL regenerated. BeschleunigerBallett's callers take the parameter with the pin bump.
- Measured on aarch64 lavapipe: lavapipe's LLVM already hoisted the loop-invariant fit out of the light loop, so
  steady-state frames of a 512 x 512 plane under 0 to 64 unbounded point lights take the same GPU time (new against old
  within -2.3 % and +1.6 %, forward and deferred); a pipeline's first frame with Mesa's shader cache off took about 2 %
  less (2.02 to 2.12 s against 2.04 to 2.18 s); the render-heavy test binaries ran 4 % faster interleaved (166.2 s
  against 173.3 s over two rounds each), the renderer suite 252.7 s against 262.2 s (one run each).
- `tests/brdf.rs`' `the_energy_fit_runs_once_per_shading_point` counts `ggx_energy`'s call sites in `forward.wgsl`
  (`shade_surface` alone) and `traced.wgsl` (`direct_light`, `trace_path`); the previous WGSL fails it (`brdf_smith_k`
  and `ibl_ambient`). Handing the kernels the probe `energy` input instead fails `shader_vectors`' brdf kernel.

### Changed (2026-11-21, the flat glTF in its default morph pose)

- **`load_flat` bakes a primitive's default morph weights** (BeschleunigerBallett plan B2): the node's `weights`, else
  the mesh's, blend through `scene::blend_morph_targets` before world space, when there is one per target. The C++
  engine draws no morphs, so `cube_morph.gltf` (mesh weight 1.0, no animation) drew neutral there and lifted here.
  `gltf_loader::default_morph_weights` is the one rule for both loaders; `load_gltf` still keeps the neutral vertices
  and the weights, from which the renderer blends once. `tests/flat.rs`'
  `default_morph_weights_bake_into_the_flat_vertices_and_the_scene_keeps_them_apart` covers the mesh weight, a node
  weight that wins and a weight count that does not match, and fails when the bake moves into `load_gltf`.
- **The parser cases of BeschleunigerBallett's `GltfParseUnit` live here** (plan X5): `tests/flat.rs` gains 18 tests
  through `load_flat` (material factors and defaults, alpha modes, `KHR_materials_unlit`, dense slots whatever an
  image's bytes, every slot's colour space and `KHR_texture_transform`, a slot's UV set, a percent-encoded image URI, a
  truncated document, flat normals at a shared corner, strips and fans, an out-of-range index, `COLOR_0`,
  `TEXCOORD_1`, authored tangents, the default scene's nodes, one range per primitive, two negative scales), and
  `the_cube_flattens_into_consistent_arrays` checks the generated tangents' length and orthogonality.

### Fixed (2026-11-21, the energy compensation's review)

- **`brdf.slang`'s Smith remaps take `MIN_ROUGHNESS`, as `distribution_ggx` and the energy fit do**:
  `smith_k_analytic` and `smith_k_sampled` floor the roughness, and `brdf_smith_k` floors it once for the lobe and its
  gain. Below 0.045 the remap masked the lobe less than the floor's gain assumed, so a white metal at roughness 0
  returned 1.21 of a uniform sky at n.v 0.01 (1.65 at 0.003). No frame changes: every caller clamps the roughness
  first. `brdf.json`'s two floor cases now hold for every output, and a white metal at roughness 0 seen at n.v 0.01
  joins them; the module before the fix misses 12 of their components. The Rust f64 mirrors in `brdf_energy.rs`,
  `traced_modes.rs` and `traced_lights.rs` floor their remaps too.
- **The manifest builds BeschleunigerBallett's entries to SPIR-V**: `sky.slang`'s `vs_vulkan_main` and `fs_main` and
  `fxaa.slang`'s `fs_main`, so a change that breaks the C++ target fails here, not at the next pin.
- Docs: a refit names `generate-shader-vectors.py` beside the WGSL (`brdf_energy.rs`, the fit's header);
  `docs/shaders.md` says the vector tolerances assume correctly rounded f32 `sin` and `cos`.

### Changed (2026-11-21, FXAA on every frame by default)

- The renderer's FXAA defaults to `Always` instead of `Deferred` (owner decision 2026-11-21), as
  BeschleunigerBallett's C++ FXAA does: `FxaaMode::default()`, the editor's `RendererSettings::default()` and the
  High preset, which is the renderer's defaults, filter a forward frame on top of its 4x MSAA and the traced modes
  too. Ultra's FXAA no longer differs from High's; Low and Medium take High's, so they filter traced frames as well.
  `tests/fxaa.rs`' `fxaa_filters_forward_frames_by_default_but_not_deferred_only` replaces
  `fxaa_leaves_forward_frames_alone_unless_always`; the Renderer tab's test starts at Always, and the web demo's
  report test and the browser check expect FXAA on the forward frame too (`test-webgpu-demo-browser.sh` adds the
  case). Five suites assumed an unfiltered forward frame: `clouds.rs`' composite, `ktx2.rs`' BC decode comparison and
  `samplers.rs`' nearest-texel check pin FXAA off (each compares pixels FXAA moves), `gpu_timing.rs` expects the
  `Fxaa` pass on both paths, and `deferred.rs` counts FXAA's 4-byte input in the forward frame's transients (80 bytes a
  pixel). `docs/running.md`'s presets and `docs/testing.md`'s browser verdicts follow.

### Changed (2026-11-21, the brdf vectors take the multiple-scattering gain)

- `scripts/shader_model.py` mirrors the compensated `brdf.slang` and `ggx_energy_fit`, reading the spline's
  coefficients from the generated `common/brdf_energy_fit.slang`; `brdf_test.slang` and `brdf.json` cover the six new
  functions (`ggx_single_scatter`, `ggx_energy_node`, `ggx_energy_coordinates`, `ggx_energy`, `multiscatter_gain`,
  `specular_albedo`) with three new cases (the furnace's white metal at roughness 0.7, clamped fit coordinates, the
  gain's energy floor), and `path_estimator.json`'s `sample_bounce.weight` takes the gain. `kernel_vectors.slang`
  writes a `float2`. `test-shader-vectors.sh` copies the fit and holds a refit to a stale `brdf.json` and
  `path_estimator.json`.

### Added (2026-11-21, the shared Slang modules' vector kernels)

- `shaders/tests/brdf_test.slang`, `noise_test.slang` and `path_estimator_test.slang` run every public function of
  their `common/` module once per case of `shaders/tests/vectors/<module>.json`, which holds the inputs, the f64
  references and each output's tolerance (BeschleunigerBallett BACKLOG X3). The first two were BeschleunigerBallett's
  compile-only dual-target guards, the third replaces OxidANT's; all three emit SPIR-V and WGSL, the WGSL committed
  under `crates/webgpu_renderer/tests/shaders/`. The references come from `scripts/shader_model.py`, a Python
  transcription of each module: it proves that the compiler and the device reproduce the formulas, while the furnace
  tests and `brdf_energy.rs`' quadrature check the formulas themselves. `scripts/generate-shader-vectors.py` writes
  the files, rejects a case an f32 kernel cannot meet, and `--check` joins `pre-push-checks.sh`. The renderer's new `tests/shader_vectors.rs` dispatches each kernel
  on the test device and checks every component, and fails while a module defines a function without an output.

### Changed (2026-11-21, multiple-scattering GGX energy compensation)

- **`shaders/common/brdf.slang` compensates the GGX lobe's lost multiple scattering** (Turquin 2019; plan N1 of
  BeschleunigerBallett's BACKLOG): `brdf_smith_k`, so `brdf_direct` and `brdf_sampled`, scale the specular term by
  `multiscatter_gain` (`1 + f0 (1 / E_ss - 1)`) and give the diffuse term `1 - specular_albedo` (E_spec(mu)) instead of
  `1 - F`, keeping `1 - metallic`. A white metal at roughness 0.7 returned 0.671 of a uniform sky at mu 1 and a white
  dielectric 1.02 at roughness 0.25, mu 0.5; both return 1 now. Both remaps take `brdf_sampled`'s E_ss: the analytic
  remap's extra masking shapes a punctual highlight and loses no bounce (docs/shaders.md).
- **New in `brdf.slang`**: `ggx_single_scatter` (the uncompensated lobe), `ggx_energy` (E_ss split by Fresnel,
  from the new generated `common/brdf_energy_fit.slang`, a 14 x 14 cubic B-spline in literal coefficients),
  `ggx_energy_node`, `ggx_energy_coordinates`, `multiscatter_gain`, `specular_albedo`, `GGX_ENERGY_MIN_N_DOT_V`.
  `brdf_direct`'s and `brdf_sampled`'s signatures are unchanged; BeschleunigerBallett compiles the same module, so its
  furnace oracle and goldens move with the pin.
- **A fit, not a table**, by measurement on aarch64 lavapipe: a 32 x 32 bilinear table was as accurate, but Slang
  emits it as a WGSL `var<private>` array that lavapipe fills per invocation (28 ms against 1.2 ms from a storage
  buffer for a million lookups, 6 s of JIT for a pipeline's first dispatch, the renderer's test binaries 2.3 to 2.9
  times as long). The spline against the furnace quadrature at its lattice's cell centres: the albedo within 1.4 %
  from n.v 1e-4, 0.56 % from 0.01, 0.13 % from 0.05 and 0.04 % from 0.2, the bias within 0.0098, 0.0047, 0.0012 and
  0.0003; the largest misses sit below n.v 0.01, within 0.6 degrees of the horizon; its cost: a million invocations
  evaluating it four times take 12 to 14 ms (the storage-buffer table 1.2 to 2.8, the private one 28 to 42), its
  module 7 to 9 ms to create (the private table 150) and its first dispatch 16 to 30 ms. Polynomial fits missed by 7
  % (55 coefficients a channel) and 3.7 % (78), rational fits had poles, and Karis' `env_brdf_approx` misses this
  lobe by about -27 % to +56 %. `tests/brdf_energy_bake.slang` bakes the lobe from `ggx_single_scatter` with
  BeschleunigerBallett's quadrature (`cs_bake`) and evaluates the fit (`cs_lookup`); its WGSL is
  `brdf_energy_bake.wgsl`, its SPIR-V a CI guard.
- **`ibl_ambient`** takes the same compensation and diffuse share, from the BRDF LUT with a baked environment and
  from `ggx_energy` without one; `env_brdf_approx` (Karis) is gone. `forward.wgsl` and `traced.wgsl` regenerated.
- Tests: `tests/brdf_energy.rs` (a stale fit fails against one refitted to a fresh GPU bake, the bake against the
  f64 quadrature, the fit's error between lattice points, E_spec never above 1 beyond the fit's error); the traced
  furnace cards (now also a metal at roughness 1, and both at mu 0.25) and the rig expect 1 within 0.01 instead of
  the single-scatter E(mu); `forward_ambient.rs` adds the raster furnace, a white card in a uniform environment in
  both raster paths; `traced_lights.rs`' analytic `brdf_direct` takes the gain through `tests/common`, a CPU mirror
  of `ggx_energy`.

### Changed (2026-11-21, FXAA in the C++ renderer)

- `fxaa/fxaa.slang`'s `fs_main` is compiled to SPIR-V by BeschleunigerBallett, whose `FxaaStage` binds its texture,
  sampler and `FxaaUniforms` as the Rust pass does; `docs/shaders.md` says so. No shader changed.

### Changed (2026-11-21, the C++ sky in its HDR target)

- `sky/sky.slang` gains `vs_vulkan_main`, the same fullscreen triangle at depth 1 from `SV_VulkanVertexID`, so
  BeschleunigerBallett draws this sky into its HDR target instead of its own untonemapped swapchain pass. The
  combined `sky.wgsl` is regenerated with the extra entry; the Rust renderer still draws `vs_main`.

### Changed (2026-11-21, one ORT-profile verifier)

- The GPU lanes, `profile-gpu-bundle.sh` and `docs/packaging.md` call the pinned hub's
  `shared/python/verify_ort_profile.py`, the only copy with mutation tests and a superset of this repo's (the same
  rule and messages, plus `--min-runs` and more providers); `scripts/verify-ort-gpu-profile.py`, its test, its mutation
  recipe and the copies two suites made of it are gone. Oxidation roadmap step 1, hub CON289.

### Fixed (2026-11-21, a failed text turn reaches the app)

- `text_generate` returned its failure as the function's `Err`, which flutter_rust_bridge puts in a future the
  generated Dart never awaits: the stream only closed, and OmniAccelerANT showed an empty answer for a missing model.
  It now sends the `kind: text` failure into the stream with `add_error`, as `start_webcam_inference` does, and returns
  `Ok`; `esp32_connect`'s "already open" and port errors take the same road. No binding changes: Dart's stream already
  decodes an error as `AnyhowException`, whose `message` holds the `kind: text`. Found by the oxidation review of
  2026-11-20 (roadmap step 0.5).

### Fixed (2026-11-20, a glTF image without a source)

- `gltf_images::parse` rejects an image with neither a `uri` nor a `bufferView`, and a `bufferView` image without a
  `mimeType`, before `gltf::Document` exists: gltf-json 1.4.1 validates neither and `Image::source` unwraps them, so a
  fuzzed file panicked the loader (`flat.rs`' mutation property on the `windows-x64` lane, seed 2). The case is in
  `flat.proptest-regressions`, and a unit test holds both shapes to an error.

### Changed (2026-11-19, the bridge foundations' review rules)

- **`kataglyphis_render_core`**: `Frustum` culls by the C++ engine's rules (owner decision 2026-11-19): an inverted
  or NaN box is unknown bounds and visible, the planes are normalised and a box up to `PLANE_TOLERANCE` (1e-4) past
  one still counts, a plane whose normal is shorter than 1e-8 is skipped. `draw_cull.slang` (and its generated
  `draw_cull.wgsl`) applies the same rules to the planes `Frustum::planes` hands it. `tests/vectors/frustum_verdicts.json`
  adds the cases the two engines used to decide differently, 30 in all: an inverted box, boxes 5e-5 and 2e-4 past a
  plane whose unnormalised form is 0.1 long, and a frustum given row by row (`"kind": "matrix"`) whose right plane
  has no normal. The renderer's new `tests/draw_cull_vectors.rs` dispatches the draw cull over every case and checks
  each slot's instances; `serde_json` joins its dev-dependencies (already in the lock).
- **`kataglyphis_render_core`**: `CloudSettings::sanitized`, which the bridge's `sanitize` returns, holds every field
  to its editor range, and a non-finite one falls back to its default, as `ShadowSettings::sanitized` does (owner
  decision 2026-11-19); it clamped only the step counts and the Scale and Density floors. The renderer's packing
  (`params_at`) keeps those C++ marshal clamps alone: the goldens of both renderers march Density above the editor's
  top of 1 (1.5, 2, 12), and three of `tests/clouds.rs` failed with the full clamp.
- **`kataglyphis_render_core`**: `sun::SunSettings` holds the Sun's defaults (towards the Sun (0.5, 0.8, 0.3), warm
  white, radiance 5, ambient 0.35), which `ForwardRenderer::new`, `RendererSettings::default` and the tracer's
  accumulation tests read instead of three copies. **`kataglyphis_cxx_bridge`**: `default_scene_settings()` carries it
  (`SceneSettings::sun`, owner decision 2026-11-19); `sanitize` passes the Sun through.
- **`kataglyphis_render_core`**: `lens::perspective` gives an empty frame aspect 1, the C++ `viewportAspectRatio`'s rule
  (owner decisions 2026-11-19 and 2026-11-20): a zero height (an infinite or NaN `frame_aspect`) and a zero width (an
  aspect of 0) alike; it clamped to 1e-6.
- **`kataglyphis_webgpu_renderer`**: `load_options_from_env` reads an empty `KATAGLYPHIS_MIKKTSPACE_TANGENTS` as unset,
  as the C++ engine reads its knobs (owner decision 2026-11-19); an empty value turned MikkTSpace on.
- **`kataglyphis_render_core`**: `ShadowSettings::sanitized` puts a NaN or infinite Strength, Distance or Split lambda
  back to its default (owner decision 2026-11-20); a non-finite Strength became 1.0, not its default 0.65.

### Fixed (2026-11-20, the Windows lanes past the test count)

- The ray-traced kernel compiles under FXC again: `load_instance` wrote a struct's matrix rows through a loop counter,
  which FXC cannot address (X3550) and so tried to unroll naga's 64-bit loop guard (X3511, `cs_ray_trace`); since
  0cb3e9b put that load inside the per-light loop, every renderer test on `windows-x64` panicked. The rows are now
  written with constant indices; `traced.wgsl` and `trace_debug.wgsl` are regenerated.
- `crates/observant/tests/scenarios.rs` builds its five scenarios in with `include_str!`: the arm64 lane runs the
  binary on a runner without the checkout, where reading `tests/scenarios` failed; the listing check runs where the
  directory exists.

### Fixed (2026-11-20, the Windows lanes count the test examples)

- `Invoke-DebugTests.ps1` and `Stage-CrossTests.ps1` expect one renderer test binary per `test = true` example too
  (`dump_gpu_timings`, `editor_snapshot`): since 2026-11-19 they counted 42 against cargo's 44 and failed the
  `windows-x64` lane before any renderer test ran (runs 44633185513 and 44726780927).

### Added (2026-11-20, the renderer settings sweep)

- `crates/webgpu_renderer/tests/settings_sweep.rs`, BeschleunigerBallett's all-maximum sweep: the corner at 1200x768
  in all three modes, then 16 seeded random settings over every mode and raster path, each inside a validation scope
  with no device loss and more than one colour; a deliberate validation error is the negative control. It runs
  weekly and by hand in `settings-sweep.yml`; 2.5 min on lavapipe on a Pi 5.

### Fixed (2026-11-20, compressed textures in the traced modes)

- The tracer decodes a BC1/3/5/7 texture (KTX2, Basis on a BC adapter) from the mip level just above its layer side
  instead of tracing the material with its factor alone, one texture per step on the web; only ETC2 and ASTC, which
  exist only where the adapter samples them, still fall back. A BC1 cube shows its green in both traced modes.

### Fixed (2026-11-20, the cube sky lights the scene)

- `StudioApp::set_skybox_faces` bakes the IBL from the loaded cube, so reflections, diffuse ambient and the path
  tracer's misses see the photographed sky instead of the procedural gradient, as C++ does. `EquirectImage::from_cubemap`
  resamples the faces with the sky pass's decode (sRGB, then untonemapped) along WebGPU's cube convention; tests hold
  each axis to its face and a one-colour cube's irradiance to its drawn radiance.

### Fixed (2026-11-20, a lost GPU device)

- `GpuContext` registers wgpu's device-lost callback: a loss sets a flag, `StudioApp::frame` stops drawing and sends the
  new `AppSignal::DeviceLost` once, `render_offscreen` fails, the native viewer exits with an error and the browser
  demo tells its page (`webgpuDemoLost`, a reload notice). Natively, uncaptured errors after the loss are logged
  instead of wgpu's panic, an abort under `panic = "abort"`; before it they stay fatal. `device.destroy()` on lavapipe
  fires the callback in the new test. Rebuilding in-process stays a separate item.

### Changed (2026-11-20, `ort` 2.0.0-rc.15)

- `ort` moves from `=2.0.0-rc.13` to `=2.0.0-rc.15` (owner OK 2026-11-20; ANTfrastructure CON95 step 2). rc.15 renames
  `execution_providers` to `ep`, makes its provider trait carry a const name and a static availability check, and
  passes the environment to every `Session::builder`. `ort_ext::Provider` is the object-safe trait the detector's
  provider list and the MIGraphX plugin share (`Builtin` wraps ort's own), and `ort_runtime::environment()` holds the
  process's one environment, of which `ort` keeps only a weak reference.

### Fixed (2026-11-20, raster normals, OBJ draws and the native build)

- Raster keeps the geometric normal of a material without a normal map: the flat fallback (128, 128, 255) decoded to a
  0.32° tilt that read +2.2 % on `traced_lights`' grazing patch. `PrimMaterial` sends normal scale 0 then, as C++ checks
  `normalTextureID >= 0`; the wall test now holds raster to the analytic radiance within 1 % too.
- `obj_to_gltf` writes one primitive per material: runs that share one are moved together in the index array, so
  Sponza draws 24 primitives instead of 385, and every triangle keeps its material.
- `apply_demo_render_scale` has a native caller in the demo test, so `Linux x64 · build + test`'s clippy passes again.

### Fixed (2026-11-20, the browser lane)

- `webgpu-demo-browser.js` fixes the render scale at 1 through the new `set_demo_render_scale` export: since the
  2026-11-17 quality presets SwiftShader rendered at 25 %, so the ray tracer's sun shadow covered 0.032 % of the viewport
  against its 0.05 % floor (0.200 % again at scale 1). The demo's one warning for an unserved sky folder and its 404s no
  longer count as page problems: the cube sky comes from BeschleunigerBallett, which only its docs build stages. A local
  `ci-container-steps.sh web-browser` run passes every mode, and so did the `[ci web]` run 44660039752.

### Changed (2026-11-20, the genai suite replays the hub's fixture cases)

- `crates/text/tests/genai.rs` replays every case of the hub tiny model's `fixture.json` (pin `14ea0aaf`, ANTfrastructure
  CON237): greedy, the schema case, two schemas that are no object (`InvalidOptions`), an object the grammar compiler
  refuses (`GenerationFailed`), no messages and no budget. AccelerANTgine and OrchestrANT replay the same list.

### Fixed (2026-11-19, the bridge foundations' review)

- **`kataglyphis_assets`**: `load_gltf` loads an external image in a folder whose name is not UTF-8 again; the
  confinement passed gltf a `file:` URI, which needs a UTF-8 path, and failed the whole scene. `image` 0.25 with
  gltf's own `png` and `jpeg` features becomes a direct dependency (already in the lock).
  `both_loaders_read_an_image_in_a_folder_whose_name_is_not_utf8`.
- `tests/flat.rs` escapes an image URI for JSON, so the `file:` cases name a Windows path as text instead of failing
  the parse on its backslashes; a `sub\..\pixel.png` case loads on every host.
- The Windows arm64 cross lane runs the test binaries without the sources: `frustum_vectors.rs` embeds
  `tests/vectors/frustum_verdicts.json` (`include_str!`), and the bridge's three source-reading contract tests print
  `SKIP: no source tree` there, as `one_camera_pipeline` does (7d33f96).
- `docs/crates.md` and the bridge's crate docs: a caught panic is `ok == false` from the loader's calls and the
  zero value (`nothing`) from the settings, parity and diagnostics calls, which report no error.

### Changed (2026-11-19, both glTF loaders read images from the document's folder only)

- **`kataglyphis_assets`**: `load_gltf`, the Rust app's scene loader, reads an image file by the flat loader's rule
  (owner decision 2026-11-19): `files::confined_file` resolves a relative URI inside the glTF file's directory,
  canonically, so `../`, a symlink out of it and any `file:` URI are refused, as they already were for buffers in both
  loaders. A PNG or JPEG is decoded from the checked file's bytes as gltf decodes it (`decode_external`), a KTX2 is
  read from it directly, so no path has to be UTF-8.
  A scene with such an image no longer loads in the app, as one with such a buffer did not; the flat loader still
  gives the image no slot. `tests/flat.rs` runs each URI through both loaders.

### Added (2026-11-19, a benchmark for the bridge's glTF load)

- **`kataglyphis_assets`**: `benches/load_flat.rs` times `load_flat` from a file, as BeschleunigerBallett's engine
  loads through the bridge (plan X7): `load_flat/cube_glb` (11.5 µs on an aarch64 WSL host, recorded) and
  `load_flat/grid_295k_triangles`, a generated GLB grid of 294,912 triangles with normals and uvs (12.3 ms there),
  which `bench-history` gates. The bench checks the grid's index count before timing it, so a failed or partial load
  cannot pass as a fast one. criterion was already in the lock; no crate was added.

### Changed (2026-11-19, the glTF fixtures belong to the loader)

- The glTF, GLB, KTX2 and OBJ fixtures moved from `crates/webgpu_renderer/tests/assets` to
  `crates/assets/tests/assets`, beside the loader they test and the one fixture set BeschleunigerBallett's C++ round
  trip will read (plan X5). The renderer's tests, examples and `EMBEDDED_SCENES` (the web demo's scenes), the
  loader's unit and `tests/flat.rs` suites and the bridge's tests read them there; `Stage-CrossTests.ps1` stages the
  new folder for the arm64 device, and `CrossTestSources.Tests.ps1` fails a copy loop without it.

### Changed (2026-11-19, the bridged crates have no unsafe code and no explicit panic)

- **`kataglyphis_assets`** and **`kataglyphis_render_core`**: `#![forbid(unsafe_code)]`, and outside its tests clippy denies `unwrap_used`,
  `expect_used`, `panic`, `todo` and `unimplemented`, since the C++ engine links it where its sanitizers and FuzzTest
  cannot reach. The one offender, `ktx2_zstd.rs`'s `level_entry`, splits the level index entry with `as_chunks`
  instead of an `expect`. `kataglyphis_cxx_bridge`'s `contract.rs` fails when a workspace crate in its
  `[dependencies]` drops either.

### Added (2026-11-19, the parity entries and the shared frustum verdicts)

- **`kataglyphis_render_core`**: `viewport` (`SceneViewport`), `model_transform` (`ModelTransform`) and the culling
  `Frustum` moved in, and the new `lens::perspective` is what `OrbitCamera::projection` returns; the renderer
  re-exports each under its old path. `tests/vectors/frustum_verdicts.json`, 24 boxes against a perspective and an
  orthographic light frustum with a visible and a caster verdict each, is checked by `tests/frustum_vectors.rs` and
  read by BeschleunigerBallett's `frustumSuite.cpp` at `third_party/OxidANT/crates/render_core/tests/vectors/`.
  It leaves out what the two tests do differently: an inverted box (C++ draws it, Rust tests its corners) and a box
  within 1e-4 of a plane (C++ normalizes the planes and keeps that margin, Rust does not).
- **`kataglyphis_cxx_bridge`**: `src/parity.rs` (C++ namespace `kataglyphis::oxidant::parity`) returns Rust's
  `parity_viewport_remap`, `parity_lens` and `parity_model_transform` for given inputs, column-major in WebGPU's
  clip space (the C++ Vulkan projection negates row 1), so the engine asserts `sanitizeViewportFraction`,
  `makeViewportRemap`, `makeVulkanProjection` and `makeGuiModelTransform` against them.

### Changed (2026-11-19, load options instead of an environment read in the shared loader)

- **`kataglyphis_assets`**: `LoadOptions` (`mikktspace_tangents`) reaches the tangent generator through
  `load_gltf_with`, `load_gltf_slice_with` and `load_flat(path, &options)`; `load_gltf` and `load_gltf_slice` keep
  their names with the defaults. The loader no longer reads `KATAGLYPHIS_MIKKTSPACE_TANGENTS`, which changed the C++
  engine's geometry from inside it: the viewer reads it at its start (`app::loader::load_options_from_env`,
  `StudioApp::set_load_options`), and a load keeps the options it started with. The flat proptest varies the option.
- **`kataglyphis_cxx_bridge`**: the shared struct `GltfLoadOptions` and `load_gltf_flat_with(path, &options)`; a
  zeroed `GltfLoadOptions{}` is `load_gltf_flat`'s defaults, so each later field's zero must be its default.
  `crates/assets/tests/assets/mirrored_uv_quad.gltf` shows the option arriving: MikkTSpace splits its 4 vertices into 6.

### Added (2026-11-19, `kataglyphis_render_core` and the bridged settings)

- **`kataglyphis_render_core`**, a wgpu-free crate (glam, bytemuck) the C++ bridge may link: the cloud and shadow
  settings moved there with their ranges and sanitize rules (`clouds`, `shadow_settings`, `CASCADE_COUNT`), and the
  renderer re-exports them under their old paths. `CloudSettings::sanitized` is the clamp `params_at` applied inline;
  the editor's unit sliders read named ranges (`COVERAGE_RANGE`, `PILLOWNESS_RANGE`, `CIRRUS_RANGE`,
  `STRENGTH_RANGE`, `SPLIT_LAMBDA_RANGE`) that the bridge reports too.
- **`kataglyphis_cxx_bridge`**: `src/settings.rs` (C++ namespace `kataglyphis::oxidant::settings`) bridges
  `default_scene_settings`, `setting_ranges` and `sanitize`, by value, so BeschleunigerBallett can compare its
  `GUISceneSharedVars{}` and GUI ranges with these field by field; BeschleunigerBallett lists the file in
  `corrosion_add_cxxbridge`.

### Changed (2026-11-19, stream lines read as the hub's shared cases say)

- `endpoint::parse_stream_line` reads a bare `error:` line as the server's error; it was read as nothing, so the
  reply looked merely cut (owner decision 2026-11-19, ANTfrastructure CON237). `crates/text/tests/stream_lines.rs`
  replays every case of the hub's `shared/contracts/openai-stream-lines.json` (pin `7e45cff3`), which OrchestrANT's
  reader replays too.

### Added (2026-11-19, a perf baseline for the Raspberry Pi 5)

- `perf/baseline-cortex-a76.json` (e893433), measured at 16890ff by the night run with thin LTO under a 5 GB cap: the
  detector's p50 is 209 ms on the CPU provider and 275 ms on XNNPACK, so XNNPACK is about 1.3 times slower on the
  Cortex-A76 too (3.7 times on x86); text decodes at 115 tok/s with a 171 ms first token on the shipped text thread
  rule. The BACKLOG entry "No performance number is tracked for the Pi" is done.

### Changed (2026-11-19, the golden tests read ModelANT's lossless photo)

- `crates/inference/tests` decode ModelANT's `contracts/fixtures/two_cats.png` (pin `bd4094a`), the lossless decode of
  `two_cats.jpg`, so the detector here gets the same pixels as AccelerANTgine's and OrchestrANT's golden tests
  (ANTfrastructure CON234). `image`'s `png` feature is a dev-dependency only. All four `real_model` tests passed on
  ORT and tract on a Raspberry Pi 5.

### Changed (2026-11-19, the test JUnit comes from the hub)

- The Linux `test` step no longer tees the log and converts it itself: the hub's `cargo_test.sh` (ANTfrastructure
  CON250, pin `be5bc3fb`) writes `logs/test-results/cargo-test.txt` and `cargo-test.xml` with the same converter, moved
  up from here, so `scripts/linux/cargo-test-junit.py`, its test and fixtures are gone. The record and the step's
  status are unchanged.

### Fixed (2026-11-19, the strict Python lane passes again)
- `scripts/windows/check_gpu_detector_parity.py` loads the hub's `check_detector_parity` through
  `importlib.import_module`: ty follows no `sys.path` entry, so the static import of 2026-11-18 failed
  `Linux x64 · Python static analysis` with `import-not-found` (run 44403773623).

### Added (2026-11-19, the ray-traced mode lights the punctual lights)
- **`kataglyphis_webgpu_renderer`**: the ray-traced mode adds every `KHR_lights_punctual` light, each through its own
  shadow ray that stops short of the light, as BeschleunigerBallett's closest-hit shader has since e43eb33e; it shaded
  the sun and emission alone. `direct_light` (`traced.slang`) loops over the sun and the lights from one shadow-ray
  call site, since SwiftShader inlines a whole traversal per call site; the path tracer's uniform pick now shares
  `punctual_sample` (`trace_shading.slang`), its per-light term. `tests/traced_lights.rs`: the discs where raster draws
  them (IoU 1.000) at the analytic radiance (0.03 % under), and a wall's shadow black; `tests/tracer.rs` counts each
  kernel's call paths to `trace_any`.

### Changed (2026-11-19, the documents agree with the C++ engine again)
- `march_clouds` drops its seven-argument overload, which only `tests/volumetric_clouds_test.slang` still called
  (BeschleunigerBallett passes its own `CloudAmbient` since 1a7475f0), and with it `cloud_ambient_analytic_sky` and
  `volumetric_clouds.slang`'s `sky_model` import; the SPIR-V test passes an ambient of two vectors, as `clouds_main`
  does. `tracer.md`, the roadmap, the crate README, `docs/shaders.md`, the cloud settings' comments and `BACKLOG.md`
  no longer say that the C++ engine lacks traced punctual lights, the untextured metallic factor, the raster's sky on
  a bounce, face-normal offsets, the wind, its own cloud ambient or the half-resolution default, that the web demo
  has no skybox, or that Density sizes the cloud box.

### Fixed (2026-11-19, one Sun rule for both renderers)

- **`kataglyphis_assets`**: `CpuScene::take_sun` takes a file's first directional light out of its lights, with a
  unit direction, or not at all when its node leaves it none (a zero direction was the C++ light's -Z). `load_flat`
  applies it: `FlatModel::sun`, the bridge's `GltfModel::has_sun` and `sun`, and `lights` without it, so
  BeschleunigerBallett can adopt the Sun as this renderer does instead of shading the Colosseum's 4098 lx sun as a
  second, unattenuated punctual light. The renderer's `upload_loaded` calls it in place of its own copy.

### Changed (2026-11-19, the C++ bridge: a file per area, errors as values, a panic profile)

- **`kataglyphis_cxx_bridge`**: the bridge is `src/gltf.rs` (`load_gltf_flat`, C++ namespace
  `kataglyphis::oxidant::gltf`, header `oxidant_bridge/gltf.h`) and `src/diagnostics.rs`
  (`kataglyphis::oxidant::diagnostics`); `src/lib.rs` keeps the plumbing, and BeschleunigerBallett names both
  files in `corrosion_add_cxxbridge`. `guarded()` is generic, and every bridged function is one `guarded()` call.
  `src/contract.rs` reads the bridge files and fails on a cxx `Result`, a `&str` or `String` parameter, a C++
  function, a body that is not one `guarded()` call, and a namespace other than `kataglyphis::oxidant::<file stem>`.
  `rusty_cxxbridge_integer`, the 42 probe, is gone.
- **Workspace**: `[profile.bridge]`, release with `panic = "unwind"` (owner decision), for BeschleunigerBallett's
  non-Debug builds: under the release profile's abort `guarded()`'s `catch_unwind` caught nothing, so a loader panic
  ended the engine in Release and Profile. `contract.rs` checks the profile.
- **`kataglyphis_cxx_bridge`**: `diagnostics::oxidant_version()`, and `take_log_records()`. The first bridged call
  installs a `log` logger that keeps each record at info and above on the thread that logged it, 1024 at most and
  then a count; the engine drains them into its own log after each call. The loader's warnings reached no log there.
- **`kataglyphis_webgpu_renderer`**: the About window's version row reads OxidANT, as the C++ About's Version is
  BeschleunigerBallett's.

### Fixed (2026-11-19, shared accessors, sampler slots and the files a glTF names)

- **`kataglyphis_assets`**: a primitive keeps only the vertices its indices use, with their morph deltas.
  Primitives on one accessor each copied all of it: the OBJ path gives every `usemtl` run POSITION 0, so Sponza's
  159,954 vertices would load 385 times (about 6.4 GB), and C++ meshes got the whole model's bounds.
- **`kataglyphis_assets`**: the flat loader keys a texture slot on its sampler's settings, not its index, so two equal
  sampler objects, or none and an empty one, no longer give one image two of the engine's 128 slots.
- **`kataglyphis_assets`**: the document, its buffers and the flat loader's images are read as regular files only: a
  FIFO or a device (Windows' `con` in any directory) blocked the load forever. A buffer file must lie inside the
  document's directory, as the flat loader's images already had to; `files::import_buffers` replaces
  `gltf::import_buffers` with its GLB chunk, data URIs, padding and byteLength check. gltf's reader panicked on a
  percent escape that is not UTF-8, for buffers and for the scene loader's images, which are now checked first,
  `file:` URIs included: gltf opened those unchecked, so a FIFO hung the scene loader and `file:///dev/zero` read
  until memory ran out.
- **`kataglyphis_webgpu_renderer`**: `obj_to_gltf` matches texture paths without `.` segments and `dir/..` pairs, so
  `tex.png` and `./tex.png` are one image.

### Changed (2026-11-18, the Windows parity run is the hub's)

- `scripts/windows/check_gpu_detector_parity.py` keeps its launcher (`kataglyphis_cli.exe onnx-detect`) and its
  lock-driven model check; the three clean processes, their profiles, the pairwise comparisons, the photo digest
  and the DirectML adapter check come from the hub's `shared/python/check_detector_parity.py` (ANTfrastructure
  CON252, pin `c5a5a637`). The packaged `onnxruntime.dll` must now also be a regular file in the stage.

### Added (2026-11-18, the no-Cargo-feature rule fails the lint gates)

- AGENTS.md's owner rule "no crate has a Cargo feature" held by habit. `quality-report.toml`'s
  `cargo_features_tables` row now carries `max = 0`, so the hub's pattern-limits gate (ANTfrastructure CON245, on
  the hub pin `ea0ba4b3`) fails a push that adds a `[features]` table outside `third_party/`, naming file and line.
  `scripts/linux/tests/test-pattern-limits.sh` plants one; recipe `consumer.oxidant-no-cargo-features`.

### Fixed (2026-11-18, a fast streamed answer is no longer called unstarted)

- A streamed `/ask` whose model is done before the server looks answered 502 `the model ended before it started`
  now and then: both the start signal and the finished run were ready, and `tokio::select!` picked one at random. It
  is biased to the start now. Seen once in CI (`a_streamed_answer_without_words_ends_with_an_error_line` on 4417f31).
  The jiff imports are in rustfmt's order.

### Added (2026-11-18, the web demo shows the C++ engine's sky)
- **`kataglyphis_webgpu_renderer`**: the browser demo fetches the six `kloofendal_43d_clear_puresky` faces (Poly
  Haven's CC0 sky, `asset::skybox::SKYBOX_NAME`) from a folder of that name beside its page, or beside
  `?scene-base=`, and draws them as the native viewer does; a face that does not arrive or decode keeps the
  procedural sky and logs why. BeschleunigerBallett's docs build stages the folder with its CC0 notice.
  `StudioApp::set_skybox_faces` is the one way in for both, and `demo_view()` reports `skybox`.

### Changed (2026-11-18, the skybox is CC0)
- **`kataglyphis_webgpu_renderer`**: BeschleunigerBallett replaced its unlicensed DOOM2016 faces with Poly Haven's
  CC0 `kloofendal_43d_clear_puresky` (Greg Zaal), an AssetANT release it fetches into
  `Resources/Textures/Skybox/kloofendal_43d_clear_puresky` as `RT.png` ... `BK.png`. `asset::skybox::SKYBOX_FACES` and
  `SKYBOX_DIR` (were `DOOM2016_FACES`, `DOOM2016_DIR`) name them; the native viewer and `editor_snapshot` find them
  as before.

### Fixed (2026-11-18, malformed glTF accessors no longer panic)
- **`kataglyphis_assets`**: gltf 1.4.1 panics on accessors its reader assumes valid: a POSITION naming a missing
  accessor (in validation), a format its semantic does not allow (`unreachable!`), no elements, or a range past its
  buffer view. Through BeschleunigerBallett's bridge, whose release profile aborts on a panic, one such file in the
  model picker ended the engine. `accessor_check.rs` rejects each with an error before the reader runs, for
  `load_gltf`, `load_gltf_slice` and `load_flat` alike; the 31 glTF files under this repo's and
  BeschleunigerBallett's resources still load.
- **Fuzzing**: `a_mutated_file_is_rejected_or_flattens_consistently` in `crates/assets/tests/flat.rs` mutates
  eight renderer assets (byte overwrites, digit swaps, truncation) and asserts an error or consistent flat arrays;
  it replaces BeschleunigerBallett's retired cgltf FuzzTest target and found the panics above in its first run.
  `accessors_the_reader_would_panic_on_are_rejected` pins one case of each.

### Changed (2026-11-18, off chrono)

- `kataglyphis_core`'s log timestamps and ObservANT's `/ask` days use `jiff` instead of the unmaintained `chrono`
  (RUSTSEC-2026-0543): the visit days, the `tz_offset_min` offset and a `day=YYYY-MM-DD` read as before. `wmi` runs
  without its `chrono` default feature, as the GPU sampler reads no WMI datetime. `deny.toml` no longer ignores
  the advisory; `.cargo/audit.toml` keeps it for a lockfile-only chrono that `cubecl-environment`'s optional `turso`
  locks and this workspace never builds.

### Added (2026-11-18, raster shadows for point and spot lights)
- **`kataglyphis_webgpu_renderer`**: the first four point and spot lights get a 512 px depth cube, at parity with
  BeschleunigerBallett's 152b5047: the same slots, depth range (the range, else 1.05 times the scene bounds' farthest
  corner, 100 without geometry; near a thousandth of far in 0.01..0.5), face matrices and layer order, and the same
  sampling (a texel of normal and light offset, five 2×2-PCF taps) in forward and deferred. Row 3 of a packed light is
  now `[cos_outer, slot + 1, near, far]`. The 24 faces are layers of one 2D depth array, not a cube array, so a
  WebGPU compatibility device samples them; `shaders/common/punctual_shadow.slang` selects the face. Each face is a
  pass after the cascades through their caster pipelines, casters culled to the light's sphere and the face's
  frustum. `ShadowSettings::punctual` and the Sun tab's LIGHT SHADOWS switch turn them off; the faces are timed as
  `ShadowCascades`. `tests/punctual_shadows.rs`; `traced_lights`' wall test now checks raster's shadow too.

### Changed (2026-11-18, perf-host links thin on a host under 12 GB)

- `scripts/linux/perf-host.sh setup` builds `kataglyphis_cli` with `CARGO_PROFILE_RELEASE_LTO=thin` and 16 codegen
  units when the host has less than 12 GB RAM: the release profile's fat-LTO, single-unit link died three times at a
  5 to 6 GB container cap on a Raspberry Pi 5. The timed work is ONNX Runtime and GenAI, and each CPU has its own
  baseline file; an amd64 build host keeps the release profile (owner decision 2026-11-18).

### Changed (2026-11-17, perf-host's text model takes the text thread rule)

- `scripts/linux/perf-host.sh setup` copies the text model with `genai-model-threads.py --threads text` (half the
  ORT pool, 1 to 4) instead of a fixed 7, so a baseline times what ships and a 4-CPU host is not oversubscribed.
  The hub pin moves to 47eac65c for that flag. Text figures in an older baseline are not comparable until it is
  re-recorded.

### Added (2026-11-17, one glTF loader for both renderers)
- **`crates/assets`** (`kataglyphis_assets`): the renderer's glTF/KTX2/Basis loader and its `Cpu*` scene types,
  moved out of `kataglyphis_webgpu_renderer` without wgpu, winit or egui. The renderer re-exports it under its old
  paths (`asset::gltf_loader`, `asset::ktx2_loader`, `scene::*`); `Vertex::LAYOUT` is now the renderer's
  `VertexLayout` trait.
- **`load_gltf_flat`** in `kataglyphis_cxx_bridge`: the same loader flattened the way BeschleunigerBallett's C++
  `GltfLoader` fills its arrays (world-space vertices, mirrored winding, a per-corner vertex for a primitive without
  `NORMAL`, a material id per triangle, a range per primitive, the document's materials plus a neutral fallback,
  lights posed by their nodes) with each texture's core image still encoded, deduped on (image, sampler, colour
  space). Errors and caught panics return `ok == false`; a `KHR_texture_basisu`-only texture gets no slot, since the
  engine decodes with stb. The engine's static library now links `gltf`, `image`, `ktx2`, `basisu`, `ruzstd` and
  `bevy_mikktspace`, all in `packaging/cargo-license-policy.json` already.

### Fixed (2026-11-17, found by BeschleunigerBallett's two-loader differential suite)
- `KHR_texture_transform`'s `texCoord` overrides the `textureInfo`'s for the UV-set mask and for generated
  tangents; a glTF without scenes loads every node instead of failing; an image URI must stay inside the document's
  directory, and a truncated base64 image gets no slot, in `load_gltf_flat`.

### Changed (2026-11-17, a text decoder's own thread rule)
- `kataglyphis_core::config::text_threads` is half the family's ORT pool, 1 to 4 (hub CON218, owner decision on a
  Pi 5 measurement: one text thread slowed a DEIM detector beside it by 36-44 % and answered fastest, three by
  87 %). `GenaiGenerator` takes it when no count is given, the model names none in its `genai_config.json`, and the
  GenAI has `OgaConfigOverlay`; GenAI's own default ignored the affinity mask. ObservANT's `llm_threads` defaults
  to 1 beside its detector (was 2), and 0 now takes the text rule instead of GenAI's default.

### Security (2026-11-17, RUSTSEC-2026-0543 ignored: chrono is unmaintained)

- RustSec marked `chrono` (0.4.45, through `kataglyphis_core` and `wmi`) unmaintained on 2026-11-17, with no safe
  upgrade, and `cargo deny` failed on it. `deny.toml` and `.cargo/audit.toml` ignore it until the move to `jiff` or
  `time` (BACKLOG). The rustdoc site's link freeze takes the three new modules' `dispatcher` links.

### Added (2026-11-17, the WebGPU renderer picks its adapter, names it in a browser and scales to a frame rate)
- **Adapter identity** (`crates/webgpu_renderer/src/adapter.rs`): wgpu leaves a browser adapter's name empty, so the
  demo reads `GPUAdapterInfo` itself and the status bar shows `WebGPU · intel gen-12lp`; a native adapter without a
  name is labelled from its PCI vendor, device id and driver. Each adapter is classified discrete, integrated,
  virtual, CPU or unknown (in a browser from Dawn's vendor and architecture names). An integrated browser GPU gets a
  status-bar hint whose tooltip names the Windows setting that picks Chrome's GPU, since Chrome ignores the page's
  power preference there (crbug.com/369219127).
- **Native adapter selection** (`context.rs`): every adapter is logged, then the viewer takes `--adapter <name>`,
  else `KATAGLYPHIS_ADAPTER` or wgpu's `WGPU_ADAPTER_NAME` (a case-insensitive part of `name (API)`), else discrete
  over integrated over virtual over unknown over a CPU rasterizer; `WGPU_POWER_PREF=low` and `WGPU_BACKEND` are
  honoured within the GL-free backends. The Renderer tab's ADAPTER list marks the adapter in use, and *Use* restarts
  the viewer on another with its original arguments (`AppSignal::UseAdapter`, `HostCaps::relaunch`).
- **Render scale** (`render/render_scale.rs`): the scene targets render at 0.25 to 1 of the output and the tonemap
  upsamples; FXAA filters at the output size. Auto steers the scale toward a target frame rate (60 FPS by default)
  from the GPU's pass times, else the median frame time, with a dead band, a one-second and 40-frame interval, and a
  doubling wait after a step up it had to take back. The viewport chip shows the internal size.
- **Quality presets** (`render/quality.rs`): Low, Medium, High (the defaults) and Ultra over existing knobs; Low and
  Medium render deferred with FXAA instead of 4x MSAA and run Auto. The browser starts at Medium on an integrated or
  unknown GPU, Low on a CPU one and High on a discrete one; the viewer at High.
- **GPU timings in a browser** needed no change: the device requests `TIMESTAMP_QUERY` wherever the adapter has it,
  Chrome's `timestamp-query` included, and the readback ring maps asynchronously there too; the stale "desktop-only"
  comment is corrected. Unit tests cover the labels, classes, hint, choice, relaunch arguments, presets and the
  Auto controller; `tests/render_scale.rs` renders both raster paths at half scale on the GPU.

### Added (2026-11-16, `/ask` streams its answer to a client that asks)
- `POST /ask` with `Accept: application/x-ndjson` answers one JSON line at a time as the model decodes: the
  `facts`, each `piece`, then `done` with the figures or `error` with the status a JSON reply would have had (owner
  decision). A refusal before the model starts keeps its own status, and a client that leaves cancels the answer;
  every other client gets the JSON reply as before. The web module's body is now a boxed body, whole or fed from a
  channel (`ChannelBody`). Four tests in `web.rs` cover the stream, a busy refusal, a reply without words and a
  client that leaves; `docs/observant.md` lists the lines. OmniAccelerANT's Stream page reads it next.

### Changed (2026-11-17, `code-complexity.allow` is empty)
- **The NVIDIA promotion test**: `test_selected_producers_control_all_downstream_jobs` (cc 16, nesting 6) asks
  `assert_downstream_job_gated` per job and `assert_rejected_unless_succeeded` per need, with the producers per
  architecture in `SELECTED_PRODUCERS`; `test_both_architectures_stage_and_reject_wrong_identity` (nesting 6) hands
  each receipt to `reject_tampered_receipt`. Old and new made the same 141 and 262 assertions in the same order (the
  last differs only in the archive digests, which change from run to run).
- **The GPU workflow test's nested `valid` (cc 16)** is the module function `reusable_inputs_valid`, with
  `scope_suffix` and `gpu_profile_gated`; old and new agreed on 3908 variants (the mutation table plus every
  single-line deletion of the three workflows, under each group and platform branch).
- **The candidate archive test (nesting 6)** rewrites its archive through `rewrite_archive`; `MODEL_FILES` replaces
  the two copies of the model-file list.

### Changed (2026-11-17, the function-size freezes are down to one row)
- **`function-size.allow` is empty**: the AMD promotion test's mutation table is the module constant `MUTATIONS`.
- **`rust-function-size.allow` keeps one row of eleven**, burn_demos' `main` at 83 lines (was 93): its ONNX
  detector arm is `run_onnx_detector`, and what is left is the subcommand dispatch, one arm per demo.
- Split under 80 lines: `parse_mtl` (one `apply_mtl_directive` per line after `newmtl`, `parse_rgb_into` for `Kd`
  and `Ke`); `encode_mp4` (`encode_pipeline`, `push_until_eos`); the CLI's `main` (`start_resource_monitor`,
  `onnx_check`); ObservANT's `run` (`precompress_web_build`, `start_runtime`); `run_monitor_loop`
  (`resource_line`); `onnx_detector_demo` (`load_session`, `warm_up_and_time`); `GpuOcclusion::cull`
  (`bind_group`, `copy_to_free_slot`); the headless tests `morph_weight_lifts_the_silhouette`
  (`cube_with_lifting_morph`, `red_pixel_stats`) and `vertex_colors_tint_the_surface`, which now shares
  `facing_quad` and `render_facing_quad` with `texture_slot_samples_its_declared_uv_set`. The tests assert what
  they did; behaviour and messages are unchanged. The `#[expect(clippy::too_many_lines)]` of the split functions go.

### Changed (2026-11-17, four more renderer functions are split under the 80-line limit)
- **`scene/lod.rs`: `simplify_primitive` (111 lines)** reads as its steps: `cell_size`, `cluster_vertices` (centroid
  and averaged normal per cell, into a `Clusters`), `copy_medoid_attributes` and `collapse_indices`.
- **`render/ibl.rs`: `IblEnvironment::bake` (108)** records its passes through a `BakeEncoder`: `environment` (the
  panorama and its mip chain), `irradiance` and `prefilter`, in the old order and one submit.
- **`asset/hdr.rs`: `every_malformed_input_is_a_typed_error_not_a_panic` (108)** loops over two tables,
  `malformed_headers` and `malformed_scanlines`, the same 18 files and errors, each row named for what it breaks.
- **`tests/headless.rs`: `texture_slot_samples_its_declared_uv_set` (107)** renders through `render_uv_set_quad` and
  `red_blue_texture`; its assertions are unchanged.
- The four rows leave `rust-function-size.allow`, and the two `#[expect(clippy::too_many_lines)]` go with them.

### Changed (2026-11-17, four quality-queue functions are split under the 80-line limit)
- **`observant/src/web.rs`: `handle` (114 lines)** keeps the route table and hands its longer branches to
  `signalling`, `json_response`, `arrival` and `clip`; `add_page_headers` sets the CORS and isolation headers.
- **`gui/src/gui.rs`: `try_build_ui` (143)** builds from `build_pipeline`, `build_layout`, `set_state_on_click` and
  `watch_bus`.
- **`webgpu_renderer/tests/headless.rs`: `masked_card_casts_half_the_shadow_of_an_opaque_one` (135)** takes its card,
  texture, render and shadow count from `shadow_card`, `half_cut_texture`, `render_card_shadow_scene` and
  `darkened_to_shadow`; its assertions are unchanged.
- **`scripts/linux/tests/test-amd-gpu-promotion.py`: `valid_promotion` (127 lines, cc 65)** asks one checker per
  concern in the old order: trigger, build, attempt binding, clean-host, gpu-profile, stage. The old and new
  function agreed on 422 workflow variants (the test's mutation tables plus every single-line deletion).
- The four rows leave `rust-function-size.allow`, `function-size.allow` and `code-complexity.allow`, and the two
  `#[expect(clippy::too_many_lines)]` go with them.

### Security (2026-11-16, an audit ignore for ruzstd, which is locked but not built)
- `.cargo/audit.toml` ignores RUSTSEC-2026-0344 (owner decision), which had stopped the Linux lane since 216b0a1:
  `ruzstd` 0.7.3 comes only through `basisu` 0.1.0, whose only release requires `ruzstd ^0.7`, and the renderer
  enables `basisu` without `zstd`, so cargo-deny does not meet the crate in the built graph. A BACKLOG entry drops
  the ignore once basisu releases on `ruzstd` 0.9.1.

### Changed (2026-11-16, owner decision: the renderer builds at opt-level 1 in debug)
- **`[profile.dev.package.kataglyphis_webgpu_renderer] opt-level = 1`** in the workspace `Cargo.toml`; dependencies stay
  at 2. Measured in `:latest` on the 8-core arm64 host, `CARGO_BUILD_JOBS=2`, with a throwaway example over 5.9 M random
  boxes (the Colosseum's triangle count) through `tracer::bvh`: `build_parallel` on 8 threads 16.1-21.3 s at
  opt-level 0, 1.31-1.63 s at 1; the single-threaded `build` 75.6-76.7 s, then 4.2-4.4 s.
- **The cost is compile time**: the renderer's lib from clean 20 to 35 s, `cargo test -p kataglyphis_webgpu_renderer
  --no-run` after it 208 to 296 s; the whole suite then ran in 159 s instead of 186 (855 passed).

### Changed (2026-11-16, owner decision: clouds march at half resolution by default)
- **`CloudSettings::half_resolution` defaults on** (`render/clouds.rs`, the one place the default is set; the Sky tab,
  the web demo and `editor_snapshot` take it from there), so every cloud image moves: a quarter of the pixels march
  and the depth-aware upsample fills the rest, 63 to 80 % less cloud time on lavapipe (the measurements of the entry
  that added the switch). A half-resolution frame marches once per pixel without the forward path's MSAA spread, so a
  silhouette pixel in front of a cloud shows bare again unless the switch is off. The C++ engine flips its default in a
  separate BeschleunigerBallett change.
- Tests: three cloud tests measure what only the full march shows and now set `half_resolution: false`:
  `silhouette_pixels_in_front_of_a_cloud_are_clouded` tests the spread (at half resolution its 54 silhouette pixels
  showed no cloud); `enabling_clouds_changes_the_frame_and_adds_detail`, the C++ test's port, still passed but only
  by 0.0001 (detail 0.0063 without clouds, 0.0186 with the full march, 0.0064 with the half); and
  `a_grazing_view_through_the_slab_is_not_grainy` tests the estimator's grain, which the upsample smooths (luminance
  contrast 0.044 full, 0.019 half, both under its 0.15). The rest pass at the default with their thresholds untouched. `half_resolution_clouds_keep_off_the_wall_...` now
  asserts the default is on and switches the full march on explicitly: mean 0.049 levels, 40 of 16384 px over 2, none
  over 8, 1.011 of the rim's alpha. `gpu_timing.rs` keeps timing forward at full and deferred at half resolution.

### Changed (2026-11-16, owner decision: the C++ path tracer's bounce misses follow this one)
- **A path-traced bounce that misses keeps this renderer's sky**: the gradient, or the loaded environment, times the
  ambient strength and the environment's intensity. The owner decided that the C++ path tracer changes to match, not
  this one; BeschleunigerBallett tracks that work, so the `BACKLOG.md` item is gone. `tracer.md` and the roadmap's
  traced row say so.

### Security (2026-11-16, Zstandard KTX2 levels without ruzstd 0.7, RUSTSEC-2026-0344)
- **`ruzstd` 0.7.3 is out of the lock**: its decoder never bounded a block's decompressed size, so a file under
  128 KiB could allocate gigabytes (RUSTSEC-2026-0344, fixed in 0.9.1). It came only from `basisu` 0.1.0's default
  `zstd` feature, and `basisu` has no release past 0.1.0 (upstream's `ruzstd ^0.9.1` PR is unmerged), so the
  renderer builds `basisu` without that feature and inflates Zstandard-supercompressed UASTC KTX2 itself
  (`src/asset/ktx2_zstd.rs`) with `ruzstd` 0.9.1 (MIT, no `hash` feature), then hands basisu the uncompressed file.
- **Bounded**: each level must declare and inflate to exactly its 4x4 blocks' size, the chain at most 512 MiB; the
  read stops one byte past the level, and a frame's window is capped at its level's size (1 MiB at least). Tests: an
  8 KiB frame of RLE blocks that would inflate to 256 MiB stops at 4097 bytes, a 2 TiB window is refused, a
  Zstandard UASTC file transcodes and retargets to the same blocks as the uncompressed one.
  Zstandard on other formats stays refused (ETC1S is always BasisLZ).

### Added (2026-11-16, a weekly job for the Rust mutation scores)
- `rust-mutants.yml` runs ObservANT's five `cargo mutants` groups from `docs/testing.md` on Sundays and by hand, one
  job per group, through the new `scripts/linux/run-mutants.sh` (container step `mutants <group>`), and uploads each
  `mutants.out`; missed and timed-out mutants are its report, a failing baseline fails it (owner decision). Until the
  image pins cargo-mutants (hub CON238) each job warns and runs nothing. `test-run-mutants.sh` holds the file lists,
  the exit codes and the no-op.

### Changed (2026-11-16, streamed textures keep their CPU chains within a budget)
- **`TextureStreaming::cpu_bytes`** (256 MiB in `INTERACTIVE`) bounds the level chains streaming keeps on the CPU.
  Past it the least recently stepped chains are dropped, during the upload already, one texture at a time, so its
  peak is the budget plus one chain. A step that needs a dropped chain rebuilds it from the scene's image through
  the upload's own `material_chain`; the app keeps that image alive as the traced scene anyway, so the bound costs
  no second copy; the rebuild counts toward the frame's byte budget. A chain that no longer rebuilds as uploaded
  freezes the texture at its levels. A texture whose tail is its finest level, and every texture while streaming is
  off, keeps no chain. `TextureResidency` reports `cpu_bytes` and `regenerated`.
- **Measured** (`tests/texture_streaming.rs`, release, lavapipe on arm64 WSL): sixteen 2048x2048 RGBA8 textures keep
  256.0 MiB of chains instead of 341.3 MiB. A rebuild costs what the upload's own chain did: a CPU box filter of
  about 0.13 s for a 2048x2048 RGBA8 image (2.1 s for sixteen), a copy for BC. Thirteen rebuilt chains of sixteen
  render byte-identical to chains kept whole.

### Added (2026-11-16, streamed textures drop the levels the camera left behind)
- **Eviction** (`render/texture_stream.rs`, `coarser_base`, `evict_now`): a texture holding more than one level
  finer than any user needs (the margin, `EVICTION_MARGIN`) for `TextureStreaming::evict_after_frames` frames in a
  row (120 in `INTERACTIVE`, two seconds at 60 Hz; 0 never evicts) drops one level a frame, never past its upload's
  tail and never past the level it wants. Evictions share the frame's byte budget and run after every finer step;
  with the copy path an eviction copies its levels and writes nothing from the CPU. The margin keeps a camera at a
  level boundary from thrashing, the frame count one that comes and goes. A streaming texture now keeps its CPU
  chain for as long as streaming is on, since an evicted level may be needed again. `TextureResidency::evictions`
  counts them.
- **Measured** (`tests/texture_streaming.rs`, lavapipe): sixteen 1024x1024 RGBA8 textures, all resident (85.3 MiB),
  then the camera flies 400 units away. Residency per frame: 61.3, 37.3, 13.3, 3.3, then the 1.33 MiB tails from the
  fifth frame on, in 48 evictions that copied 29.3 MiB and wrote nothing. A texture evicted to its tail and streamed
  back renders byte-identical to the whole upload.

### Changed (2026-11-16, a streaming step copies the resident levels on the GPU)
- **A finer step writes only its new levels** (`render/forward/streamed_texture.rs`): the new texture gets the
  levels the old one lacks from the CPU chain and the rest by `copy_texture_to_texture` from the old texture, in one
  submit a frame. Before, every resident level was written again from the CPU. A backend that cannot copy the format
  (GL with a compressed texture, `gpu_copy_allowed`, checked at run time) keeps the CPU path, as does
  `TextureStreaming::gpu_copies = false`. `TextureResidency` counts `step_written_bytes` and `step_copied_bytes`.
- **Measured** (`tests/texture_streaming.rs`, lavapipe): one 1024x1024 texture from its 128-texel tail to the full
  chain in three steps. RGBA8: 5.25 MiB written from the CPU and 1.75 MiB copied, against 7.0 MiB written; BC1:
  0.66 MiB and 0.22 MiB against 0.88 MiB. Both paths render byte-identical frames.

### Added (2026-11-16, mip-tail texture streaming in the WebGPU renderer)
- **`ForwardRenderer::texture_streaming`** (`TextureStreaming`, off by default; the app sets
  `TextureStreaming::INTERACTIVE`): an upload writes each material texture's levels up to 128 texels a side and
  keeps the finer ones on the CPU. Each frame works out, per texture, the finest level any primitive using it needs:
  log2 of texels per pixel at the nearest point of the primitive's world AABB, from the slot's UV density (UV area
  over surface area), its `KHR_texture_transform` and the model's largest axis scale. Visible textures step first,
  then the furthest from what they need, then the cheapest; one level a frame each, within 8 MiB, the first step
  always. A step writes a new texture from the finer base (whole 4x4 blocks for BC/ETC2/ASTC, never past the device's
  side) and rebuilds the bind groups of the primitives that sample it, the MASK casters' shadow bundles included.
  Switching streaming off finishes every texture on the next frame; `finish_texture_streaming` does it at once,
  `texture_residency` reports resident and full bytes. Plain WebGPU, so the browser streams as well.
- **The upload path is one level chain** (`render/texture.rs`): RGBA8 box-filtered, BC passthrough, Basis
  retargeted to ETC2/ASTC or BC decoded on the CPU all become a `LevelChain` written by `write_chain` from any base.
- **Measured** (`tests/texture_streaming.rs`, release, lavapipe on arm64 WSL): sixteen 2048x2048 textures after the
  upload. RGBA8: 1.33 MiB on the GPU instead of 341.3 MiB, but 2.15 s against 2.27 s, as the CPU box filter, which
  the tail needs too, is nearly all of it. BC1 (no filter): 0.17 MiB instead of 42.7 MiB, in 2.6 ms instead of
  17.4 ms. A fully streamed frame is byte-identical to the whole upload's.

### Changed (2026-11-16, indirect draws from a GPU draw cull in the WebGPU renderer)
- **Every scene draw is `draw_indexed_indirect`** (`crates/webgpu_renderer/src/render/draw_cull.rs`,
  `shaders/draw_cull/draw_cull.slang`). A compute pass, `FramePass::DrawCull` first in every raster frame
  (`TimedPass::DrawCull`, "DrawCull"), takes one slot per primitive and winding run and writes its
  `DrawIndexedIndirectArgs` for the camera and each active cascade: the camera frustum, last frame's occlusion and the
  eye-inside guard for the camera, each cascade's frustum without its near plane for the casters; a culled slot keeps
  its index count and gets no instances. The forward, G-buffer, blended and shadow draws read those arguments; the
  mirrored run binds the instance buffer at its offset, so `first_instance` stays 0 without `INDIRECT_FIRST_INSTANCE`.
- **No CPU readback decides a draw any more.** The occlusion query pass resolves into a storage buffer and the compute
  culler keeps its visibility buffer; the next frame's draw cull reads either on the GPU. Their readback rings remain
  for `occlusion_visibility`, `occlusion_samples` and `gpu_culling_visibility` only, and both now measure every frame,
  skipping only the copy when no ring slot is free. The Visibility counts (`occlusion_cull_stats`, `primitive_stats`,
  `shadow_caster_stats`) are GPU counters behind a non-blocking readback: current after `render_to_pixels`, a frame or
  two late in a window.
- **The CPU still skips encoding what its exact frustum test culls**, camera and cascades alike: wgpu's encode and
  submit cost grows with every draw, culled or not. Encoding all 1600 cubes of a 40x40 grid and leaving the frustum to
  the GPU took the median CPU frame (encode + submit, release, llvmpipe, 320x180) from 5.4 to 11.8 ms. With the
  pre-cull, close (441 drawn) and overview (1449 drawn), frustum only / with the compute culler / with queries: before
  5.96 / 6.02 / 6.14 and 7.01 / 7.13 / 7.38 ms, after 6.38 / 8.74 / 9.54 and 9.29 / 12.49 / 10.09 ms. Most of it is
  wgpu's default indirect-call validation (`InstanceFlags::VALIDATION_INDIRECT_CALL`, a check pass per indirect draw):
  with `WGPU_VALIDATION_INDIRECT_CALL=0` the same run took 6.23 / 6.42 / 6.89 and 7.45 / 7.72 / 8.04 ms. Release builds
  therefore switch it off (`context::instance_flags`; the variable set to 1 restores it), debug builds and the tests keep
  it. Occlusion-culled draws are still encoded, since only the GPU knows them.
- One draw per slot, natively and on the web: every draw rebinds its material group and buffers, so
  `multi_draw_indexed_indirect` needs a shared vertex/index buffer and bindless materials first.
- Images: a hash of the frame, HDR, depth and shadow map with the Visibility counts over 72 settings (forward and
  deferred, frustum culling on and off, no occlusion, queries and the compute culler, one and three cascades, three
  cameras, a 123-primitive scene with blended, double-sided and mirrored-instanced primitives) was identical before
  and after.
- Tests: `tests/indirect_draws.rs` (a culled draw has no instances and a drawn one exact arguments, a mirrored run is
  its own draw, a camera turn culls and draws again, blended draws are frustum-culled, each cascade keeps only its
  casters, and occlusion by queries and by compute culls the hidden cubes while the frame stays identical to an
  unculled one); `tests/cull_constants.rs` pins the draw cull's workgroup and layouts.

### Added (2026-11-16, glTF `KHR_texture_basisu` and ETC2/ASTC Basis targets in the WebGPU renderer)
- **glTF `KHR_texture_basisu`**: `load_gltf` and `load_gltf_slice` no longer go through `gltf::import`, which
  decodes every image itself and refuses `image/ktx2`. `src/asset/gltf_images.rs` parses without gltf's
  validation, accepts the extension in `extensionsRequired` and as a texture's only source, then validates the
  rest as gltf does. A KTX2 image (by MIME type or `.ktx2` URI; GLB view, data URI or file) loads through
  `load_ktx2`, every other image through gltf's own `image::Data::from_source`, so every existing glTF imports
  the same images. A texture takes its extension image when that loads, else its core `source` with a warning;
  without a fallback the failure fails the load. Fixtures: `cube_basisu.gltf` (required, no fallback,
  `ramp_uastc.ktx2`) and `cube_basisu_fallback.gltf` (a KTX2 that is not one, and a 2x2 red PNG fallback). On
  llvmpipe the first draws the ramp's red, green and blue corners (555/452/624 dominant pixels at 128x128, with
  BC and decoded alike), the second only red.
- **Basis targets by adapter**: `CompressedFormat::Etc2Rgba8Unorm` and `Astc4x4RgbaUnorm`; the device requests
  `TEXTURE_COMPRESSION_ETC2` and `_ASTC` where offered (`GpuContext::supports_etc2`, `supports_astc`). The load
  still transcodes to BC7 and keeps the KTX2 (`CompressedTexture::basis_source`); an upload without BC
  transcodes it again to ETC2, else ASTC 4x4, and only without either decodes BC7 on the CPU. A failed
  transcode or upload problem falls back to that BC7 path.
- **Tested on the CPU only**: llvmpipe and lavapipe expose neither ETC2 nor ASTC, so the GPU test of that path
  skips there. `basis.rs` decodes the transcoded blocks: ETC2 through a test decoder written from the
  specification (ETC1 modes plus EAC alpha; it panics on T, H and planar), ASTC through basisu's own LDR block
  decoder. Level 0 against the source ramp: ETC1S to ETC2 7.0 mean, identical to basisu's RGBA32; ETC1S to
  ASTC 7.0 (0.35 from RGBA32); UASTC to ETC2 4.1 (its ETC1 hint); UASTC to ASTC 1.3, identical to RGBA32.

### Added (2026-11-16, Basis KTX2 transcoding in the WebGPU renderer)
- **`load_ktx2` transcodes Basis Universal KTX2**: ETC1S (BasisLZ) and UASTC LDR (uncompressed; Zstandard levels
  go through `ruzstd`, untested here) become a BC7 mip chain (`src/asset/basis.rs`), or RGBA8 when the base is not whole 4x4 blocks. An adapter
  without BC takes the existing CPU BC7 decode, so the same file draws everywhere. The transcoder is the
  pure-Rust `basisu` 0.1.0 (Apache-2.0, a port of basisu v2_1_0's transcoder, plus `ruzstd` 0.7.3, MIT), so the
  wasm32 demo builds it too, where the `basis-universal` C++ binding would need a C++ toolchain for
  `wasm32-unknown-unknown`.
  UASTC HDR, ASTC/XUASTC sources, video, cubemaps and arrays are refused by name.
- **Fixtures**: `ramp_etc1s.ktx2` (835 B) and `ramp_uastc.ktx2` (1664 B), a 32x32 ramp with six levels encoded
  by `basis-universal` 0.3.1 (basisu 1.16) and repacked from `.basis` by `tests/assets/repack_basis_ktx2.py`;
  `green_uastc.ktx2` (332 B), solid-colour UASTC blocks a unit test rebuilds byte for byte. Measured against the
  source on level 0: ETC1S to BC7 5.1 mean (34 max) of 255, to RGBA32 7.0; UASTC to BC7 1.3 (9 max). The tests
  bound ETC1S at 10 and UASTC at 2, with the transposed ramp as a negative control, and upload both, with and
  without BC, inside a validation scope.
- **ETC2/ASTC targets and glTF `KHR_texture_basisu`** followed the same day (next entry).

### Added (2026-11-16, ObservANT's visit rules replay against scenarios)
- **Five hard cases replay through the visit rules in the `test` step**: `crates/observant/tests/scenarios.rs`
  reads `tests/scenarios/*.jsonl` and drives each run through the default `score` and `max_box_area`, the spots
  marked not a cat, `counted` and `Presence` (`capture::replay`, the same `Visits::record` the camera calls, which
  now returns the change), asserting the visits and stays within 1 s. The scenarios are synthesised from the hand
  observations in `docs/observant.md` and here by `tests/scenarios/synthesise.py`, not recorded on a Pi, and their
  `provenance` says so: `drying-rack-still` (the rack at 0.27 to 0.34 that never moves: no visit),
  `drying-rack-cat-in-front` (the rack under its ignored spot and a cat in front of it: one visit of 44 s),
  `cat-behind-the-sofa` (50 s out of sight: one visit of 112 s), `feeding-hour` (two cats, breaks of 40 and 30 s,
  then 98 s: two visits) and `dark-room` (lone 0.2x hits, a lamp's whole-frame box at 0.31 and 0.2x boxes, a dim cat
  at 0.25 to 0.31: one visit of 51 s).
- **Each rule fails its scenario when broken**, measured by planting the change and replaying:

  | Change | Fails | Replayed |
  | --- | --- | --- |
  | `CONFIRM` 2 → 1 | `dark-room` | a lone hit arrives at 15 s |
  | `RETURN` 60 → 40 s | `cat-behind-the-sofa` | two visits |
  | `RETURN` 60 → 120 s | `feeding-hour` (and two more stay open) | the 98 s break merges |
  | `score` 0.25 → 0.3 | `dark-room` | the dim cat never arrives |
  | `score` 0.25 → 0.2 | `dark-room` | the lamp's 0.2x boxes arrive at 150.5 s |
  | `max_box_area` 0.9 → 1.0 | `dark-room` | the lamp's whole-frame box arrives |
  | `IGNORE_IOU` 0.5 → 0.99 | `drying-rack-cat-in-front` | the rack arrives at 1 s and never leaves |
  | `counted` without the motion gate | `drying-rack-still` | the rack arrives at 61 s |
- **`--record-scenario FILE`** (`record_scenario`, off by default) writes a live run in that format: a header (size,
  `inference_fps`, the ignored spots at the start, `floor`, `provenance`), then per model run `t`, the boxes and the
  lately moved blocks as runs (`scenario::Recorder`). While it records the model is asked down to 0.1
  (`RECORD_FLOOR`) and the service applies `score` itself, so a replay can judge a lower threshold. A recording
  replaces a synthesised scenario once its visits are written into `EXPECTED`.

### Changed (2026-11-16, render graph v2: the post chain)
- **Bloom, SSAO and FXAA render into the frame graph's pool** (`render/forward/frame_graph.rs`'s
  `transient_targets`): bloom's half-resolution output and scratch (`Bloom`, `BloomScratch`), SSAO's raw and blurred
  occlusion (`AmbientRaw`, `Ambient`) and FXAA's input (`Tonemapped`, in the tonemap's output format, which
  `FrameConfig::output_format` carries). `BloomPass::bind`, `SsaoPass::bind` and `FxaaPass::prepare` take the pool's
  views and rebind when it moves one; a frame without the row backs none, and the tonemap samples a zero texel in
  their place, as their strength is zero there. On an even output bloom's output takes the half-resolution cloud
  march's texture. 1920x1080 deferred + clouds + bloom, SSAO and FXAA: 206.7 MiB of these targets before the graph,
  95.9 MiB with a texture each, 80.1 MiB aliased (scene and clouds 63.3, bloom 7.9, SSAO 1.0, FXAA 7.9); with the
  half-resolution march 210.6, 99.9 and still 80.1 MiB.
- **The trace resolve records in its own row**: `TracedPasses::encode` records the kernel and `encode_resolve` the
  resolve (`TraceResolve` holds its targets and the sky that draws after it), so `trace_resolve` no longer rides on
  the kernel's row. `TimedPass` and its names are unchanged.
- No image moves: frame, HDR, depth and cloud hashes over 21 settings (forward, deferred, clouds full and half, FXAA
  off and always, bloom or SSAO off, auto exposure, both cullers, an odd output, ray and path traced with and
  without clouds), two frames each on a fresh renderer and again in one renderer switching through all of them, were
  bit-identical before and after.
- Tests: `frame_graph::tests` (the post targets exist exactly when their rows run, bloom takes the half march only
  when the sizes agree, the measurement above with a row per pass); `tests/deferred.rs`'s pool bytes count bloom,
  SSAO and FXAA.

### Changed (2026-11-16, render graph v2)
- **The frame is compiled from a render graph every frame** (`crates/webgpu_renderer/src/render/graph.rs`). Passes
  declare what they read and write; `FrameGraph::compile` orders them by those edges (Kahn, ties to the order rows were
  added in), culls passes no exported resource needs, fails a cycle, an undefined read or a second writer, and packs
  transient textures into slots: equal descriptions, lifetimes that never meet. wgpu places the barriers itself, so the
  graph's job is order and lifetimes. `TransientPool` backs the slots, reuses textures of equal description across
  frames, drops the rest, and says when a target moved, which rebinds what samples it.
- **The renderer's frame is a graph of its settings** (`render/forward/frame_graph.rs`): drawn mode, raster path,
  clouds (half resolution, noise pending), bloom, SSAO, auto exposure, culling and FXAA choose the rows; each row is one
  `ForwardRenderer` method (`render/forward/record.rs`). The rows are added in the old record order, so the derived
  order is that order and no image moves: a hash of the frame, HDR, depth and cloud targets over 16 settings (forward,
  deferred, clouds full and half, FXAA off, SSAO and bloom off, auto exposure, both cullers, ray and path traced) was
  bit-identical before and after. `TimedPass` and its names are unchanged.
- **Transients**: the forward MSAA HDR and depth, the HDR and depth targets, the depth spread, the G-buffer and the
  cloud targets. A deferred frame holds no MSAA targets, a forward one no G-buffer, a traced one neither, and a
  deferred frame's clouds reuse the G-buffer normal's texture. At 1920x1080, deferred + clouds + bloom, SSAO and FXAA:
  189.8 MiB of these targets before, 79.1 MiB with a texture each, 63.3 MiB aliased; forward + clouds stays 150.3 MiB,
  a traced frame with clouds takes 39.6. Bloom's chain, SSAO's targets and FXAA's intermediate stay their passes'
  own (`BACKLOG.md`). `read_cloud_target` returns `None` after a frame without clouds, where it returned the last march.
- Tests: `graph::tests` (derived order, stable tie-break, culling, exported side outputs, the cycle, undefined read and
  double write errors, aliasing, and 2000 random graphs whose aliased transients never overlap);
  `frame_graph::tests` (all 960 setting combinations compile and record every row, the hand-written order, the
  v1 timing and cloud/FXAA order checks, only the drawn path's targets, the measurement above); `tests/deferred.rs`
  `each_path_holds_only_its_own_targets_and_deferred_clouds_alias_the_gbuffer` (the pool's bytes on a device).

### Removed (2026-11-16, shader leftovers)
- **`traced.slang` drops its dead `import sky_model`**: unused since 18e178a, as `trace_shading.slang` imports
  `sky_model` for `sky_with_sun` and `bounce_sky` itself. No WGSL changes.
- **`brdf.slang` drops `geometry_smith`**: no shader called it after 7354e2d; `geometry_smith_k` with
  `smith_k_analytic` is the same value. A consumer calling it (BeschleunigerBallett's `tests/brdf_test.slang`) passes
  `smith_k_analytic(roughness)` to `geometry_smith_k` instead.

### Added (2026-11-16, Slang import gate)
- **`scripts/check-slang-imports.py` fails a dead Slang `import`** (a module none of whose top-level names the
  importer mentions), run by `pre-push-checks.sh` and so by `lint-gates.yml`'s script suites; fixtures in
  `scripts/linux/tests/test-slang-imports.sh`. `docs/testing.md` says what counts as a use.

### Added (2026-11-16, clouds at half resolution, off by default)
- **`CloudSettings::half_resolution` marches a quarter of the pixels** (`render/forward/cloud_pass.rs`,
  `shaders/clouds/cloud_march.slang`): the march writes a target half as wide and high, each texel marching to the
  nearest scene depth of the 2x2 pixels it covers, and `fs_upsample` fills the full-size cloud target from the four
  nearest texels, weighted bilinearly and by `cloud_upsample_depth_weight` (`volumetric_clouds.slang`: the relative
  distance difference, so a texel across a depth edge counts for nothing). The tonemap and bloom read the full-size
  target as before; such a frame marches once per pixel, without the MSAA spread. Off by default, so no image moves;
  the Sky tab's CLOUDS section has the switch. `dump_gpu_timings` takes `--clouds` and `--half-res-clouds` (the camera
  inside a thin box, so every pixel marches).
- **Measured on lavapipe** (1280x720, 96 frames, the `Clouds` span covering march and upsample; another build shared
  the host, so absolute times are loose, the ratios less so): the camera inside a thin box over `cube_on_plane`
  320.7 to 65.6 ms (-80 %), the image 0.002 levels apart on average; the default slab seen from below at a grazing
  angle 356.8 to 108.0 ms (-70 %), mean 0.87 levels, 7.5 % of pixels more than 2 levels and 0.40 % more than 8 apart,
  at most 25; the dense low slab of `enabling_clouds_changes_the_frame_and_adds_detail` 146.7 to 54.8 ms (-63 %), mean
  1.18 levels, 11.3 % over 2, 2.9 % over 8, 0.17 % over 24, at most 40, where the fine noise's thin streaks show
  stair steps. The default stayed off for the owner to decide; it is on since the owner's decision the same day.
- Tests: `half_resolution_clouds_keep_off_the_wall_and_close_to_the_full_march` (`tests/clouds.rs`, 128x128): no cloud
  over a wall in front of the box, the sky just beside it keeps 1.01 of the full march's alpha (a plain bilinear
  upsample: 0.85), the shown frame 0.05 levels apart on average, none over 8; switching it off restores the full
  march exactly. `gpu_timing.rs` times the deferred run at half resolution.

### Added (2026-11-16, the wind moves the clouds)
- **The noise drifts through the cloud box with time** (`sample_density`, `shaders/common/volumetric_clouds.slang`):
  `cloud_unpack` reads a wind offset from `cloudLightMarch.yzw`, which the C++ engine packs as zero, and the noise
  lookup subtracts it; the box stays put. The host packs wind velocity times time, wrapped in f64 to the noise's
  256-unit period (`CloudSettings::wind_offset`, `NOISE_PERIOD`), so a long run keeps f32 precision and an offset of
  zero is today's image. `ForwardRenderer::cloud_time_seconds` is the clock: the app sets it from its own each frame,
  everything else leaves it at 0, so every test and snapshot stays deterministic. The default wind is (4, 0, 1.5)
  units per second (a fine noise tile every 15 s); the Sky tab's CLOUDS section has a Wind row. The march costs one
  subtraction more.
- Tests: `the_wind_moves_the_clouds_with_time_and_a_pinned_time_repeats` (`tests/clouds.rs`): time 0 draws the still
  cloud bit for bit, a pinned time repeats its frame, 20 units of wind move the alpha of 1671 of the box's 1792 pixels
  by more than 0.02 with no cloud outside the box, and 256 units later the frame is the same again;
  `the_wind_wraps_at_a_period_both_noise_lookups_share` (`cloud_constants.rs`), the offset's unpack
  (`cloud_math.rs`), its wrap after a day (`render::clouds`) and the app's clock (`app::frame`).

### Changed (2026-11-16, Scale alone sizes the cloud box)
- **Density no longer resizes the cloud box** (`cloud_unpack`, `shaders/common/volumetric_clouds.slang`): the half
  extents are `cloudMeshScale.xyz * 10`, where they were that times Density (`cloudMeshScale.w`), so a thinner cloud
  shrank its box with it. Density still multiplies every noise sample. The default Scale becomes (630, 3.15, 630), the
  old (1000, 5, 1000) times the default Density 0.63, so the default slab keeps its 6300 by 31.5 half extents, and
  `CloudSettings::place_box` takes the half extents without Density: no test image moves. The C++ engine packs the
  same block, so its boxes grow by 1/Density with the next pin bump until its default Scale and `place_cloud_box`
  follow (`BACKLOG.md`).
- Tests: `density_and_scale_change_apart` (`tests/clouds.rs`): a quarter Density keeps all 1728 clouded pixels of a
  box (0 change; the old unpack moved 1648) while its alpha falls from 171 to 45, and a box 1.5 times as wide changes
  no ray it does not lengthen (alpha bit for bit, inside the back face's outline); `cloud_math.rs` unpacks one
  Scale at two Densities to one radius.

### Changed (2026-11-16, one path estimator for both path tracers)
- **`shaders/tracer/path_estimator.slang` moves to `shaders/common/path_estimator.slang`**, so the C++
  `path_tracing.slang` can import it with the next pin bump instead of keeping its own copies. Russian roulette
  (`russian_roulette_survives`, was `traced.slang`'s `survives`) and the per-pixel seed (`path_rng_seed`) join the
  RNG, the basis, the visible-normal GGX sampling, its pdf, the lobe probability and `sample_bounce`. Diffed against
  the C++ kernel: RNG constants, seed, basis, sampler, pdf, lobe probability, clamps and roulette are the same; the
  C++ bounce still weights by `brdf_direct`'s analytic Smith remap, which over-masks a sampled lobe, so its goldens
  move when it takes the shared `sample_bounce` and `brdf_sampled`. The emitted `traced.wgsl` changes only by those
  two names.
- Tests: `shaders/tests/path_estimator_test.slang` calls every function and emits to SPIR-V and WGSL.

### Changed (2026-11-16, the NVIDIA promotion test checks its contract per job)
- **`scripts/linux/tests/test-nvidia-gpu-promotion.py`: `valid` (171 lines, cc 21) and `test_wiring_and_mutations`
  (156) fall under the limits**, and their rows leave `function-size.allow` and `code-complexity.allow`. `valid` cuts
  the sections once (`jobs_of`) and asks one checker per concern: the callers, the matrix outputs, the attempt guards,
  trigger and select, the producer, clean-host, gpu-profile and stage. The mutation tables are module constants and
  `assert_each_occurrence_rejected` mutates one occurrence at a time. The old and new `valid` agreed on 574 workflow
  variants (the mutation tables plus every single-line deletion of both workflows).

### Changed (2026-11-16, the OBJ converter's two largest functions are split)
- **`asset/obj_to_gltf.rs`: `to_gltf` (281 lines) and `parse_obj_with_materials` (171) fall under the 80-line limit**,
  their rows leave `rust-function-size.allow`. `to_gltf` assembles the document from `write_buffer`,
  `primitives_json`, `image_uris`, `texture_arrays_json`, `materials_json` (one `material_json` per material, with
  `metallic_factor_json`, `roughness_factor_json` and `emissive_json`) and `color_json`; the parser keeps its
  keyword match and hands each directive to an `ObjParser`. `material_texture_uris` replaces the three copies of the
  texture-slot list. The output is byte-identical to the old code's on 17 OBJs (with and without materials, the
  error messages included); the tests are unchanged.

### Fixed (2026-11-16, a path-traced bounce masks with the Smith remap for sampled light)
- **The path tracer's bounces take Epic's `k = alpha / 2`** (`brdf_sampled`, `shaders/common/brdf.slang`;
  `sample_bounce`, `shaders/tracer/path_estimator.slang`). The bounce weight evaluated `brdf_direct`, whose
  `k = (r + 1)^2 / 8` is meant for analytic lights and over-masks a sampled lobe at grazing angles. A white metal card
  in the furnace, roughness 0.3: 0.974 to 0.987 at `mu` 1 and 0.668 to 0.899 at `mu` 0.5 (the exact height-correlated
  Smith lobe: 0.991 and 0.975); roughness 0.7: 0.638 to 0.671 and 0.524 to 0.613 (exact 0.698 and 0.704). NEE and the
  raster keep `brdf_direct`, bit-identical in the emitted WGSL; the shadow rig's furnace mean moves from 0.987 to 0.994.
- **New in `brdf.slang`, `brdf_direct` and `geometry_smith` unchanged**: `smith_k_analytic`, `smith_k_sampled`,
  `geometry_smith_k` and `brdf_smith_k` (the BRDF with a given remap), and `brdf_sampled`. The C++ path tracer's
  bounce (`path_tracing.slang`) should switch to `brdf_sampled` with the next pin bump, and its furnace oracle with it.
- Tests: the furnace quadrature takes the remap (`Smith`), the cards expect `brdf_sampled`'s E(mu), and the metal card
  must land closer to the exact Smith lobe than the analytic remap (failed before at roughness 0.3, `mu` 1: 0.974
  against the remap's 0.976 and the exact 0.991). The dielectric card at roughness 0.25, `mu` 0.5 now reads 1.024
  (E(mu) 1.022, against the analytic remap's 1.004): Epic's diffuse does not shrink with the masking.

### Fixed (2026-11-16, PCF taps compare at the receiver plane's depth)
- **A receiver sloped against the light no longer shadows itself at larger PCF radii** (`shadow_visibility`,
  `shaders/forward/forward_lighting.slang`). Every tap compared against the centre's depth with one bias, so an outer
  tap a few texels away read the receiver's own nearer depth as an occluder. On a lone ground plane under 15, 30 and 50
  degree suns (2048 texels, 3 cascades), the pixels darkened by 3+ levels were 0, 0 and 0 at radius 2, 36893, 905 and
  743 at radius 3, and all 63994 at radius 5; now 0 at every radius. Radius 0 is bit-identical.
- **The kernel is shared**: `shaders/common/shadow_pcf.slang` (`receiver_plane_depth_slope`, `IShadowTaps`,
  `pcf_visibility`). The slope comes from the shading normal and the affine light-space matrix's cofactor rows, not
  from derivatives, which the deferred pass cannot take; it stops growing past 84 degrees to the light axis
  (`PCF_MIN_RECEIVER_COS`). The C++ `cascaded_shadow.slang` can import it with the next pin bump;
  `shaders/tests/shadow_pcf_test.slang` emits it to SPIR-V with a combined `Sampler2DArrayShadow` as that file binds.
- Tests: `a_sloped_receiver_stays_lit_at_every_pcf_radius_and_shadows_still_darken` (a lone ground at radius 0, 2, 3
  and 5 under three suns, and a card's shadow on it: 191 to 624 pixels at every radius). Controls: a zero slope
  reproduces the old counts exactly; the uv y sign flipped darkens the whole ground from radius 2.

### Fixed (2026-11-16, the cloud noise tiles, so no seam crosses a cloud box)
- **Every channel of the noise volume tiles** (`noise_volume_texel`, `shaders/common/volumetric_clouds.slang`). The
  march wraps box-local coordinates with `frac`, so a channel that does not continue across the volume's faces showed
  a faint cross through the box centre, as looking up at the default slab. `fbm_value` takes x's period and
  `valueNoise` wraps its lattice cells into it per octave (`wrap_cell`), each octave hashing the cells the old
  `x * 2 + 100` recurrence hashed. Worley did not tile either: it wrapped neighbour cells with `fmod`, which keeps the
  dividend's sign, so cell -1 was not cell `numCells - 1`. Across a face the mean step was 7 to 27 times an inner texel
  step for all four channels (0.10 to 0.17 against 0.006 to 0.031); now within 1.1 times, and below it for the fBm
  channels, whose lattice points meet at the face.
- **The box centre reads the volume's middle** (`sample_density` adds 0.5 inside both `frac`s). The tiled noise at the
  face, where every small box sat, held about two thirds of the old density (a CPU replica's mean over the tests'
  16 x 10 x 8 box: 0.026 against 0.039); the middle, which tiling leaves as it was, holds 0.037. Without the shift five
  cloud tests found too little cloud to judge.
- **The C++ engine reads both**: its `noise_volume.slang` writes `noise_volume_texel` and its march calls
  `sample_density`, so its cloud goldens move with the next pin bump (`BACKLOG.md`).
- Tests: `every_noise_channel_tiles_across_the_volume_faces` (each channel's step across each face under twice its
  inner step; all twelve failed before). `a_daylit_cloud_is_not_much_darker_than_the_sky_behind_it` marches density
  1.5, as its box at 1.0 now holds 604 dense pixels, under its floor of 819; it shows 77 % of the sky (79 % before).

### Changed (2026-11-16, ObservANT's capture loop keeps its camera apart from its logic)
- **`crates/observant/src/capture.rs` holds only what needs a camera**: the worker, its pipelines, the bus and the
  inference thread. `capture/logic.rs` holds the rest, which a test drives with set values: `Timing`, `Backoff` and
  the pause, the boxes' lifetime, `Visits` (now built by `Visits::new` from the config) and `counted`, the arrival
  photo, and the frame geometry (`capture_size`, `I420Layout`, `isp_scales`, `flip_method`, `exact_frame`).
  `capture::Timing` stays where `main.rs` names it. The tests of the moved code moved with it, unchanged; the
  `cargo mutants` row and file list in `docs/testing.md` name both files.

### Fixed (2026-11-16, the clouds are lit by the sky and no longer grainy at a grazing angle)
- **The shared estimator scatters the sky as ambient** (`shaders/common/volumetric_clouds.slang`). It lit a cloud by
  the sun's single scattering alone, so dense cloud showed 48 % of the luminance of the sky behind it (the default sun
  and procedural sky, a box at the horizon, linear HDR). A sample now also scatters `CloudAmbient`, the drawn sky's
  mean radiance over the upper and the lower hemisphere, blended by its height in the box: a conservatively scattering
  medium under uniform sky light shows that sky's radiance. The host fills it per sky mode
  (`render::clouds::CloudAmbient`): the procedural gradient's per-hemisphere integrals in closed form, a cube map's
  faces sRGB-decoded and untonemapped as the sky pass draws them (64 texels a face edge at most), or the navy; a
  path-traced frame always takes the procedural one, which its camera misses keep. The sun
  adds Wrenninge et al.'s scattering octaves (three, each halving energy, light depth and g), and each step's
  in-scattering is integrated exactly (`1 - exp(-density * dt)`), so a long step cannot overshoot. The same box now
  shows 79 %; with powder off 109 %.
- **A long path through the box takes more steps.** The slider's count spans the box's thinnest extent; a longer path
  takes proportionally more, at most four times the slider's and 128 (`cloud_march_steps`), so the default 8 become
  at most 32. Powder reads the slider's step through that extent instead of the step taken, so the count does not
  change it. Looking up through the default slab at 3 to 34 degrees, neighbouring pixels differed by 42 % of the
  cloud's luminance (8 steps) and 31 % at 128; now 4.5 % (128 steps: 2.0 %), and alpha's neighbour roughness went
  from 1.58 to 1.11 times the 128-step march's. Sampling the coarse noise in place of the fine one on long steps was
  measured too and dropped: at a fixed count it took alpha from 1.58 to 2.2 times the 128-step roughness.
- **The C++ engine keeps its call.** `march_clouds` keeps its seven-argument overload, which lights by the analytic
  sky; the eight-argument one takes `CloudAmbient`. `light_march` became `light_optical_depth`, which the octaves need.
  The engine's cloud goldens move with the next pin bump (`BACKLOG.md`).
- Tests: `a_daylit_cloud_is_not_much_darker_than_the_sky_behind_it` (above 70 %),
  `a_grazing_view_through_the_slab_is_not_grainy` (luminance roughness under 15 %, alpha within 1.25 times 128
  steps'; 1.58 with the step count fixed), `the_cloud_ambient_is_the_drawn_sky` (the cube map's and the navy's
  ambient against the HDR sky the pass drew), `a_longer_path_takes_more_steps_within_a_bound` (`cloud_math.rs`), and
  the closed forms against the panorama's integral and a solid cube map (`render::clouds`).
  `clouds_appear_when_enabled_and_vanish_when_disabled`, `geometry_in_front_of_the_clouds_hides_them` and
  `feature_matrix.rs`'s cloud scene now look at the navy, as the C++ goldens do, the first and the last without
  powder: over the horizon, the procedural sky's brightest band, an ambient-lit cloud changed only 191 of 2992
  pixels by more than 5 levels. The path-traced frame keeps that horizon, so the matrix checks its march against
  forward's alone there.

### Fixed (2026-11-16, the headless GPU tests' intermittent crash has a cause on arm64)
- **llvmpipe at 256-bit vectors corrupts the heap on aarch64.** Looping every renderer GPU test binary at
  `--test-threads 4` in the image on the arm64 dev host (Mesa 26.0.8, LLVM 21.1.8): at the image's
  `LP_NATIVE_VECTOR_WIDTH=256`, 6 of 270 binary runs crashed (`occlusion` 4 of 10), plus 4 in about 50 under gdb;
  at 128, none of 405, nor `occlusion` 100 times at 14 threads. The `occlusion` crash of 2026-10-22, after 7 of 11
  cases, has this shape; its width was not recorded. The stacks: a SIGSEGV in
  `llvm::SelectionDAG::createOperands` under MCJIT on an llvmpipe thread, and glibc's `double free or corruption` and
  `free(): invalid size` when a test thread frees its arena on exit. Serially, 25 runs each of `deferred` and
  `occlusion` at 256 passed: it takes concurrent compiles at 256 bits, which points at a race in LLVM's AArch64 backend.
- **The tests refuse that adapter.** `GpuContext::headless_or_skip` checks the adapter before it makes a device and
  refuses llvmpipe wider than 128 bits on aarch64 (`check_test_adapter`), naming `LP_NATIVE_VECTOR_WIDTH=128`: under
  `KATAGLYPHIS_REQUIRE_GPU` every GPU test fails at once instead of a binary crashing one run in a few. CI already
  exported 128 on arm64; a bare `cargo test` in the image did not. The app keeps the adapter.
  Afterwards, 405 more binary runs at 128 passed, and at 256 all 270 failed at once with that message, none by a signal.
- Tests: `llvmpipe_wider_than_neon_is_refused_on_aarch64_only` (256 refused on aarch64; 128 there, 256 and 512 on
  x86_64 and a hardware adapter pass). The amd64 crash of 2026-10-19 stays unreproduced (BACKLOG P3).

### Changed (2026-11-16, the traced scene uploads over frames and frees its CPU geometry)
- **The first upload of a traced scene spreads over frames.** `TraceUpload` (`render/tracer/upload.rs`) makes every
  buffer and texture array at once, then writes at most `TraceBuildOptions::upload_bytes_per_frame` a frame
  (`UPLOAD_BYTES_PER_FRAME`, 64 MiB: the full Colosseum's half gigabyte in about eight frames, not one), in pieces of at
  most 64 K entries or one mip level; the frame rasters meanwhile and `TraceStatus::Building` reports
  `TraceStage::Uploading` with the share written. `set_instances` during the upload restarts the build as during the
  build, and a model transform set meanwhile reaches the top level when the upload ends. `TraceGpuScene::upload` and
  `finish_build` still upload in one go.
- **After the upload the CPU keeps only what the top level is rebuilt from.** `TraceScene::release_geometry` drops the
  triangles, positions, packed vertices and texels (the full Colosseum: about 175 MiB of nodes stay of about 480 MiB),
  unless a mesh deforms, which re-poses from them, or `TraceBuildOptions::keep_cpu_geometry` keeps them for CPU queries;
  `triangle_count`, `vertex_count` and the stats keep the counts, and a recount keeps the uploaded layers' bytes.
- Tests: `tests/tracer.rs` uploads a textured cube at 256 bytes a frame over 8 frames, untraced until the last, then
  finds its CPU geometry gone, its nodes and stats equal to a one-shot upload's and every one of 1600 rays hitting the
  same triangle on both GPUs and on the CPU; a skinned bar keeps its geometry. Mutants: ignoring the budget, never
  writing the triangles and never releasing each fail it.

### Fixed (2026-11-16, no tofu in egui's debug windows)
- **egui's Style editor and inspection windows draw their symbols.** Two subsets of the fonts egui itself ships
  (epaint_default_fonts 0.37.0) follow Roboto and Cousine in both families: Noto Emoji (OFL-1.1) cut to the 18 symbols
  of those windows it has, and emoji-icon-font (MIT) cut to the 8 it lacks (`assets/fonts/NotoEmoji-Subset.ttf`,
  `EmojiIcon-Subset.ttf`, 11 KiB together). `assets/fonts/NOTICE` records each source, its hash, the `pyftsubset`
  command that reproduces the subset and the MIT text, so the files BeschleunigerBallett's docs build stages beside
  the demo (`NOTICE`, `OFL-1.1.txt`, `Apache-2.0.txt`) still carry every licence.
- Tests: `ui::fonts` renders both windows and finds no character without a glyph (the old chain drew 12 as tofu),
  checks the 26 symbols in both families, and pins both subsets' hashes to the ones `NOTICE` records.

### Fixed (2026-11-16, egui text weighs natively what it weighs in the browser)
- **egui paints through the output's linear twin.** On an sRGB surface egui's coverage blended in linear light, so
  text came out a different weight than on the browser's non-sRGB canvas. The surface now carries its non-sRGB view
  format (`view_formats`, where the adapter has `SURFACE_VIEW_FORMATS` and `VIEW_FORMATS`), `GpuContext::ui_format`
  names it, and `StudioApp` paints the scene through the sRGB view and the editor through the linear one
  (`Overlay::format`), also offscreen (`create_viewable_2d_texture`). Without the flags it paints as before.
- Tests: `app::frame` `editor_text_on_an_srgb_target_weighs_what_it_does_on_a_linear_one` compares the menu bar of an
  sRGB and a linear offscreen frame: identical (913887 levels of ink on both, worst texel 0), where the old path left
  884632 against 913887 and a texel 30 levels off.

### Added (2026-11-16, F5 reloads the post chain)
- **`reload_shaders` rebuilds every pass of the frame.** `ShaderSources` carries twelve files (`FILES`, read in order by
  `ShaderSources::from_files`): beside the scene, sky, cloud and traced WGSL now the tonemap, FXAA, bloom, SSAO,
  histogram and depth resolve. The code moved to `render/forward/reload.rs`, compiled in one validation scope and
  installed only when it passes. Bloom, SSAO, the histogram and the depth resolve swap their pipelines
  (`compile`/`replace_pipelines`); the tonemap pair is compiled there once and kept as `TonemapShaders`, which every
  `TonemapPass` the renderer draws with rebuilds from on its next frame (`TonemapPass::use_shaders`), so the window's
  pass and an F12 screenshot's fresh one (`TonemapPass::with_shaders`) show the same reloaded tonemap.
- Tests: `tests/post_reload.rs` refuses each of the six post shaders without its entry point and keeps the frame,
  and takes each valid edit: a flat tonemap in the screenshot and the window's pass, then the shipped one back; FXAA,
  a constant resolved depth, a shifted manual exposure, a blue bloom and full occlusion. Mutants: skipping
  `use_shaders` and dropping the resolve's new pipeline each fail one test.

### Fixed (2026-11-16, clouds reach the pixels a silhouette half covers)
- **A silhouette pixel marches to both of its depths.** The forward path's depth resolve
  (`shaders/depth_resolve/depth_resolve.slang`) writes, beside the nearest sample, the farthest one and the share of
  samples nearer to it than to the nearest into `depth_spread` (`Rg32Float`, 8 bytes a pixel). Where they differ the
  cloud march (`shaders/clouds/cloud_march.slang`) marches a second time to the farthest and mixes the two results by
  that share, so a pixel half sky behind an edge no longer shows a one-pixel rim without cloud. Deferred and traced
  frames have no MSAA and march once (`depth_spread.x` in the cloud uniforms). Slang now emits the resolve's
  `@builtin(frag_depth)` from the output struct itself, so the manifest's retargeting patch went.
- Tests: `tests/clouds.rs` `silhouette_pixels_in_front_of_a_cloud_are_clouded` reads the cloud alpha on the columns
  a wall's left and right edges cut: 0.107 against 0.162 beside them, where the old march left all 54 at 0;
  `shader_export` pins the resolve's one colour output beside its depth.

### Fixed (2026-11-16, bloom no longer glows through clouds)
- **Bloom's bright pass thresholds the clouded scene.** The clouds march before bloom now, and `fs_brightpass`
  (`shaders/bloom/bloom.slang`) composites their premultiplied target over the HDR first, as the tonemap does, so a
  sun or lamp they hide spills no halo past their edge. The tonemap no longer scales bloom by the transmittance. The
  cost is one more sample per half-resolution texel; `BloomPass::rebuild` takes `BloomInputs` with the cloud view, and
  `TimedPass::Clouds` reports before `Bloom`.
- Tests: `tests/clouds.rs` `a_light_the_clouds_hide_does_not_bloom_around_them` hides a glowing card in a dense box:
  the halo outside the box falls from 14100 colour levels to 110 (the old shaders: 2362 of 2362 in the first layout,
  and the bright pass with its cloud flag ignored, 14100 of 14100); the graph test puts the clouds before bloom.

### Added (2026-11-16, a new `set_instances` count reaches the built traced scene)
- **`set_instances` with a new count re-instances a built traced scene** instead of waiting for the next upload. Each
  instanced primitive keeps a template (`TraceScene::templates`, moved with its node), and `set_instance_extras`
  rebuilds the top level from it, returning `InstanceChange::{Moved, Recounted, Refused}`. A new count gets new records
  and node-maxima buffers, a new scene uniform and bind group (`TraceGpuScene::write_records`); the meshes' nodes stay
  on the CPU and the vertex, triangle and texture buffers on the GPU. A primitive merged into the world-space mesh is
  still refused and flagged by `instances_current()`, now per primitive.
- Tests: `tests/feature_matrix.rs` adds a second traced cube where raster adds it (the centroid shift within 0.05 px
  of raster's) and goes back to one, and a merged cube stays put, flagged; keeping the old bind group after a recount
  draws no cube at all. On the CPU three, then moved, then one instance trace as brute force over unchanged meshes.

### Added (2026-11-16, the traced scene follows skins and morphs)
- **A skin whose joints an animation moves, or a morph whose weights one drives, traces as its own mesh** and follows
  the raster's pose: `Tracer::pose_deformed`, called with the animation's node matrices and each primitive's weights,
  skins and blends the rest vertices again on the CPU as `forward.slang` does, refits the mesh's BVH bottom-up in
  place (`bvh::refit`) and writes only its vertices, its nodes and the top level (`TraceGpuScene::write_meshes`). A
  pose change bumps the tracer generation, so the path tracer's mean restarts. Skins and morphs no animation moves
  still merge at their first pose.
- Tests: `skinned_bar.gltf` bent in `tests/traced_modes.rs` moves its traced upper half by 14.5 px against raster's
  14.6; without the re-pose the traced bar stays (65.4 px against 48.9), without the refit it lags (60.8). On the CPU
  a bent skin and an animated morph trace as brute force, every node bounding its children; a skin no animation
  moves merges.

### Changed (2026-11-16, lavapipe traces the full Colosseum)
- **A node's and a packed vertex's two 16-byte halves bind apart** (`tracerNodeMax`, `tracerVertexExtras` at
  bindings 9 and 10 of the scene group), so every tracer buffer holds 16 bytes an entry. The full Colosseum needed
  175 MiB of records and 143 MiB of vertices, past lavapipe's and the browser's 128 MiB per storage binding; now its
  largest buffer is the triangles' 90 MiB, and a browser scene holds about 8.4 M stored triangles, vertices and nodes.
  The scene binds 6 storage buffers, so the modes' kernels use all 8 of WebGPU's default per stage. Uploads write the
  split buffers 64 K entries at a time. `TraceBufferSizes` names six buffers; `check_buffers` checks counts alone.
- Tests: a scene behind 4.3 M padding nodes and vertices traces and decodes on lavapipe as on the CPU (writing every
  upload chunk at the first chunk's offset fails it, and only it); the limits test at the full Colosseum's counts;
  `the_full_colosseum_traces_on_this_device`, ignored by default (`docs/testing.md`): 1600 of 1600 rays agree with
  the CPU traversal on lavapipe, whose binding limit is 128 MiB, in 84 s unoptimised.

### Added (2026-11-16, the path tracer's punctual lights and environment)
- **The path tracer lights with the scene's `KHR_lights_punctual` lights.** Each segment picks one light uniformly
  and divides its term by the pick's chance, 1 / count, through one shadow ray that stops just short of the light, so
  a punctual light casts a traced shadow; the raster's punctual lights stay shadowless. The falloff, KHR range window
  and spot cone moved into `shaders/common/punctual_light.slang`, which `forward_lighting.slang` and
  `trace_shading.slang` both import (`forward.wgsl` regenerated, the same arithmetic). The kernels bind the raster's
  light buffer itself and the environment cube at a third group (`TRACE_LIGHTS_GROUP`), 6 of WebGPU's 8 storage
  buffers per stage. The ray-traced mode keeps no punctual lights, as the C++ one has none.
- **A bounce that misses sees the loaded environment** (`set_environment`) at mip 0, times the ambient strength and
  the environment's intensity as the raster's IBL ambient takes it; without one, the gradient as before. The camera's
  misses keep the procedural sky. The accumulation starts over when a light changes (a hash of the packed lights) or
  an environment is set or cleared (`AccumulationKey::lights`, `environment`).
- `tests/traced_lights.rs` on lavapipe: two ranged point lights lit where raster lights them (IoU 0.976 of the pixels
  over a tenth of the peak), nothing past their range windows, the centre 0.55 % under the analytic radiance (raster
  0.08 % over); a spot cone cut where raster cuts it (IoU 1.0); the ground behind a wall black in the traced frame
  where shadowless raster lights it (0.0000 against 0.0969), beside it within 2 %; a white card under a constant
  coloured environment at 0.994 of its colour in every channel. Mutations, each failing its test: dropping the
  1/count (centre 0.390 against 0.784), the shadow ray (0.0961 behind the wall), the environment sample (the card at
  0.36, 0.80 and 1.99 of the environment). `tests/traced_modes.rs` adds the environment to the reset premises.
- **One shadow-ray call site in the path tracer.** SwiftShader inlines a whole traversal per call site: with one
  `trace_any` call for the sun and one for the punctual light, the web demo's path-traced frame did not arrive within
  the browser test's 300 s. `next_event` now traces both from one loop (`LightSample`, `shadowed`): 117 s, against
  124 s before the punctual lights, and the same verdicts (light 165.7, tint 28.3).

### Changed (2026-11-16, the browser test judges the traced modes by their shadows)
- **A traced frame must draw its own shadow, not just change 1 % of the viewport**, which the ray and path tracers
  cleared by 2.6 and 3.2 %. In the cube's sun shadow, which the ray tracer leaves black for want of an ambient term,
  the ray-traced frame must hold 0.05 % of the viewport at every channel under 48 and ten times forward's count; the
  path-traced frame must be sky-lit there (mean brightest channel 80) and tinted by the cube's red bounce and the
  blue sky (mean (r + b) / 2 − g 10). Measured on SwiftShader at 960x528: a black shadow of 0.174 % (forward none),
  165.7 bright and tinted 28.3 at 88 samples (forward 0.8, the ray tracer 32 bright). Clouds keep their 1 % floor
  against deferred (33.0 %). `webgpu-demo-browser.js` exports `shadowSignature`; `test-webgpu-demo-browser.sh` checks
  it and the new verdicts.

### Fixed (2026-11-16, clippy on the renderer's wasm32 build)
- `cargo clippy -p kataglyphis_webgpu_renderer --target wasm32-unknown-unknown -- -D warnings` failed on
  `large_enum_variant`: the browser's tracer job holds its whole `TraceSceneBuilder` inline, so `State::Building`
  dwarfed the other variants (`render/tracer/job.rs`). It boxes the job now. The `fmt-clippy` step runs that
  invocation after the workspace clippy, so the browser-only code is linted in CI: 1 min 49 s from a cold target
  directory at two jobs.

### Added (2026-11-16, FXAA on the deferred path)
- **The deferred path is anti-aliased.** `render::fxaa` runs FXAA 3.11's quality edge walk (`shaders/fxaa/fxaa.slang`,
  the generated `fxaa.wgsl`, a manifest row) after the tonemap: on a filtered frame the tonemap draws into an
  intermediate of the output's format and FXAA filters that into the output. Luma comes from the encoded values on the
  web canvas and from the square root of the linear ones an sRGB target hands back. `ForwardRenderer::fxaa`
  (`FxaaMode`): `Off`, `Deferred` (the default: deferred raster frames, which shade one sample) and `Always` (forward
  on top of its 4x MSAA, and the traced modes). The Renderer tab's FXAA row (live in every mode) and
  `RendererSettings::fxaa` through `Default`, `of` and `apply`. `TonemapPass::prepare_fxaa` builds it the first
  filtered frame and reallocates the intermediate on a resize.
- **Measured** (`tests/fxaa.rs`, lavapipe, 256x256): a dark card whose edge runs 8.6° off vertical against the sky.
  One sample per pixel leaves no blended pixel in any of 128 rows; FXAA blends all 128 on an sRGB target and 102 on
  the web's `Rgba8Unorm` (forward's MSAA 74 and 75) and cuts the edge band's squared luma steps from 3.11 M to 1.80 M
  (MSAA 2.36 M). No pixel more than two from a step moves by more than one level, and forward frames at the default
  stay bit-identical to FXAA off. On cube_on_plane the deferred frame's gradient energy goes from 1.42 times forward's
  to 0.83, and its mean channel difference to forward within two pixels of an edge from 2.58 to 2.28 levels, 0.02
  elsewhere either way. Headless Chrome draws the deferred step with FXAA (1474 colours, was 1099).
- `TimedPass::Fxaa` (index 14, profiler label "FXAA") after `Tonemap`; `name()` stays first and its existing arms
  unchanged. **BeschleunigerBallett's `Compare-RendererTimings.ps1` must treat `Fxaa` as optional** beside `GBuffer`,
  `DeferredLighting`, `Clouds`, `RayTrace`, `PathTrace` and `TraceResolve`: a default `dump_gpu_timings` run draws
  forward, which FXAA leaves alone. The profiler drops the row at once when FXAA stops filtering, as on a switch of
  mode or path.
- `tests/deferred.rs`'s parity views turn FXAA off and keep comparing the shading: FXAA also smooths the texture steps
  MSAA keeps, which took cube_textured's mean channel difference to forward to 1.15 levels, over the 1.0 bound.
- Render graph: the tonemap writes `Tonemapped` and a last `fxaa` row reads it into `Output`, in every frame.
- Web demo: `demo_view()` reports `fxaa`, and the browser test fails a deferred frame without FXAA or a forward one
  with it.

### Added (2026-11-16, the web demo's every render mode drawn in headless Chrome)
- **A browser has drawn a traced frame, the deferred path and the clouds.** `scripts/linux/webgpu-demo-browser.js`
  opens the release wasm demo in the image's Chrome for Testing 157 on SwiftShader's WebGPU (the hub's
  `webgpu-canvas-readback.js` read-back and `check-docs-sidebars.js` launcher), turns the camera to 5°, and steps through
  forward, deferred, deferred with clouds, ray traced and path traced through two new wasm exports, `set_demo_view` and
  `set_demo_camera`, plus `demo_view()`, which reports the drawn mode (`drawn_mode`), the path, the clouds, the tracer
  and the samples (`app/web.rs`, `wasm_demo.rs`). Each frame is read back and must hold 256 colours with none over
  90 % in the scene viewport; clouds must change 1 % of it against deferred and a traced frame 1 % against forward;
  any console error or warning, browser log warning or uncaught exception fails the run. Measured: 3678 colours and
  32.9 % changed with clouds, 2.6 % ray traced, 3.2 % path traced at 72 samples, no WebGPU message; the five frames
  look as `editor_snapshot` draws them on lavapipe, so Tint and SwiftShader found no bug to fix. `ci-container-steps.sh
  web-browser` builds and runs it; `web-browser.yml` runs that on request (`[ci web]`, `[ci browser]`) or by hand and
  uploads the frames; `test-webgpu-demo-browser.sh` checks its verdicts and console filter
  ([testing.md](docs/testing.md#the-web-demo-in-a-browser)). Closes the P1 item "No browser has drawn a traced frame,
  the deferred path or the clouds".

### Fixed (2026-11-16, an OBJ opened in memory keeps its masks and its TGA and BMP textures)
- **An OBJ opened in memory drew its `map_d` cut-outs as solid cards and dropped every texture that was not PNG or
  JPEG** (Sponza's vase plant and chain). `parse_mtl` reads `map_d` into `ObjMaterial::alpha_texture`; `obj_to_glb`
  (`app/obj_glb.rs`) multiplies the base colour's alpha by the mask's red channel, as the C++ shaders test it, packs
  that as its own PNG and makes the material MASK at 0.5 (`ObjLoader.cpp`'s cutoff); a mask without a base colour
  texture composites over white. A texture glTF cannot carry is decoded by its extension (BMP, TGA; `image` gains
  those codecs and JPEG, no new crate) and packed as PNG. The file converter `convert_file` still writes no composite
  and warns per masked material. `tests/assets/obj_mask` is a card with `map_Kd red.bmp` and `map_d half_mask.tga`:
  `an_obj_card_with_a_map_d_mask_draws_only_its_uncut_half` keeps 1306 of the opaque card's 2627 red pixels (0 red
  before: the BMP was dropped), `a_map_d_mask_becomes_the_base_colour_alpha_of_a_mask_material` failed on the OPAQUE
  mode before, and `map_d_is_read_apart_from_d_and_the_other_maps` covers the MTL. This also covers
  BeschleunigerBallett's idea "`obj_to_gltf` drops `map_d`" for the editor's library, which opens OBJ through it.

### Fixed (2026-11-16, the camera GUI makes a lost surface anew)
- **`crates/gui` answered a lost surface with a configure only**, which wgpu 30 cannot satisfy natively, so the camera
  window stayed black after the platform dropped its surface. The renderer's rule moved from `context.rs` into
  `crates/webgpu_renderer/src/surface_recovery.rs` (`recovery` and `recreate_surface`), which the GUI includes by
  `#[path]`: a dependency on the renderer would bring its GL backend into the GUI. The GUI keeps the instance, window and
  adapter backend, recreates a natively lost surface (a browser's Lost still reconfigures) and retries a recreate that
  failed on the next frame. `a_lost_surface_is_made_anew_and_a_covered_or_stalled_one_left_alone` expects the
  recreate where the GUI's old mapping test expected a reconfigure.

### Fixed (2026-11-16, a BC texture on an adapter without BC keeps its texels)
- **A BC texture the device could not take became one white texel**, whatever the slot: a normal map then bent every
  normal to (1, 1, 1). `upload_material_texture` (`render/texture.rs`) now decodes BC1, BC3, BC5 and BC7 on the CPU
  (`asset/bc_decode.rs`) when the adapter lacks `TEXTURE_COMPRESSION_BC` or wgpu refuses the payload's size, keeps its
  mip chain, and uploads BC5 linear as the adapter would. A payload whose base level does not decode leaves the slot
  its neutral default (the flat normal for a normal map; `an_undecodable_normal_map_leaves_the_normal_flat` shaded 692
  against the flat 720 before). `a_bc5_normal_map_keeps_its_normal_on_an_adapter_without_bc`
  shaded 692 where the texels shade 641 before; `the_cpu_decode_of_every_bc_format_draws_like_the_adapters_own` draws
  each format's random blocks within 2 of lavapipe's own decode (10.3 apart on average for BC1 before), and
  `every_bc7_mode_decodes_like_the_basis_universal_reference` pins 4096 blocks per BC7 mode to basisu's `unpack_bc7`.

### Fixed (2026-11-16, the tile-light grid is conservative)
- **A point or spot light was cut off in tiles that listed other lights**: `render/tile_grid.rs` bounded its range
  sphere by the screen AABB of the centre and the six `pos ± range * axis` points, which under-covers the silhouette
  by up to `D / sqrt(D² - r²)`. The rect now comes from the sphere's tangents per screen axis (Mara & McGuire 2013),
  exact for the perspective lens and the docked viewport's remap, with a pixel of padding; a sphere reaching the eye
  plane takes the whole grid. `every_point_a_light_reaches_shades_in_a_tile_that_lists_it` (300 random cameras, 32
  lights with ranges from 0.01 to 50, 64 points inside each range) missed 4009 of 313052 on-screen points before;
  `a_sphere_is_bound_by_its_tangents_not_its_axis_points` pins one rect.
- **An empty tile iterated every light**, up to 256 per fragment, to hide that under-coverage. `forward_lighting.slang`
  now shades nothing there. An overflowing tile stores its true count past `MAX_LIGHTS_PER_TILE` (32, pinned against
  the shader by `max_lights_per_tile_matches_the_slang_constant`) and still shades every light.

### Fixed (2026-11-15, the browser demo's crate texts are reviewed)
- `packaging/cargo-license-policy.json` covers `kataglyphis_webgpu_renderer`'s graph for `wasm32-unknown-unknown`, the
  WebGPU demo BeschleunigerBallett's docs site ships; the hub's stager stopped at the first two gaps. `bevy_mikktspace`
  1.0.0 declares `Zlib AND (MIT OR Apache-2.0)` and ships only `LICENSE-APACHE` and `LICENSE-MIT`: its reviewed entry
  names the crate's own `src/lib.rs`, whose Copyright section carries Morten S. Mikkelsen's Zlib notice for the
  MikkTSpace code it reimplements (upstream has no Zlib file at the crate's commit 9de78a28 either).
  `kataglyphis_webgpu_renderer` takes the repository's `LICENSE` like every workspace crate, plus the texts of the
  two Dear ImGui fonts it embeds (`assets/fonts/`). The stager now stages 258 packages for that root and target;
  `test-cargo-license-policy.sh` stages it too.

### Changed (2026-11-15, the Colosseum releases are published)
- AssetANT published `Colosseum-gltf-v1` and `Colosseum-web-v1`; both archives match the SHA-256 that
  `resources/scenes/scenes.lock` pins, and `bash scripts/linux/fetch-models.sh --scenes --dest <dir>` unpacked both on
  a clean cache (276 MiB and 59 MiB). The P0 backlog entry is gone, and the roadmap's demo-scene row is done.

### Fixed (2026-11-15, the traced modes' fallback)
- **An output whose accumulation does not fit the device reports raster.** The frame rastered, but `drawn_mode()`
  still said traced, so the tonemap dropped SSAO and the chip, outliner and profiler named the traced mode. The fit is
  now part of the drawn mode (`accumulation_bytes` against the device's storage binding and buffer limits, for the
  current output), `ForwardRenderer::traced_fallback` gives the reason, and the chip reads
  `Raster  ·  Forward  ·  accumulation too large, rastering` with the reason in the switch's tooltip. A test caps the
  limit one byte below a 32 x 32 accumulation: the frame is the raster one with its SSAO, the drawn mode Raster, and a
  16 x 16 output traces again; without the fix it reads PathTraced and the frame lacks its SSAO.

### Added (2026-11-15, the C++ dielectric furnace checks)
- `tests/traced_modes.rs`: a lone white dielectric card at roughness 0.5 and 0.25, mu 1 and 0.5, within 0.01 of
  E(mu), as the C++ `PathTracingPassesTheWhiteFurnaceTest` grades it (measured 0.9938/0.9943, 0.9913/0.9910,
  0.9984/0.9995, 1.0041/1.0036). The furnace golden moved to the C++ shadow rig and grades the HDR mean against the C++
  0.98..1.002 (measured 0.987) and 98 % of pixels within 0.1 of the sky. A 1.5 % gain a bounce fails both: the rig
  reads 1.008, the first card 1.0085 against 0.9943.

### Fixed (2026-11-15, the tracer with the raster settings, deferred path and clouds)
- **A traced frame replaces either raster path.** The deferred G-buffer and lighting passes sit beside the forward pass
  and depth resolve inside the traced frame's skip, so a ray- or path-traced pick over `RasterPath::Deferred` runs no
  raster pass; `raster_path` applies while the frame rasters, and the chip, Renderer tab and Render menu name or
  enable it only then (`Raster  ·  Deferred  ·  BVH 42 %` while a traced pick waits).
- **The clouds march to the traced depth.** Both kernels write the primary hit's NDC depth into the accumulation's
  alpha (the ray tracer its hit, the path tracer an unjittered ray through the pixel centre, as the C++
  `raytrace.rgen.slang` and `path_tracing.slang` write theirs; 1 on a miss), and the resolve writes it into the
  single-sample depth target, so the clouds stop at traced geometry as they stop at raster's: the C++ engine's
  `cloudDepthSourceForThisFrame`. No storage binding is added. Before, a traced frame's clouds marched to whatever
  depth the last raster frame left, or the cleared target, and drew over a wall in front of them.
- **A ray-traced miss shows the sky pass.** The resolve's render pass draws the one-sample sky against the traced
  depth: the DOOM2016 cube map, the navy with the skybox off, or the procedural sky, as raster does; the path tracer
  keeps its own sky term, as the C++ one does.
- **The model transform and `set_instances` move the traced scene.** `Tracer` keeps the root
  (`set_root_transform` on every change, kept across a build, reset by an upload) and the explicit instances, which a
  build instances and a built scene moves in place when the count matches; each bumps the generation, so the path
  tracer's mean starts over. A new instance count waits for the next upload (`Tracer::instances_current`).
- **F5 rebuilds the traced kernels.** `ShaderSources` gains `traced` and `trace_resolve` (six files);
  `reload_shaders` builds both kernels, the resolve and the ray tracer's sky inside its error scope, though they
  otherwise compile lazily, so a module the device refuses keeps the old ones.
- **The profiler shows a traced frame's own passes.** A pass kept its average for 32 measured frames after it stopped
  running, and the traced rows came last, so a traced frame's profiler listed the raster rows above the fold for 32
  frames (minutes on lavapipe). A switch of drawn mode or raster path now drops the passes the new frames do not record
  (`GpuTiming::forget`, their stamps in readbacks still in flight too), and the rows follow record order; a test
  switches forward, ray, path, deferred, ray and forward and reads each frame's exact pass list after four frames.
- **A traced frame reads 0 / 0 in the Visibility tab** (`primitive_stats` too, as the C++ engine zeroes its meshes).
- **The traced shadow golden compares at full shadow strength**, as the other shadow goldens do since the C++
  default became 0.65 (IoU 0.935 against the view-fitted cascades).

### Added (2026-11-15, the tracer with the raster settings, deferred path and clouds)
- `tests/feature_matrix.rs` over the traced modes, picked over the deferred path (lavapipe, structural): clouds on in
  both modes leave a wall in front untouched (0 pixels) while 10743 and 10748 of 13332 sky pixels change, and the march
  over the open sky is bit-identical to forward's; the traced depth matches the deferred one within 4.2e-7 with no
  pixel disagreeing on coverage (108 against forward's four-sample resolve, all on silhouettes); a ray-traced miss
  shows each cube face, the navy and the procedural sky as raster does, a path-traced one its own gradient; the model
  transform set before the build and changed after it moves the traced cube by raster's shift (0.13 px apart) and
  restarts the mean; `set_instances` before the build and in place after it moves the traced cube as raster's, and a
  new count is flagged; each raster path and traced mode times exactly its passes with every feature on; raster frames
  on both paths are bit-identical after a trip through both modes, whose frames count 0 / 0.
- `tests/traced_modes.rs`: a reload refuses a kernel or resolve without its entry point before the path kernel ever
  compiled, keeps the frame, draws an edited kernel and comes back with the shipped one.
- `app::frame`: across a switch to path tracing the scene rect stays put for 40 frames while the profiler drops the
  raster rows, and the mean grows by one sample each frame (the scrolling pass list already keeps the dock's height).
- Editor: with a traced frame drawn, clicking the Renderer tab's or the Render menu's Deferred leaves the raster path
  alone; the profiler's value column fits a five-digit millisecond time (a path-traced Colosseum frame on lavapipe).
- `ForwardRenderer::read_depth_target` (tests and diagnostics), `traced_kernel_compiled`; `Tracer::set_instances`,
  `root_transform`, `instances_current`; `TraceScene::set_instance_extras`; `editor_snapshot` takes `spp=N` and
  `frames=N`.

### Changed (2026-11-15, the tracer with the raster settings, deferred path and clouds)
- `TimedPass::ALL` lists 14 passes in record order for either kind of frame: `RayTrace`, `PathTrace` and
  `TraceResolve` (indices 11 to 13, profiler labels "Ray trace", "Path trace", "Trace resolve") sit after
  `OcclusionCull`, where a traced frame records them; `name()` stays first and unchanged. BeschleunigerBallett's `Compare-RendererTimings.ps1` must treat `GBuffer`, `DeferredLighting`,
  `Clouds`, `RayTrace`, `PathTrace` and `TraceResolve` as optional, as it does `OcclusionCull`.
- `RendererSettings` carries `render_mode`, `trace` and `reset_accumulation` through `Default`, `of` and `apply`;
  `TraceFrameUniforms` gains `view_proj`; the render graph's traced frames keep the cloud rows.

### Fixed (2026-11-15, the raster settings, deferred path and clouds together)
- **The deferred path follows the raster settings.** The settings' shadow code (PCF radius, strength on the sun
  term, the C++ bias and its per-cascade scale, selection by view depth) lives in `forward_lighting.slang`'s
  `shadow_visibility`, which `fs_main` and `fs_deferred_lighting` share through `shade_surface`. The deferred sky is
  built on the cube-map sky layout, so the DOOM2016 faces and the switched-off navy show on both paths.
  `sync_shadow_map` also rebinds the deferred lighting pass's group 0 (`rebind_deferred_shadow_map`), which binds
  the shadow map too: without it the frame after a new resolution or cascade count sampled the old map, 32206 of
  65536 pixels off at 512 texels and one cascade. The G-buffer and lighting passes count the Visibility tab's
  primitives, blended ones included, as the forward pass does, and the clouds march on the depth the G-buffer pass
  writes as on the forward path's resolved one.
- **F5 rebuilds the cloud pipelines.** `ForwardRenderer::reload_shaders` takes `ShaderSources` (forward, sky, cloud
  march and cloud noise WGSL; `ShaderSources::shipped()`, `ShaderSources::FILES`) and builds the march and noise
  pipelines inside the same error scope as the others, even with clouds off, so a cloud shader that cannot build is
  refused and every old pipeline stays. Accepted, the march rebinds its target and the noise volume refills from the
  new shader on the next cloud frame; before clouds first run, that frame builds on the reloaded pipelines. The
  viewer watches and reloads all four files. Tests: a refused reload of either cloud shader leaves the frame and the
  volume byte-identical, an edited noise and march land in every texel, the shipped shaders bring the frame back
  exactly, and a reload with clouds off is what their first frame uses. The tonemap (and with it the cloud
  composite), bloom, SSAO, histogram and depth-resolve WGSL are built once and not reloaded.
- **A reload checks the deferred entry points before the first deferred frame.** The deferred pipelines are built
  lazily, so a reload on a forward-only renderer skipped them: a module without `fs_deferred_lighting` was accepted,
  and the first deferred frame then failed pipeline creation outside any error scope. `reload_shaders` now builds
  them in its scope either way and keeps them only once deferred has run (a test refuses that module on a
  forward-only renderer, then draws a clean deferred frame).
- **The Sun tab leaves an unlisted shadow resolution alone.** Showing it wrote 2048 over a resolution such as 600,
  which the renderer draws at its nearest listed size, 512; the row now selects that nearest size and writes only
  when clicked.
- **`editor_snapshot` aims every shot from the host's start view.** `zoom=` multiplied the radius left by the shot
  before and `pitch=` carried into later shots; both now apply to the view the host opened on (a unit test, which
  `cargo test` runs since the example is marked `test = true`).

### Added (2026-11-15, the raster settings, deferred path and clouds together)
- `tests/feature_matrix.rs`, every feature on both raster paths (lavapipe, structural): the shadow masks of forward
  and deferred at PCF radius 5, strength 1 and one cascade agree (IoU 0.994), the radius widens the penumbra on both,
  a new resolution and cascade count while deferred match a fresh deferred renderer within 10 pixels at 512, 4096
  and 1024 texels (32206 pixels off without the rebind), the cube faces and the navy show alike on both, clouds
  change the sky alike and leave a wall in front untouched (0 pixels) with a bit-identical march over the open sky,
  the model transform moves the cube by the same vector, the primitive, caster and occlusion counts match with
  culling on and off, and with every feature on each path reports exactly the passes it runs (the timings list
  each pass at most once and in `TimedPass::ALL` order, so this does not check the order they record in).
- The `RendererSettings` round trip writes a value away from its default in every field, so dropping any of
  `apply`'s assignments fails it.
- Editor tests over the merged rows (`ui::editor::tests::combined`): the Render menu's radios and culling switch,
  the Renderer tab's raster path and culling switch, the Sky tab's SKYBOX and CLOUDS switches, both outliner eyes
  and the Sun's cascade count, and the profiler scrolling to the last of eleven passes beside the culled counts.
- `graph` tests: each raster path's graph has a row for every pass it times and times every other row, and the
  clouds march after the depth writer and before the tonemap on both; `TimedPass` labels are unique.

### Added (2026-11-15, the volumetric clouds)
- The C++ engine's volumetric clouds in the WebGPU renderer, with the C++ bugs fixed rather than copied:
  `ForwardRenderer::clouds` (`render::clouds::CloudSettings`, the C++ ten controls, defaults and clamps), off by
  default. The box is the axis-aligned one the C++ tooltips describe: Offset moves it, Scale times Density times
  ten are its half extents, and the noise is sampled box-local, so moving the box carries its clouds. The march
  stops at the scene depth, so geometry in front hides the clouds and geometry inside cuts the march short, and the
  tonemap composites them premultiplied-over in linear HDR, before exposure and ACES, the same over sky and geometry.
- `shaders/common/volumetric_clouds.slang`, the cloud mathematics both renderers share: the noise volume's texels,
  `cloud_unpack` of the C++ `SceneUBO` cloud block, the box, density, Henyey-Greenstein phase, light march and
  `march_clouds`. They take an `ICloudNoise`, which Slang specializes per caller, so the C++ engine keeps its
  combined `Sampler3D` and WGSL takes a texture and a sampler. `shaders/tests/volumetric_clouds_test.slang` emits it to SPIR-V as the C++ engine will
  import it. A ray with a zero direction component no longer turns the slab test into NaN.
- `render/forward/cloud_pass.rs`: the 128³ `rgba16float` noise volume (a write-only 3D storage texture, the one
  way WebGPU writes that format) is made and filled by `cloud_noise.slang` the first frame clouds are on and kept;
  `cloud_march.slang` marches every pixel per frame in a full-screen pass that reads the single-sample depth (the
  forward path resolves it, the deferred G-buffer pass writes it), bound as unfilterable float so the WGSL needs no
  depth patch. `TimedPass::Clouds`, graph rows `cloud_noise` (untimed, it
  runs once) and `clouds`, and `TonemapPass`'s binding 6 with `params.z` as the clouds switch.
- The Sky tab's CLOUDS section (switch, March steps, Light steps, Density, Coverage, Pillowness, Cirrus, Powder
  effect, Scale on ImGui's logarithmic drag, Offset) with the C++ ranges, formats and tooltips, and the outliner's
  eye on Clouds, which was disabled. `editor_snapshot` takes `cloudy`, `pitch=DEG` and `zoom=F`.
- Tests: the C++ cloud goldens ported (`EnablingCloudsChangesTheFrameAndAddsDetail`, the device-survival frames,
  Offset moving the box, the depth, the composite) with stronger checks: the clouds stay inside the projected box
  and leave every other pixel's bytes untouched, switching them off restores the frame exactly, a box behind the
  camera or above the view draws nothing, the noise fills all four channels in all three dimensions, and every
  pixel over sky and over a card matches `cloud + hdr x (1 - alpha)`. On the adapter, `cloud_march.wgsl`'s box,
  phase function and unpack are checked against CPU references; `tests/cloud_constants.rs` pins the Rust bounds
  to the Slang literals.

### Changed (2026-11-15, the volumetric clouds)
- The profiler's GPU passes scroll once there are more than the dock shows.

### Added (2026-11-15, the deferred raster path)
- **A deferred raster path beside forward**, switched at run time like the C++ engine's Forward/Deferred control:
  `ForwardRenderer::raster_path` (`RasterPath`), `RendererSettings::raster_path`, the Renderer tab's *Raster path*
  segments and the Render menu's radios, and the viewport chip reads `Raster  ·  Deferred`. A G-buffer pass
  (`fs_gbuffer`) writes, at one sample, normal + metallic (`Rgba16Float`; a negative metallic marks
  `KHR_materials_unlit`), albedo + occlusion (`Rgba8UnormSrgb`) and roughness + emissive (`Rgba16Float`, so an
  emissive strength above 1 survives): 24 of WebGPU's 32 colour bytes per sample. Its depth goes straight into the
  single-sample depth target, so SSAO and both occlusion cullers read it and the MSAA depth resolve is skipped. One
  more pass (`fs_deferred_lighting`) lights every covered pixel full-screen, rebuilding its position from that depth,
  then draws the sky and the sorted BLEND primitives forward against the same read-only depth with single-sample
  twins of their pipelines; mirrored primitives get the clockwise-front twins. Shadows, the tiled punctual lights,
  IBL and the post chain are the forward path's. The first deferred frame builds the G-buffer and its pipelines, a
  resize rebuilds the G-buffer, and a shader reload rebuilds the deferred pipelines inside its error scope.
- **One lighting module for both paths**: `shaders/forward/forward_lighting.slang` holds the frame, IBL and light
  bindings, the cascaded shadows, the punctual lights, the IBL ambient and `shade_surface`; `fs_main` and `fs_gbuffer`
  share `sample_material`, and the lighting pass reads the G-buffer back into the same `SurfacePoint`. The BRDF table
  is read at level 0, its only mip, which stays legal after the lighting pass's non-uniform return; the forward frames
  of eight test scenes are bit-identical to before. Nothing under `shaders/common/` changed.
- **Forward stays 4x MSAA and deferred one sample, measured rather than hidden** (`tests/deferred.rs`, lavapipe,
  256x256, seven views): mean luminance at most 0.37 levels apart, coverage 0.0021, mean channel difference at most
  0.50, away from edges at most 0.30 (a 0.9 albedo rounds down 0.4 % in the 8-bit target), and every channel
  difference above 24 levels lies on a silhouette or crease. On the Colosseum's start view at 1600x900 the frames are
  6.4 levels apart on average and 8.8 % of the pixels differ visibly: 0.3 to 0.6 levels on the flat arena floor, 14
  on the crowd, whose figures are smaller than a pixel and come out 3.6 levels darker on one sample. With SSAO and
  bloom off the numbers stay (6.2 levels, 3.6 darker), which leaves the resolve order: MSAA averages linear radiance
  before the concave ACES and sRGB curves. GPU time on lavapipe at 1280x720 (`dump_gpu_timings`, forward vs G-buffer + lighting):
  cube_on_plane 41.3 vs 13.3 + 27.2 ms, point_light 52.5 vs 14.2 + 32.4 ms, cube_alpha 47.2 vs 14.4 + 27.8 ms; a CPU
  rasterizer's numbers, not a GPU's. Rebuilt from 32-bit depth at the Colosseum's clip planes, a position is 6 mm
  off at the arena's 150 m and 40 cm at 1 km.
- `TimedPass::GBuffer` ("G-buffer") and `TimedPass::DeferredLighting` ("Lighting + sky"); `name()` stays first and its
  existing arms unchanged. The render graph's `deferred_frame_graph` swaps the forward and depth-resolve rows for
  them, with a `GBuffer` resource. `dump_gpu_timings --deferred` times the deferred path; BeschleunigerBallett's
  `Compare-RendererTimings.ps1` derives its required Rust passes from `name()` and must treat `GBuffer`,
  `DeferredLighting`, `Clouds`, `RayTrace`, `PathTrace` and `TraceResolve` as optional, as it does `OcclusionCull`:
  a default `dump_gpu_timings` run draws forward raster without clouds, so it reports none of the six.
- `editor_snapshot` takes a `deferred` shot option.
- Tests: `tests/deferred.rs` (parity on the shadowed plane, with a baked environment, under punctual lights, on MASK
  and BLEND, on a transformed texture, on an emissive strength of 3 and on a mirrored instance; shadows landing
  where forward's do, IoU 0.999 against 0.000 for the mirror image; MASK cut-outs and BLEND composites; punctual
  pools within 5 %; a double-sided MASK card from behind and its culled single-sided twin; unlit; the switch both
  ways across a resize; SSAO and occlusion queries on the G-buffer depth; a hidden cube culled by both cullers; a
  shader reload, and one refused for a missing deferred entry point), the GPU-timing pass test on both paths, the
  graph's deferred rows, the G-buffer's colour-byte budget, the depth rebuild's precision, and the editor's switch,
  Render menu and chip.

### Added (2026-11-15, the C++ inspector's raster settings in the WebGPU renderer)
- **Shadow controls with BeschleunigerBallett's ranges and defaults** (`render::shadow_settings`,
  `ForwardRenderer::shadows`), bound in the Sun tab's SHADOWS section: the switch, resolution 512 to 4096, 1 to 3
  cascades, PCF radius 0 to 5 ((2r+1)² comparison taps, each a bilinear 2×2 PCF), strength (0.65, on the sun term
  alone), distance 5 to 500 (60) and the split lambda (0). A new resolution or cascade count reallocates the depth
  array and rebuilds every primitive's group 0 (`sync_shadow_map`); the outliner's Sun row says `N cascades` or
  `no shadows`. Shadows off skips the cascade passes and zeroes the caster counts.
- **Cascades fitted to the view frustum**, the C++ `computeCascadeDataInto` (`render::cascades::fit_cascades`): the
  practical split scheme up to the shadow distance, each slice's bounding sphere as a texel-snapped ortho box in a
  world-fixed light basis, splits and selection by view depth. They were fitted to the scene, so the Colosseum's 8 km
  ground got metre-sized texels and a bias of metres. WebGPU core has no depth clamp to pancake casters, so a box's
  near plane reaches the scene's point nearest the light and the shader scales the bias by the C++ box's depth range
  over this one's: the bias keeps the C++ size in metres.
- **One shadow-bias formula in both renderers**: `forward_lighting.slang` takes `cascaded_shadow.slang`'s
  `max(0.002 * (1 - N·L), 0.0005)` (BeschleunigerBallett's backlog idea; the old `clamp(... + 0.0005, ..., 0.004)` is
  gone). Shared shaders under `shaders/common/` are unchanged.
- **Shadow casters culled per cascade** against the cascade's box without its near plane, as the C++ multiview pass
  culls; each cascade's bundle is re-recorded only when its caster set changes, and `shadow_caster_stats` counts
  draws over the cascades.
- **The C++ cube-map skybox and its switch** (`asset::skybox`, `ForwardRenderer::set_skybox`, `skybox_enabled`): the
  native viewer and `editor_snapshot` load BeschleunigerBallett's `Resources/Textures/Skybox/DOOM2016` (six PNG faces,
  found in the working directory or an ancestor like `Resources/Models`); elsewhere, and in the browser, the
  procedural sky stays. The sky enters the HDR target inverse-tonemapped, so at 0 EV it shows the faces' own colours as
  the untonemapped C++ sky pass does; switched off it shows the C++ navy. The outliner's eye and the Sky tab's SKYBOX
  switch toggle it. The faces carry no licence in BeschleunigerBallett's `licenses/` or `LICENSES-README.md`, so the
  web demo does not ship them.
- **The Model tab's transform** (`render::model_transform`, `ForwardRenderer::model_transform`): position and XYZ
  rotation (T·Rz·Ry·Rx, the C++ `makeGuiModelTransform`) and Reset transform. It is one root matrix left of every
  primitive's instances, so bounds, culling, cascades and shadows follow, and it moves the scene's punctual lights; a
  load resets it, as the fixed C++ editor does.
- **The frustum-culling switch** (`ForwardRenderer::frustum_culling`) in Render › Frustum culling, the Renderer tab's
  FRUSTUM CULLING header and the profiler's Visibility tab, which counts the primitives drawn
  (`primitive_stats`) and casters drawn and what both culled, as the C++ tab does.
- A scene's start view fits the shadow distance: twice its distance to the target, never under the C++ 60 m, so
  the Colosseum's arena is shadowed from `Kamera_Arena` (`Framing::shadow_distance`).
- `image` is a normal dependency for the skybox's PNG faces; `gltf` already built it, so `Cargo.lock` is unchanged.
- Tests: `tests/shadow_controls.rs` (the penumbra grows with the PCF radius, every resolution reallocates and matches a
  fresh renderer, 1 to 3 cascades each shadow from their own layers, strength scales the shadow and the switch removes
  it and its casters, a card 50 m away on an 8 km ground keeps its shadow), `tests/scene_controls.rs` (each cube face
  along its axis, the switch's navy, the model transform moving the model and its shadow, frustum culling counts,
  the light colour), CPU tests for the split scheme, frustum coverage, texel stabilisation, the bias scale and the
  fitted distance, and editor tests for every bound row. The existing shadow tests measure at strength 1, as the C++
  goldens do; `a_far_extra_caster_leaves_the_near_shadow_intact` now checks that caster culling engages, and
  `every_cascade_layer_is_rendered_with_its_own_light_matrix` and the orbit-fit tests of `render::cascades` gave way
  to the frustum-slice ones, since their probes assumed every cascade covers the whole scene.

### Fixed (2026-11-15, the app host after the two editor merges)
- **The animation clock got f32 seconds**: `StudioApp::advance` narrowed its elapsed time before
  `set_animation_time`, which takes f64 since the scene fixes, so a clip stepped by 1/64 s after 36 hours and by
  1/8 s after twelve days. It passes f64; the idle spin's yaw stays wrapped in f64. Test:
  `the_animation_clock_keeps_its_fraction_after_days_of_uptime`.
- **A wheel or trackpad scroll zoomed by physical pixels**: at devicePixelRatio 2 one Chrome notch (100 CSS px,
  200 physical) zoomed twice as far as at 100 %. The orbit controller takes the window's scale factor
  (`OrbitController::set_scale_factor`) and divides wheel pixels, drags and fingers by it once; the app no longer
  divides the drag rate itself, so nothing scales twice. Tests:
  `a_wheel_scroll_zooms_as_far_per_logical_pixel_at_every_scale`, `each_pixel_delta_is_scaled_once`;
  `an_orbit_drag_turns_as_far_per_logical_pixel_at_every_scale` moved from `app::input` to the controller.
- **The wheel and a pinch held the radius to 0.2..500 m**: the first notch on a bounds-fitted Colosseum, a 15 km
  fit, snapped in to 500 m, and from `Kamera_Arena` the view could not back off farther than 500 m. Framing derives
  `Framing::radius_range` from the scene's clip planes, twice the near plane to half the far (the default camera's
  0.2..500 m), and `apply_framing` hands it to the controller. Tests:
  `a_bounds_fitted_eight_kilometre_scene_zooms_from_its_start_radius`,
  `the_wheel_and_a_pinch_keep_to_the_radius_range`.

### Added (2026-11-15, the editor's model library and the Colosseum)
- `resources/scenes/scenes.lock` pins AssetANT's `Colosseum-gltf` and `Colosseum-web` archives;
  `scripts/linux/fetch-models.sh --scenes` (Windows: `Get-Models.ps1 -Scenes`) unpacks them into
  `resources/scenes/<name>/` through the hub's fetcher. Nothing packages or fetches them in CI.
- The native viewer's startup chain: the command line, `KATAGLYPHIS_MODEL_OVERRIDE` (the C++ engine's variable),
  the fetched Colosseum (OxidANT's `resources/scenes`, then BeschleunigerBallett's `Resources/Models`), then the
  embedded cube with the fetch command in the status bar (`app::discovery`).
- The model library (`app::library`, `ui/editor/library.rs`): BeschleunigerBallett's `Resources/Models`, OxidANT's
  `resources/scenes` and the command line file's folder, `.gltf`, `.glb` and `.obj` (converted in memory,
  `app::obj_glb`); the C++ folder groups, order and filter; a click picks, a double-click on the pick, Enter while
  the pick holds it, or Load loads; the mark is the row the host loaded; tooltips with the path and the scene's credit.
  The browser lists its showcase scenes and a `Colosseum` row that fetches `Colosseum-web.glb` beside the page or
  from `?scene-base=`, with streaming progress; the page's `<select>` gains it.
- Loads off the frame (`app::loader`): a worker thread parses natively, the main thread uploads; the scene on
  screen stays until the new one is ready, a failure shows in the status bar instead of panicking, and the status
  bar and the viewport chip show the progress.
- Start views (`app::framing`): a load starts at `scenes[0].extras.active_camera`, else the first glTF camera,
  else a fit of the bounds; near and far follow the scene's size, so the 8 km Colosseum ground neither clips nor
  z-fights at the arena. `EditorAction::FrameScene` (View › Frame scene) returns there.
- A loaded scene's `asset.copyright` in the status bar, the Model tab and About, which CC BY 4.0 asks for; a
  narrow status bar shortens the device to its API before it cuts the credit.
- A loaded scene's first directional light becomes the Sun (direction and colour; the Sun keeps its intensity and
  its cascaded shadows). Added as a punctual light at its 4098 lx, the Colosseum's sun drew the frame white.
- `TimedPass::label()`, the profiler's readable pass names; `name()` stays first and unchanged for
  BeschleunigerBallett's timing script.
- `DockPrefs::web()`: the browser starts without the profiler and drops the inspector before the scene dock, so the
  docs iframe keeps the library; Reset layout returns to it.

### Changed (2026-11-15, the editor's model library and the Colosseum)
- `StudioApp::load_scene` frames the scene as a load does; `editor_snapshot` takes `--model=` and `--web-model=`.
- `obj_to_gltf::read_obj` and `texture_source`, split out of `convert_file`, which keeps its behaviour.

### Fixed (2026-11-15, the editor's model library and the Colosseum)
- **The viewer panicked on a missing or broken model**; it shows the error and keeps the scene on screen.
- **A new scene was never framed**: both shells reset to a 4 m orbit at the origin, so a large scene showed from
  inside or not at all.

### Added (2026-11-15, the Studio Pro fly camera and Camera tab)
- `scene::fly`, the C++ engine's fly camera: W A S D move along the view and its right vector, Q and E turn
  90°/s, the held right button looks around at 0.25°/px with the pointer held (winit's `Locked`, `Confined` where
  a platform has no lock, the Pointer Lock API in a browser; raw `DeviceEvent::MouseMotion`), the pitch stays
  within ±89° and a step integrates at most 0.1 s. It drives the same `OrbitCamera` as the orbit controller:
  flying moves eye and target together and turns about the eye, orbiting turns about the target, so an orbit after
  a flight circles the point ahead. The speed starts at a quarter of the scene's diagonal per second, the C++
  10 units/s in a 40-unit Sponza, so a 1 m cube and an 8 km city both take four seconds to cross; a start view
  closer to its target caps it at half that distance per second (`app::framing`).
- Input routing: a press egui consumes never reaches the fly camera, a release always does, losing the window's
  focus releases every key and ends the look, and winit's synthetic presses on focus gain are ignored. While
  looking egui sees no pointer moves; the pointer comes back where the look began, as GLFW's does.
- The Camera tab: field of view, near and far planes on log scales (far stays twice near), the fly speed, and
  *Frame the scene*, which emits `EditorAction::FrameScene`: back to the scene's start view (`app::framing`) at
  its fly speed. CONTROLS lists W A S D, Q E and the right mouse; a test keeps every fly key in it and off every
  shortcut.

### Changed (2026-11-15, the Studio Pro fly camera and Camera tab)
- The screenshot key moved from S to F12: S flies back.

### Fixed (2026-11-15, the app, UI and web bugs)
- **A Timeout, Occluded or Validation acquire ended the viewer's frame loop**: nothing asked for the next redraw.
  `GpuContext::acquire` repairs the surface and says when to retry, next frame or, occluded, on
  `WindowEvent::Occluded(false)`. A Suboptimal frame reconfigures after presenting, as `context.rs` claimed; a
  native Lost surface is made anew from the window, where reconfiguring it was a validation panic, and a browser's
  Lost, a failed configure, reconfigures.
- **A window or canvas over 8192 px panicked in surface configure**: the surface scales down within the device's
  `max_texture_dimension_2d` with the window's aspect (`context::surface_extent`, the one clamp the render fix
  below uses too), and egui paints at the same scale, so it still hit-tests where it draws.
  `headless_render` and `dump_gpu_timings` check their size (`GpuContext::check_target_size`).
- **The windowed viewer took a GL adapter** and panicked translating SSAO's WGSL. Every context asks for
  `context::BACKENDS` (`Backends::PRIMARY`; the render fix below had asked natively for every backend but GL),
  and `context::check_adapter` refuses any other backend with a reason, windowed and headless.
- `dump_gpu_timings` wrote `frames_measured: 96` without timestamps; it writes 0 then, as the C++ schema does, and
  otherwise the frames whose timestamps arrived. Its JSON tests run with `cargo test` (`[[example]] test = true`).
- **A touch egui consumed left a ghost finger** in the orbit controller (a tap on a panel was enough), so every
  later one-finger orbit pinched instead; a consumed lift or move updates the fingers, and lost focus clears them.
- An orbit drag turned per physical pixel, so a HiDPI screen or a phone orbited 2-3x faster; it turns 0.25° per
  logical pixel.
- The idle spin's yaw is computed in f64 and wrapped to 360°; f32 degrees stepped visibly after a few hours.
- Web: a browser with `navigator.gpu` but no adapter panicked behind a live "drag to orbit" status. The page shows
  its WebGPU fallback with the reason (`webgpuDemoFailed`), and the scene picker opens only once the device is up
  (`webgpuDemoReady`); a native test checks that the page defines each hook the demo calls.
- Web: winit cancelled Tab, F5, Ctrl+R and Ctrl +/-/0 on the focused canvas, a keyboard trap in the docs iframe.
  A capture-phase listener on the canvas's parent leaves them to the browser unless an egui widget has focus.
- Web: after a drop the scene picker still showed the startup scene, which then could not be picked again; a drop
  clears it (`webgpuDemoDropped`).
- `crates/gui`: a minimized, covered or stalled window (an Occluded, Timeout or Validation acquire) quit the camera
  GUI; it skips the frame, and a Suboptimal one reconfigures after presenting. `submit_frame` is 57 lines and left
  `rust-function-size.allow`.
- `crates/gui`: the overlay painted at the window's scale, so egui's Ctrl +/- zoom drew the UI off its hit areas and
  the detection boxes off the video; it paints at the pass's own `pixels_per_point`.
- `crates/gui`: the CPU graph sat at the top whenever the process used more than one core; it scales to 100 % or
  the history's peak.

### Added (2026-11-15, the ray-traced and path-traced modes)
- The C++ engine's ray-traced mode on the tracer core: one ray through each pixel centre, the forward pass's
  GGX and Lambert BRDF lit by the sun through a traced shadow ray (any-hit, MASK alpha-tested), emission, unlit
  albedo, no ambient term; a miss shows the raster sky. `shaders/tracer/traced.slang` (`cs_ray_trace`).
- Its path tracer (`cs_path_trace`, the estimator of BeschleunigerBallett's `path_tracing.slang` in
  `path_estimator.slang`): a jittered primary ray, NEE to the sun, a one-sample mix of the GGX (visible normals) and
  cosine lobes, Russian roulette, 1-64 samples a frame and 1-16 bounces (`ForwardRenderer::trace_settings`), a
  running mean a pixel in a storage buffer that starts over when the camera, viewport, output size, sun, sky light,
  settings or traced scene change, and a white-furnace mode (`TraceSettings::furnace`). The untextured metallic factor
  counts. A bounce that misses gets the sky's light at the raster's ambient strength.
- `trace_resolve.slang` copies the accumulation into the HDR target, so exposure, bloom and the tonemap apply as
  after raster. Dispatches cover 256 x 256 tiles with at most 4 M path segments each, short for a browser's GPU
  watchdog. Each kernel compiles the first time its mode draws.
- `ForwardRenderer::drawn_mode`, `accumulated_samples` and `reset_accumulation`; GPU timing for `RayTrace`,
  `PathTrace` and `TraceResolve`; the render graph's traced frames.
- The editor: the menu bar's switch, the Render menu, the outliner, the inspector title and the viewport chip name the
  drawn mode, raster while the BVH builds, with the build's progress in the chip and the switch's tooltip; the
  Renderer tab's PATH TRACING rows (samples, bounces, white furnace, accumulated samples, restart).
- `editor_snapshot` takes `rt` and `pt`; `tests/traced_modes.rs` ports the C++ PT and RT goldens to lavapipe.

### Changed (2026-11-15, the ray-traced and path-traced modes)
- A ray- or path-traced frame skips the shadow cascades, the forward pass, the depth resolve, occlusion culling and
  SSAO, and reports no drawn primitives or shadow casters, as the C++ engine's traced frames do.
- Picking the path-traced mode stops the viewer's idle camera spin, which would restart its accumulation every frame.
- The traced scene follows rigid animated nodes; `Tracer::generation` counts its changes.

### Added (2026-11-15, the compute-shader tracer core)
- `render::tracer`, the core of the ray-traced and path-traced modes: a binned-SAH BVH the CPU builds (16 bins on
  three axes, sampled above 16 K boxes, leaves of 4, depth capped at the traversal stack) in two levels, repeated
  and animated meshes instanced in object space and the rest merged in world space; the flat GPU arrays (records,
  triangles, positions, packed vertices), the material table and the textures resampled into two mipmapped texture
  arrays; the CPU traversal the GPU one is tested against. Layout, limits and API: `crates/webgpu_renderer/docs/tracer.md`.
- `shaders/tracer/bvh_traverse.slang`: closest- and any-hit traversal over one stack for both levels, with glTF's
  MASK alpha test at level 0, surface and material fetch; `trace_debug.slang` traces a ray buffer for the tests.
- `Tracer::set_root_transform` and `set_primitive_transforms` move instances (the model transform, animated nodes)
  by rebuilding only the top level.
- The traced scene builds the first time `ForwardRenderer::render_mode` is traced: on a worker thread natively, a
  budget per frame in the browser; `trace_status()` reports its stage and progress, the Renderer tab shows it. The
  full Colosseum (6.0 M triangles) builds in about 2 s natively.
- The menu bar's switch, the Render menu and the Renderer tab set the render mode; the frame rasters until the
  modes land.
- `examples/trace_build.rs`: a glTF's build times per stage, buffer sizes and fit to the browser's limits.

### Changed (2026-11-15, the compute-shader tracer core)
- Natively `GpuContext` requests the adapter's `max_storage_buffer_binding_size` and `max_buffer_size`; every other
  limit, and everything in the browser, stays at WebGPU's defaults.
- `StudioApp` hands each scene it uploads to the renderer's tracer (`ForwardRenderer::set_trace_source`), which drops
  it once the traced scene is built.

### Added (2026-11-15, the Studio Pro editor shell)
- `ui::Editor`, BeschleunigerBallett's docked C++ editor in egui, one module per dock under
  `crates/webgpu_renderer/src/ui/editor/`: the menu bar (brand, File/View/Render/Help, the centred renderer switch,
  the frame rate), the status bar, the scene dock (outliner; the library for now over the loaded model), the
  inspector with its five tabs, the profiler (frame figure, frame-time graph, GPU passes, visibility), the viewport
  chip and the About modal. No `CentralPanel`: the scene is the root `Ui`'s leftover rect, which becomes
  `camera.viewport`.
- The C++ dock geometry (`DockPlan`): default, minimum and maximum sizes, drop order on narrow and low windows, whole
  pixels at every scale; custom splitters inside the scene edge that re-anchor every frame, never rewrite a
  preference on a click, ignore a pointer another button holds, and are egui's so a press there never orbits.
- F1 hides and shows the editor (the camera gets the whole frame), F5 reloads the shaders, S takes a screenshot; one
  key table feeds the handlers and the Camera tab's CONTROLS. Esc quits only when, before the pass, nothing had focus
  and no menu or About was open. The double-click window follows the frame rate, as in the C++ editor.
- `src/ui/widgets/` and `src/ui/icons.rs`: the C++ custom widgets as egui painter widgets (fill slider, axis drags,
  pill toggle, segmented control, tab bar, list row, keycap, metric row, status dot, captions, property rows) and
  its eleven stroke icons, each with headless tests.
- `StudioApp::headless` and `render_offscreen`, and `examples/editor_snapshot.rs`, which renders the editor over a
  scene into PNGs at any size and scale, natively or as the browser draws it, on lavapipe without a window.

### Changed (2026-11-15, the Studio Pro editor shell)
- Body text is a 12.8-point em: Dear ImGui sizes a face by ascent minus descent, so the C++ 15 px Roboto is that em
  and egui's 15 points drew it 17 % larger. Rows are 15 points and frames 23, as in the C++ editor.
- The inspector carries the old overlay's controls: the sun's radiance, colour and direction (from the sun into the
  scene, as in C++, instead of azimuth and elevation), the ambient light, bloom, SSAO, exposure, auto exposure and
  occlusion culling with its counts. `RendererSettings` reads them before the egui pass and writes them back after
  it, so the editor needs no GPU.
- Shader reload moved from R to F5, the C++ key.

### Removed (2026-11-15, the Studio Pro editor shell)
- `OverlayControls` and its re-export: the editor replaces the floating panel.

### Fixed (2026-11-15, the renderer's frame, lighting and post core)
- **Every shadow cascade rendered with cascade 0's light matrix** (since 2026-07-24): a render bundle sees only the
  bind groups it sets itself, so the one cached caster bundle's cascade index 0 beat each pass's own, and layers 1
  and 2 held cascade 0's projection. Every fragment past the first split, most of a typical view, got a misplaced,
  mis-scaled shadow. Each cascade records its own bundle now; `every_cascade_layer_is_rendered_with_its_own_light_matrix`
  reads the layers back (`read_shadow_map`) and checks two points' depths against each cascade's matrix.
- **Removed instances kept casting shadows, and a shader reload left shadows on the old shaders**: the bundles bake
  each draw's instance count and pipelines, but only a reallocated instance buffer or a new scene re-recorded them.
  `set_instances` re-records them whenever a count changes (the clearing path too), `reload_shaders` after every
  successful reload. Tests: `shrinking_or_clearing_instances_removes_their_shadows`,
  `reloading_shaders_rerecords_the_shadow_bundles`.
- **Point and spot lights without a glTF `range` lit one 16×16 tile** (Blender's default export): range 0 means
  unbounded, but the tile binning collapsed its footprint to the tile under the light's centre, or none behind the
  camera, and a KHR directional light leaves no tile empty for the all-lights fallback. Such a light is binned into
  every tile now. A tile more than 32 lights overlap dropped the rest without a trace; it lists none now, so the
  shader shades every light there. Tests in `tile_grid.rs`.
- **The occlusion-culling checkbox panicked on scenes past 4096 primitives**, and below it whenever doubling the
  query set overshot (2100 primitives, then 2200, asked for 4200): one query set holds at most
  `wgpu::QUERY_SET_MAX_QUERIES`. Growth stops at the limit and only the first 4096 boxes are queried; the rest stay
  visible. `occlusion.rs:358` is `:396` for `buffer_desc_single_definition.rs` now. Tests:
  `query_capacity_never_grows_past_the_query_set_limit`,
  `more_boxes_than_the_query_set_limit_record_without_a_validation_error`.
- **Double-sided sheets cast no shadow with their back to the light, and vertex-alpha cut-outs cast solid shadows**:
  every caster but a textured MASK one went through the back-culled shadow pipeline, although the camera pass draws
  double-sided materials from both sides and discards MASK fragments by vertex alpha too. Double-sided casters use
  an unculled pipeline now, and every MASK caster the alpha-testing one (with the white fallback when untextured).
  Tests: `a_double_sided_sheet_casts_a_shadow_with_its_back_to_the_light`,
  `vertex_alpha_cut_outs_of_an_untextured_mask_cast_no_shadow`.
- **Mirrored nodes and instances rendered inside out** (Khronos NegativeScaleTest, a part mirrored with scale -1):
  glTF reverses a primitive's winding under a negative determinant, but every pipeline culled clockwise faces, and
  the instance normal transform (the bare cofactor, det·A⁻ᵀ) pointed mirrored normals inward. A primitive whose node
  mirrors space, and each mirrored instance (stored after the upright ones and drawn separately), use clockwise-front
  pipelines, built the first frame one is drawn; the cofactor carries the determinant's sign and the bitangent sign
  follows the mirror, so normal maps keep their relief. Skinned normals took the forward matrix and sheared under a
  non-uniform joint or instance scale; they take the same sign-corrected cofactor. A double-sided back face flipped
  the normal and bitangent but not the tangent, mirroring a normal map's X relief; the whole mapped normal flips
  now. Tests: `tests/mirrored.rs`,
  `a_non_uniform_instance_scale_shades_a_skinned_mesh_like_an_unskinned_one`.
- **A screenshot at the window's own size froze the window's bloom and AO** until the next resize (the viewer's S at
  a 1920×1080 surface): `render_to_pixels` forced bloom and SSAO to rebuild, and only its own temporary tonemap
  pass was rebound to the new textures. Each rebuild now names its input set, every `TonemapPass` remembers the set
  it samples and rebinds when they differ, and a screenshot rebuilds nothing. Test:
  `a_screenshot_at_the_window_size_leaves_the_window_post_inputs_live`.
- **Radiance past the half-float range blackened hot spots**: the Rgba16Float HDR target stores anything above
  65504 as +Inf on most GPUs (lavapipe rounds it to 65504), bloom spread the Inf and ACES turned it into NaN, so a
  lamp inside a fixture or a strong emitter drew a black block. The forward and sky passes clamp their output to
  65000, the bloom bright pass clamps after its exposure scale, and the tonemap caps its input at 1e4, where ACES
  has long saturated. Test: `a_hot_spot_past_the_half_float_range_saturates_instead_of_turning_black`, whose
  infinite-emissive scene (a glTF `emissiveStrength` past f32's range) fails on lavapipe without the clamps; it
  reads the target back through the doc-hidden `read_hdr_target`.
- **The shared GGX NDF clipped every specular peak below roughness 0.154** (`shaders/common/brdf.slang`, which
  BeschleunigerBallett's C++ renderer compiles too): its `max(PI * denom², 1e-6)` guard engaged at the peak, so a
  0.045-roughness lobe kept 1.45% of its energy and highlights dimmed as surfaces got smoother. The guard now only
  keeps a rounding error off zero, and the NDF raises roughness below 0.045 to that floor itself, so every caller,
  the C++ ones whose textured roughness reaches 0 included, gets a finite lobe. BeschleunigerBallett's goldens need
  a re-run with the next OxidANT pin. Tests: `tests/brdf.rs` evaluates the emitted WGSL on the GPU; the peak is
  1/(πr⁴) and the projected lobe integrates to one from roughness 0.045 to 1.
- **Bloom thresholded at the previous frame's exposure**: its bright pass multiplies by the exposure the reduce pass
  writes, but ran before it, so a fresh renderer at EV -3 bloomed its first frame at EV 0 and an auto-exposure step
  reached bloom a frame late. The histogram and the reduce run before bloom now, the render graph declares bloom's
  `Exposure` read (`forward_graph_is_valid` fails on the old order), and `TimedPass::ALL` follows the new record
  order. The roadmap's "validated in debug builds" was never true: the unit test validates the graph. Test:
  `the_first_frame_blooms_at_its_own_manual_exposure`.
- **A new scene inherited the last one's adapted exposure**, so with auto exposure on a dark model dropped after a
  bright one started 32× underexposed; `HistogramPass::reset_exposure` existed but nothing outside the tests could
  call it. `upload_scene` resets the exposure to `exposure_ev`, and `ForwardRenderer::reset_exposure` does it on
  demand. Test: `uploading_a_scene_resets_the_adapted_exposure` (through the doc-hidden `read_exposure`).
- **`ibl_intensity` was ignored after `set_environment`**: the bake was the only write of it into the IBL uniforms,
  unlike every other public knob. They are written every frame now. Test:
  `ibl_intensity_takes_effect_after_set_environment`.
- **Re-enabling occlusion or compute culling culled with visibility from an old camera**: both readback paths kept
  their last result while switched off, and the compute path's unread slots drained after the switch back, so
  objects revealed in between popped in for a few frames. Any change of the two culling flags now resets both
  paths. Test: `re_enabling_culling_forgets_the_visibility_from_before`.
- `MSAA_SAMPLE_COUNT`'s "(1 disables MSAA)" was false: the forward pass always sets a resolve target and the depth
  resolve reads a multisampled texture, so 1 fails validation. A const assertion now refuses it at compile time.
- **`render_to_pixels_with_format` mislabelled BGRA and panicked on wider formats**: it promises RGBA8 bytes, so
  `Bgra8Unorm` (the browser's preferred canvas format) came back channel-swapped and `Rgba16Float` overran the
  4-byte row pitch in a validation panic. It returns an error for anything but `Rgba8Unorm` and `Rgba8UnormSrgb`.
  Test: `render_to_pixels_refuses_formats_that_are_not_rgba8`.
- The docs claimed shadow-caster culling that does not exist: `bounds.rs` said the cascade pass culls casters, and
  the bounds invariant listed it as a consumer, but the cached bundles draw every caster. Both say so now, and
  `caster_culling_engages_and_shadows_survive` is `a_far_extra_caster_leaves_the_near_shadow_intact`, which pins
  drawn == considered.
- **An older occlusion readback could overwrite a newer one**: both readback rings drained their ready slots in
  index order, which after a wrap is not age order, so frame 3 in slot 2 could land after frame 4 in slot 0 and
  culling lagged an extra frame. Each slot records a sequence number and only a readback newer than the last applied
  one is applied (`occlusion::newer_readback`, shared by `gpu_occlusion.rs`). Test:
  `a_late_older_readback_never_overwrites_a_newer_one`.
- **GPU timings kept reporting a pass after it stopped running** (bloom or SSAO at strength 0, auto exposure off,
  culling off): each frame resolved its slot's whole query range, and an unwritten query resolves the stamps an
  earlier frame left there, which passed the plausibility filter. Each `PassScope` now marks the stamps it hands
  out, a frame samples only the passes it stamped, and a pass missing for a full averaging window drops out of
  `gpu_timings_ms`. Test: `a_pass_that_stops_running_drops_out_of_the_timings`.
- **Large triangles picked coarse shadow cascades**: the cascade came from an eye distance computed per vertex and
  interpolated, which overestimates inside a big triangle, so a floor under the camera read its far corners'
  distance and took cascade 1 or 2, with their coarser texels and larger world-space bias. `fs_main` measures each
  fragment's own distance now; the `viewDepth` varying is gone. Test:
  `a_huge_floor_takes_its_cascade_from_each_fragment_distance`.
- **A cascade clipped casters between the light and its box**: each cascade's depth range was a fixed ±4r band
  around its centre, so with the focus off the scene centre and a low sun a tall caster's top fell before cascade
  0's near plane and its shadow tip vanished near the camera. The near plane now also reaches the scene box's corner
  nearest the light; ranges that already reached it are unchanged. Test:
  `no_cascade_clips_a_caster_between_the_light_and_its_box`.
- **BC5 normal maps shaded inside out**: BC5 stores a normal map's x and y and samples blue as 0, so the shader's
  `normal.z = 2b - 1` was -1 and a flat texel turned the normal around. A normal sample with blue exactly 0 now
  rebuilds z from the unit length glTF requires; RGB maps never sample blue 0 for a valid normal, so they shade as
  before. Test: `a_bc5_normal_map_shades_like_a_flat_one`.
- **A GL adapter could win adapter selection natively**: both contexts asked for every backend, and wgpu ranks a
  GL adapter (an integrated or unknown GPU) above lavapipe, so headless tests skipped on hosts where Vulkan worked,
  and a windowed host whose best adapter was GL (a Windows VM) panicked building the depth-resolve and SSAO
  pipelines, whose depth `textureLoad` has no GLSL form. No context requests GL (`context::BACKENDS`, above).
  Test: `native_contexts_never_request_the_gl_backend`.
- **A window wider or taller than 8192 px panicked**: the device asks for WebGPU's default limits, but the surface
  took any size, so a window across two 5K monitors failed surface validation. The surface now scales down to the
  device's largest texture side with its aspect kept, and the scene renders at that size. Test:
  `a_surface_past_the_texture_limit_scales_down_with_its_aspect`.
- **The IBL bake dropped small bright sources**: the panorama-to-cube pass took one bilinear tap per cube texel
  although a 2048-wide panorama holds about five texels per face-centre cube texel, and the irradiance pass read
  mip 0 on a 128x64 grid, so a sun a few texels wide was lit or missed by its sub-texel position (a 2x2-texel sun
  vanished entirely). The cube pass now averages a tap grid sized to the panorama's texels (up to 16 per side), and
  each irradiance tap reads the mip whose texels match its patch of the hemisphere. Test:
  `a_small_sun_gives_the_same_irradiance_at_any_sub_texel_offset` (within 3% of the analytic irradiance).
- **Compute occlusion culling culled boxes seen through narrow gaps**: it tested 8×8 point taps across each box's
  screen rect, so a box visible only through a gap between taps (a slit, a colonnade) was culled, and stayed culled
  since it never re-entered the depth buffer; the roadmap called the path conservative. A rect of up to 4096 texels
  now has every texel tested (early out at the first one at or behind the box), and a larger rect is drawn. Test:
  `a_box_seen_through_a_two_pixel_slit_is_never_gpu_culled`.
- **A vertex on a zero-scale joint, or under an instance with a zero scale axis, shaded its triangles with NaN**:
  the forward pass's `normalize` of the collapsed normal or tangent is NaN, and every fragment of a triangle that
  touches the vertex interpolated it (near-black on lavapipe, whose min and max drop the NaN). Rigs hide parts this
  way. `forward.slang`'s `normalize_or` passes zero from the vertex, which leaves the direction to the triangle's
  other vertices; a fragment whose vertices all collapsed faces the camera, and a zero tangent leaves the mapped
  normal at the geometric one. Tests: `a_vertex_on_a_zero_scale_joint_never_shades_nan`,
  `a_flattened_instance_never_shades_nan`.

### Fixed (2026-11-15, the renderer's scenes and assets)
- **A skinned mesh in a scene without animations drew in raw mesh space**: its joint buffer stayed identity,
  because only `set_animation_time` posed joints and it returns early without clips. `upload_scene` now poses the
  joints from the file's node transforms, and its scene bounds come from the skin-widened boxes, so the cascades
  fit the posed mesh from the first frame.
- **Every mipmapped KTX2 BCn texture failed wgpu validation** (a panic on native): levels below 4x4 were copied
  at their logical size, and wgpu copies whole blocks. They copy their block-rounded size now. A base that is not
  whole 4x4 blocks (6x6, 1000x750), which WebGPU cannot create, is refused by `load_ktx2`, and a payload built in
  code that wgpu would reject falls back to white with a warning. `tests/ktx2.rs` uploads through a material now;
  its old upload test drew a scene without primitives, so the texture was never created.
- **A glTF primitive whose triangles were all dropped panicked the first frame** (`buffer slice can not be
  empty`, also on the web demo's drag-and-drop): every index out of range, or a strip of two indices, left an
  empty index buffer. The loader skips such a primitive with a warning, and `upload_scene` never creates an empty
  vertex or index buffer, so a scene built in code with an empty primitive draws nothing for it instead.
- **A glTF node cycle overflowed the stack** (an abort natively, a dead canvas on the web): the loader recursed
  into children with no visited set. It walks the node trees with an explicit stack and visits each node once,
  warning on a second visit; `CpuScene::compute_world_transforms` resolves parents iteratively too, so a
  50 000-level chain, valid glTF, no longer overflows either.
- **A NaN keyframe time panicked every animation frame**: both end tests of the keyframe search fail for NaN,
  which left the binary search at 0 and underflowed. The loader drops a channel whose times are empty, not finite
  or decreasing, whose values are not finite, or whose value count does not fit its keys, and the search pins a
  NaN time or key to the first key.
- **A glTF texture or an equirect over 8192 px a side panicked at upload** on native (nothing rendered on the
  web): the device runs at WebGPU's default limits. A material texture now uploads from the first level of its
  CPU mip chain within `max_texture_dimension_2d`, and the IBL bake box-halves an equirect until it fits; a BCn
  payload over the limit falls back to white.
- **`decode_hdr` let a 40-byte header allocate a 512 MiB scanline**, and on wasm32 an image over 2^26 pixels
  panicked with `capacity overflow` instead of returning an error. The width has a cap of its own (65 536), the
  pixel cap is 8192 x 4096 on 32-bit targets (a compile-time check keeps twice the image allocatable), and the
  output grows with `try_reserve`, so a failed allocation is `HdrError::BadDimensions`.
- **A node hidden with scale 0 reappeared at full size once animation ran**: `compute_world_transforms` turned an
  all-zero scale into 1. The singular matrix is finite, the normal matrix already guards its inverse, and zero
  scale is how exporters hide a node, so it stays; only non-finite inputs are replaced.
- **An indexed glTF without NORMAL was not flat-shaded**: each shared vertex kept the normal of its last face (24
  of 36 corners on an 8-vertex cube). Such a primitive is un-indexed first, one vertex per corner with its morph
  deltas, as glTF's flat normals need. A zero-area face no longer overwrites a corner's normal with zero, and a
  zero or non-finite normal or tangent, from a degenerate face or from the file, is repaired (face normal or +Y, a
  perpendicular tangent, `w` a sign), since the shader's `normalize` turned it into NaN shading.
- **Generated tangents always followed TEXCOORD_0**, so a normal map on TEXCOORD_1 was lit along the wrong axes.
  The Lengyel and MikkTSpace generators read the UV set the normal texture samples, as glTF specifies.
  `generate_tangents_mikktspace`'s callbacks moved out of its body, which leaves its `rust-function-size.allow` row.
- **With `KATAGLYPHIS_MIKKTSPACE_TANGENTS`, morph deltas landed on the wrong vertices**: MikkTSpace renumbers
  vertices in first-use order and splits them at seams, and the deltas kept the file's numbering. It returns each
  new vertex's source, and every target's deltas are gathered through it, split copies included.
- **Skins over 256 joints were truncated silently**, so vertices on joint 256 and up read a clamped or zero matrix
  and their bounds ignored those joints. `MAX_JOINTS` is gone: the joint buffer holds the whole skin, within the
  device's storage-binding limit. The loader drops influences on joints the node's skin does not have, and every
  influence of a weighted mesh on a node without a skin, which the shader skinned with no palette and drew at the
  mesh origin instead of the node transform.
- **Every animation clip played at once**, each clip overwriting the ones before it per channel (Fox.glb always
  showed Run). `set_animation_time` samples one clip, the first by default; `animation_names`,
  `active_animation` and `set_active_animation` pick it, and a switch returns nodes and morph weights to the
  file's pose first.
- **Animation stuttered after a day or two of uptime**: `set_animation_time` took f32 seconds and wrapped them in
  f32, which steps by 1/64 s after 36 hours. It takes anything `Into<f64>` now (an f32 still compiles) and wraps
  each clip in f64 before narrowing. `StudioApp::advance` still converts its seconds to f32 (`src/app/frame.rs`).
- **Punctual lights on animated nodes never moved**: a light's pose was baked at load. `CpuLight` carries its node
  (`node`, `None` for a fixed light), and `set_animation_time` re-poses every such light from its node's world
  transform (`CpuLight::pose_at`, the loader's rule: the node's origin, pointing down its -Z) and repacks them.
- **Morph culling bounds assumed weights in [0, 1]**, so a default weight of 2 or a CUBICSPLINE overshoot drew
  geometry the frustum test, the shadow casters and the cascade fit did not see; `renderer-bounds-invariant.md`
  called the box conservative outside that range, which it was not. Each target now covers `min(0, w)` to
  `max(1, w)` of its current weight, and an animation frame that moves the weights rebuilds the box.
- **QEM LODs broke normals and UVs at every hard edge and seam**: the weld merged coincident vertices and kept the
  first one's attributes, so 24 of `cube.gltf`'s 36 corners took a neighbouring face's normal and UV before any
  collapse. Welding is topology only now: each face corner keeps its own attribute set, a collapse blends the sets
  its removed faces pair across the edge and refuses one that would need two at a corner, and seam edges get the
  same constraint planes as open rims.
- **glTF's NEAREST and LINEAR min filters still sampled the generated mip chain**, so minified pixel art blurred
  into box-filtered averages and LINEAR got trilinear 16x anisotropic filtering. `CpuSampler::mipmaps` is false
  for them, and such a slot samples a one-level view of the texture (a zero LOD clamp would not do: Vulkan counts
  a clamped LOD of 0 as magnified and switches to the mag filter); the upload stays shared.
- **An image URI with an uppercase extension, or the common wrong MIME type `image/jpg`, failed the whole glTF
  load**: the importer matches `png`, `jpg` and `jpeg` exactly. The renderer enables `gltf`'s `guess_mime_type`,
  which decides by the PNG or JPEG bytes. `obj2gltf` writes a `mimeType` for every image and refuses a texture
  that is neither PNG nor JPEG, which converted fine and then failed to load.
- **One large wheel event snapped the orbit radius to its minimum**: the zoom factor `1 - amount * zoom_step`
  reached zero at ten notches (one 300 CSS-px flick at devicePixelRatio 2) and went negative beyond, and zooming
  in and out by the same amount did not return. It is `(1 - zoom_step)^amount` now. Dividing pixel deltas by the
  window's scale factor needs the host's DPI and stays with the editor work.

### Fixed (2026-11-15, the renderer's egui overlay and its shells)
- **No egui text rendered since the egui 0.37 bump**: 0.37 bundles no font unless its `default_fonts` feature is
  on, so every glyph was a box in the renderer's overlay and in `crates/gui`. The renderer embeds the C++ editor's
  Roboto Medium and Cousine (`crates/webgpu_renderer/assets/fonts/`, byte for byte BeschleunigerBallett's Dear ImGui
  copies, with their Apache-2.0 and OFL-1.1 texts and a NOTICE; a test pins all four hashes). `crates/gui` turns on
  egui's `default_fonts`, and `packaging/cargo-license-policy.json` gets `epaint_default_fonts@0.37.0` back with the
  0.37.0 archive's font licences. A test in each crate lays the UI's strings out under `MissingGlyphPolicy::Panic`.
- **The overlay paints at egui's own scale** (`FullOutput::pixels_per_point`, zoom times the window's), passes the
  device's largest texture side, pins the dark theme and turns keyboard zoom off; it painted at the window's scale,
  so a Ctrl `+` zoom drew the UI off its hit areas.
- **The viewer's S, R and Esc fired while typing**: they are read inside the egui pass now, and do nothing while a
  text field has focus. Esc first releases focus or a popup, then quits; the browser demo never quits.
- **The web demo animated and auto-orbited per frame**, so their speed followed the display rate, and the auto-orbit
  reset the wheel zoom every frame. It runs on time like the viewer, and only the yaw orbits.

### Added (2026-11-15, the Studio Pro foundation)
- `src/ui/{palette,theme,fonts}.rs`: the C++ editor's palette, style and type scale in egui points.
- `SceneViewport` and `OrbitCamera::viewport`: the C++ `makeViewportRemap` lens shift, Y negated for WebGPU clip
  space, so the camera centres on the rect the docks leave free while every pass stays full-frame. A full-frame
  camera's projection is bit for bit what it was.
- `src/app/`: `StudioApp`, the one host `examples/viewer.rs` and `src/wasm_demo.rs` run, in the C++ frame order:
  acquire, one egui pass, its actions, the scene with the camera on the free rect, egui paint, present. It starts
  GPU timing. The viewer opens at 1600×900 logical like the C++ app, and screenshots with the full-frame camera.
  `viewer.rs redraw` and `wasm_demo.rs window_event` leave `rust-function-size.allow`.

### Changed (2026-11-15, the forward renderer is one module per pass)
- `render/forward.rs` keeps `ForwardRenderer`, its public API and the frame's pass order; each pass and the
  resources it owns moved to a module under `render/forward/`: `shadow`, `main_pass`, `sky`, `targets` (with the
  depth resolve), `culling`, `post` (bloom, SSAO, exposure, tonemap), `light_grid`, `frame`, `environment`, `upload`,
  `animate`, `primitive` and `readback`. `render_tonemapped` is now one `encode_*` call per pass. No function there
  is over 56 lines in the hub's count, so the five `forward.rs` rows of `rust-function-size.allow` (`new`,
  `upload_scene`, `render_tonemapped`, `render_to_pixels_with_format`, `set_animation_time`) are gone. The two
  source-text tests scan the new files too.

### Fixed (2026-11-15, three new tests on the Windows arm64 cross lane)
- The lane runs the cross-built test binaries on a machine without the source tree (run 43750810210), so the
  capture tests' photo, read through `CARGO_MANIFEST_DIR`, was missing and `one_camera_pipeline` found no `src`. The
  photo is now in the test binary (`include_bytes!`) and written to a temporary folder, as the inference crate's
  tests do; the source-reading guard says SKIP without a source tree, which every lane that builds has.

### Changed (2026-11-15, `src`'s coverage leaves the generated bridge out)
- The `coverage` step passes `src/frb_generated.rs` to tarpaulin's `--exclude-files` beside `third_party/*`: the file
  was 1157 of `src`'s 1795 lines and no Rust test runs it, so `src` read 24 % (run 43737706756) and 67.6 % without
  it, and the workspace 78.8 % against 85.9 %. `src`'s floor goes from 19 % to 65 %; `docs/testing.md` says so.

### Changed (2026-11-15, the wgpu GUI captures through the media crate; two camera pipelines left)
- `crates/gui` drops its own pipeline (`build_pipeline`, which never read its bus) and runs a
  `kataglyphis_media::CaptureSession` at the camera's own size: `CaptureConfig` takes width or height 0 for the
  camera's own size and framerate 0 for any. A camera that ends, fails or goes silent for 10 s now ends the window
  with that reason. `media-check` builds the same session unstarted (`CaptureSession::unstarted_pipeline`), so it
  reports `videoconvert`, `videoscale` and the frame sink, and the Linux package checks `videoscale` instead of
  `capsfilter`. `crates/media/tests/one_camera_pipeline.rs` fails when a crate other than `crates/media` or
  ObservANT builds an appsink. `gstreamer-app` left the GUI's dependencies.

### Fixed (2026-11-15, the app's camera session ends when the camera goes silent)
- `kataglyphis_media`'s frame slot stamps the session's start and each frame; `take_latest` closes it with
  `no frame for 10.0 s` (`capture::STALL_AFTER`, the same 10 s as ObservANT) once nothing came for that long. The app
  engine's loop waited on a silent camera forever; it now ends with that reason, which the app shows. Tests: a launch
  line that never sends and one whose valve closes after a frame, in the media crate and through the engine
  (`FrameSlot::set_stall_after`, hidden, shortens the time).

### Added (2026-11-15, mutation recipes for the detector's pre- and postprocessing)
- Five `consumer.oxidant-inference-*` recipes run `cargo test -p kataglyphis_inference --lib` against red and blue
  swapped, the score threshold ignored, a NaN corner kept, the corners unclamped and one scale for both axes; each
  proved to bite with two mirrors (26 min on a Pi 5, cold builds included). `crates/inference` had none.

### Added (2026-11-15, ObservANT's stall and re-probe times are a `Timing` value)
- `capture::Timing` holds the 10 s stall and the 30 s re-probe of a stand-in, both formerly constants, as a field of
  `Worker` with today's numbers as default. Tests: an image at one frame a second against a 300 ms stall ends the
  capture with `no frame for 0.3 s`, and a stand-in pattern ends at its re-probe time while a chosen test pattern or
  image has none. The stall message names tenths of a second now (`no frame for 10.0 s`). `main.rs`'s `run` moved its
  status setup into `build_status` (112 to 91 lines in `rust-function-size.allow`).

### Added (2026-11-15, the app engine's end reasons are tested)
- `WebcamEngine::start` builds the detector and the capture and hands them to `run`, whose worker
  (`infer_until_done`) takes the model as a closure; `kataglyphis_media::CaptureSession::from_launch` (hidden, for
  tests) starts a session from a launch line. Three tests: a camera that ends (`videotestsrc num-buffers=5`) ends
  the session with `the camera stream ended`, a model that fails every frame ends it after exactly 30 runs, and one
  good run in 25 keeps it going past 100. `start` left `rust-function-size.allow` (107 lines, now under 80).

### Added (2026-11-15, ObservANT's capture loop runs in tests with the real model)
- `capture.rs` tests run the whole worker: the real model on `two_cats.jpg` opens one visit with both cats through
  the pacer and `spawn_inference` (skipped without the model, required where `KATAGLYPHIS_REQUIRE_MODEL=1`), and an
  `image:` path that is missing at start is tried again after the 1 s backoff and delivers frames once the file
  exists. The test helper became `Capturing`, which a test can start with a detector. 4 s on a Pi 5 for both.

### Fixed (2026-11-15, `/healthz` takes no lock while it holds another)
- `Status::to_json` copies what it needs out of `detected` and releases it before it locks `clips`, `stats` or
  anything `health()` reads; it held `detected` throughout, so the lock order was right by convention only. A test
  holds `clips` on one thread and then wants `detected` while `to_json` runs on another: on the old order the two
  wait forever and the test fails after 5 s (checked), on the new one it returns.

### Changed (2026-11-15, the endpoint client has a limit per phase; ObservANT's `llm_timeout_s`)
- `Endpoint` waits 5 s for the connection (`connect_timeout`) and 120 s for any one read, the response head
  included (`read_timeout`), beside the 300 s cap on the whole request (`timeout`); it had the cap alone, so a
  server that took the question and went quiet held ObservANT's one `/ask` slot for five minutes. A timeout is
  the new `TextError::EndpointTimedOut` (kind `endpoint_timed_out`), no longer `EndpointUnreachable`, and
  ObservANT answers it with 504. `llm_timeout_s` (default 300, at least 1) sets both the endpoint's cap and the
  answer's limit. Tests: a server silent before its head, after it and after a piece; a stream that keeps
  talking until the cap; on Linux a connection that never opens (a full accept queue); a silent endpoint behind
  ObservANT with `llm_timeout_s = 1`. Five mutation recipes, `consumer.oxidant-text-*-timeout`, `-request-cap`
  and `-timeout-kind-*`, each proved to bite.
- `docs/observant.md` replaces an unmeasured reload time with a measured one: a fresh CLI process that loads
  SmolLM2-135M and gives one token takes 0.7 s on a Pi 5, 1.3 s with a cold page cache.

### Added (2026-11-15, ObservANT unloads an idle language model)
- `llm_idle_unload_s` (default 600; 0 keeps it) unloads `llm_model_dir`'s model after that many seconds without a
  question, and the next question loads it again (owner decision). A task started beside the web server asks the
  `Assistant` every quarter of that time, at most a minute; a running answer holds the model, and an endpoint has
  nothing to unload. Tests: an idle model unloads and reloads, a running answer and an endpoint keep theirs, and
  only an in-process model with a non-zero setting unloads.
- The app's text bridge (`src/api/text.rs`) does the same for its cached local model: a watcher thread, started
  with the first load, drops a model unused for 600 s (`IDLE_UNLOAD`), skipping a turn in flight through
  `try_lock`; each generation and embedding marks the model as used. No generated binding moved.

### Changed (2026-11-15, the Rust detector follows the family's ORT thread rule)
- Without `KATAGLYPHIS_ORT_THREADS` the detector's session takes the usable CPUs but one, 1 to 8
  (`kataglyphis_core::config::family_threads`, from `available_parallelism`), as OrchestrANT and AccelerANTgine
  do (owner decision; was ORT's own default, a written choice of 2026-10-11). `0` still keeps ORT's own count;
  ObservANT's 2, the bench's 2 and every set value stay. Measured on a Pi 5 (4 CPUs, two runs each, p50): ORT's
  default 237-247 ms, 3 threads 234-242 ms, 4 threads 253-262 ms, 7 threads 525-567 ms. `docs/running.md` and
  `docs/observant.md` say so.

### Changed (2026-11-15, a text failure keeps its kind)
- `TextError::kind()` names each variant with a fixed snake_case word (`invalid_options`, `model_load_failed`,
  `endpoint_unreachable`, ...), and `every_error_names_its_kind` asserts them distinct. ObservANT maps it: the
  caller's `InvalidOptions` is 400, a library, model or provider that cannot load 503, everything past it 502, each
  with the text body as before (`each_kind_of_text_failure_has_its_status`). The bridge's `text_generate` and
  `text_embed` errors start with `kind: `, so no generated binding moved; the web build says
  `library_unavailable: `.

### Fixed (2026-11-15, the wasm32 build)
- `text_default_options` has read `kataglyphis_text`'s defaults since dc3916e, which wasm32 did not depend on, so
  `cargo check --target wasm32-unknown-unknown -p oxidant` failed; no lane builds it. The root crate depends on the
  text crate there too (its endpoint and GenAI stay native), and six native-only helpers are gated off wasm32, so
  clippy passes for both targets.

### Added (2026-11-15, ObservANT's in-process model is capped and reports its speed)
- `llm_threads` (default 2; 0 leaves GenAI's own count) holds `llm_model_dir`'s decoder to that many intra-op
  threads beside the detector's two: `GenaiGenerator::load_with` lays `thread_overlay(n)` over the model's
  `genai_config.json` through `OgaConfigOverlay`, bound optionally, and refuses to load when the library lacks it.
- `/ask` and `POST /summary` return `time_to_first_token_ms` and `decode_tokens_per_second`, and each answer logs
  its token count and both figures; the goldens carry the two keys. Tests: the overlay, a capped tiny-model load
  that still gives the oracle's continuation, and the `llm_threads` default and parse.

### Changed (2026-11-15, a greedy GenAI turn continues the last generator)
- `GenaiGenerator` keeps the generator of a greedy turn without `json_schema` and every token it holds; the next
  prompt rewinds it to the start the two share (`OgaGenerator_RewindTo`) and appends only the rest
  (`OgaGenerator_AppendTokens`). Room: prompt, budget and 1024 more tokens, capped at `genai_config.json`'s
  `context_length`; the decode loop now ends at `max_new_tokens` itself. Sampling, a schema, a prompt sharing
  nothing, one that does not fit or a GenAI without the five symbols (bound optionally) start a fresh generator.
  New test `a_continued_generator_gives_the_tokens_of_a_fresh_one`. On a Pi 5, turn 5 of a five-turn chat reaches
  its first token after 48-52 ms instead of 539-540 ms (release CLI, two runs each).
- `kataglyphis_cli chat --then TEXT` (repeatable) asks each text as one more turn of the same conversation;
  `perf-host.sh text-turns` and `quality-report.toml`'s `text_turns_rust` time turn 1 and turn 5.

### Added (2026-11-15, goldens for the rest of ObservANT's JSON)
- `tests/fixtures/api/{settings,visits,summary,summary_words,ask}.json`: what `/settings`, `/visits`, `GET` and
  `POST /summary` and `/ask` answer for a camera with one visit and a stub model, arrival, day and times fixed.
  `the_api_answers_match_their_goldens` in `web.rs` compares them; `OBSERVANT_UPDATE_GOLDEN=1` rewrites them.
  A renamed settings key fails it (proven by hand in the image). The `/healthz` test shares the new
  `golden` test module.
- OmniAccelerANT 2cabbff reads them: `test/observant_api_goldens_test.dart` parses `/settings`, `/visits`, `/ask` and
  `POST /summary` from this directory at its pin.

### Fixed (2026-11-15, the healthz goldens on the Windows arm64 runner)
- `healthz_matches_its_goldens` embeds the three goldens with `include_str!`; it read them at run time, and the
  cross-built test on `windows-11-arm` runs where no checkout of the fixtures sits, so it compared against an empty
  text (run 43645553880). `OBSERVANT_UPDATE_GOLDEN=1` still rewrites the files.

### Changed (2026-11-14, crates/esp32 under the function-size gate)
- `crates/esp32` is the host's USB-serial bridge, not firmware, so clippy checks it like any crate: its root sets
  `#![warn(clippy::too_many_lines)]` and `check-rust-function-sizes.sh` scans it. `read_loop` (89 lines) hands
  each board message to the new `device_event`, so no row and no `#[expect]` are needed.

### Fixed (2026-11-14, the healthz golden test on a Windows checkout)
- `healthz_matches_its_goldens` compares the golden with its line ends made LF: a Windows checkout hands the JSON
  over with CRLF, so the test failed on both Windows lanes while ObservANT's answer was right.

### Fixed (2026-11-14, a text recipe ran the other mirror's binary)
- The 13 `consumer.oxidant-text-*` recipes build into `${RUNNER_TEMP:-/tmp}/oxidant-text-mutations-<mirror>`, one
  target directory per mirror. They shared one: cargo names a workspace member's artefacts without its absolute
  path, so two mirrors running in parallel overwrote each other's fingerprints and a mutant could run the other
  mirror's unmutated test binary. `consumer.oxidant-text-unknown-provider-on-cpu` survived that way in CI, and bites
  with two jobs now.

### Changed (2026-11-14, five more crates under the function-size gate)
- `crates/text`, `crates/core`, `crates/esp32-protocol`, `crates/cli` and `crates/telemetry` set
  `#![warn(clippy::too_many_lines)]`, and `check-rust-function-sizes.sh` scans them. Two functions were over 80 lines
  in the hub's count: the CLI's `main` (92 in clippy's count, `#[expect]` and a row) and telemetry's
  `run_monitor_loop` (a row only: clippy counts it under 80 without its comments). Left out: the GUI, the demos,
  the ESP32 firmware crate, the C++ bridge and the renderer (`BACKLOG.md`).
- `crates/gui` too: `try_build_ui` (the GTK window, `#[expect]` and a row) and `submit_frame` (a row only, under 80
  in clippy's count).
- `crates/burn_demos` too: its `main` (`#[expect]` and a row) and `onnx_detector_demo` (a row only).
- `crates/cxx_bridge` too, with no function over the limit.
- `crates/webgpu_renderer` too: eleven of its long passes are over 80 in clippy's count and carry an `#[expect]`
  and a row; eleven more (shorter in clippy's count, or in its integration tests, example and wasm demo) a row
  only. Only the ESP32 firmware crate is left, since it builds for the board.

### Changed (2026-11-14, one guard for a cancel while the model loads; a client that leaves is tested)
- `kataglyphis_text::after_load` runs a generation on what a loader opened, or gives `None` when the cancel fired
  while it loaded (a backend clears the token as a run starts, so that cancel would be lost). ObservANT's
  `Assistant::run` and the app's `src/api/text.rs` each had their own copy; both call it now, the app still
  clearing its shared token first and answering an empty cancelled turn, ObservANT refusing the question.
- `web.rs` test `a_client_that_leaves_cancels_its_answer`: a held model gets the cancel within a second of the
  client closing its socket mid-answer, as the docs promise. Unit test in `crates/text`; recipe
  `consumer.oxidant-text-cancel-while-loading-lost`.

### Changed (2026-11-14, the small text rules live once, in `kataglyphis_text`)
- **`Provider` parses its own name** (`impl FromStr`): `cpu` or nothing, `cuda`, `dml`; any other name is
  `ProviderUnavailable`. ObservANT's `ask.rs` took an unknown name for the CPU (only `config.rs` stood in the way)
  and `src/api/text.rs` refused it with its own copy of the match; both parse through it now. The CLI keeps its
  typed `--provider` values.
- **`FinishReason::as_str`** gives `stop`, `length` or `cancelled`, where `ask.rs` and `src/api/text.rs` each
  spelled them out. **`text_default_options`** is built from `GenerationOptions::default()`, not a second list of
  the same numbers.
- Unit tests in `crates/text` (every name, three refused ones, the three reasons); recipe
  `consumer.oxidant-text-unknown-provider-on-cpu`.

### Added (2026-11-14, `/healthz` has goldens OmniAccelerANT can read)
- `crates/observant/tests/fixtures/healthz/{idle,visit,problem}.json`: what `/healthz` answers for a camera with an
  ONNX Runtime model, idle, during a visit (boxes, a kept clip, the stats) and with a model run that has not come
  back for 30 s. `healthz_matches_its_goldens` in `status.rs` fails when `to_json` differs from them, with the clock
  and build fields set to fixed values; `OBSERVANT_UPDATE_GOLDEN=1` rewrites them. OmniAccelerANT parses these files
  instead of its copy of one answer. A renamed key fails the test (proven by a mutation in the image; no manifest
  recipe, since this repository's mutation lane runs without GStreamer).

### Changed (2026-11-14, ObservANT's own builds use its profile)
- `observant_build_producer` (`scripts/linux/observant/lib/producer-container.sh`) builds
  `cargo build --profile observant`, and `run-producer-pi.sh` runs `target/observant/kataglyphis_observant`, so
  the camera service built here is release with `panic = "unwind"` (owner decision of 2026-11-13): a panic in one
  answer costs a 502, not the camera. Built once in the arm64 image: the profile compiles and the binary prints its
  config. `docs/observant.md` shows the profile's path; `test-observant-producer-container.sh` holds the command.
  OmniAccelerANT's packages take it at their next pin of this repository.

### Fixed (2026-11-14, ObservANT names a frame of the wrong size)
- `push` in `crates/observant/src/capture.rs` took the first `frame::size(width, height)` bytes of a sample, so a
  longer buffer (row padding, the 854-pixel shear of 2026-11-11) was cut and a shorter one skipped, without a word.
  `exact_frame` now ends the capture with an error that names both sizes and row padding as the likely cause; the
  loop logs it and backs off. Unit test with a buffer 4 bytes too long and one 4 bytes too short.
- **The other three silent fallbacks around a size are said or refused.** A model that names no fixed input size
  logs "640x640 assumed" in both backends (`dims_from_nchw` in `ort_backend.rs` and `tract_backend.rs`); an output
  shorter than its shape is an error in `postprocess.rs` instead of fewer rows; and the media appsink keeps why a
  sample is no frame (no buffer, no caps, caps that are no video, a buffer it cannot map) as the capture's end,
  where the bus said only "internal data stream error". One unit test each.

### Added (2026-11-14, genai.rs's hand-typed GenAI signatures are checked against the header)
- `scripts/linux/check-genai-signatures.py` takes the declarations of the 37 symbols `crates/text/src/genai.rs`
  binds (its optional `OgaGeneratorParamsSetGuidance` lookup included) from the image's `ort_genai_c.h` and compares
  them with `crates/text/genai-signatures.txt`. The Linux `test` step runs it first, so a GenAI bump that changes a
  signature fails before the build and prints the old and the new line; `--write` renews the snapshot.
- Tests: `test-genai-signatures.sh` (a declaration over two lines, a commented-out one, a changed and a vanished
  signature, no header) and the step suite; recipes `consumer.oxidant-genai-signatures-unchecked`,
  `consumer.oxidant-genai-lookup-uncounted` and `consumer.oxidant-genai-check-not-in-test-step`.

### Changed (2026-11-14, AGENTS.md knows the Windows GenAI has llguidance)
- `AGENTS.md` § 5 still named Windows as the lane whose GenAI lacks llguidance; both chains build it since 254b7ea,
  as `docs/text.md` says. The sentence now says so; a GenAI built without it still refuses a schema with
  `TextError::JsonSchemaUnsupported`, and that unit test stays.

### Added (2026-11-14, a per-test record of the Rust tests)
- **The Linux test step writes `logs/test-results/cargo-test.xml`.** `scripts/linux/cargo-test-junit.py` turns the
  step's `cargo test` log into JUnit, also after a failed run: one case per test with its outcome, an ignored test's
  reason, a failed test's captured output, and one failed case `(binary ended early)` naming the signal for a binary
  that died before its summary, as the golden suite's SIGSEGV did. The lane uploads it in
  `lane-reports-<suffix>`, and `quality-report.toml` declares it (`cargo-test`), so `quality-report.sh --compare`
  grades tests passed and skipped. Stable libtest prints no per-test time; each suite carries its binary's total.
- Tests: `test-cargo-test-junit.sh` over two recorded logs (verbose with a failure, a crash and doc-tests; plain with
  colour codes and the slow-test notice) and the step suite; recipes `consumer.oxidant-junit-crash-dropped` and
  `consumer.oxidant-junit-failure-unrecorded`.

### Changed (2026-11-13, egui 0.37; the vendored egui-winit is gone; owner request)
- **The egui family moves from 0.36 to 0.37** (`egui`, `egui-winit`, `egui-wgpu` in `crates/gui` and
  `crates/webgpu_renderer`); wgpu stays at 30. 0.37 carries emilk/egui#8516, so the vendored, patched
  `third_party/egui-winit-0.36.2` and its `[patch.crates-io]` row are deleted; `cargo check -p
  kataglyphis_webgpu_renderer --target wasm32-unknown-unknown` builds without them. `egui::Id::new` is deprecated in
  0.37; the overlay's detection layer uses `Id::unique` with the same source. The lock gains `wl-clipboard-rs`,
  `petgraph`, `os_pipe`, `tree_magic_mini`, `fixedbitset` and `unicode-properties` through `egui-winit`'s clipboard.
- **The license policy follows.** `accesskit` 0.25.2 and the six egui crates at 0.37.0 publish no license file;
  their entries in `packaging/cargo-license-policy.json` take the originals from accesskit's commit f3026222 and from
  egui's tag 0.37.0 (the crates name commit 7c0b4040, which is not on GitHub); every text is byte for byte the one
  reviewed before. `unicode-properties` gets its reviewed expression `(MIT OR Apache-2.0) AND Unicode-3.0`, as
  `unicode-ident` has. All four packaged targets stage.
- Proved on the arm64 dev host: clippy `-D warnings` on `kataglyphis_gui` and `kataglyphis_webgpu_renderer` with all
  targets, the wasm32 check, and `kataglyphis_gui`'s tests. The renderer's GPU tests and the Windows build run in CI.

### Added (2026-11-13, a hard gate on function size; owner decision)
- **A new function over 80 lines fails clippy in four crates.** `crates/observant`, `crates/inference`,
  `crates/media` and the root crate set `#![warn(clippy::too_many_lines)]`; `clippy.toml` sets the limit to 80.
  The four functions over it (`encode_mp4`, `handle`, `run` in ObservANT, `WebcamEngine::start`) carry
  `#[expect(clippy::too_many_lines)]`.
- **A frozen function may not grow.** `scripts/linux/check-rust-function-sizes.sh`, run by `pre-push-checks.sh`
  and so by the lint lane, holds every function over 80 lines in those crates to its row in
  `rust-function-size.allow`; a new one or a grown one fails. Suite `test-rust-function-sizes.sh`, recipes
  `consumer.oxidant-rust-size-*`. The renderer, the GUI and the demos follow (BACKLOG).

### Changed (2026-11-13, four owner decisions)
- **The default score threshold is 0.25 everywhere.** `KATAGLYPHIS_SCORE_THRESHOLD` defaulted to 0.5 while
  ObservANT and the bridge floor used 0.25, the value measured at the cameras; one picture gave different results
  per product. The variable's default is now `DEFAULT_SCORE_THRESHOLD`, 0.25 (hub CON235). **A caller that relied
  on 0.5 sets the variable.**
- **The endpoint sends `top_p` and `top_k` only when the caller moved them.** `chat_body` sent both with every
  sampled request, OmniAccelerANT's web client neither, so a strict server could refuse `top_k` on one path only.
  Each is now sent only when it differs from its default (1.0 and 50); the server chooses otherwise.
- **ObservANT has a build profile of its own.** `[profile.observant]` inherits release and sets
  `panic = "unwind"`, so a panic in one answer costs a 502 and not the camera. Nothing builds with it yet:
  OmniAccelerANT's package script is the next step (BACKLOG).
- **The arm64 lane runs once a week.** `linux-arm64.yml` gets a `schedule` (Sundays 03:43 UTC), an exception to
  the on-request rule as `linux-riscv64.yml` has one: it had run for 3 of 32 commits to the camera code.

### Added (2026-11-13, the detector checks what the model says about itself)
- **A model that names another preprocessing or another layout is refused at load.** ModelANT's models carry
  `kataglyphis.preprocess` and `kataglyphis.output` in their ONNX metadata; the Rust detector read neither, so a
  later model that wants letterbox, or rows in another layout, would have given wrong boxes without an error.
  `PersonDetector` now reads both keys from the file before a backend loads
  (`crates/inference/src/person_detection/model_says.rs`) and fails with both names when they contradict
  `KATAGLYPHIS_PREPROCESS` or the one layout it decodes, `xyxy_score_class`. The keys come from the file's
  `metadata_props`, so ONNX Runtime and tract, the Android backend, get the same answer. A model without the keys
  loads as before, and no default changes. C++ and Python hold the same check.
- Tests: three unit tests and one load test per backend with files that hold only metadata; the shipped model
  still loads. The open question of the two default score thresholds (0.5 and 0.25) is the hub's CON235.

### Changed (2026-11-13, a tract that stands in for ONNX Runtime is a problem; owner decision)
- **`/healthz` reports the stand-in.** When ONNX Runtime does not load and tract runs in its place, the camera goes
  on detecting and `/healthz` gives `ok: false` with
  `the model runs on tract, ONNX Runtime did not load: <ORT's reason>` (the first 200 characters). Before, only
  `backend: "tract"` showed it. A camera without a frame, a run that hangs and a model that fails are named first.
  A tract that was asked for by `KATAGLYPHIS_ONNX_BACKEND=tract` is no problem.
- **The detector keeps ORT's reason.** `PersonDetector::fallback_reason()` is `Some` only for a tract that stands in.
- Tests: `healthz_calls_a_tract_that_stands_in_for_onnx_runtime_a_problem` and one more assertion in
  `crates/inference/tests/ort_fallback.rs`.

### Fixed (2026-11-13, a model run that hangs or takes minutes is noticed)
- **Boxes of a run long ago are dropped.** The capture loop drew the last boxes on every frame whatever their age,
  so with `privacy = "pixelate"` their area stayed sharp while the model hung, and whoever walked through it was
  shown. Boxes now count for two runs at the slowest rate a cat in view is looked at, each with the model's own
  time, and for 2 s at least (`box_lifetime` and `fresh` in `crates/observant/src/capture.rs`); after that the
  list is emptied, which pixelates the whole frame, and `/healthz` lists no box. This also ends a box that stayed
  on screen after the picture went dark.
- **`/healthz` says when the model does not answer.** A run in flight for more than 20 s gives
  `ok: false` and `problem: "the model has not answered for N s"`; before, `health()` judged the camera, the
  frame age and three failed runs, never a run in flight. The run's time or its failure ends the problem.
- **A stop keeps the last sighting although the worker hangs.** `main.rs` persists before it joins the capture
  worker, and again after.
- **A start in the app does not wait for ever.** `SessionSlot::start` waited without a bound for the session
  before to let go of the camera; it now gives up after 10 s with `the session before still holds the camera`,
  keeps waiting for that session at the next start, and takes the camera once it has ended.
- Five unit tests. Not done: ending the run itself (`RunOptions::terminate`), kept in `BACKLOG.md`; no hung run
  was provoked on a real model.

### Added (2026-11-13, `/healthz` names the detector's backend)
- **ObservANT's `/healthz` has `backend` (`ort` or `tract`) and `execution_provider` (`cpu`, `xnnpack`, ...).**
  Both are read from the detector once, when the service builds its `Status`, and both are `null` without a model.
  The two keys are new and no other key changed, so OmniAccelerANT's parsers read the body as before.
  `healthz_names_the_backend_and_the_provider` in `crates/observant/src/status.rs` holds them.
- **A fall back to tract is visible, and still no problem.** `ok` stays true when ONNX Runtime did not load and tract
  runs. Whether the service unit refuses the fall back or `/healthz` reports it as a `problem` is the owner's
  decision, kept as a blocked entry in `BACKLOG.md`.

### Changed (2026-11-13, the text contract comes from the ModelANT pin)
- **`crates/text/tests/contract.rs` compiles in `third_party/ModelANT/contracts/text-generation-v1.json`.** The hand
  copy `crates/text/tests/contracts/text-generation-v1.json`, which nothing compared with the original, is deleted;
  its bytes equalled the file at the recorded gitlink (`a6eaca1`). No script and no other test read the copy.
- **The photo is held to ModelANT's copy.** `the_photo_is_byte_for_byte_the_one_modelant_holds` in
  `crates/inference/tests/real_model.rs` compares `crates/inference/tests/fixtures/two_cats.jpg` with
  `third_party/ModelANT/contracts/fixtures/two_cats.jpg`. The photo stays here: ModelANT cites it as the original, and
  OmniAccelerANT reads that path.
- **No lane stages a new file.** The contract and both photos are compiled into the test binaries, as the inference
  contract already is, so `scripts/windows/Stage-CrossTests.ps1` and the riscv64 lane are unchanged.

### Changed (2026-11-12, `migraphx` loads AMD's plugin module)
- **`KATAGLYPHIS_ORT_DEVICE=migraphx` registers AMD's plugin module `libmigraphx-ep.so` by path (owner, 2026-11-12;
  hub CON231 step 2).** The hub removed the in-tree MIGraphX provider from `:latest-rocm` on 2026-11-08, so the by-name
  append had nothing to reach and the AMD path was dead (on the arm64 CPU build it answers `MIGraphX execution
  provider is not supported in this build`).
  `crates/inference/src/ort_plugin.rs` holds one row per plugin (the registration name, the variable that names its
  root, the module's file name) and takes the module from `$ORT_AMDGPU_EP_ROOT/lib` when that variable is not empty and
  the file is there, else from the directory of the loaded ONNX Runtime library, where a package carries it. It
  registers the module once per process as `MIGraphX`, never unregisters it, and appends exactly one of the devices
  listed under that name, with `device_id` as the only option.
- **The provider's name is `MIGraphX`, no longer `MIGraphXExecutionProvider`.** `ProviderUnavailable` and the log say
  `MIGraphX`. AMD's module takes the registration name as the name of its devices and of its provider (read in its
  source), so an ONNX Runtime profile should say it too, and `scripts/verify-ort-gpu-profile.py --device migraphx`
  expects it. The device name `migraphx` and the label `execution_provider()` returns are unchanged.
- **`migraphx_mem_limit` is no longer passed.** The plugin has no such option and fails the creation of its provider
  on an option it does not list.
- **A named `migraphx` that cannot load still fails; it does not become a CPU session.** No module, a module ONNX
  Runtime cannot register and a module that lists no device are each `ProviderUnavailable: MIGraphX`, with the paths
  tried or ONNX Runtime's reason; `auto` logs the reason and tries the next choice. The HIP copy check runs before
  the registration, which already asks HIP for its devices.
- **The AMD package carries the CPU ONNX Runtime, the plugin module and the plugin's texts.**
  `package-linux.sh --ort-variant amd` takes ONNX Runtime from the CPU prefix (the rocm image has no GPU build), keeps
  the ELF closure from patching the module, and stages the image's plugin licence tree and `provenance.txt` as
  `licenses/onnxruntime-ep-amdgpu/`; the hub has no helper for those texts, so
  `scripts/linux/lib/ort-runtime-bundle.sh` has one. `verify-gpu-packages.sh` compares the module and the texts with
  the image's in the tar, the deb and the AppImage and refuses an AMD tar or deb with a `libonnxruntime_providers_*`
  file. The package checks clear `ORT_AMDGPU_EP_ROOT`, so they load the package's own module.
- **`linux-x64-amd-gpu.yml` proves the CPU core against its wheel, requires the image's module, and runs the packaged
  launcher without a card:** `migraphx` must fail with `ProviderUnavailable: MIGraphX failed to register` naming the
  packaged module, and `auto` must run on the CPU.
- **`ort`'s `migraphx` feature is gone from `crates/inference`**; it only built the in-tree wrapper. `Cargo.lock` is
  unchanged.
- **Not proved.** No line of this ran with `libmigraphx-ep.so`: this machine is arm64 without an AMD card, and the
  rocm image is amd64. Proved here against the image's ONNX Runtime 1.31.1: the three failures above (Qualcomm's
  plugin module stands in for a module that registers and lists no device), the registration guard, and the append
  call with the CPU provider's device. The AMD package build, the workflow and every run on a card are open
  (`BACKLOG.md`). The hub pin moves from d66d390 to da9b23a, whose `verify_ort_profile.py` expects `MIGraphX` for
  the parity run. CUDA keeps its present loading (`BACKLOG.md`).
- **A registration another library of the process made is used.** AccelerANTgine and this crate can share one
  loaded ONNX Runtime in one app, and ONNX Runtime refuses a second registration of a name. `migraphx` now takes the
  devices that are already listed under `MIGraphX` instead of failing with `already registered` (found by
  AccelerANTgine's review of the same move).
- **The AMD package's ONNX Runtime is proven as the stripped twin of the wheel's library.** The first run of the
  candidate lane on `:latest-rocm` (run 43303579930) stopped in its first step, `expected one wheel matching every
  native library; found 0`: the step and `verify-gpu-packages.sh` asked for the wheel's exact bytes, which holds for
  the NVIDIA prefix only. The image strips the CPU core, the one an AMD package carries. Both ask for exact bytes on
  NVIDIA alone now; the package check's test and one recipe hold it.

### Changed (2026-11-13, the hub's hook pair and the census option)
- **A push runs what the lint lane runs.** The hub pin moves to the commit that holds the consumer hook pair and
  the census option. `scripts/linux/pre-push-checks.sh` is the lint lane's script suites in one file:
  `lint-gates.yml` calls it, and the hub's pre-push hook runs it after the lint gates, so a suite a pin move turns
  red stops the push (as it did not on 2026-11-12). The wrapper loses its own stale-recipe loop: the hub's gates
  check staleness now. `AGENTS.md` § 5 names the one config line.
- **The AMD package passes the hub's census the supported way.** `package-linux.sh` tells the census the
  launcher's library path (`--library-path lib/glibc:lib`) for the AMD variant: the module must stay the image's
  bytes and has no run path of its own, which stopped the second candidate build on `:latest-rocm` (run
  43314831939). The wiring test and one recipe hold the call. The next run (43345664993) passed the census, showed
  the packaged module refusing a request by name without a card (`HIP failure 100`) while `auto` took the CPU, and
  stopped at the hub's AppImage verifier, which still asks an AMD AppImage for exact wheel bytes (`BACKLOG.md`).

### Added (2026-11-12, ModelANT's decode cases are replayed)
- **The detector replays the decode cases of ModelANT's `inference-v1.json`.** The contract held four cases, all for
  preprocessing; since ModelANT a6eaca1 it also holds the five rules for end-to-end rows (a finite score at least
  the threshold, a class inside the range, finite corners in order, no overlap suppression, boxes cut to the frame)
  as raw rows with their expected detections. `postprocess.rs` runs every case through `parse_yolo_like_detections`
  and compares the list in row order; a case ModelANT appends is replayed without an edit here. The `ModelANT`
  gitlink moves from 9e8ffde to that commit.

### Changed (2026-11-12, rows no detector of the family keeps)
- **A row with no such class or with its corners swapped is no detection (owner, 2026-11-12).** AccelerANTgine
  dropped such rows; this decoder and OrchestrANT's kept them, so a class past the 80 names reached the caller with no
  label, swapped corners became a box of negative width, and the bare cast made a NaN class a person. The class is
  checked as the float it is and the corners must be in order; a row whose corners are equal, a point, stays.

### Fixed (2026-11-12, thinking models on the text path)
- **A thinking model's reasoning is counted and kept out of the answer (audit genai-native-4).** The endpoint
  parser read only `delta.content`, so the reasoning of llama-server and vLLM (`reasoning_content`) and of Ollama
  (`reasoning`) vanished without a trace, and a model in process would have given its `<think>` notes as the answer.
  `parse_stream_line` yields them as the new `StreamEvent::Thinking`; `<think>...</think>` inside the text is cut out
  for both backends, also a block that never closes, and a tag split over two pieces is held back the way a stop
  string is. `GenerationResult::thinking_chars` counts what was thinking.
- **A `</think>` without its `<think>` ends thinking, and the answer starts with its first word (owner,
  2026-11-12).** Qwen3's template opens the block in the prompt on some servers; everything before the lone tag is
  thinking, as OrchestrANT's `answers.py` reads it, so `result.text` is the text after it (`on_text` has shown the
  earlier text by then). The white space a model writes directly after `</think>` is dropped.
- **`/ask` and `POST /summary` say when the budget went into thinking.** The 502 for a reply without words names the
  thinking count and the two ways out, a larger `llm_max_new_tokens` or thinking switched off at the endpoint; a
  model that ended by itself gets `it only thought` without the budget advice. A successful `/ask` carries
  `thinking_chars`.
- **Not in this change.** No option switches thinking off, a plain `llm_base_url` still cannot send the switch, the
  bridge's `TextEvent` and the CLI's figures do not carry the count. Nothing was run against a real thinking
  model: the tests replay stream lines written in each server's shape.

### Changed (2026-11-12, ObservANT offers H.264 first on Windows)
- **On Windows the camera service lists H.264 before VP8 in its offer (owner, 2026-11-12).** Since the Windows chain
  ships the VP8 plugin, viewers took VP8, the sender's default first codec, and got no picture: OmniAccelerANT's
  installer test shows the VP8 packets reaching `vp8dec`, which never outputs a frame and logs nothing. H.264 is the
  codec that test proved before. The other codecs keep their order and stay on offer, and other systems keep the
  sender's own order.

### Changed (2026-11-12, hub pin)
- **The hub moves from 62bf45f to d66d390 (159 commits).** CI already builds in the image and with the actions of the hub's
  `develop`; the pin only decided which copy of the hub's scripts and gates this checkout runs, and it had fallen behind
  the image (owner, 2026-11-12: move all pins). No shared file this repo takes from the hub changed, and the
  consumer-pin, shared-config and ratchet gates pass at the new pin.

### Changed (2026-11-12, the local gates see stale mutation recipes)
- **`scripts/linux/run-lint-gates.sh` checks the mutation recipes first.** A refactor that moves a line a recipe names makes
  the recipe stale, and only CI's mutation gate said so, after the push. The hub's `verify_mutations.py --stale-check`
  takes a tenth of a second and runs before the gates now. `core.<pid>` and `vgcore.*` files are ignored, so a test that
  aborts a child cannot be committed with its dump again.

### Changed (2026-11-12, JSON schemas on Windows)
- **The schema test expects an answer on Windows too.** The Windows chain builds GenAI with llguidance now (hub LAI-H2),
  so the test that asserted `JsonSchemaUnsupported` there failed on the first Windows lane run with the new image: the
  generator answered `{"a":"#$%"}`. One test holds the answer to the schema on both lanes; the mapping of GenAI's
  "guidance is unavailable" to `JsonSchemaUnsupported` keeps its unit test.

### Fixed (2026-11-12, an endpoint's error as plain text)
- **A streamed `{"error": "..."}` is the generation's error.** Only OpenAI's nested `error.message` was read; Ollama
  sends the text itself, which was skipped, so the run ended with "the stream ended without a finish reason" and the
  server's own words were lost.

### Fixed (2026-11-12, a stop that does not wait)
- **`stop_webcam_inference()` returns at once.** It is a sync call on Dart's UI thread and joined the worker, so the app
  froze for the running inference and the camera driver's close, and for a whole model load when Stop was pressed while
  a start was under way. It asks the session to end; a thread of its own waits for it, and the next start waits for that
  thread, since the camera is free only then. A stop during a start ends the new session as soon as it exists.
- **`text_cancel()` while the local model loads ends the turn.** The backend clears the token as it starts, so the
  cancel was lost and the whole answer generated; the turn ends with `cancelled` and no token.
- **`kataglyphis_cli chat` stops generating when nobody reads it.** After the first failed write (`chat | head`) it
  decoded the rest of the answer before it reported the broken pipe.
- **The wgpu GUI takes its boxes away when inference is switched off.** The boxes of the last inferred frame stayed over
  the live picture, and a frame still in flight brought them back.

### Fixed (2026-11-12, questions the model did not answer)
- **A model that answers nothing is a 502 that says so.** A model that spent its token budget thinking returned no text,
  and `/ask` and `POST /summary` passed that on as a 200 with an empty answer.
- **A client that left while the model loaded is not answered.** The backend clears the cancel token as it starts, so the
  cancel was lost and a whole answer was decoded for nobody while every other question got 503.
- **A request body that never comes is refused after 10 s** with 408 on `/ask`, `/summary` and `/settings`. The limit on
  the request head ends with the head, so such a client held one of the 128 connection slots for as long as it liked.
- **An endpoint's error body is kept when it is cut inside a character or is not UTF-8.** It was read as a string, which
  kept nothing of it, so the reply named a status and no reason.
- **A cancel ends an endpoint's generation at once.** It was seen only when the server's next line arrived, so while a
  slow server worked on its first token a client that had left kept `/ask` busy, and `text_cancel()` did nothing. The
  stream is read on a thread of its own and the generation polls its token every 20 ms.
- **The test that crashes a child on purpose leaves no core file.** Where dumps are on it wrote 19 MB into
  `crates/inference/`, which the large-file ratchet then refused.

### Changed (2026-11-11, webcam preview, capture errors, detector copies)
- **The webcam preview keeps the camera's rate.** The engine pushed a frame to the Flutter texture
  only when it took one for the model, so the preview ran at the inference rate (about 6 frames a
  second on a Pi 5). `CaptureSession::start_observed` now calls an observer for every captured
  frame, and the texture push is that observer; the model still takes the newest frame when it is
  free.
- **A webcam session that ends says why.** The capture pipeline's bus was never read: an unplugged
  camera or refused caps ended the frames in silence. A bus handler now closes the frame slot with
  the pipeline's error (`FrameSlot::error`), the engine reports it once through its event callback
  (`Result<EngineEvent, String>`), and `start_webcam_inference` sends that, a failed start and a
  model that fails 30 runs in a row to Dart as stream errors. A finished session no longer blocks
  the next start with "already running".
- **The camera index picks the camera on Linux.** `CameraSource::Device(n)` was ignored wherever
  the source is not Media Foundation or kernel streaming; it now builds the n-th listed device's
  own source element.
- **Capture caps ask for square pixels and prefer the asked frame rate.** Without the pixel aspect
  ratio a 4:3 camera asked for 1280x720 arrived stretched; the frame rate in `CaptureConfig` was
  never used. A camera without that rate still starts, at its own.
- **The detector copies less per frame.** ONNX Runtime reads the preprocess buffer through a
  `TensorRef` instead of an owned copy (4.9 MB at 640x640), and preprocessing divides each column
  offset out once per frame and normalises through a 256-entry table. The floats are unchanged, bit
  for bit. On a Pi 5, 640x480 to 640x640: 2.5 ms to 1.8 ms, plus 0.9 ms for the copy.
- A frame nobody took lends its buffer to the next one, so a consumer slower than the camera no
  longer costs an allocation per frame.

### Fixed (2026-11-11, padded widths, hung probes, NaN boxes)
- **ObservANT refuses a width GStreamer pads.** I420 rows are padded to four bytes, luma and
  half-width chroma alike, and `frame.rs` reads them tightly packed: at 854x480 a frame is
  616320 bytes, not the 614880 the service sliced, so picture, model input and snapshot sheared.
  `width` must now be a multiple of 8.
- **A camera probe that hangs is killed.** `run_with_timeout` gave up on `rpicam-hello` after its
  timeout but left the process and its reader thread, one more with every retry.
- A detection with a NaN or infinite corner is dropped; it passed every clamp and reached the
  overlay as a box that cannot be drawn.
- A capture pipeline that fails to start is set to Null, and its error names the element and the
  bus message, not just the failed state change.

### Changed (2026-11-04)
- The GPU lanes no longer install `libgtk-4-dev`: `cargo build -p kataglyphis_cli` links without it on the published
  `:latest-rocm` (`05518138`) and `:latest-nvidia` (`70bc45db`, amd64). The lanes themselves have not run without it yet.

### Fixed (2026-11-04, debug GUI panic)
- **Every debug `kataglyphis_cli gui` and renderer `viewer` died on their first frame.** Both applied egui's texture
  deltas by reference and then dropped them, and epaint's debug-only drop check panics on a delta left in place
  (`Dropped TexturesDelta with 1 unapplied deltas`). Release builds drew correctly. Both now drain the deltas, and the GUI
  frees textures on a failed frame too. `gui_finishes_its_first_frame` runs the real window path under Xvfb, and the
  renderer has a headless test ([testing.md](docs/testing.md#the-whole-suite)).
- **The GUI aborted when it drew before the first camera sample, in release builds too.** It issued the camera quad's
  draw with no bind group, and wgpu's validation error ended the process. Whether it hit depended on which came first,
  the first redraw or the first sample. The GUI now skips that draw until a frame exists.

### Changed (2026-11-04, a too-small runner)
- **A job the hub's `prepare-linux-ci-host` refused for runner disk re-runs alone** (`retry-disk-refusal.yml`, hub CON216). Any other
  failure stays failed. `On request`, `release.yml` and GPU candidate lanes are not named, so they never re-run.

### Added (2026-11-04, LAI-O4)
- **ObservANT answers questions about its visits.** `POST /ask` gives a language model the camera's figures of the last
  seven days and returns its answer with those facts. `GET /summary` serves one local day's computed figures; `POST
  /summary` adds the model's words, and a day without visits asks no model. The model is a GenAI directory or an endpoint
  (`llm_model_dir`, `llm_base_url`, `llm_backend`), loaded at the first question. Unconfigured, both POSTs answer 503.
  Both are refused from any page but the camera's own, and `/healthz`'s `ask` says whether a model is configured
  ([observant.md](docs/observant.md#questions-about-the-visits)).

### Added (2026-11-04, LAI-O5)
- **GenAI embeds, through `crates/text`.** `GenaiGenerator::embed` reads a decoder's `hidden_states` output, takes the
  mean over the text's tokens and scales it to unit length. `kataglyphis_cli embed --model-dir DIR` and the bridge's
  `text_embed` with a `model_dir` use it. A model exported without that output fails with
  `TextError::EmbeddingsUnsupported`, naming `include_hidden_states=true`. Proven on the hub's tiny model; no released
  model has the output yet ([text.md](docs/text.md#embedding)).

### Fixed (2026-11-03, a card without a CUDA kernel)
- **A card the NVIDIA packages have no kernel for gets a message, or the CPU.** `person_detection/cuda_probe.rs` runs a
  one-`Relu` model on CUDA before the real session. On `cudaErrorNoKernelImageForDevice`, `cuda` fails with
  `ProviderUnavailable` naming the card and its compute capability, and `auto` moves on. It used to create the session,
  fail on the first node and, on `auto`, stop with no CPU run. Every other probe failure stays for the real session to
  report. Seen on an RTX 2080 (compute capability 7.5) with the images' `86;87;89;120`.

### Added (2026-11-03, fresh registry)
- **A unit test keeps webrtcsink out of OxidANT's scanner-less packages**, whose in-process scan of a fresh registry could
  leave it without codecs. OmniAccelerANT's ObservANT package carries both and proves the worst order.

### Changed (2026-11-03, allow debt)

- **`test-detector-parity.py`'s preflight test delegates to two helpers** and leaves `function-size.allow`.

### Fixed (2026-11-03, MIGraphX hang)
- **A MIGraphX load no longer waits without end for an AMD GPU that does not answer.** Under WSL on an RX 9070 XT the first
  copy to the GPU never returns (hub CON202). The load now tries one copy first and fails with `ProviderUnavailable`
  after 30 seconds; `auto` goes on to the CPU. There is still no CPU fallback for `migraphx`.

### Changed (2026-11-03, unsafe blocks)
- **`crates/text/src/genai.rs` has three `unsafe` blocks fewer.** The optional guidance symbol shares `bind!`'s lookup, and each
  read-then-release of a GenAI string is one block, so the repo is back at its 34 blocks.

### Changed (2026-11-03, detector model)
- **The detector model is `deim_dfine_n_coco-v2`.** v1 finds nothing on DirectML, where MatMul of a matrix by a
  1-D vector computes wrongly (hub CON220).

### Fixed (2026-11-02, riscv64 text contract)
- **The `linux-riscv64` lane runs the text contract again.** `riscv64-test` fetches `llm.lock` and runs
  `crates/text/tests/contract.rs` apart, on scalar MLAS with GenAI and the model required, because ORT
  1.31.0's RVV `MatMulNBits` reads null scales on the 4-bit model (`docs/ci.md` § The riscv64 lane,
  `BACKLOG.md`). Every other test stays on RVV. `test-ci-container-steps.sh` holds the wiring, with five
  mutation recipes.

### Changed (2026-11-02, hub ORT package checks)
- **`verify-gpu-packages.sh` calls the hub's `ort-package-proof.sh`** instead of carrying its ORT library and
  notice checks, with `--reject-invalid --reject-links` keeping its stricter rule. Exit statuses are unchanged.

### Added (2026-11-02, perf-host)
- **`quality-report.sh --perf-host` latencies** in `quality-report.toml`, with
  `scripts/linux/perf-host.sh`, the CLI's `detect-latency` and a tracked `perf/baseline-<cpu>.json`.

### Changed (2026-11-02, AGENTS.md back to what to do now)
- **The lint gates hold it there.** `run-lint-gates.sh` and `lint-gates.yml` run the hub's
  `verify_agents_drift.py`.
- **`AGENTS.md` shrank from 1,025 to about 440 lines.** The lane detail moved to the new
  `docs/ci.md`, the cat cam to `docs/observant.md`, the Windows container to `docs/windows.md`, the
  bin rename and package closure to `docs/packaging.md`, the WSL recipe to `docs/getting-started.md`,
  coverage to `docs/testing.md`, the renderer's documents and large files to `docs/crates.md`.
  Section 5 names every workflow, and `docs/text.md` and `docs/ci.md` are in `docs.yml`'s guides.

### Changed (2026-11-02, one owner per fact)
- **The COCO class names come from the hub.** `crates/core/src/coco-classes.txt` is the synced copy
  of `shared/config/coco-classes.txt`, held byte-identical by the lint gates' shared-config check;
  `coco.rs` parses it at compile time, so a short, long or CRLF copy fails the build.
- **`models.lock` owns the model's file name.** `MODEL_FILE` compiles from its one `.onnx` row;
  Linux packaging reads it through `scripts/linux/lib/models-lock.sh`, Windows packaging and the
  GPU candidate workflow through `scripts/windows/Get-ModelLockFile.ps1`, and the parity check
  through the hub's lock parser. `test-models-lock.sh` runs the GPU profile against a fixture lock
  naming a different model and fails a second tracked owner of the name.
- **`embeds_marker` lives in `kataglyphis_core::provenance`**; ORT and GenAI re-export it.
- **`kataglyphis_media::frame_sink` makes every frame sink**, in the capture session, ObservANT
  and the GUI. The GUI's sink no longer sets `emit-signals`, which only the signal API reads.

### Changed (2026-11-02, shared script helpers)

- The Linux GPU check scripts share `scripts/linux/lib/gpu-check-common.sh`; the argument parsers of `clippy-windows.sh`, `check-ort-chain-only.sh`, `package-linux.sh` and `run-producer-pi.sh` share `scripts/linux/lib/cli-args.sh`. It stays local because the hub's `parse_cli_value_options` accepts an empty value, which these scripts refuse.
- The Linux suites share `tests/lib-suite.sh` and the GPU fixtures `tests/lib-fake-gpu.sh`; a mirror test copies those companions beside the script it copies.
- The renderer pages take their origin and path note from the crate README. Duplicated blocks fall from 47 to 16 without any allow row.
- `frb-codegen.sh` keeps its private parser: OmniAccelerANT's tests copy that file alone, so a sourced helper would break them.

### Fixed (2026-11-01, webrtcsink on a fresh registry)
- **A supplied plugin scanner keeps the registry scan out of process.** Since c7d3593
  `ensure_gst_initialized` added `GST_REGISTRY_FORK=no` even when the caller set
  `GST_PLUGIN_SCANNER`, as OmniAccelerANT's Linux launcher and `install::adopt` on Windows do.
  The in-process scan then registered webrtcsink before `vpx` and the RTP payloaders whenever the
  filesystem listed it first, and ObservANT's first start on a fresh registry failed with
  `No codec available for encoding stream video_0` (OmniAccelerANT runs 41275429526, 41278759760).
  A scanner in `GST_PLUGIN_SCANNER` or `GST_PLUGIN_SCANNER_1_0` now leaves `GST_REGISTRY_FORK`
  unset; `a_caller_scanner_keeps_the_scan_out_of_process` holds it.

### Added (2026-11-01, language AI)
- **`seed`, `json_schema` and `stop` in `kataglyphis_text`.** `GenerationOptions` carries them to GenAI
  (`random_seed`, `OgaGeneratorParamsSetGuidance("json_schema", ...)`, stop strings in the decode loop with
  `finish_reason` `Stop`) and to endpoints (`seed`, `response_format`, `stop`); the CLI takes `--seed`,
  `--json-schema` and `--stop`, and the bridge's `TextOptions` the same three fields. A GenAI without
  llguidance, the Windows chain's, refuses a schema with the new `TextError::JsonSchemaUnsupported`.
- **`resources/models/llm.lock`** with OrchestrANT's SmolLM2-135M-Instruct row, fetched by
  `scripts/linux/fetch-models.sh --llm` in the test and coverage steps and by `Invoke-DebugTests.ps1` into
  `target\llm-models`, and **`crates/text/tests/contract.rs`**, which replays ModelANT's text-generation-v1
  capital-of-france case to its exact ids and `Paris`.
- **GenAI tests for the options** on the hub tiny model, whose tokenizer llguidance accepts (`BACKLOG.md`
  § Recorded probes), and **five mutation recipes** on the hosted lane: the seed and the guidance in
  `genai::configure`, greedy decoding, and the endpoint's `seed` and `response_format`.

### Changed (2026-11-01, tests that can fail)
- **Per-crate coverage floors sit within 3 points of their figures.** Raised from runs 41256294473
  and 41275077677: observant 83, inference 85, text 94, cli 87, core 80, gui 29; the others were
  already close.
  `check-crate-coverage.py --max-slack 3` warns about a larger slack without failing, and a crate
  without a floor now fails. Ten new recipes in `ort-license-mutations.json` prove both changes.
- **The lane uploads the reports quality-report reads.** The `-all` artifact listed
  `tarpaulin-report.xml`, which tarpaulin never writes; it now carries `cobertura.xml`. A new
  `lane-reports-<suffix>` artifact holds `cobertura.xml` and `logs/code-quality/rustdoc.txt` from
  the new `rustdoc-log` step, so coverage and rustdoc warnings are collected at the same SHA. The step
  turns cargo's colours off: the lane's `CARGO_TERM_COLOR=always` hid every warning from the count.

### Added (2026-11-01, cv)
- **Any-class detection over the bridge.** `detect_rgba(rgba, width, height, classes)` runs the
  default model and keeps the given class ids (empty keeps all), `detector_labels()` returns the class
  names by id, and `WebcamStreamConfig.classes` filters the live stream. `detect_persons_rgba` and
  `start_webcam_inference` stay as wrappers with their tests unchanged. `DetectionEvent` names its
  `backend` and `execution_provider`. `src/frb_generated.rs` is regenerated; OmniAccelerANT must
  regenerate its Dart side with this pin.
- **XNNPACK and DNNL through `KATAGLYPHIS_ORT_DEVICE=xnnpack|dnnl`.** A named provider that is
  missing or fails to register returns `ProviderUnavailable` (`kataglyphis_inference::provider`),
  never a CPU session; DNNL is `ProviderUnavailable` off x86_64. `PersonDetector::with_ort_device` and
  `execution_provider` are new; `onnx-detect --tract` writes tract's results.
- **The test step's backend parity check.** `scripts/linux/check-backend-parity.sh` compares ORT on CPU
  against tract, XNNPACK and DNNL on ModelANT's `two_cats.jpg` with the hub's
  `compare_detector_parity.py` and checks each ORT profile with `verify_ort_profile.py`. Five
  `consumer.oxidant-backend-parity-*` mutation recipes. Hand-run mutant: a channel swap in tract's
  input fails it (`Detector parity failed: CPU and GPU detections do not match within tolerance`).

### Changed (2026-11-01, cv)
- **The COCO class names moved from `kataglyphis_observant::coco` to `kataglyphis_core::coco`**, so
  the bridge reaches them on every target; observant re-exports the module.
- **The `:latest` amd64 image's DNNL provider cannot load**: `libonnxruntime_providers_dnnl.so` needs
  `libdnnl.so.3`, which the image does not ship (hub BACKLOG CON191). `dnnl` is `ProviderUnavailable`
  there until a chain ships oneDNN; `cpu_accelerators.rs` then requires DNNL to run.

### Fixed (2026-11-01)
- **The riscv64 media test keeps QEMU's loader and CPU settings for its isolated child.**
  The existing plugin-path isolation and explicit library-path handling are preserved.

### Changed (2026-11-01, bench-history)
- **Benchmarks run only the `[[bench]]` targets, after the release build.** `ci-container-steps.sh bench`
  calls `cargo bench --workspace --locked --bench '*'`: `--benches` had also run all 16 library and binary
  unit-test harnesses under the bench profile, which compiled 532 crates in 23 min 24 s (job 124574433901).
  It runs in its own *Benchmarks* job with its own sccache key (`<arch>-bench`): the bench profile builds
  every dependency with `panic=unwind`, unlike the release build's `abort`, so it shares nothing with the
  release build, and inside the build job's 1.5 GB cache its 213 crates were evicted before each run
  (8 min 07 s and 10 min 07 s in runs 41260356146 and 41268852734).
  In that job a cold cache took 11 min 08 s (job 124777515954) and a warm one 4 min 33 s (job 124793215868).
- **The hub's `bench-history` action grades the means** (keys `criterion-x64`, `criterion-arm64`) against
  the median of the default branch's last 20 runs, read from 90-day artifacts instead of a 7-day cache. The
  gated benches are the five from 100 µs, as before; `draw_box` only warns.
- **Removed `scripts/linux/bench-report.py` and `scripts/linux/tests/test-bench-report.sh`**: the hub's
  `bench-history.py` prints the identical table on that suite's fixtures, and its own suite covers the cases.

### Changed (2026-11-01)
- **PowerShell complexity is strict.** `powershell-quality.yml` passes `strict: true` on push and PR
  after the three findings reached 0: `Build-Windows.ps1` runs each build step from a named function,
  and `New-GpuCandidate.ps1` and `Stage-CrossTests.ps1` check their inputs in helper functions. The
  build steps, their order and their checks are unchanged.
- **Python static analysis is strict.** `python-static.yml` passes `strict: true` to the hub's
  reusable workflow on every push, PR and dispatch, after the Ruff findings (12) and ty diagnostics
  (16) reached 0: shebang scripts got their executable mode, regex and import-spec results are
  narrowed before use, the detector parity runner takes explicit `cwd`/`env` parameters, and the
  burn lock checker returns an exact three-part version and raises `TypeError` for a non-string field.

### Added (2026-10-31)
- **`scripts/linux/quality-report.sh`** runs the hub's `quality-report.sh` on this checkout; the
  tracked `quality-report.toml` declares the docs build list, lane outputs and repo metrics it reads.
  The code-quality-report workflow sets `quality-report: true`, so every push and PR is graded against
  the newest successful develop record and uploads `code-quality-measurements`.
- **Security audit lane and enforced `sha-pin`.** `security-audit.yml` calls the hub's lockfile audit on push, PR, Mondays and dispatch; the lint gates arm the hub's `sha-pin` workflow convention.

### Added (2026-10-31)
- The `fmt-clippy` step regenerates `src/frb_generated.rs` with the hub-pinned generator, after full
  cross-target `cargo metadata --locked`, refuses a Dart loader stem other than `oxidant`, and fails
  when the committed file differs. `scripts/linux/frb-codegen.sh` is the one bridge input and flag
  set; OmniAccelerANT's generator calls it. cargo-expand is pinned at 1.0.127 by checksum. See
  [docs/testing.md](docs/testing.md#the-bridge-bindings).

### Security (2026-10-31)
- **cargo-deny checks every build target.** `deny.toml` adds `x86_64-pc-windows-msvc`,
  `aarch64-pc-windows-msvc`, `aarch64-linux-android` and `wasm32-unknown-unknown` to the three Linux
  targets; `cargo deny check advisories licenses bans sources` (0.20.2) passes on all seven with no new
  allowance.
- **The endpoint backend redacts its key and bounds stream lines.** `Endpoint`'s `Debug` prints
  `api_key` as `<redacted>`, and its server-sent stream reader refuses a line over 1 MiB with
  `TextError::StreamLineTooLong` instead of buffering it. See [docs/text.md](docs/text.md).

### Added
- Allow scoped reusable GPU workflow calls and independent Windows GPU vendor selection.
- Allow NVIDIA Linux candidate runs to select x64, arm64 or both architectures.
- Prepare an opt-in Linux AMD x64 and NVIDIA x64/arm64 checked-artifact stage with current-attempt receipts; promotion remains blocked until detector output parity is verified on hardware.
- Add a real-image ONNX detector diagnostic that can repeat inference in one session.
- Prepare CPU/GPU detection comparison for checking each finished Linux GPU package.
- Scope Windows GPU candidate uploads and hardware profiles to the current workflow attempt without overwriting prior artifacts.
- Scope Linux GPU candidate uploads and their clean-host and GPU checks to the current workflow attempt without overwriting prior artifacts.
- Reject Linux GPU DEBs with incorrect embedded package identity, target architecture or GPU vendor version.
- Allow the NVIDIA Linux and Windows GPU candidate workflows to be called by other workflows while keeping hardware profiling optional and outputs unverified.
- **Language models (LAI-O1 to O3).** `crates/text` generates text on the chain's ONNX Runtime GenAI,
  loaded at run time from the chain install and refused unless it embeds the chain's build tree, or on
  an OpenAI-compatible endpoint by URL or `backends.json` name, with streaming, cancel and the speed
  figures. The CLI gains `chat` and `embed`; `src/api/text.rs` streams the same to Dart. The suites
  decode the hub's tiny GenAI model, which ANTfrastructure ad6177f6 carries, and CI requires it
  through `KATAGLYPHIS_REQUIRE_GENAI=1`. See [docs/text.md](docs/text.md).
- The GenAI backend's time to the first token includes the prefill: its clock starts before the prompt is
  encoded, not after GenAI took it in.
- The Cargo license policy reviews ring 0.17.14 (`Apache-2.0 AND ISC`), which the CLI now ships through
  the endpoint client's rustls; its five original texts, the once_cell polyfill's included, are pinned by SHA-256.

### Fixed (2026-11-25, found by the layout table: BeschleunigerBallett plan I7)
- Register MIGraphX through ORT's generic provider options, avoiding the legacy struct's malformed empty model-cache path.
- **riscv64 tests no longer try the amd64 GStreamer plugins.** ANTfrastructure is pinned at 0aef805d,
  whose `riscv64_cross_env` drops the host-triplet entries from `GST_PLUGIN_PATH`,
  `GI_TYPELIB_PATH` and `LD_LIBRARY_PATH`; each test process had warned about 300 times.
- **Patched source copies stay in the lock graph.** Lock maintenance moved tract to 0.23.9, past the
  clang-cl copy in `third_party/tract-linalg-0.23.8`, and cargo only warned. `tract-onnx` is pinned
  to `=0.23.8` as Burn is, and `scripts/linux/check-cargo-patches-used.py` fails when any
  `[patch.crates-io]` copy is missing from `Cargo.lock`; the `--apply` wrapper runs it, and
  `test-cargo-patches-used.sh` proves it red.
- `Cargo.lock` refreshed within the current versions (tokio 1.54.1, ureq 3.5.0, cc 1.10.0, ICU 2.4).
  ort rc.15 and egui 0.37 stay deferred: ort changed its session and environment API, and
  egui-winit 0.37.0 still lacks the wasm32 fix the vendored 0.36.2 copy carries.
- The Cargo license policy follows clipboard-win to 5.4.3; its release commit's LICENSE is byte-identical
  to the reviewed copy. The policy suite's mutations find crates by name, not version, and assert their
  own step succeeds, so a lock refresh can no longer turn one into a vacuous pass.
- Cover `kataglyphis_cxx_bridge`'s crate graph in the reviewed Cargo license policy so BeschleunigerBallett can ship its texts, and stop the Windows license suite leaking the verifier's expected failure status into the Pester runner.
- Ship the original license texts of every crate the CLI links, per packaged target, in all Linux and Windows formats, using ANTfrastructure's Cargo license stager and a reviewed policy for crates whose archives lack them; Windows payloads that ship the chain ONNX Runtime also carry the matching wheel's license and notices.
- Generate the MSI's installed RTF from the complete project license, retaining the existing installer flow.
- Require the project logo for MSIX creation and reject missing or invisible images.
- Match bundled Linux ONNX Runtime libraries to one wheel and verify its original license and notices in every package.
- Stage the project license in Linux bundles and Windows portable, MSI and MSIX payloads using ANTfrastructure's shared helpers.
- Use the project logo for the Windows MSI shortcut and Add/Remove Programs entry.
- Embed the project icon in the Windows CLI using ANTfrastructure's shared Rust build helper.
- Remove the unused optional Burn Torch/ZIP/Zstd dependency chain from `Cargo.lock` through a
  documented `burn-dispatch` 0.22.1 patch; the strict cargo audit now needs four fewer exceptions.
  A CI lock-graph mutation test and Renovate's reviewed Burn pin prevent the chain returning.
- Fix rustdoc's README and ObservANT guide links to the shared producer helper; they now lead to
  its source on GitHub instead of a missing path in the published site.
- Share ANTfrastructure's Windows config selection and source-copy loop fixture with
  Ballett while preserving this repo's path validation and shader mutation assertions.
- Stage the owned `forward.slang` source with Windows arm64 test artifacts so both native
  renderer shader-constant tests can read it through their embedded workspace path.
- The shared riscv64 cross environment isolates GStreamer pkg-config from the amd64 image's
  metadata, and its smoke rejects x86_64 link paths before the workspace tests run.
- The README's shader guide uses a GitHub permalink, so its link also resolves
  when the README is included as the crate's rustdoc front page.
- Shared shader comments now point to OxidANT's color-space guide; the migrated
  sources no longer refer to a documentation path found only in BeschleunigerBallett.

### Changed
- Profile the Linux GPU tarball, DEB payload and AppImage separately on the
  hardware runner, so each finished package must execute model operators on
  its requested provider before the optional GPU check passes.
- Pass Windows container root exclusions to ANTfrastructure's shared selector;
  keep the existing Rust output policy and deep tar exclusions.
- Share ObservANT's container binary probe and Cargo build transport with
  OmniAccelerANT; keep this Pi runner's explicit `--build` policy and image entrypoint.
- Share the arm64 stage-directory Pester assertions with OrchestrANT through an
  ANTfrastructure fixture; keep the Cargo-specific reset command and callback here.
- Request direct submodules in both Windows build lanes, avoiding the
  ANTfrastructure/DocumANTation recursion during checkout.
- Reuse ANTfrastructure's empty-stage directory helper for Windows cross-test
  staging; test stale cleanup and failed allocation.
- Pin ANTfrastructure's shared Bash/PowerShell reuse scanner so CI reports
  consumer-to-hub overlap candidates.
- Pin ANTfrastructure to the Renovate driver that updates both direct submodules to their
  remote default branches and initializes missing checkouts on apply, including WSL over
  Windows Git checkouts.
- Verify the Renovate wrapper and shared config in CI without applying updates.
- Reuse the hub's PowerShell quality workflow for automatic complexity reports and a manual
  strict limit check; keep existing strict analyzer coverage while refactoring two findings.
- **Shared contracts and standalone shaders** (2026-10-22): preprocessing runs the
  ModelANT RGB/RGBA, stride, offset and letterbox references; each concurrent request
  retains its model even if another path replaces the bounded cache. Texture ABI types,
  result codes and header are generated from one contract, and loaded plugins must
  report the expected version before Rust resolves their frame callback.
- **GTK4 builds on Linux** (2026-10-22): `gui-gtk` uses the image's GTK4 >= 4.10,
  keeps its bus watch through the session and stops video on shutdown. Linux tests
  require its lifecycle check under Xvfb; packages include GTK's closure and video sink.
- **The README header shows OxidANT's own logo, `images/logo.svg`** (2026-10-21, owner): a rusted
  ant inside a gear, from the family set DocumANTation's `scripts/make_repo_logos.py` draws.
  `images/logo.png`, the package icon and the rustdoc logo, is rendered from it at 256 px.
- **The docs site carries the guides** (2026-10-21, ANTfrastructure's rustdoc builder takes `guides`
  since that day). `docs.yml` passes all eight `docs/` pages; each is rendered in rustdoc's layout
  beside `oxidant/index.html` and listed atop every page's sidebar, and a link into the repository
  leads to GitHub. Proof in `:latest`: 8 guides, 478 of 594 pages navigated, the sidebar check green
  on the crate page and every guide at 1400, 700 and 400 px, the link gate 595 documents with its 24
  frozen findings.
- **The cxx bridge is its own crate, `crates/cxx_bridge`** (`kataglyphis_cxx_bridge`, 2026-10-21).
  BeschleunigerBallett's engine calls one function, `rusty_cxxbridge_integer`, and took it from the
  root staticlib, which since 3.0.0 links GStreamer and the ORT loader on Linux and Windows. The new
  crate depends on `cxx` alone (native-static-libs on Linux: `-lstdc++ -lgcc_s -lutil -lrt -lpthread
  -lm -ldl -lc`), and BeschleunigerBallett imports it with `CRATES kataglyphis_cxx_bridge`. The root
  package loses `src/native_only.rs`, `cxx` and `cxx-build`; its `build.rs` only sets `cfg(desktop)`.
  **Breaking for a `corrosion_add_cxxbridge` over `oxidant`'s `native_only.rs`**: BeschleunigerBallett
  was the only one and moves with its gitlink.
- **3.0.0: no Cargo features any more; every target builds what it can run** (2026-10-20, owner:
  "They are no longer just an opt-in feature. They will stay there forever"). Every `[features]`
  table is gone, each dependency is unconditional or `[target.'cfg(...)'.dependencies]`, and the code
  gates on `cfg(target_os)` and the root's `cfg(desktop)`. **Breaking for anyone passing
  `--features`**: cargo now refuses the names, OmniAccelerANT's `KATAGLYPHIS_RUST_FEATURES` included.
  - Linux (x64, arm64, riscv64) and Windows (x64, arm64) build the whole workspace: tract and the chain
    ORT with CUDA registered (DirectML on Windows), GStreamer capture, the webcam engine, the ESP32
    bridge, the wgpu GUI and the burn demos. `aarch64-linux-android` builds `oxidant` with the
    detector on tract. `wasm32-unknown-unknown` builds it without the detector: tract built there and
    took the release wasm from 0.66 to 15.5 MB, but the model loads from a file and the web has no file
    system. The calls a target cannot serve answer so; no frb signature changed. The GTK4 GUI waits
    for GTK4 in the Linux image (`BACKLOG.md` has the change).
  - ORT first, tract as the fallback, loudly: with `KATAGLYPHIS_ONNX_BACKEND` unset the detector warns
    `Falling back to tract: <ORT's reason>`, and a model neither loads names both reasons.
    `PersonDetector::with_backend` and `backend_name` are new. `KATAGLYPHIS_ORT_DEVICE=auto` on an
    ORT without the CUDA provider now runs ORT on the CPU, where it dropped to tract.
    `model_errors.rs`, which compiled out when both backends were on, tests each backend's error and
    the pair's; `real_model.rs` checks that ORT is the backend and that tract finds both cats too;
    `ort_fallback.rs` (new) points `ORT_DYLIB_PATH` at nothing and checks the warning and tract's result.
  - The burn demos are their own crate, `crates/burn_demos` (`kataglyphis_burn_demos`, bin
    `burn_demos`, no longer `burn-demos`: a hyphen in `CARGO_BIN_EXE_*` does not survive the hub's sh
    sccache launcher), so `oxidant`, which both consumers link, carries no Burn; neither does it depend
    on `kataglyphis_gui` any more. The demos return their results and have 19 tests (each demo, the
    binary, the detector demo on the real model), which found `binary_cross_entropy` using `1 - pred`
    where `1 - target` belongs. Plots use plotters' `ab_glyph` and the system's TrueType font
    (`fc-match`, then the usual files; Lucida Console in Server Core) instead of font-kit, whose
    pkg-config link paths put the distro's `libstdc++` ahead of GCC 16.2's under tarpaulin, where the
    chain ORT then failed to `dlopen`.
  - The GUI's wgpu has no GL backend, which its `GpuBackend` never picks: the `opengl32.dll` import
    kept the CLI from loading in Server Core. The GUI crate, untested until now, has 15 tests, and the
    CLI's integration tests run `media-check`.
  - `kataglyphis_media::ensure_gst_initialized` sets `GST_PLUGIN_SYSTEM_PATH(_1_0)=""`,
    `GST_REGISTRY_FORK=no` and a per-copy `GST_REGISTRY` beside the bundled `GST_PLUGIN_PATH`, each
    only when unset (the hub's rule for a package's GStreamer).
  - **The Linux packages carry their closure**: `scripts/linux/package-linux.sh` replaces the hub's
    one-binary `package_archive.sh` call; the bundle has the image's GStreamer, GLib, FFmpeg and GCC
    runtime (`elf-closure.sh`), the chain ORT unpatched, the GUI's plugins, the model and the image's
    glibc for an older host (`bundle-loader.sh --beside`), and is proven before packing. The new
    `clean-host` job installs and starts the `.deb`, the tarball and the AppImage on a bare runner.
  - CI: `TEST_FEATURES`, `FEATURE_CHECK_SETS` and the `feature-check` step, `linux-x64.yml`'s
    `feature-matrix` job and its `feature-checks-per-job` input, `Invoke-WindowsConfigMatrix.ps1`
    (a featureless `base` and four feature builds; `Invoke-AppProfiles.ps1` now builds and runs the
    full CLI in debug and release, since its `profile` build ran the 16 GB runner out of LLVM memory), `Build.CargoFeatures`/`CARGO_FEATURES` and every `--features` in the
    Windows scripts are gone, and so is `deny.toml`'s `all-features`. Coverage now measures
    `crates/media`, `src/webcam_engine.rs`, the GUI and the burn demos, which no module hides behind
    a feature any more: 70.98 % of 12357 lines (72.9 % of fewer lines on 2026-10-19), with new floors for
    the three crates and `src` raised to 19 %.
  - Proof, 2026-10-20: in `:latest` every container step of the Linux lane (720 tests passed, the
    bench, release, docs and the packages with their closure, G6 and element checks), the riscv64 step
    under QEMU (720 passed, 8 min 33 s), `oxidant` for `aarch64-linux-android` (the NDK's clang) and
    `wasm32-unknown-unknown` (the web lane's nightly and flags) under `clippy -D warnings`, and the
    packages on a bare `ubuntu:26.04` and on `debian:13` (glibc 2.41, so the bundled glibc); in
    `:winamd64` the x64 lane's container half (381 tests, the CLI in each profile, `Build-Windows.ps1`'s
    14 steps) and the bundle's `onnx-runtime` and `media-check` on the host.
- **Dependabot is off** (2026-10-20, owner: dependency upgrades go only through Renovate as a local
  CLI, ANTfrastructure's `docs/dependency-updates.md`). `.github/dependabot.yml` (cargo and GitHub
  Actions) is deleted and the repository's Dependabot security-update PRs are disabled; Dependabot
  alerts stay on. `renovate.json` and `docs/updates.md` no longer call it present.
- **The README logo is the family's ant** (2026-10-17, owner: one icon in every repository),
  drawn from OmniAccelerANT's `assets/icons/kataglyphis_app_icon.svg`.
- **The README's hero image is an animated WebP** (2026-10-17): `images/Rust.gif` was 7.5 MiB, the same
  136 frames as `images/Rust.webp` (ffmpeg's libwebp, quality 70) are 2.1 MiB, with no visible loss
  side by side. A checkout and every README view load 5.4 MiB less.
- **The README is a short overview** (2026-10-19, owner: the family's README rule, ANTfrastructure's
  `docs/repository-family.md`). 671 lines became 83; the rest moved to eight new guides in `docs/`
  (`getting-started`, `crates`, `testing`, `running`, `observant`, `windows`, `packaging`, `updates`),
  and the contributing, licence and contact boilerplate to the family page. Its links are absolute,
  since the README is also the `oxidant` crate's rustdoc front page. Corrected on the way: the test
  and clippy commands take the lanes' four `TEST_FEATURES` and the `KATAGLYPHIS_REQUIRE_*` trio,
  ObservANT's default config is `observant.toml`, zune-core is no longer held at 0.5.1, the image's
  WiX is 7, Renovate's `--apply` is no longer gitlinks only, and the crate table lists the two ESP32
  crates.
- **The release runs on the hub's `release-publish.yml`** (2026-10-19, ANTfrastructure c3fc7585):
  `release.yml`'s version check and release job are its two stages, and the hub's
  `collect-release-assets.sh` picks the files by `release.yml`'s `collect:` options.
  `scripts/linux/collect-release-assets.sh` and its suite are gone; the hub's suite holds OxidANT's
  uploads. On one fake release run in `:latest`, the old and the new collector gave the same 14
  files, byte for byte, the zips' members included.
- **`run-producer-pi.sh` collects the host libcamera closure with the hub's `elf-closure.sh`**
  (2026-10-19): the four roots go in under their SONAMEs, then `--ldd --no-default-system
  --no-runpath` with the same eight C-runtime names as `--system`. In `:latest`, over the image's
  libcamera, libcamera-base and two IPAs (25 libraries) and over `libgstlibcamera.so` plus the chain
  ORT (36), the old walk and the new one hold the same SONAMEs with the same bytes; only the old
  walk's real-name copies beside its soname links (`libcamera.so.0.7.2`) are gone. A library ldd
  cannot find now stops the collection instead of being left out.
- **The script suites run on the hub's `lib/test-harness.sh`** (2026-10-19):
  `test-check-crate-coverage.sh` (8 assertions) and `test-bench-report.sh` (12) drop their own
  `expect`/`check` counters for `t_assert_rc`, `t_assert_grep` and `t_summary`, and now report every
  failed assertion instead of stopping at the first. `lint-gates.yml`'s `script-tests` job checks the
  hub submodule out for it. In `:latest` both pass with the old counts, and four planted bugs in
  `check-crate-coverage.py` and `bench-report.py` fail them.
- **`fetch-models.sh` and `Get-Models.ps1` run the hub's `fetch-data-lock.py`** (2026-10-19,
  ANTfrastructure CON98): `python3 -I` and `python -I` on `resources/models/models.lock`, the
  callers' `--dest`/`-Destination` and `--lock`/`-Lock` passed on. Windows now keeps a cache too
  (`%LOCALAPPDATA%\kataglyphis-models`), and the cache's old bare `<sha256>` entries still serve.
  In `:latest` the old and the new `fetch-models.sh` wrote the same three files, `0644`, byte for
  byte; in `:winamd64`, where `python` is `C:\temp\cpython\PCbuild\amd64\python.exe` (3.15.0) and
  `python3` is not on `PATH`, the old and the new `Get-Models.ps1` did too.
- **The generated-artifacts check is the hub's suite** (2026-10-19, ANTfrastructure 1a174d9c).
  `scripts/windows/tests/Repo.GeneratedArtifacts.Tests.ps1` is gone; `lint-gates.yml`'s
  `generated-artifacts` job runs the hub's `shared/windows/tests/Repo.GeneratedArtifacts.Tests.ps1`,
  which reads the same ten pathspecs from `scripts/windows/generated-artifacts.txt`, then this repo's
  own suites in a second step. Under Pester 3.4.0 and 6.1.0 it passes 2/2 on this tree; a `docs/*`
  line fails it on 9 tracked files, and a `**/__pycache__/` line is refused.
- **`Build-Windows.ps1` reads the MSIX version with the hub's `Get-PackageVersion -VersionFile
  'Cargo.toml' -Required`** (2026-10-19, ANTfrastructure 1a174d9c). `Get-CargoMsixVersion` and its
  four cases in `CargoTarget.Tests.ps1` are gone; the hub's reader takes `[workspace.package]` before
  `[package]` the same way and throws on a `Cargo.toml` without a version. This tree gives `2.3.4.0`
  (MSI `2.3.4`) as before, and `MSIX_VERSION` still overrides it.
- **`Invoke-WindowsLane.ps1` moves the CI compiler cache with the hub's `Restore-CiCompilerCache
  -Cache sccache, cargo` and `Save-CiCompilerCache`** (2026-10-19, ANTfrastructure 1a174d9c), in place
  of its own robocopy pair; it still sets `RUSTC_WRAPPER` and the `SCCACHE_ERROR_LOG` directory.
  In `:winamd64` with stub lane steps, the old and the new script leave the same trees, a failing
  step included: sccache and `registry\cache` back in `CI_COMPILER_CACHE`, `registry\src` and
  `git\checkouts` left behind. A cache that cannot move back now warns instead of failing the lane.
- **`Invoke-HostTests.ps1` grades with `Invoke-StagedTests.ps1 -AssertVerdict`** (2026-10-19,
  ANTfrastructure 1a174d9c) instead of parsing the `TESTS:` line itself. On the host and in
  `:winamd64`, over synthetic manifests, the old and the new script give the same exit codes and
  counts for a pass, a failure, a run whose one test skipped itself and a missing binary; only the
  messages say "staged test(s)" where they said "host test(s)".
- **`Invoke-StevedoreBuild.ps1` runs on the hub's `Invoke-RepoContainerBuild.ps1`** (2026-10-19,
  ANTfrastructure 1a174d9c). The driver keeps only its spec; the hub streams the sources into a
  reused `kata-rust-build` container by tar-pipe and `target\container\<profile>` and `logs` back,
  and checks that every exe built there reached the host. `Build-RustAll.ps1` and `Test-RustAll.ps1`
  take the runner's `-Workspace` and import `WindowsContainerLog.Common` through
  `Resolve-BuildModule.ps1`, where they read `C:\ws-mnt` and `C:\host-scratch`. Gone: the bind
  mounts, the `%LOCALAPPDATA%` scratch dir, `-StageSources`, `-StagingDir` and `-Docker` (now
  `-DockerExe`); new: `-FreshContainer` and `-WhatIf`. `-Test` in `:winamd64` (rustc 1.99.0, a new
  container): debug 1m46s, profile 1m50s, release 1m15s, 325 tests passed in 25 binaries, 6m09s in
  all; 2 exes per profile verified on the host, and `release\kataglyphis_cli.exe stats` runs there. A
  second build-only run in the kept container took 12 s.
- **AGENTS.md and the shipped texts say what is true** (2026-10-19). AGENTS.md: Renovate's
  `--apply` writes every ecosystem, not gitlinks only; the zune-core hold is gone (`Cargo.lock`
  has 0.5.3; its history is in `docs/updates.md`); the clippy, test and bench commands take the
  lanes' four `TEST_FEATURES`; the image's `CARGO_HOME` belongs to uid 1001, so the feature job
  drops its `-e CARGO_HOME`; the crate list names the two ESP32 crates. ObservANT's `--help`,
  its config and COCO comments and the Pi runner's message no longer say YOLO (the model is
  DEIM-D-FINE-N). The root package's description, the CLI's `about` and the MSI and MSIX
  descriptions no longer call it a project template. `docs/crates.md`'s literature keeps the
  renderer's shading references and drops the Vulkan, C++ and path-tracing ones.
- **The docs link the hub instead of restating it** (2026-10-19, ANTfrastructure a447ef3c).
  AGENTS.md's CI rule, workflow names and concurrency, https submodule rule, CRLF fix, riscv64
  mechanism and QEMU traps and history rewrite point at the hub's pages, keeping this repo's
  tokens, release contents and exceptions. `docs/getting-started.md`'s container recipe is the
  one measured that day (PowerShell `nerdctl`, `target/` and the cargo home on named volumes,
  the uid 1001 chown), not a copy of the hub's; `docs/updates.md` keeps this repo's Renovate
  facts. `doc-dupes-hub.allow` turns on the hub's `doc-dupes --against-hub` gate, with the
  owner's docs rule as its one row. Corrected: `[ci linux]` runs the riscv64 lane too, and
  `.github/renovate.json` says `branch = develop`.
- **The docs site has its own workflow** (2026-10-19, ANTfrastructure 89b098c9). `docs.yml` calls
  the hub's `build-docs.yml` with `builder: rustdoc`; the Linux lanes lose the `docs` input, the
  *Create docs* and FTP steps and the `SERVER`/`USERNAME`/`PW` secrets, which `docs.yml` maps onto
  the hub's `FTP_*`. The site documents all 11 crates (the root package alone before), carries the
  hub's `.htaccess` and 404 page, and fails on a dead internal link; `docs/site-links.allow`
  freezes the 20 that rustdoc copies from `tracing`'s blanket `WithSubscriber` docs. It publishes
  on a push to `develop` or `main`, never cancelled, where the lane published from its last step
  with `continue-on-error: true` and not at all after a red step. The site job in `:latest`: 518
  documents, 20 findings, 20 frozen, `.htaccess` and `404.html` in `target/doc`.
- **`resources/web/combined-theme.css` is no longer tracked** (2026-10-19). ANTfrastructure's
  `cargo_build_doc.sh` writes it from the family theme and `rustdoc-mapping.css` on every docs build
  and is its only reader (`--extend-css`), so every theme move left a diff in the checkout (558
  lines in, 114 out after the move to 89b098c9). It is in `.gitignore` now; the Windows bundle, MSIX
  and MSI, which copy `resources/` whole, no longer ship it.
- **AGENTS.md drops "The image's Rust may be older than its own pin"** (2026-10-19). In `:latest`
  (`sha256:b52f8c34…`, the registry's current tag) `rustc` is `/usr/local/cargo/bin`'s 1.99.0 in login
  and non-login shells, the hub's `RUST_VERSION=1.99.0`; Ubuntu's 1.93.1 in `/usr/bin` sits behind it,
  and the hub's cargo drivers hoist the pinned toolchain and log it (`rust toolchain: … rustc 1.99.0`).
  The section is now *The trap a Windows checkout hits before anything runs*, the CRLF one.

### Fixed (2026-11-25, found by the layout table: BeschleunigerBallett plan I7)
- **Every Windows build compiles C and C++ with clang-cl** (2026-10-21). The arm64 cross lane and the
  local Stevedore driver (`Build-RustAll.ps1`, `Test-RustAll.ps1`) left `CC` and `CXX` unset, so
  cc-rs took MSVC's `cl`; they set both now, as the x64 lane does. cc-rs 1.8 adds the triple itself
  (`--target=aarch64-pc-windows-msvc`) and archives with `llvm-lib`.
- **The Windows real-model tests run instead of passing by skipping** (2026-10-21). Neither lane
  fetched the model before its tests, and `Build-Windows.ps1` ran *Unit Tests* before *Fetch
  Models*. `Invoke-DebugTests.ps1`, `Test-RustAll.ps1` and *Unit Tests* fetch it first and set
  `KATAGLYPHIS_REQUIRE_MODEL=1`; `Stage-CrossTests.ps1` stages the model and the chain ORT for the
  arm64 device, whose test command requires the model too, so there the detector also proves the
  DirectML fallback to the CPU.
- **The coverage figure leaves out the vendored crates** (2026-10-21). tarpaulin counts every file
  under the workspace, so the vendored `third_party/tract-linalg-0.23.8` took the Linux lanes'
  figure to 56.36 % against the 70 % floor (6192c6b x64 run 39560313916, 6aa85f8 arm64 run
  39560662137). The `coverage` step passes `--exclude-files 'third_party/*'`, which drops
  egui-winit's 30 lines too: 78.43 % (8775 of 11188 lines) in `:latest` x64, every crate floor kept.
- **The Windows x64 build works with clang-cl as `CC`, and the lane builds that way** (2026-10-21).
  tract-linalg 0.23.8 (0.23.9 alike) renders its x86_64 kernels as MASM on the MSVC target and
  sends the AVX-512 VNNI pair through cc-rs, so clang-cl, whose GAS probe passes, got MASM text:
  `invalid instruction mnemonic '_text'`, then `failed to run custom build command for
  tract-linalg`. OmniAccelerANT's clang-cl build hit it; this repo's x64 lane stayed green because
  cc-rs fell back to MSVC's `cl` there, against the family rule. `third_party/tract-linalg-0.23.8`
  is the published crate (sha256 `1cc37ab3…a222`, the index's and the old lock's) with one
  `build.rs` line changed, `if !use_masm() && assembler_supports_avx512vnni() {`, routed in through
  `[patch.crates-io]`; its `PATCHED.md` holds an upstream-ready report. The x64 lane
  (`Invoke-WindowsLane.ps1`) sets `CC` and `CXX` to the image's clang-cl. The arm64 cross lane and
  the local Stevedore driver still take cc-rs's default (`BACKLOG.md`).
  - **DirectML says when it is not there.** The detector registered DirectML through
    `with_execution_providers`, which drops a failed registration silently, and then logged
    `ORT DirectML execution provider enabled` regardless. It registers directly now and warns
    `ORT DirectML provider unavailable, running on the CPU: <ORT's reason>` on failure. The
    session's fate is unchanged: the arm64 chain ORT does carry the DirectML EP (`providers:
    ['DmlExecutionProvider', 'CPUExecutionProvider']` on `windows-11-arm`, hub run 39544745432),
    and where no D3D12 adapter matches, ORT refuses the registration (`No devices detected that
    match the filter criteria`) and the session runs on the CPU.
  - Proven in `:winamd64` (2026-10-21): the x64 lane (`Invoke-WindowsLane.ps1 -TargetArch amd64`)
    passed in 32 min with every cc-rs build on clang-cl (`CC = Some(clang-cl)` in the build
    scripts' output), 381 workspace tests in 32 binaries, every `Build-Windows.ps1` step through MSI,
    and the bundle's `onnx-runtime` and `media-check` on the host. With the lane's `CC`,
    `cargo build -p tract-linalg` exits 101 (`'_text'`) from crates.io and 0 vendored. In Server Core
    the detector logged the DirectML warning above and still built its ORT session; `real_model.rs`
    found both cats on ORT there. In `:latest` the Linux steps `ort-chain-only`, `security`,
    `fmt-clippy`, `test` (720 passed, the one known ignore) and `release` passed with the vendored
    crate.
- **rustls-webpki 0.103.16 and webpki-roots 1.0.10** (2026-10-20): RUSTSEC-2026-0382 and -0381, published
  that day, failed both Linux lanes' security step; ObservANT's ureq takes both. webpki-roots 0.26.11,
  lockfile-only behind torch-sys's ureq 2 and with no fixed 0.26 release, joins `.cargo/audit.toml`.
  `deny.toml` drops the paste and ttf-parser ignores, which cargo-deny now calls stale.
- **The WebGPU demo draws in the browser again** (2026-10-20). The docs site's demo stayed white:
  Chrome refused `forward_pipeline_layout` (`bindGroupLayoutCount (5) is larger than the maximum
  allowed (4)`), so all four forward pipelines and every forward pass were invalid, and Tint refused
  `tonemap.wgsl` (`'@location(0)' appears multiple times`). The tile light grid and its indices moved
  from group 4 into group 3 beside the punctual lights (bindings 1 and 2, one layout and bind group in
  `render/forward.rs`), and `tonemap.wgsl`'s vertex stage returns `FullscreenVsOut` itself, both
  regenerated from BeschleunigerBallett's Slang. Native tests never saw it: `GpuContext` asked for
  the adapter's `max_bind_groups`; it asks for `wgpu::Limits::default()`, WebGPU's, everywhere now,
  and `tests/shader_export.rs` fails on a `@group` past 3 and on a repeated `@location`. On the old
  tree those two tests and 57 GPU tests failed under `KATAGLYPHIS_REQUIRE_GPU=1` (lavapipe, `:latest`);
  the new one passes them all, and Chrome 155 on SwiftShader draws the demo with no WebGPU warning.
- **A `.gltf` with `data:` images loads from memory** (2026-10-20). gltf 1.4's `import_slice` refuses
  every image URI when it has no base path, an embedded `data:` one too, so the web demo's "PBR
  textures" scene failed with `external reference in slice only import`. `load_gltf_slice` imports
  the images itself after refusing an external one by name; its two new tests in `tests/headless.rs`
  failed on the old loader with that error, and Chrome 155 now loads all five demo scenes.
- **The Linux lanes' clippy passes again** (2026-10-19). `EngineConfig::on_detections`, added with
  the ESP32 bridge in 0a4f9a7, failed `clippy -D warnings` with `type_complexity` at
  `src/webcam_engine.rs:34`; its type is the `DetectionsHook` alias now. `ci-container-steps.sh
  fmt-clippy` in `:latest` reproduced the error before the change and passes after it.
- **A board found only through `/dev/serial/by-id` reports its MAC** (2026-10-19). Its serial
  number kept udev's interface suffix (`E8:06:90:9D:3E:78-if00`), so `DeviceInfo::mac()` was
  `None` for exactly the board the libudev-less enumeration missed. `crates/esp32/src/discovery.rs`
  cuts the suffix; the new by-id test failed on the old code with that string.
- **The ESP32 bridge is tested, and the Linux lanes' coverage passes again** (2026-10-19). 0a4f9a7
  added 747 measured lines, 99 of them run by a test, so run 39220063931 stopped at `70.00% coverage,
  7468/10669 lines covered` against `--fail-under 70`. The tests check behaviour: the protocol's twelve
  wire tags, a byte-exact Ping frame, the decoder's foreign version, oversized length, unknown variant
  and full buffer, and three proptest properties (`crates/esp32-protocol/tests/framing.rs`); the link
  over an in-memory serial line through the new `Link::start` (handshake retry, events in order, echoes
  ignored, sequence numbers, the detection throttle and per-mille clamp, write and read failures, the
  6 s idle disconnect, close and drop); discovery's port mapping and order; the frb API's event mapping
  and every command with and without a link; the webcam engine's detections hook. The API's connect
  checks and fills the link slot under one lock, so two connects cannot both pass. `ci-container-steps.sh
  coverage` in `:latest`: 72.89 % (7782/10676); `crates/esp32` (92.9 %) and `crates/esp32-protocol`
  (98.8 %) get floors of 91 and 97, `src/` (14.6 %) 13 instead of 5.
- **The rustdoc logo shows on every page of rust.jonasheinle.de** (2026-10-19). `html_logo_url` was
  `../logo.png`, which reaches the site root only from `oxidant/*.html`; one level deeper
  (`oxidant/api/…`, 60 of the 64 logo pages in today's build) it named `/oxidant/logo.png`, a 404.
  It is `https://rust.jonasheinle.de/logo.png` now, the file `cargo_build_doc.sh` copies there from
  `images/logo.png`.

## [2.3.4] - 2026-10-16

### Added

- **Releases** (2026-10-16, owner). Every push to `main` runs the new `release.yml`: a version
  check against `Cargo.toml` and the CHANGELOG, all five lanes, then the tag `v<version>` and a
  GitHub release with the Linux packages for x64 and arm64, the Windows MSI, MSIX and portable
  zip for both arches and a `SHA256SUMS`, only when every lane is green.
  `scripts/linux/collect-release-assets.sh` picks the files (each flatpak gets its arch, the
  portable folder is zipped, test bundles and reports stay out; 9 checks in
  `test-collect-release-assets.sh`, also run on a real release run's uploads), the hub's
  `publish-github-release.sh` publishes them. `linux-x64.yml` no longer runs on pushes to `main`
  itself, since `release.yml` calls it there.

- **ObservANT's `/visits`: every visit of the last 30 days** (2026-10-15). `/healthz` lists only
  the last 20 visits, too few for statistics per day or hour. `Status` now keeps a history of
  `[arrival, stay]` pairs in `visits.json` beside `recent`, at most 30 days and 10 000 visits; a
  file from before starts it from its `recent`, and a restart closes a visit it cut short at
  `last_seen`, as it does for `recent`. `GET /visits` serves it under the same host check and peer
  CORS as `/healthz`. Tests: counting, stays and a restart, the 30-day edge and the cap, an older
  file, and the endpoint.

- **Mutation testing of the capture loop, and the riscv64 lane meets the real model**
  (2026-10-15). cargo-mutants on `capture.rs`: 87 of 124 compiling mutants caught at first, 98
  now. The arrival photo's privacy test only checked that the filtered photo differs, so a
  filter swapped between on and off passed; it now decodes the JPEG and wants the corner far
  from the cat flat with the filter and sharp without. New tests for `bus_says_done` (an error
  with its text, end of stream as done) and for the restart pause, now `sleep_unless`, which
  fails after 5 s instead of hanging when it never ends; a zero width is not divided by. The
  riscv64 test step fetches the model and sets `KATAGLYPHIS_REQUIRE_MODEL=1` like the Linux one:
  its real-model tests reported `ok` having skipped. The Windows lanes do the same and are in
  `BACKLOG.md`, since their tests run before the model is fetched.

- **Mutation testing of ObservANT's frame, clip and stats code** (2026-10-15). cargo-mutants on
  `clip.rs`, `frame.rs`, `stats.rs`, `output.rs` and `precompress.rs`: 376 of 412 compiling
  mutants caught at first, 400 now. The privacy filter had the most gaps, because its tests used
  one-colour chroma: they now check the 15 % margin to the pixel in both directions, that a block
  takes its own mean, and that the colour planes are kept inside a box and pixelated outside.
  New tests also pin the box outline's exact pixels at every thickness and at the frame's last row
  and column, a box with swapped corners, each pixel's own luma and 2x2 chroma in `to_rgba`, the
  clip's frame counts (`frames_kept`, split out of `Clip::spawn`), a new scratch directory per
  encode, and the stats sampler reading `/proc`. The output pipeline's tests fail after 10 s instead
  of hanging when `run` never returns. Of the 12 left, 9 only widen the privacy filter's
  whole-block shortcut, whose per-pixel path paints the same picture.

- **Mutation testing of ObservANT's camera choice, config and webhook** (2026-10-15). cargo-mutants
  on `camera.rs`, `config.rs` and `notify.rs` caught about 90 % of 145 compiling mutants; now 134.
  New tests: a webcam counts by its UVC driver or its USB bus, and needs a format it can decode;
  `rpicam-vid` without a listed sensor leaves the choice to libcamera; a configured `/dev/video`
  path the providers list is that device; every config limit is valid itself (0 inference fps,
  60 s clips, a one-port ICE range, http and https webhooks); the retries fit inside the 10-minute
  age limit; a short webhook host keeps its path out of the log. The 11 left read real camera
  devices or change a log line. Two decisions in `probe` became `probe_rpicam` and
  `asks_providers`, so they are tested without a Pi camera, and `status.rs` uses
  `notify::unix_now` instead of a copy of its own; the behaviour is unchanged. The webhook tests
  fail after 10 s instead of hanging when no event comes.

- **The camera's restart backoff is tested** (2026-10-15). `Capture::run` waits 1 s doubling to 32 s
  between failed captures, starts over after one that ran more than a minute, and re-probes at once
  when a stand-in test pattern ran its course; the audit found none of it tested. The rule is the
  `Backoff` type now, unchanged, with tests for each case and both boundaries.

- **Mutation testing of ObservANT's arrival logic** (2026-10-15). cargo-mutants planted 393 bugs in
  `motion.rs`, `presence.rs` and `status.rs`; the tests caught about 92 % of the 379 that compile.
  New tests for each gap: a box reaches exactly one block around itself and needs two moving, and
  does not wrap past the right edge; a change of 12 is noise and 24 of 4 800 blocks are motion;
  motion within a period waits for the next look; an IoU of exactly 0.5 keeps a detection; only a
  missing visits file falls back to the old name; a name and the ignored spots may reach their
  limits; a frame 21 s old is a problem and 20 s not; the counters and the failure count; visit
  times are wall-clock seconds. Now 375 of 379; the 4 left change a log line or a bound no client
  sees.

- **Telemetry tests that test it** (2026-10-15). `kataglyphis_telemetry` stood at 8.4 % with
  tests that built a struct and read it back, and one that expected the process-wide counters
  at zero, which a second recording test would have broken. Now: `tick` turns frames,
  inferences and their durations into rates over the elapsed time and falls to zero when idle;
  the GPU fields appear only when sampled; `write_line` appends; the monitor thread writes every
  field to its log file and stops on drop.

- **Mutation testing of ObservANT's network-facing code** (2026-10-15). cargo-mutants planted 163
  bugs in `web.rs` and `static_files.rs`; the tests caught about 84 % of those that compile. New
  tests for each gap: every content type, the gzip cache (once per version), route resolution
  (a file, a directory's index, an app route, a missing asset), the peer origin echo, bytes the
  signalling server sends with its 101, a response head split over packets, an endless one cut
  off at 16 KiB before the handshake timeout, and a refusal re-framed without the upstream's
  `Transfer-Encoding`. Now 142 of 145; the 3 left are equivalent (AGENTS.md).

- **Tests from the audit of 2026-10-15** (the owner asked whether the tests catch regressions):
  - *The bridged core is tested with its real features.* `TEST_FEATURES` adds
    `oxidant/gstreamer,oxidant/onnxruntime`, so `src/webcam_engine.rs` and the webcam API
    compile for tests at all; `src/` stood at 6.2 %. Eight tests: the engine on
    `videotestsrc` with the real model, headless, delivers frames in order with an inference
    time and a frame rate and stops its worker (the channel closes); a missing model, a
    missing texture library and a library without `knt_push_frame` each say so; the rolling
    frame rate; the probe and the default plugin name.
  - *Per-crate coverage floors.* `scripts/linux/check-crate-coverage.py` grades each crate
    and `src/` from tarpaulin's `cobertura.xml` against its own floor, so the renderer's
    90 % no longer carries a crate at 8 %. Its suite plants a crate under its floor. The
    floors sit just under that day's figures (observant 82.7 %, renderer 90.8 %, inference
    79.2 %, cli 74.1 %, core 63.6 %, telemetry 8.4 %, `src/` 5.7 %), and tarpaulin gets
    `--timeout 300`. Measuring them showed that tarpaulin 0.37.5 leaves every
    `#[cfg(feature = …)]` module out of its report (`crates/media`, `src/webcam_engine.rs`),
    so those modules' new tests count as tests, not as coverage (AGENTS.md).
  - *Property tests on what ObservANT reads from the network and its config file*, in each
    module's `mod properties`: the Range header (a served range never leaves the file, a
    well-formed one is served as asked), the query, the Host/Origin check (a public name is
    refused unless allowed, an address literal passes), request paths (none, however
    encoded, leaves the web root), the camera spec and the config (a config that validates
    keeps its numbers in range). Two planted bugs, `..` let through and an unclamped range
    end, each fail them with a shrunk input (`..`, `bytes=0-` on one byte). They replace
    `tests/fuzz_test.rs`, which exercised a placeholder function of its own.
  - *`KATAGLYPHIS_REQUIRE_GST=1`* in the test and coverage steps turns the clip and
    `webrtcsink` tests' self-skip into a failure; `cargo test` hides a passing test's skip line.
  - *Benchmarks against the median of the last 20 runs.* `bench-report.py` warns above
    +25 % and fails a mean from 100 µs that doubles, once 3 earlier runs exist; the cache
    keeps a small `.bench-history/` instead of `target/criterion`. `lint-gates.yml` runs the
    script suites (`scripts/linux/tests/`).

- **Criterion benchmarks, tracked in CI** (2026-10-14, owner: benchmarks belong in each project's own
  tooling, for regression testing). `crates/observant/benches/frame_stages.rs` and
  `crates/inference/benches/detector.rs` run under the existing `cargo bench` step, which now fetches the
  model and runs every bench of the workspace. The Linux lanes cache `target/criterion` from the default
  branch per arch, and `scripts/linux/bench-report.py` writes each mean and its change into the run summary,
  warning above +25 %. First numbers on a Pi 5: a detection 261 ms, I420 to RGBA 1.61 ms, the privacy
  blocks 0.59 ms, a snapshot JPEG 11.0 ms, the motion thumbnail 0.52 ms. They replace the two `#[ignore]`d
  `stage_costs` tests of the same day. `kataglyphis_observant` is a library plus `main.rs`, so benches and
  integration tests can reach its modules.

- **The detector is tested with its real model** (2026-10-14). `crates/inference/tests/real_model.rs`
  runs DEIM-D-FINE-N on a 480 px photo of two cats (`tests/fixtures/two_cats.jpg`, 85 kB):
  both found, the front one at 0.8 or more, every box inside the photo, neither taken for a
  dog or a person, and a class filter keeps only its class. The Linux lanes fetch the model
  and set `KATAGLYPHIS_REQUIRE_MODEL=1`, so there it cannot skip. The inference crate was at
  37.6 % line coverage with no test that ran a model.
- **A coverage floor**: the `coverage` step fails below 70 % of the workspace's lines
  (tarpaulin `--fail-under`); it measured 71.3 % before these tests. Raise it as tests land.

- **`/healthz` says when ObservANT's picture is too dark** (2026-10-14). The motion gate
  already let the model idle on a black picture; `dark` now says so, and `ok` stays, since
  a night without IR is no outage.
- **Two measurements, ignored by default** (replaced the same day by the Criterion benches above). On a
  Pi 5: DEIM-D-FINE-N 420 / 258 / 265 ms at 1 / 2 / 4 threads, preprocessing 3 ms, postprocessing nil, a
  snapshot JPEG 10.7 ms, I420 to RGBA 1.7 ms.

- **Configurable classes, cats by default** (2026-10-14). `classes` (COCO names, `["cat"]`
  unless set) replaces the hard-wired cat filter, in the settings and through
  `POST /settings {"classes": [...]}`, checked whole (one to 80 known names, each once) and
  kept across restarts in `settings.json`; the model's runs read them each time.
  `/healthz` lists `classes`, each visit names its `class` and each `arrived` event too, the
  class of the best detection. `coco.rs` holds the 80 names. `all_classes` still counts every
  class.

- **`/healthz` reports what the cat cam achieves and costs** (2026-10-14): `stats`, sampled
  every 2 s by a thread of its own (`stats.rs`), names the frames pushed per second, the
  model's time per run (smoothed) and runs per second, and from `/proc` and `/sys` its CPU
  share of one core, the cores, its resident memory, the 1-minute load, the board's
  temperature, and its uptime. A number it cannot read is `null`, so off Linux only the
  rates show. The web app's Stats panel reads it.

- **A privacy filter for showing the cat cam in public** (2026-10-14). `privacy =
  "pixelate"` in the settings blocks out everything but the detection boxes (each grown by
  15 %, 32-pixel blocks at 640 wide) in the stream, `/snapshot.jpg`, the arrival photos and
  the clips; the model still sees the whole frame. Only the file sets it; `/healthz` names it
  (`privacy`). `frame::pixelate_outside`, with tests for blocks, kept boxes, edges, the
  capture pipeline and the arrival photo.

- **A visit keeps the boxes it arrived with** (2026-10-14): `/healthz`'s `cat.recent[]` and
  `cat.json` carry `boxes` (fractions), so a page can mark a past false arrival "not a cat";
  older visits have none.

- **`scripts/linux/clippy-windows.sh`** (2026-10-14) runs the Windows lanes' lint, clippy
  `--all-targets -D warnings` for `x86_64-pc-windows-gnu`, on Linux in minutes: as root in
  `:latest` it installs mingw for ring's C and adds the target. With the `I420Layout` slip
  below put back, it fails with the CI's message.

- **Peers, a viewer cap and the build in `/healthz`** (2026-10-14).
  - `peers` (origins) in the config: a GET of `/healthz`, `/snapshot.jpg`, `/arrival.jpg`
    or `/arrival.mp4` whose `Origin` is one of them gets `Access-Control-Allow-Origin` and
    `Cross-Origin-Resource-Policy: cross-origin`, so another cat cam's page can show this
    one; `/healthz` lists them for the page's overview.
  - `max_viewers` (8, 0 for no limit) caps the open `/webrtc-ws` sockets, `503` beyond;
    `/healthz` counts them as `viewers`. Each viewer costs an encoder.
  - `version` in `/healthz` and the start log: `CATCAM_VERSION` at build time, which
    `package-catcam.sh` sets to the package version and commit, else the crate's `-dev`.

- **A cat must move to arrive, and spots can be marked "not a cat"** (2026-10-14).
  - The motion pacer stamps each 8x8 block when it changes; a detection starts a visit
    only with two such blocks from the last 10 s in or around its box (`motion::Moving`).
    An open visit takes every detection, so a sleeping cat stays counted. The first look
    counts as motion everywhere: whatever the camera starts on has just come into view.
  - `POST /settings {"ignore": [[x1, y1, x2, y2], ...]}` (fractions, at most 16) drops a
    detection whose IoU with a spot exceeds 0.5 before it counts, is drawn or scores.
    Kept in `settings.json`; a rotation change clears them. `/healthz` lists the boxes
    drawn now as `cat.boxes`, which the web app's "Not a cat" button posts.
  - `last_score` and the pacer's still-cat rate follow the counted detections, so a still
    false cat costs the idle rate, not half the full one.

- **The cat cam's review fixes (2026-10-13).**
  - Each of the last five arrivals keeps its own picture, `/arrival.jpg?t=<arrival time>`
    as for the clips, so a later false visit no longer replaces the picture a phone
    notification shows. An earlier version's single `arrival.jpg` is taken over.
  - A second arrival while one's clip records gets a clip of its own; overlapping clips
    share their frames, at most three record at once, two wait for the encoder.
  - The webhook tries an event again after 5 s, 15 s, 45 s and 2 min, in order, and drops
    one older than ten minutes: a Home Assistant restart no longer loses a visit.
  - `/healthz` says `ok: false` with a `problem` when no frame came for 20 s or a test
    pattern stands in for a missing camera, and reports `frame_age_s` and `model_age_s`.
  - `/webrtc-ws` and `POST /settings` take requests only from the cat cam's own page: a
    browser's `Origin` must match its `Host`, and the host must be an IP, a bare or local
    name, or listed in the new `allowed_hosts` (another site's page and DNS rebinding get 403).
  - `/snapshot.jpg` encodes once per frame, one at a time, however often it is asked for.
- **Each cat arrival is a video too (2026-10-12).** `cat_webrtc` keeps the last 3 s of
  annotated frames at 10 fps (`clip.rs`, buffers held by reference, no copy), and on an
  arrival adds the next 7 s and encodes them on a thread of its own with `openh264enc`,
  `h264parse` and `mp4mux` (faststart, so playback starts before the end loads).
  `/arrival.mp4` serves it with byte ranges, which Safari's `<video>` needs; `/healthz`
  names the newest one's arrival as `cat.clip`; and `notify_url` gets a `clip` event once
  it is written, with the arrival's time and score, so a notification can add it. The last
  five clips stay in the state directory as `clip-<time>.mp4`, and `?t=<time>` serves that
  arrival's own or `404`, so a false visit right after the cat cannot put its clip behind
  the cat's notification; arrival events carry the visit log's own time for that. `clip_seconds` (default 10, 0 for none) sets the
  length. A GStreamer without one of those elements records no clip and says which.
- **The page changes the cat cam's settings at run time (2026-10-13).** `GET /settings`
  answers the `name`, `rotate` and `score`; `POST /settings` takes any of them as JSON (JSON
  only, so another site's form cannot send it) and checks the whole post before it applies
  any of it. A turn (0, 90, 180 or 270 clockwise) reaches `videoflip`, always in the capture
  pipeline now, on the next frame, with no restart; a score (0.05 to 0.95) the next model
  run; a name the next webhook event. `/healthz` reports `rotate`, `score` and the `frame`
  size and rate. What the page set is kept in the state directory's `settings.json` and wins
  over the config file, key by key. The frame caps carry square pixels, so a quarter turn is
  bordered into the frame instead of stretched: before, 90 and 270 squeezed the turned 3:4
  picture into 4:3. `rpicam-vid --rotation 180` is gone; 180 goes through `videoflip` like
  the other angles. OmniAccelerANT's Camera page is the front end.
- **`--precompress DIR` ships a web build smaller (2026-10-12).** It writes a zopfli
  `<file>.gz` beside every file the server would gzip, on every core, and the server sends
  that file instead of compressing its own, unless the original is newer. OmniAccelerANT's
  packager runs it: on a Pi 5, a phone's first visit to the cat cam page went from about
  4.62 MB to 4.46 MB (`skwasm_heavy.wasm` 2291 to 2214 kB, `main.dart.wasm` 1479 to
  1418 kB; plain HTTP at a LAN address is no secure context, so Flutter loads the heavy
  renderer), 3.93 to 3.75 MB over loopback, and nothing is compressed or held in memory
  for it at run time. `zopfli` 0.8.3; its dependencies
  were in the lockfile already.
- **The kept clips are listed, and a departure names its arrival (2026-10-12).**
  `/healthz` gains `cat.clips`: the arrival of every clip `?t=` still serves, newest
  first, for a page that lists them all. A `left` event carries the arrival it ends
  (`arrived`) and the score that arrival was confirmed at (`best_score`), so a receiver
  can update the notification it sent for that arrival and drop a false visit's
  departure under the same threshold. A `clip` event of a visit already over carries its
  `stayed_s`, as a visit shorter than the clip's post-roll ends before the clip is written.

### Changed

- **The version lives in `Cargo.toml` alone: 2.3.4** (2026-10-15, owner). `[workspace.package]`
  said 0.1.0 while `VERSION.txt` said 2.3.4, and CI, the packages and the MSIX read the text file.
  `VERSION.txt` is gone; `compute-version.sh` and both Windows lanes' `version-file` hand the hub's
  `version_util.sh` the `Cargo.toml`, and a local Windows build's MSIX version comes from it through
  `Get-CargoMsixVersion` (`WindowsCargoTarget.Common`) instead of `Build-Windows.config.psd1`'s
  `0.1.0.0`. Every workspace crate is 2.3.4, so ObservANT's `-dev` build reports `2.3.4-dev`.

- **CI: a push to `develop` runs Linux x64 and the gates; the other build lanes run on request**
  (2026-10-15, owner rule for the family, ANTfrastructure's `docs/branch-and-release-strategy.md`).
  Linux arm64, Linux riscv64, Windows x64 and Windows arm64 lost their push and pull-request
  triggers. A commit message asks with `[ci <lane>]` (`[ci windows]`, `[ci arm64]`,
  `[ci riscv64]`, `[ci all]`), which the new `on-request.yml` reads through the hub's
  `requested-lanes` action, and each lane has *Run workflow*. Each lane's concurrency group is
  its literal name now, since `github.workflow` is the caller's inside a called workflow and
  would put every requested lane in one group. riscv64 keeps its weekly GPU run.
- **The default model is DEIM-D-FINE-N (Apache-2.0), fetched rather than tracked**
  (2026-10-14, owner). The AGPL-3.0 `resources/models/yolov10m.onnx` (59 MiB) is no longer
  tracked; `MODEL_FILE` is `deim_dfine_n_coco.onnx` (15 MiB, COCO 80, 43.0 AP), built from
  DEIM's pinned checkpoint by [ModelANT](https://github.com/Kataglyphis/ModelANT) in the
  same `[1, 300, 6]` layout, so the parser and the default plain-resize preprocessing stay.
  `resources/models/models.lock` names it, its license and notice with URL and SHA-256;
  `scripts/linux/fetch-models.sh` and `scripts/windows/Get-Models.ps1` (the Windows build's
  *Fetch Models* step) fetch and check them, through a cache. Against YOLO26n on 12 arrival
  pictures of three cat cams it found cats more often and more surely, at about 260 ms a
  run instead of 190 ms on a Pi 5. The burn demo `onnx-yolov10` is `onnx-detector` (the old
  name stays an alias). Test fixtures use generic private addresses, not the cat cams' real ones.
- **The cat cam is ObservANT** (2026-10-14, the owner's name for it). Cats stay the default,
  detecting is general. The crate is `crates/observant` (`kataglyphis_observant`), the Pi
  script `scripts/linux/observant/`. `/healthz`'s `cat` object is `detection`, the visits file
  `visits.json`, the settings `observant.toml`, the variable `KATAGLYPHIS_OBSERVANT_CONFIG`, the
  build stamp `OBSERVANT_VERSION` and the default name `ObservANT`. An install from before
  carries over: `catcam.toml`, `cat.json`, `KATAGLYPHIS_CATCAM_CONFIG`, `CATCAM_VERSION` and
  Windows' `omni-accelerant-catcam` folder are still read while the new ones are absent.
- **A cat back within a minute continues its visit** (2026-10-14). At the feeding trough
  one cat walking about had made 21 visits in an hour, 10 to 90 s apart, each with its own
  arrival event, clip and count. Being in view still ends after about 3 s without a hit (the
  boxes, the motion gate and the still rate follow it); the visit ends only a minute after the
  last sighting, so the departure event comes a minute later and `stayed_s` spans the whole
  stay.
- **A Pi camera turned a quarter captures the picture as small as it ends up** (2026-10-14).
  At 90 and 270 degrees `rpicam-vid` and libcamera deliver 480x360 (for 640x480) through
  the ISP's free scaler, so `videoscale` only adds the side borders. Measured on a Pi 5,
  30 fps: resampling the turned 480x640 cost 20 % of a core, borders alone 3 %. A turn
  between landscape and portrait restarts such a capture once (`Ended::Turned`); other
  sources keep their size and still turn live. On a second camera host (rotate 270) the service
  went from 21 % to 4 % of a core.
  - `rpicam-vid --codec yuv420` pads each row to 128 bytes: 480 wide writes 512-byte rows
    (276480 bytes a frame, measured). `rawvideoparse` now gets those strides and offsets;
    read as tight rows the picture was green stripes. Only a width that pads alike at 64
    and 128 bytes is captured smaller, so the stride holds on either ISP.
- **Renovate skips the vendored `third_party/egui-winit-0.36.2` (2026-10-14).** A packageRule
  in `.github/renovate.json` (`matchFileNames`, `enabled: false`) keeps its upstream
  `Cargo.toml` and `Cargo.lock` out of the report and out of lock maintenance. Its rows had
  made the 2026-10-07 apply refuse its whole run, and cargo exits 101 on that lock. The
  egui family stays watched through the root `Cargo.toml`. The hub's planner
  (`renovate_planner.py lockmaint`) now lists only the root and crate manifests.
- **The six Linux feature checks run in one job (2026-10-13).** `linux-x64.yml`'s
  `feature-matrix` pulled the 12.8 GB image six times, once per feature set, and each job
  spent 6-9 min on that prologue for 1-3 min of `cargo check`: 56-67 runner-minutes a run
  for about 13 min of work (runs 38394017265, 38400294322, 38407158265). Now one job runs
  `bash scripts/linux/ci-container-steps.sh feature-check`, which checks every set in
  `FEATURE_CHECK_SETS` in one container and one warm target directory. Each set has its own
  log group and, on failure, its own `::error` annotation, and every set runs even after
  one fails. All six pass that way in `:latest` on the dev box. Dispatching `linux-x64.yml` with
  `feature-checks-per-job` brings back one job per set.

### Fixed (2026-11-25, found by the layout table: BeschleunigerBallett plan I7)

- **`inference = "auto"` runs the model on 1 GB boards** (2026-10-15). It skipped the model
  below 1024 MiB of RAM to spare a 512 MB Pi Zero 2 W, but the GPU keeps part of every board's
  RAM: a 1 GB Pi 3 Model B reports 905 MiB, so it streamed without detection. The threshold is
  768 MiB (`auto_inference_fits`), between the two, and a test pins both boards' figures.

- **An infinite box coordinate no longer overflows `Moving::near`** (2026-10-15). `index(v) + 1`
  overflowed for `inf` (`usize::MAX`), a panic in a debug build; it saturates now, and a box far
  past the frame is still cut to it. Found while checking the last mutant of the arrival logic.

- **`KATAGLYPHIS_SCORE_THRESHOLD` and `KATAGLYPHIS_INFER_EVERY_MS` take surrounding spaces**
  (2026-10-15), as `KATAGLYPHIS_ORT_THREADS` already did: `" 0.4"` fell back to 0.5 without a
  word. `crates/core`'s env readers parse through pure functions now (`parse_preprocess`,
  `parse_or`, `parse_log_level`), so the rules have tests; the crate had none of its own.

- **A missing model file says so** (2026-10-15). `PersonDetector::new` answered a wrong path
  with "No ONNX backend available. Build with --features onnx_tract…", which sends one
  looking for a missing runtime. It now checks the file first ("no ONNX model at <path>"),
  and when ORT fails on a file that exists, its own reason is kept ("ORT could not load
  <path>: …") instead of the generic line. Found by the new webcam engine test;
  `crates/inference/tests/model_errors.rs` pins both messages.

- **`list_cameras` no longer runs on the caller's thread** (2026-10-15). It was
  `#[frb(sync)]`, and the device monitor it starts brings libcamera up: OmniAccelerANT's
  Stream page called it as its feature probe, which held the app's first frame 0.94 s on a
  Pi 5. It is async now, and `webcam_inference_available()` answers the probe from
  `cfg!(all(feature = "gstreamer", onnx))`, which also stops a gstreamer-only build from
  offering a pipeline whose start would fail.
- **ObservANT, from the deep review of 2026-10-14:**
  - *Reads need a local host name too.* `own_host` now runs on every request, so a page
    that DNS rebinding pointed at the board cannot read `/snapshot.jpg`, the arrival
    photos or the clips as its own; `own_page` adds the `Origin` check for the acting ones.
  - *No connection flood.* At most `MAX_CONNECTIONS` (128) are served at once, a newer one
    is closed unanswered and logged once a minute, and hyper gets a timer, so a request
    head must arrive within 10 s (without one hyper 1.x skips its header timeout).
  - *A failing model shows.* Three failed runs in a row make `/healthz` say `ok: false`
    with `the model fails: …`; every failed run clears the drawn boxes, which stayed sharp
    under the privacy filter before; the log keeps the first failure and one line a minute.
  - *The privacy filter locks the classes.* With `privacy = "pixelate"`, `POST /settings`
    refuses other `classes` and classes a page saved earlier give way at start, since a box
    of `person` stays sharp; `GET /settings` names `privacy`.

- **A browser that vanished frees its viewer place** (2026-10-14). The web server's
  connections carry TCP keepalive (60 s idle, then a probe every 10 s), so one whose peer
  slept or left the Wi-Fi without closing ends in about 2.5 minutes, with its `/webrtc-ws`
  socket and its `max_viewers` place. Before, nothing ended it until the server sent
  something, and enough of them would have kept new tabs out.

- **Windows arm64 built again after the quarter-turn capture** (2026-10-14). `I420Layout`
  serves only the `cfg(unix)` rpicam source, so Windows' clippy `-D warnings` called it dead
  code (run 38496162066); it is `cfg(unix)` now, and the next Windows round passed.
- **A GStreamer without the clip encoder no longer leaves a scratch directory per arrival
  (2026-10-13).** `encode_mp4` made its directory before it built `openh264enc`,
  `h264parse` and `mp4mux`, and returned early when one was missing, past the cleanup at
  its end. Windows arm64's GStreamer has no `openh264enc`, so the test that a failed
  encode leaves nothing behind failed there from a9e3b58 on, while x64 stayed green. The
  directory is removed on drop now, after the pipeline; a test hides `openh264enc` from
  the registry for one encode, and fails against the old code (939990b).
- **The ORT loader accepts the chain ORT of the 2026-10-08 `:winamd64` (2026-10-10).** That image's
  `onnxruntime.dll` names its sources `C:/temp/onnx-src/onnxruntime/core/...`, with forward and mixed
  separators, and no longer the backslash form `verify_chain_build` looked for. So every Windows ORT
  session fell back and failed, and OmniAccelerANT's Windows cat cam test lost its cat. `embeds_marker` now
  treats `/` and `\` alike, as it already ignored case. In `:winamd64`, the cat cam found 2 cats (best score
  0.72) with the image's ORT, where it failed before the change.
- **The cat cam runs ORT on two threads that sleep between runs (2026-10-11).** ORT's
  default, four threads spin-waiting for the next run, kept the test Pi's live service at a
  133 % average over 5.8 days at 2 Hz. On ANThology's photo the process took 183 % that
  way and 81 % now, with the same detections. Installed there, the live service went from
  131 % to 70 % of a core (60 s each, same camera, same scene). `inference_threads` sets
  the count. The inference crate keeps ORT's default for every other caller, and
  `KATAGLYPHIS_ORT_SPIN` / `KATAGLYPHIS_ORT_THREADS` set both for any of them.
- **A cat counts after two hits in a row (2026-10-11).** A lone detection near the score
  threshold logged an arrival and a departure a second apart, and drew a box for half a
  second. 52 of the 72 arrivals in the test Pi's journal were that. A cat now leaves after
  3 s without a hit (longer at slow rates). The journal keeps its words.
- **The cat cam's frames stay I420 from camera to encoder (2026-10-12).** The capture
  asked for RGBA, so every frame was converted from the camera's I420 and back for the
  encoder. Boxes are drawn into the YUV planes now, and only the model's frames and
  snapshots are converted. The test Pi's idle service went from 13 % to 9 % of a core. On
  ANThology's photo the best score moved from 0.72 to 0.76: the photo now passes through
  chroma subsampling, as a camera's frames always did.
- **A Pi camera mounted upside down is flipped by the sensor (2026-10-11).** `rotate = 180`
  becomes `rpicam-vid --rotation 180` instead of a `videoflip` over every RGBA frame, which
  halved the capture thread on the test Pi (11 % to 5 %). Two 4 s stills of its imx219, with
  and without the flag, show the same scene turned 180°, as the `videoflip` turned it.

### Added
- **The cat cam keeps a log of the cat's visits (2026-10-12).** `/healthz`'s `cat.recent`
  lists the latest 20, newest first: `arrived` in Unix seconds and, once the cat has left,
  `stayed_s`. The log lives in `cat.json` beside the count, and a `cat.json` from before it
  still loads. The service also writes that file once more when it stops, so the next start
  closes a visit the stop cut short at the cat's last sighting; after a power cut, at the
  last arrival or departure written.
- **The cat cam remembers its cat across restarts (2026-10-12).** Visits, the last
  sighting and score, and the arrival frame are written to systemd's `$STATE_DIRECTORY` on
  every arrival and departure and read back at start, so an upgrade or a reboot no longer
  turns the Stream page back to "No cat seen yet".
- **The cat cam tells a webhook when a cat comes or goes (2026-10-12).** `notify_url`
  gets `{"event": "arrived"|"left", ...}` as JSON over http or https, from a thread of its
  own; `/arrival.jpg` is the frame the arrival was confirmed on, boxes drawn. Logs never
  carry the URL's path, which is a Home Assistant webhook's secret.
- **The cat cam serves its web build gzipped (2026-10-12).** The Flutter boot's main files
  went from 20.2 MB to 7.5 MB for a browser that accepts gzip. Each file is compressed on
  its first request (614 ms for the 7 MB CanvasKit on a Pi 5) and kept in memory while it
  is unchanged. A revalidation, the common request of a return visit, no longer reads the
  file at all.
- **The cat cam idles its model while nothing moves (2026-10-11).** `motion.rs` compares
  8x8-block mean luma between looks; with no motion and no cat in sight the model runs at
  `idle_inference_fps` (default 0.2) instead of `inference_fps`. A still scene without a
  cat dropped from 74 % to 12 % of a Pi 5 core at 2 Hz. A cat in view, a fresh hit or
  motion keeps the full rate. `/healthz` gains `model_runs`. A black frame (2026-10-12)
  skips the idle run as well, which took the dark room at night from 9 % to 2 %.
  A cat in view with nothing moving is looked at every `still_period`, twice the full
  rate's period (2026-10-13); motion restores the full rate, and the visit lingers past
  the still period. The test Pi's drying rack, a false cat at 0.34, went from 69 % to 36 %.
- **`/snapshot.jpg` and the cat in `/healthz` (2026-10-11).** The cat cam's web server
  encodes the latest frame, boxes included, when asked. `/healthz` gains `cat`: whether
  one is in view, when one was last seen, the visits counted and the last best score.
- **`crates/cat_webrtc` is the cat cam service (2026-10-05).** One process now does what
  a container, nginx and a board-local script did:
  - It picks the camera: a Pi camera through `rpicam-vid`, else a libcamera CSI camera,
    else a UVC webcam. With none it streams a test pattern and re-probes every 30 s.
  - It serves OmniAccelerANT's web build with `/webrtc-ws` proxied to its signalling
    server, which moved to `127.0.0.1` by default.
  - It reads a TOML config under the flags, pins the ICE ports, turns STUN off by
    default and stops cleanly on SIGTERM.
  - Measured in `:latest` (x64), with nothing else running:
    - Headless Chrome played the stream from the built-in server over plain HTTP from a
      non-loopback address: 640x480, 875 frames in 29 s.
    - Every ICE candidate sat in 40000-40099.
    - Inference found both cats in ANThology's photo (best score 0.59).
    - A missing camera and a broken source recovered as designed.
  - **On Windows the exe runs from its install folder (2026-10-06).**
    - `install.rs` points GStreamer, ONNX Runtime and the model at the folder beside the
      exe, and the settings file moves to `%ProgramData%\omni-accelerant\catcam.toml`
      there.
    - In a `:winamd64` rebuilt with the hub's WebRTC fixes, OmniAccelerANT's MSI
      installed it, and it ran with only System32 on PATH, loading modules only from that
      folder and Windows.
    - A `webrtcsrc` viewer decoded 60 frames, and the bundled `yolo26n` on the bundled
      chain ORT found the cat.
  - **First board run: a Raspberry Pi 5 (imx219, Debian 13), 2026-10-05.** It
    ran as OmniAccelerANT's packaged service and picked the camera via `rpicam-vid`.
    Headless Chrome on another host played it at 29 fps. Three fixes came out of it:
    - `rpicam-vid` is now owned by a guard. A failed pipeline setup no longer leaves one
      zombie per retry.
    - Probes skip the device providers when rpicam has the camera, and probe nothing for
      `test` and `image:`. The host's libcamera, with its TensorFlow Lite and abseil, no
      longer loads into the service.
    - `inference_fps` (default 2, `--inference-fps`) caps the model's rate. Without a
      cap, YOLO held the Pi 5 at 380 % CPU; capped, it uses 132 % of one core.
  - **`run-producer-pi.sh` streamed from that board's CSI camera on 2026-10-06, the first
    time outside QEMU.**
    - `--build` built the producer, and the image's entrypoint kept `/hostlibs` ahead of
      its own libcamera (CON23's order), so `libcamerasrc` ran the host's `v0.7.2+rpt`
      with libpisp 1.7.
    - `yolov10m` ran on ORT.
    - Through `serve.sh --http`, Chrome on another host played 701 frames in 23 s.
    - A trap for anyone sharing the `kataglyphis-cat-target` volume: a build from the
      superproject layout leaves `env!("CARGO_MANIFEST_DIR")` pointing at
      `/workspace/third_party/OxidANT`. Cargo sees the same relative paths under the
      runner's mount and does not rebuild, so `--build` keeps that model path. `cargo
      clean -p` on the workspace crates cures it.
- **Every test runs on every Linux and Windows lane (2026-10-01).** Before this, the Linux
  lanes ran 358 tests and both Windows lanes 167.
  - All lanes test with `--features 'kataglyphis_media?/gstreamer,kataglyphis_inference?/onnxruntime'`
    (`TEST_FEATURES` in `scripts/linux/ci-container-steps.sh`). `crates/media`'s
    `capture_test` is `cfg(feature = "gstreamer")` and had compiled empty everywhere. The
    `?/` form selects the member's own feature: the plain one also switched on the optional
    `kataglyphis_media` dependency of `kataglyphis_gui` and the root package
    (`cargo tree -e features`). Linux clippy takes the same features.
  - Windows x64: `Invoke-DebugTests.ps1` runs the workspace minus the renderer, adding
    `kataglyphis_inference` (20), `kataglyphis_telemetry` (4) and the capture tests (2). It
    builds the renderer's lib and all 18 integration test binaries for the host, listed in
    `target\host-tests\tests.json` and checked against `tests\*.rs`. `Invoke-HostTests.ps1`
    runs them through the hub's `Invoke-StagedTests.ps1`, which the arm64 lane uses too.
  - Windows arm64: `Stage-CrossTests.ps1` builds the whole workspace's tests, renderer
    included, with the same features. It stages the product's GStreamer plugins beside the
    capture test, and of the programs only those an integration test starts.
  - Both Windows lanes set `KATAGLYPHIS_REQUIRE_GPU=1`, so a renderer test with no
    adapter fails instead of skipping itself. `GpuContext` carries the `adapter_info`, and
    `headless_or_skip()` writes it once per test binary straight to stderr, past libtest's
    capture, as an `ADAPTER:` line. lavapipe (x64 and arm64) and the x64 runner's WARP
    (`Microsoft Basic Render Driver`, Dx12) all report `bc=true timestamps=true`, so under
    the flag `ktx2::uploads_bc1_when_supported` and
    `gpu_timing::every_pass_reports_a_finite_non_negative_duration` fail rather than skip
    without those features.
  - Both Windows lanes' clippy covers `--workspace --all-targets --locked`, as on Linux; it
    covered the root package, `kataglyphis_cli` and `kataglyphis_gui` only.
  - Coverage passes `--workspace`, the test features and `KATAGLYPHIS_REQUIRE_GPU=1` to the
    hub's `cargo_coverage.sh`. Without `--workspace`, tarpaulin measured the root package
    alone, which has no unit tests: `0.00% coverage, 0/754 lines covered`.
  - Measured at 338c4da, which still carried a separate adapter-report test (360 without
    it): Linux x64 and arm64 361 passed, 1 ignored (runs 36889465993, 36889466121), coverage
    65.23% (4994/7656 lines); Windows x64 361 passed, 1 ignored, 30 in the container and 331
    on the host (run 36889466941). The Windows arm64 run (36889467167) stopped in
    `headless.exe`: the process died after `running 39 tests` with no test finished and no
    panic text, the first rendering any arm64 test had done on WARP (the tests that ran
    before it create devices but draw nothing). Its renderer binaries now run one test at
    a time (`--test-threads=1`), which passes; the parallel crash is not root-caused
    (BACKLOG.md).
  - Measured at 776685b, every lane green and the same set everywhere: Linux x64 and arm64
    360 passed, 1 ignored (runs 36907253295, 36907253309), coverage 65.26% (5000/7662);
    Windows x64 360 passed, 1 ignored, 30 in the container and 330 on the host (run
    36907253841); Windows arm64 `TESTS: passed=360 failed=0 skipped=1` on `windows-11-arm`
    (run 36907253720). WARP reports `bc=true timestamps=true` on both Windows runners.
- **The arm64 cross lane runs the x64 lane's tests on `windows-11-arm` (hub CON43, 2026-10-01).**
  - `Invoke-WindowsLane.ps1 -StageTests` calls the new `Stage-CrossTests.ps1`. It builds
    the four targets of `Invoke-DebugTests.ps1` with `cargo test --no-run` for the target
    triple, from `C:\ws` like the x64 tests.
  - It stages them under their repo-relative paths, together with `kataglyphis_cli.exe`
    (for `CARGO_BIN_EXE`), the per-directory DLL closure, the renderer's source tree and
    fixtures, the hub's `Invoke-StagedTests.ps1` and a `tests.json`.
  - On the runner, the test-command links `C:\ws` to that mirror, so the paths compiled
    into the binaries resolve.
  - The renderer runs with `--nocapture`, and its `SKIP: no GPU adapter` lines count as
    skips, not passes.
  - Measured on x64 in `:winamd64`: 4 test binaries and the CLI staged, and
    `TESTS: passed=4 failed=0 skipped=0`, the renderer left out because Server Core has no
    `opengl32.dll`.
- **The Linux lanes render the WebGPU golden tests, on lavapipe (2026-09-29).** The
  `test` step of `scripts/linux/ci-container-steps.sh` exports
  `KATAGLYPHIS_REQUIRE_GPU=1`, so a missing adapter panics instead of skipping. The
  family image has a software Vulkan device since ANTfrastructure CON19; proven
  locally on the amd64 child (`vulkaninfo`: deviceType CPU, `llvmpipe`), the step
  green with no `SKIP: no GPU` line. The one test that fails on it,
  `a_non_uniform_instance_scale_shades_like_the_same_node_scale` (the known
  instanced-normal bug, 987 px, blocked upstream), is `#[ignore]`d with its reason.
- **Every Windows package carries the GUI's GStreamer plugins and its model, and
  both lanes prove it (2026-09-25).**
  - The camera pipeline creates its elements by name, so their plugins were in no
    import table: the bundle, MSIX and MSI shipped GStreamer's DLLs but not one
    plugin, and the GUI could not start on a machine without the image's
    `C:\runtime`. *Stage GStreamer Plugins* now copies `Build.GStreamerPlugins`
    (`Build-Windows.config.psd1`) into `lib\gstreamer-1.0` beside an exe that links
    GStreamer, and a plugin the image lacks fails the build. The plugins seed the
    DLL closure, so what they import lands beside the exe.
  - The GUI initialises GStreamer through `kataglyphis_media::ensure_gst_initialized`,
    as the webcam engine does, which points `GST_PLUGIN_PATH` at the plugins beside
    the exe; `kataglyphis_media::bundled_plugin_dir` names that directory for both.
  - `kataglyphis_cli media-check` (with `gui_windows`) builds the pipeline without
    starting it and prints the plugin behind each element. It fails on a missing
    element, and when an exe that carries plugins takes one from anywhere else.
    The x64 host step and the arm64 run job both run it on the packaged exe.
  - `resolve_model_path` takes `resources\models\yolov10m.onnx` beside the exe
    before the compile-time checkout path, so a packaged app finds its model with
    no `KATAGLYPHIS_ONNX_MODEL`. The MSI now installs `resources\` too.
  - The MSI installs the bundle's whole tree: its generated group
    (`msi-payload-files.wxs`, was `msi-payload-dlls.wxs`) holds one component per
    file, placed with WiX v4's `Subdirectory`. `New-OrtProvenPayload -IncludeDirectory`
    copies `lib\` into each payload before G6 proves it.
- **The Windows exe loads the chain ONNX Runtime, and every package carries its
  DLL closure on both arches (owner decisions 2026-09-25).**
  - The CLI's `onnxruntime_directml`/`onnxruntime_cuda` (and `onnx_tract`) features
    now reach the GUI's inference (`kataglyphis_gui?/...`) and the root crate's
    `onnxruntime`. Until now nothing in the exe called ORT, so Build-Windows staged
    none and no package shipped one (the x64 log said so on every run).
  - `kataglyphis_cli onnx-runtime` loads the chain ORT through
    `ort_runtime::ensure_ort_loaded` and prints its path. The arm64 run job and the
    x64 host step both run it.
  - The GUI's person-detection overlay had never been compiled: `clippy -D warnings`
    found five unused imports and an `if let Some` over a field that is no `Option`
    (`poll_inference`). Both are fixed, and `kataglyphis_telemetry`'s two inference
    counters are `pub`, because the GUI's inference thread calls them. Checked for
    `onnxruntime_directml`, `onnx_tract` and `onnxruntime_cuda`.
  - `Build-Windows.ps1` stages the DLL closure on x64 too, with the hub's
    `Get-ProductDllSearchPath` (the chain ORT, then `C:\runtime\bin`, then the
    target's VC++ runtime). Both arches write `dist\windows-<x64|arm64>`: the
    portable bundle (exe, `resources\`, closure), the MSIX, and the MSI, whose
    generated group now holds every payload DLL.
  - The package features live in `Build-Windows.config.psd1`
    (`gui_windows,onnxruntime_directml`), not in two workflows' env.
- **The Windows x64 lane is a thin caller of the hub's `container-ci-windows.yml`**
  (the family's next sharing step). `scripts/windows/Invoke-WindowsLane.ps1` runs
  the debug tests, the config matrix and `Build-Windows.ps1` in the container. The
  lane's `host-command` runs the renderer tests and the packaged exe on the host.
  The version comes from `version-file: VERSION.txt`, and `dist/windows-x64`
  uploads as one artifact, as the arm64 lane's does. `New-ReleaseArchive.ps1` is
  gone: the bundle is what the zip held, now with its closure and `resources\`.
- **A Windows arm64 lane that cross-builds and then runs the product (owner
  decision 2026-09-25).** `windows-arm64-cross.yml` ("Windows arm64 · cross
  build + run") is a thin caller of ANTfrastructure's reusable
  `container-ci-windows.yml`: `Build-Windows.ps1 -TargetArch arm64` in the
  family image's arm64 bundle, the hub's arch gate over `dist/windows-arm64`
  (every binary arm64, every import resolvable on a clean device), and
  `kataglyphis_cli.exe --help` + `stats` on GitHub's `windows-11-arm`.
  `Build-Windows.ps1` takes `-TargetArch amd64|arm64` (default: the image's
  `WINDOWS_TARGET_ARCH`). A cross build builds with `--target`, runs clippy for
  aarch64, leaves audit/deny, fmt and the tests to the x64 lane, stages the DLL
  closure beside the exe (hub `Copy-PeImportClosure`), and writes the portable
  bundle, `*_arm64.msix` and `*-arm64.msi`. `WindowsCargoTarget.Common` holds
  every arch-dependent path and name, pinned by `CargoTarget.Tests.ps1`; the
  x64 paths are unchanged. The AppxManifest takes its `ProcessorArchitecture`
  from `__MSIX_ARCH__`, and the MSI's generated DLL group is `PayloadDlls`
  (was `OrtRuntime`): the chain ORT on x64, every payload DLL on arm64. Its
  fragment moved out of `dist\msi` into the target directory, and the MSI's
  `InstallerVersion` is 500, which an ARM64 package requires (WIX1143).
  Verified in the arm64 bundle: 10/10 steps, 12 arm64 binaries in the bundle
  (the exe, the VC++ runtime, GStreamer/GLib), the arch gate clean with no
  unresolved import. The hub pin moves from 2fdddbc7 to 6b576c27, which
  carries the reusable lane and `Copy-PeImportClosure`.
- **Three gates this repo did not have.** `--ratchets` on the lint lane (the
  docs cross-reference gate plus eight measurement gates, frozen at
  `<repo>/<gate>.allow`); a PowerShell lint job running ANTfrastructure's
  `Invoke-Lint.ps1 -Path scripts -FailOnAnalyzer`; and
  `scripts/windows/tests/Repo.GeneratedArtifacts.Tests.ps1`, which asserts that
  nothing generated is tracked. Seeded freeze files: `comment-size.allow`,
  `code-complexity.allow`, `dead-functions.allow`.
- **The renderer's three design documents, in `crates/webgpu_renderer/docs/`**:
  `renderer-bounds-invariant.md`, `webgpu-renderer-roadmap.md` and
  `webgpu-gltf-rust-plan.md`. They moved out of `BeschleunigerBallett/docs/`
  under decision D6 — this repo owns the WebGPU renderer, code *and*
  documentation — and BeschleunigerBallett keeps a pointer file at each old
  path rather than a copy. The four pages that describe *both* renderers
  (`gpu-golden-testing.md`, `model-loading.md`, `shader-sharing.md`,
  `webgpu-srgb-audit.md`) stayed there and are still referenced absolutely.
  The four references to the moved pages — `crates/webgpu_renderer/README.md`,
  `src/lib.rs` and twice in `src/render/bounds.rs` — point at the moved pages
  again. Three of them are written `../docs/<name>.md` / `../../docs/<name>.md`,
  relative to the file rather than to the crate: a bare `docs/<name>.md` in code
  is resolved from the REPO ROOT by the docs cross-reference gate, which is what
  it means to a reader too.
- **`scripts/linux/cat-stream/run-producer-pi.sh`**, the Raspberry Pi 5 runner
  for `crates/cat_webrtc`, moved here from OmniAccelerANT under decision D12:
  it belongs with the crate it builds and starts. OmniAccelerANT keeps a
  pointer and still owns the web half, `serve.sh`.

### Changed
- **Lock file maintenance moves 61 packages (2026-10-13, the Renovate report).**
  - `cargo update` takes every in-range release, among them cxx 1.0.205, proptest 1.12.0
    (with rand_xorshift 0.5.0), serde_json 1.0.154, turso 0.8.3, uuid 1.28.0, zopfli 0.8.4
    and syn 3.0.9. `ort` stays `=2.0.0-rc.13`: rc.14 targets ONNX Runtime 1.31.0 with a new
    `Environment` API, and the images still carry 1.30.0. `zune-core` stays 0.5.3.
  - `third_party/egui-winit-0.36.2/Cargo.lock` is again not refreshed. cargo exits 101 there
    (`current package believes it's in a workspace when it's not`), because the crate sits
    inside this workspace without being a member; a copy outside it updates. No build reads
    that lock, and `PATCHED.md` vouches for every file but `src/lib.rs` as published.
  - Verified in `:latest` (x64): `ci-container-steps.sh` `ort-chain-only`, `security`,
    `fmt-clippy`, `test` (457 passed, the one known ignore, lavapipe with
    `KATAGLYPHIS_REQUIRE_GPU=1`), `release` and `docs`; `cargo check` for each of the six
    `feature-matrix` rows; the renderer's wasm32 check; `run-lint-gates.sh --ratchets`.
- **tokio 1.53.1 → 1.53.2, hyper 1.11.1 → 1.12.0, upload-artifact v7.0.1 → v7.0.2
  (2026-10-07, the evening Renovate report).**
  - Both crates are lockfile-only moves (`cargo update -p tokio@1`, then `-p hyper@1`,
    the order `renovate-local.sh --apply` runs them). hyper 1.12 drops `futures-channel`,
    and the lock loses windows-sys 0.60 and the windows-targets 0.53 family with it.
  - The report's five rows for `third_party/egui-winit-0.36.2` (log, serde, webbrowser,
    smithay-clipboard, objc2) were not taken. That `Cargo.lock` is the published crate's
    and is never read: cargo refuses to refresh it because the crate sits inside this
    workspace, which is also why the apply half refused the whole run.
  - Verified in `:latest` (x64): `ci-container-steps.sh fmt-clippy`, `test` (395 passed,
    the one known ignore, lavapipe with `KATAGLYPHIS_REQUIRE_GPU=1`), `security` and
    `ort-chain-only` pass, so do the renderer's wasm32 check and `run-lint-gates.sh`.
- **burn 0.21.0 → 0.22.0 and glam 0.33 → 0.34 (2026-10-07, from the Renovate report).**
  - burn 0.22 drops the backend type parameter: models and tensors are plain types
    (`Tensor<2>`, `nn::Linear`), and the backend is a runtime `Device`. The burn demos
    run on `Device::flex()`, with `.autodiff()` for training. Flex replaces NdArray,
    which 0.22 deprecates.
  - `burn-ndarray` and `burn-autodiff` are gone as direct dependencies. The root package
    enables burn's `flex` and `optim` features instead, and `optim` implies `autodiff`.
  - Two smaller API changes: the optimizer is a `ModuleOptimizer`, and `save-load` writes
    a burnpack file through `Module::save_file`/`try_load_file`, because 0.22 removed the
    `Recorder` API.
  - `tensor-demo` prints `TensorData` through `Display`, because its `Debug` shows raw
    bytes in 0.22.
  - The bincode advisory (RUSTSEC-2025-0141) left both ignore lists: burn-core no longer
    pulls bincode, and cargo-deny reported it `advisory-not-detected`.
  - glam 0.34 removed the deprecated `Mat4` projection and `look_at_*` methods. The
    renderer already used `glam::camera`, so it needed no code change.
  - Verified in `:latest` (x64):
    - `ci-container-steps.sh fmt-clippy`, `test`, `security`, `release` and
      `ort-chain-only` pass, and so does `run-lint-gates.sh`. The test step ran
      395 tests on lavapipe with `KATAGLYPHIS_REQUIRE_GPU=1`, with 0 failed and the one
      known ignore.
    - `cargo clippy --all-targets --features burn_demos -D warnings` is clean.
    - All six `feature-matrix` rows and the renderer's wasm32 check build.
    - Every burn demo ran, including `onnx-yolov10` with adapter training on the chain ORT.
- **arm64's renderer tests run llvmpipe at 128-bit vectors (2026-10-06).** The image's
  256-bit setting (hub CON44, for Mesa's BVH sort) made LLVM's AArch64 JIT kill a renderer
  test binary in four of about twenty arm64 runs since 2026-10-05. Three SIGABRTs were
  `LLVM ERROR: Do not know how to split this operator's operand!` (`forward_ambient`,
  `occlusion`, `headless`) and one a SIGSEGV in `forward_ambient`. OxidANT uses no ray
  tracing and no subgroups, so `ci-container-steps.sh` exports `LP_NATIVE_VECTOR_WIDTH=128`
  on aarch64, the native NEON width. The SIGABRT runs: 37367760093, 37382902869,
  37005853556; the SIGSEGV: 37428962397.
- **The arm64 parallel renderer crash has a name (2026-10-06).** Dispatch 37422053110 ran the
  renderer tests in parallel on `windows-11-arm`: `ibl.exe` died with `0xC0000005
  STATUS_ACCESS_VIOLATION`, faulting module `d3d10warp.dll` at offset 0x80528 (WARP
  10.0.26100.9278), reported by the hub runner's exit-code and WER naming. The fault is in
  Microsoft's WARP, so the renderer tests stay serial there and the BACKLOG row is closed.
- **The Linux x64 feature check runs on every push (2026-10-06).** `feature-matrix` lost its
  `[build-features]` marker, the last opt-in job here: the owner's rule is that every lane
  runs. Its first run ever, dispatch 37423257667, passed all six rows (`gstreamer`,
  `gui_linux`, `gui_linux,gstreamer`, `gui_windows`, `onnxruntime`, `burn_demos`).
- **The arm64 lane can run the renderer tests in parallel on dispatch (2026-10-06).** The
  `parallel-renderer-tests` input of `windows-arm64-cross.yml` drops Stage-CrossTests.ps1's
  `--test-threads=1` from `tests.json` on the runner, so one run can name the WARP crash
  with the hub runner's exit-code and WER reporting. Push runs stay serial.
- **The Linux lanes ship a deb, an AppImage and a flatpak beside the tar (2026-10-06, hub
  `1b99f7b5`).** `PACKAGE_TYPES` was `tar`, because the hub's `package_archive.sh` wrote the
  tar and stopped. It now builds all four from the release `kataglyphis_cli`, installed as
  `oxidant`:
  - the deb as `/usr/bin/oxidant`, depending on `libc6, libgcc-s1` (the binary links
    `libc`, `libm` and `libgcc_s`);
  - the AppImage;
  - the flatpak as `org.kataglyphis.oxidant` on freedesktop 24.08.

  The lane passes `packaging/linux/oxidant.desktop` (`Name=OxidANT`, `Terminal=true`) and
  `images/logo.png`, a real 128×128 PNG. `packaging/flatpak/` is gone: its `icon.png` was
  the escaped text of a 1×1 PNG, `icon.png.b64` a 1×1 image, and its hand-written
  manifest pointed at `../../target/release/oxidant` and was never read. Proven in
  `:latest` on this binary: the deb's binary runs, the AppImage runs, and the flatpak
  installs and runs through `flatpak run`. The BACKLOG row is closed.
- **The renderer iterates fixed chunks as arrays (2026-10-06).** All 46 sites in
  `crates/webgpu_renderer` that clippy 1.98's `chunks_exact_to_as_chunks` flagged now use
  `as_chunks::<N>()`, so each element is a `&[T; N]`:
  - the glTF and OBJ triangle loops, with `tri.map(|i| i as usize)`;
  - the HDR tests;
  - histogram;
  - IBL, whose BRDF read-back is now a plain `.to_vec()`;
  - LOD and QEM;
  - 26 in the integration tests, which clippy reaches only once the lib compiles.

  The two GPU timestamp read-backs drop their `try_into().expect(…)` for
  `u64::from_le_bytes(*b)`. The workspace-wide allow in `Cargo.toml` is gone. The one
  `chunks_exact` left, `channels * 2` in the 16-bit PNG path, has no constant size.
  In `:latest`: workspace clippy with CI's features and `-D warnings` is clean, rustfmt is
  clean, and the renderer's 163 unit tests and every integration suite pass, the 38
  `headless` GPU tests on lavapipe included.
- **The MSI step and the helper table became hub calls (2026-10-05, hub `b9247b03`, CON55).**
  The *MSI Packaging* step of `scripts/windows/Build-Windows.ps1` calls the hub's
  `Invoke-MsiPackage`. It used to resolve `wix.exe` itself, assemble the `wix build` argv and
  write the payload fragment, about 50 lines. It still decides what the payload is: the G6-proven
  DLLs, `lib\` and `resources\`. `AGENTS.md` § 2 links the hub's
  *Reach for these before writing a helper* table instead of carrying a copy of it. With those
  two, `BACKLOG.md` § *Waiting on ANTfrastructure* is empty and gone.
- **Five local copies became hub calls (2026-10-05, hub `54e7d7fc`, CON55).** The hub's
  `Get-ANTfrastructurePin` replaces `Resolve-CargoToolPin` in `scripts/windows/Build-Windows.ps1`.
  The hub's cargo drivers register `CARGO_SAFE_DIRECTORY`, so `ci-container-steps.sh` only
  exports it; `riscv64-test`, which runs cargo itself, sources the hub's `_cargo_wrapper.sh`.
  The README links the hub's MSIX trust steps instead of repeating them. The hub's unused
  `windows/scripts/rust/Build-Windows.ps1` is deleted by owner decision: this repo owns its
  Windows Rust build.
- **Comments are one line, only the why (2026-09-30).** The family rule, linked from
  `AGENTS.md` to [the hub's `AGENTS.md`](third_party/ANTfrastructure/AGENTS.md#comments-one-line-only-the-why):
  140 files, 5.7k lines out and 1.2k in. Traps moved to their docs pages (for example
  `crates/webgpu_renderer/docs/renderer-bounds-invariant.md`), and `AGENTS.md` gains
  *Tests and scripts that read source text*. The line-number pins in
  `buffer_desc_single_definition.rs` follow the edit (`occlusion.rs:358`,
  `histogram.rs:102`). `cargo fmt --check`, clippy `-D warnings` and the source-reading
  tests pass. ANTfrastructure moves to `497ba711` for the gate that grades every
  language and the bootstrap templates the two local copies follow.
- **`run-producer-pi.sh` runs through the image's entrypoint (2026-09-29).** All three
  `nerdctl run`s drop `--entrypoint bash`; `/hostlibs` is handed in as the caller's
  `LD_LIBRARY_PATH`, which ANTfrastructure CON23's entrypoint keeps ahead of the
  image's libcamera, behind GCC's runtime. The prologue appends the image's other
  media paths and refuses an image older than CON23. Proven under QEMU only; a board
  run is open in BACKLOG.md.
- **The chain ORT staging and every payload's proof are the hub's
  `WindowsOrtPayload.Common`** (hub `73a8dd74`, 2026-09-25), which grew out of this
  repo's own module of that name. The local copy and its Pester suite are gone;
  the cases live on in the hub's `OrtPayload.Common.Tests.ps1`. The hub's copy
  refuses an ONNX_ROOT that is not the chain install for the target arch before
  it copies anything, where the local one only checked for `bin\onnxruntime.dll`.
  `Build-Windows.ps1` names the hub commit it needs when the pin is older.
- **Build-Windows' clippy lints the CLI and the GUI crates as well as the root
  package**, with the CLI's features qualified (`kataglyphis_cli/...`). Linting the
  root package alone had left the Windows-only GUI code, which only the CLI's
  features switch on, unlinted until it reached the release build (2026-09-25).
- **Every platform lane runs on every push and PR, under the family's new
  workflow names (owner request, 2026-09-24).** `rust_ubuntu26_04.yml` became
  `linux-x64.yml` ("Linux x64 · build + test") and `linux-arm64.yml` ("Linux
  arm64 · build + test"), two thin callers of one `reusable-linux.yml` ("Linux ·
  reusable build", `workflow_call`) that holds every step both architectures
  share; the x64 caller keeps the docs publish and the opt-in feature check.
  `rust_windows2025.yml` became `windows-x64.yml` ("Windows x64 · build +
  test"). The arm64 row no longer needs `[build-arm]` and the Windows lane no
  longer needs `[build-win]` - no build job carries an `if:` - so neither
  reports `skipped` behind a badge that looks like a pass. `workflow_dispatch`
  stays on all three. `lint-gates.yml` is displayed as "Lint gates" and
  `submodule-pins.yml` as "Submodule pins". Each triggered build workflow has
  its own concurrency group (the Windows lane had none); every build job
  carries `timeout-minutes` and a `permissions:` block, and every artifact
  upload `if-no-files-found: error`, which takes this repo's hub
  workflow-conventions census from 9 findings to 0. README badges, AGENTS.md,
  BACKLOG.md, `.github/actionlint.yaml` and the script headers that named the
  old files follow.
- **ONNX Runtime is the family's chain build only, loaded at run time
  (owner rule 2026-09-23).** `ort/download-binaries` is gone from every
  feature: `onnxruntime`, `onnxruntime_directml`, `onnxruntime_cuda`,
  `burn_demos` and `crates/gui`'s `onnxruntime` statically linked pyke's
  prebuilt ORT 1.28.0 from cdn.pyke.io, including the shipped
  `kataglyphis_cli` release. Every ORT feature is `load-dynamic` now
  (`onnxruntime_dynamic` stays as an alias); `Cargo.lock` lost ureq 3, the
  TLS stack and `openssl-sys` with it, nothing was upgraded.
  `crates/inference/src/ort_runtime.rs` picks the dylib — `ORT_DYLIB_PATH`,
  the exe's directory, then the image's chain prefix — and refuses the bare-name
  load that reached Windows ML's `System32\onnxruntime.dll`. It hands `ort` an
  absolute path only (a relative `ORT_DYLIB_PATH` went to the OS search
  verbatim), and refuses any file that does not embed the chain's ORT source
  path (`C:\temp\onnx-src\onnxruntime\core\`, `/opt/onnxruntime/onnxruntime/core/`),
  so a PyPI, GitHub-release or Windows ML copy named by `ORT_DYLIB_PATH` no
  longer loads just because it clears ort's API-24 floor. The CUDA path no
  longer copies provider DLLs out of pyke's download cache. The Windows release
  zip (`scripts/windows/New-ReleaseArchive.ps1`), MSIX and MSI carry the chain
  `onnxruntime.dll` (+ `DirectML.dll`, `onnxruntime_providers_shared.dll`)
  staged from `$env:ONNX_ROOT\bin`. Each package ships a payload that
  ANTfrastructure's ORT census (G6, `Test-OrtProvenanceTree`) proves byte for
  byte against the image's chain ORT, with every importer resolving to it
  (`scripts/windows/modules/WindowsOrtPayload.Common.psm1`); a hub pin before its
  ORT single-source commit of 2026-09-23 stops the build naming it. Whether a
  payload loads ORT is decided over the exe and every DLL it ships, so an
  ORT-consuming DLL beside a plain exe gets the chain ORT and its G6 proof too,
  instead of shipping with nothing beside it for System32's copy. The Linux lane gates
  it with `scripts/linux/check-ort-chain-only.sh` (lock + resolved feature
  graph, all targets, and every `ort` declaration in the graph must carry
  `load-dynamic` — the workspace dependency declares it, so no feature subset
  can link ORT). `run-producer-pi.sh` defaults `ORT_DYLIB_PATH` to
  `/usr/local/lib/onnxruntime-cpu/lib`, not `/opt/opencv5`'s copy.
- **`crates/cat_webrtc` no longer bakes in a path into a sibling submodule
  checkout.** `--image` has no compile-time default; it falls back to
  `$KATAGLYPHIS_CAT_IMAGE`, and with no image and no live-source flag the binary
  exits with a message naming both. The old default pointed out of this
  repository, past its superproject and into another submodule's working tree,
  and resolved nowhere else (decision D5).
- **The Linux CI lane runs `scripts/linux/ci-container-steps.sh <step>`** instead
  of eight inlined copies of the same container prologue.
- **The docs publish and `cancel-in-progress` follow the repository's actual
  default branch** rather than a typed `refs/heads/main`.
- **`AGENTS.md` was rebuilt on ANTfrastructure's six-section template.**
- **`third_party/ANTfrastructure` moved to `d339cd52`, and the `powershell-lint`
  job became a `uses:`** — the retirement the job's own comment specified one
  pin earlier ("when a reusable lane carries this gate without a Python build
  attached"). Hub `d339cd52` added `build-python-package` to the reusable
  `python-ci-windows.yml` (boolean, `default: true`, so every caller written
  before it is byte-for-byte unaffected), gated
  `build-test-python-package-on-windows` on it, made `GHCR_PAT`
  `required: false` — a required secret is refused at call time and would have
  kept the lint unreachable for exactly the callers it was added for — and made
  the build job assert the token itself, naming `build-python-package: false`
  as the alternative. The call here passes `build-python-package: false`,
  `lint-powershell: true`, `lint-path: scripts` and **no `secrets:` block**;
  nothing was held back from the deleted job. It was compared field by field
  first, not assumed: same `windows-2025` (the lane's `runs-on` default), same
  `timeout-minutes: 20`, the same pinned `actions/checkout@3d3c42e5` (v7.0.1)
  with `submodules: true` and `fetch-depth: 1`, the same
  `Install-Module PSScriptAnalyzer -RequiredVersion 1.25.0 -Force -Scope CurrentUser`,
  and the same `Invoke-Lint.ps1 -Path <lint-path> -FailOnAnalyzer` — where
  `-FailOnAnalyzer` is unconditional upstream and is deliberately not an input,
  which is what this tree measures (`PSSA: 0 error(s), 0 warning(s)
  [PSScriptAnalyzer 1.25.0]` over all 9 files). `shell: pwsh` arrives from the
  lane's workflow-level `defaults` instead of the deleted job-level block. The
  one difference is **additive**: upstream tests for the gate script first and
  throws a message naming the submodule, where the copy here would have
  reported a bare `pwsh -File <absent>` path error. This supersedes the
  "the job stays" decision recorded in the `35960a87` row below. The
  shared-config templates did not move across this bump either, which
  `sync-shared-config.sh --repo-root . --check` confirms rather than the commit
  range being taken on trust ("Shared config in sync", both rows OK). All three
  gate jobs in `lint-gates.yml` are now one `uses:` onto ANTfrastructure.
- **`third_party/ANTfrastructure` moved to `35960a87`**, and nothing local was
  deleted for it — deliberately, row by row. The shared-config templates are
  byte-identical across the bump, which
  `sync-shared-config.sh --repo-root . --check` confirms rather than the commit
  range being taken on trust ("Shared config in sync", both rows OK).
  `lint-powershell`/`lint-path` on the hub's reusable `python-ci-windows.yml`
  reproduce this repo's `powershell-lint` job exactly — same runner, same
  pinned PSScriptAnalyzer 1.25.0, same unconditional `-FailOnAnalyzer`, and
  `lint-path` defaults to the `scripts` this job passes — but they are inputs
  to the family's **Python** lane, whose build job has no `if:` and would run a
  Python package build and demand a `GHCR_PAT` alongside the two-minute lint;
  the job stays, with that recorded where it lives.
  `WindowsMediaRuntime.Common` stages a GStreamer/ONNX DLL closure and replaces
  nothing here (the `onnxruntime_*` names in `scripts/windows/` are cargo
  features, not a staging step). `fix_bind_mount_ownership` is a `chown` of a
  container-written tree, not the `git safe.directory` guard
  `ci-container-steps.sh` keeps, so that `BACKLOG.md` row stays blocked.
  `cmake-build.sh --configure-arg` and the bandit argument fix have no caller
  here — no CMakeLists.txt, no bandit. The flatpak pair does not reach
  `package_archive.sh`, which is unchanged, so the tarball-only row stays open.
  All eight "Waiting on ANTfrastructure" rows were re-checked against the new
  pin and say so.
- **`third_party/ANTfrastructure` was pinned at `3c83a5e3`**, and three local
  forks went with the bump. `scripts/linux/ci-container-steps.sh`'s `fmt-clippy`
  case delegates to `cargo_fmt_clippy.sh` now that the driver takes
  `CARGO_CLIPPY_ARGS` instead of hard-coding `--all-features`; the ~100-line
  MSIX orchestration in `scripts/windows/Build-Windows.ps1` is one
  `Invoke-MsixPackage` call; and both of that script's inline version parses are
  one `Get-PackageVersion`. The vendored `scripts/linux/lib/antfrastructure.sh`
  was re-synced to the rewritten template. Both reasons this repo had hand-rolled
  `cargo fmt` / `cargo clippy` were fixed upstream first: the driver's old first line
  `rustup component add rustfmt` exited 127 on an image without rustup (it probes first
  now; its header says PROBE, DO NOT ADD), and `--all-features` was hard-coded at its
  line 40. That exit 127 was masked by `continue-on-error: true` for months and let an
  entire crate reach the default branch unformatted and with 12 clippy errors; the step
  gates now.
- **AGENTS.md links host procedures instead of retyping them.** Both times it
  contradicted the hub, a procedure had been retyped: it claimed Dev Drive volumes
  *refuse* bind mounts (they work; create-then-rename fails), and it carried an
  `fsutil devdrv` command that lacked `/volume` and split its filter list on a space,
  so it could never have worked.
- **Both gate lanes are one `uses:` onto a reusable ANTfrastructure workflow**
  rather than a copied job — `lint-gates.yml` and `submodule-pins.yml`.
- **`.gitmodules` uses an `https://` url**, not `git@github.com:`: an SSH pin is
  inherited by a recursive checkout from OmniAccelerANT, where no key exists.
- **`BACKLOG.md` no longer claims the ARM lane cannot go green.**
  `:latest-cross` is a multi-arch OCI index carrying amd64, arm64 and riscv64 —
  verified 2026-09-15 with `nerdctl manifest inspect`, and AGENTS.md has said so
  since the index landed on 2026-09-04. The lane stays opt-in via `[build-arm]`,
  which is a runner-minutes decision and not a blocker.
- **The Pi runner asks ANTfrastructure for both things it used to retype.**
  The CI image reference comes from `linux/scripts/ci-image-ref.sh` (a literal
  in a tracked `*.sh` is what the CI-image-ref lint gate refuses), and the
  loader path is composed by the image's own `media-env.sh` plus
  `path-helpers.sh`'s `_path_prepend_unique` instead of a hand-typed list that
  had `/opt/gcc-16.2.0` frozen into it.

### Fixed (2026-11-25, found by the layout table: BeschleunigerBallett plan I7)
- **MSIX signing works, and `Build-Windows.ps1` does it (2026-09-25).** The README's
  route ran ANTfrastructure's standalone `New-MsixPackage.ps1` over
  `packaging/msix/AppxManifest.template.xml`, but that script fills `__PACKAGE_NAME__`-style
  tokens and the template carries the `__MSIX_*__` tokens `Build-Windows.ps1` fills, so the
  manifest came out unfilled. `Build-Windows.ps1`'s MSIX step now passes the hub's
  `-Sign -SigningRoot`: a `*.pfx` at the repository root and `MSIX_PFX_PASSWORD` sign and
  verify the package, and without one it stays unsigned, as in CI. The README makes a
  test certificate with the hub's `GenerateCertificateMSIX.ps1`, and its MSIX and MSI
  paths follow `dist\windows-<arch>`. Needs the hub commit where `-Sign` takes
  `-SigningRoot`.
- **The ORT payload suite follows the hub's stricter G6 fingerprint (2026-09-25).**
  Since hub 502b9089, the census counts a source path as an ORT fingerprint only when it
  is a whole `__FILE__` string ending in NUL. The hub bump to 2fdddbc7, made for the
  Windows sccache fix, brought that rule here. `OrtPayload.Tests.ps1`'s fake chain and
  stale DLLs wrote the path followed by a space, so the stale case read as `UNPROVEN`,
  not `STALE`, and the lint lane's Pester step failed (run 36101778073). The fixtures
  now end the path in NUL, as OmniAccelerANT's `OrtRunner.Tests.ps1` does: 10 of 10 pass.
- **The `gui_windows` build compiles again (2026-09-24).** The wgpu 30 upgrade set
  the new `SurfaceConfiguration::color_space` in the renderer but missed the second
  literal in `crates/gui/src/gui_wgpu/wgpu_init.rs`. That module compiles only under
  `gui_windows`, so no Linux build had ever seen it. The Windows lane stopped there
  with `E0063` (run 36044802271). It now uses `SurfaceColorSpace::Auto` like the
  renderer. Checked in the Linux image with `cargo check --locked`: the root crate
  with `gui_windows`, plus all four GUI rows of the Windows config matrix built as
  `kataglyphis_cli`. Without the fix the same check reproduces the `E0063`. The
  opt-in `feature-matrix` job gains a `gui_windows` row for that reason, and the
  "`gui_linux` is the wgpu path" claim is corrected in the job's comment and in
  AGENTS.md: that feature pulls the wgpu dependencies but compiles no GUI module.
- **The WebGPU renderer compiles for wasm32 again (2026-09-24).** No published
  `egui-winit` builds for `wasm32-unknown-unknown`: on wasm32, egui's `DroppedFile`
  requires `bytes_async`, and `egui-winit`'s `NativeFile` implements only `bytes`
  (emilk/egui#8436). The renderer's wasm demo drives its overlay through
  `egui_winit::State`, so BeschleunigerBallett's wasm size-budget gate, which builds
  it for wasm32, failed (run 36020443791). Upstream fixed it in #8516, merged to
  egui's main on 09-07 but not in 0.36.2. `third_party/egui-winit-0.36.2` is the
  published crate (sha256 checked against the crates.io index) with #8516's `lib.rs`
  change applied unchanged. The root `Cargo.toml` routes `egui-winit` to it through
  `[patch.crates-io]`, and the egui family moves to 0.36.2 (the patched crate needs
  it). Checked in the Linux image: `cargo check --locked` for wasm32 and native, and
  the gate's own `cargo build --release` for wasm32 (10,241,933 bytes before
  wasm-opt, budget 12 MiB after). Temporary: `PATCHED.md` and a blocked BACKLOG
  item say when and how to remove it.
- **The host run of the renderer's lib tests finds their fixtures (2026-09-24).** The
  first host run (36038436509) started the binary and ran 163 tests: 159 passed and
  4 failed, every one on a path. The tests embed `env!("CARGO_MANIFEST_DIR")` at compile
  time, which in the container is `C:\ws\crates\webgpu_renderer`. The runner's checkout
  is `D:\ws`, so `tests\assets\*.gltf` and the crate's `src` tree were not found.
  `Invoke-HostTests.ps1 -ContainerRoot 'C:\ws'` now links that path to the workspace
  with a directory junction (no admin needed). It refuses an existing `C:\ws` that is
  not a junction to this tree. Tested in a throwaway tree: create and read through the
  junction, accept a matching one, refuse a real directory.
- **The Windows lane runs the WebGPU renderer's lib tests on the runner host
  (2026-09-24).** Its first always-on run (36019995362) built everything and
  then failed `Invoke-DebugTests.ps1`'s renderer step: the lib test binary
  exited `0xc0000135` (`STATUS_DLL_NOT_FOUND`) before `main`, like every
  renderer test binary. wgpu's `gles` backend imports `opengl32.dll` at load
  time, and servercore does not ship it (README, *Tests*). The container now
  only builds that binary (`cargo test --no-run --message-format=json`) and
  records its path in `target\host-tests\`. A new host step,
  `Invoke-HostTests.ps1`, runs it from the same bind-mounted tree. It refuses
  a missing list, an empty list and a missing binary. Tested against cargo's
  message shapes under strict mode, and against those failure cases.
- **A pull request no longer reds the Linux lane at its artifact upload
  (2026-09-24).** The artifact was named after `github.ref_name`, which on a PR
  is `<number>/merge`, and `upload-artifact` refuses a `/` in a name - run
  35752031200 (2026-09-22) built, tested and packaged green and then failed
  there. It is named after `VERSION` now, as the Windows lane's artifacts and
  the tarball already were. Found while making the lane run on every PR on
  both architectures.
- **The `TEXTURE_2D_SHAPE_OK` regression guard now matches the code rustfmt
  actually produces.** `texture_desc_single_definition` demanded the marker
  comment on the *same line* as the `wgpu::TextureDescriptor {` it exempts, but
  that line runs past `max_width` at all three non-goal sites, so rustfmt 1.9.0
  (toolchain 1.98.1) moves the comment down into the literal's body and puts it
  back there on every `cargo fmt`. The two gates contradicted each other: no
  source text could satisfy both. The guard now accepts the marker on the
  literal's own line *or* as the first line of its body. Every assertion is
  unchanged - an unmarked literal still fails, the marked count is still exactly
  3, and `render/texture.rs` still holds exactly 1 definition. Latent since
  2026-08-07, when the graphics-stack upgrade reflowed the three comments; it
  surfaced only now, because until the security gate above went green the lane
  failed at `cargo audit` and never reached `cargo test`.
- **The security gate is green again**, entirely by upgrading rather than by
  ignoring: `h2` 0.4.15 → 0.4.19 (RUSTSEC-2026-0258), `chacha20` 0.10.1 → 0.10.2
  (yanked), `stable-vec` 0.4.2 → 0.4.3 (unsound) and `rustls` 0.23.43 → 0.23.45
  with `rustls-webpki` 0.103.13 → 0.103.15 (RUSTSEC-2026-0285). No RUSTSEC id
  was added to either ignore list; two stale ones were removed from both
  (quick-xml RUSTSEC-2026-0194 / -0195, fixed by quick-xml 0.41.0).
- Formatting and clippy against the pinned toolchain 1.98.1: two rustfmt hunks,
  and clippy 1.98's new `chunks_exact_to_as_chunks` allowed once at the
  workspace level with a reason (see `BACKLOG.md`).
- `scripts/windows/Build-Windows.ps1` installs cargo-audit and cargo-deny
  `--version`-pinned from `versions.env`, and no longer swallows the install
  failure or prepends a scoop shims directory that does not exist in the image.

### Removed
- 15 committed Windows build logs under `logs/windows/` (untracked, kept on
  disk), the empty README *Prerequisites*, *Roadmap* and *Acknowledgements*
  sections, and the Lorem-ipsum feature table.

## 2026-08-07

### Verified baselines (container, 32 CPUs)

**2026-08-07, winamd64, rustc 1.97.1** — `Invoke-StevedoreBuild.ps1 -MemoryGb 32`:

- Builds: debug 1m35s, profile 1m32s, release 1m12s — all three green. Release binary verified on the host: `stats --path README.md` → `Lines: 476, Words: 1905, Bytes: 20104`. (Those figures describe the README **as it stood that day**; the file has since grown — `wc -lwc README.md` measured 537/2512/24364 on 2026-09-06 — so a re-run printing bigger numbers is the tool working on a bigger file, not a regression. Compare a re-run against the README of the same date, not against this line.)
- Tests: the 8 that predate `crates/webgpu_renderer` still pass (3 integration, 1 proptest, 4 telemetry). **`kataglyphis_webgpu_renderer` is excluded from the container run** — `scripts/windows/container/Test-RustAll.ps1` passes `--exclude kataglyphis_webgpu_renderer` and logs that it did. Its test binaries exit `0xc0000135` (`STATUS_DLL_NOT_FOUND`) before `main`, because linking wgpu with the `gles` backend makes the executable import `opengl32.dll`, which Server Core does not ship. The loader resolves that import, so no runtime flag helps; without the exclusion the whole `cargo test --workspace` crashed and reported nothing. `gles` stays on purpose (OpenGL fallback for hosts without Vulkan/DX12) — run `cargo test -p kataglyphis_webgpu_renderer --locked` on a desktop Windows machine instead.

  Not a regression from the wgpu 30 upgrade. The old "8 passed / 0 failed" baseline was recorded on 2026-07-17, and the renderer crate landed on 2026-07-18 — the container test lane has therefore *never* run with that crate present. The image is Server Core with no GPU stack; a wgpu-linked binary needs graphics DLLs it does not ship.

  `Invoke-StevedoreBuild.ps1 -Test` used to fail as a whole because of this. It no longer does — the exclusion lives in `Test-RustAll.ps1`, so the container lane is green and reports 8 passed. Drop the `--exclude` once the image carries the missing DLLs.

**2026-07-17** (superseded, kept because it is what the 8-test figure refers to): builds debug 1m11s / profile 1m31s / release 1m08s; tests 8 passed / 0 failed, 1 doc-test ignored — measured before `crates/webgpu_renderer` existed.

### Packaging: what actually happens when you run it

Verified 2026-08-07 by running `Build-Windows.ps1 -SkipTests` in `:winamd64`:

- **MSIX works.** `Kataglyphis.RustProjectTemplate_2.3.4.0_x64.msix`, 51.69 MB, manifest with every token substituted. `makeappx.exe` resolves via `Resolve-WindowsSdkToolPath` to `Windows Kits\10\bin\10.0.26100.0\x64\`. The identity became `Kataglyphis.OxidANT` on 2026-09-05, so a build today writes `Kataglyphis.OxidANT_<VERSION>_x64.msix`; the old filename stands here because it is what that run actually produced. Windows treats the two identities as different apps, so an installation predating that date is not upgraded — it has to be uninstalled first, see the MSIX section of the README.
- **MSI works, but only since the WiX v4 migration** (2026-08-07). It had never produced a file. Two independent faults, both masked by the step being optional:
  1. `cargo wix -p kataglyphis_cli` looks for WXS files inside the package it was pointed at (`crates/cli/wix/`); this repo keeps its single WiX source at the workspace root. `Msi.WxsFile` had been sitting unread in the config the whole time.
  2. Even with the path fixed, **cargo-wix cannot drive this image.** 0.3.9 is its newest release and it shells out to WiX v3's `candle.exe`/`light.exe`. ANTfrastructure installs **WiX 4.0.6** as a dotnet tool — a single `wix.exe`, no candle — so it failed with *"The compiler application ('candle') does not exist at the 'C:\WiX' path"*.

  `Build-Windows.ps1` now calls `wix.exe build` directly (resolved from `$env:WIX`, then PATH) and `wix/main.wxs` is **WiX v4 schema**: `<Package>` instead of `<Product>` + inner `<Package>`, `<SummaryInformation>`, `<StandardDirectory>` instead of the `TARGETDIR` nesting, `Bitness='always64'` for `Win64='yes'`, `AllowAbsent` for `Absent`, and `<ui:WixUI>` for `<UIRef>`. `WixUI_FeatureTree` needs `-ext WixToolset.UI.wixext`, which the image already ships (4.0.4). Paths that move with the build — the binary follows `CARGO_TARGET_DIR` — go in as `-d Version= / ExeSource= / LicenseRtf=` preprocessor variables, so the WXS never assumes a `target\release` beside the workspace root.

  **If you touch this: cargo-wix is not an option again unless it gains WiX 4 support.** Check its releases before reintroducing it.

**Packaging and security steps are now `Invoke-BuildStep -Critical`, not `Invoke-BuildOptional`.** That matters because ANTfrastructure's `Invoke-BuildOptional` is `try { & $Script } catch { Write-BuildLogWarning }` and **never registers the step with the build context** — so it cannot appear in the summary at all. The pre-fix run reported **"7 steps, 7 succeeded, 0 failed (100% success rate)"** while MSI *and* the license check had failed. If you see a suspiciously perfect summary, that percentage covers only the `Invoke-BuildStep` steps; read the WARNING lines.

`cargo-deny licenses` also failed on that run (advisories, bans and sources passed) and was equally invisible. Fixed by allowing `BSL-1.0` in `deny.toml` — xxhash-rust via cubecl-common → burn; it was the only rejection.

`CARGO_TARGET_DIR` may be absolute — the in-container scripts set `C:\ct`. `Build-Windows.ps1` now handles that (`IsPathRooted`); before, `Join-Path` produced `C:\...\workspace\C:\ct\msix-staging` and MSIX died on "The filename, directory name, or volume label syntax is incorrect".

### The graphics-stack upgrade

`wgpu` 29→30, `naga` 29→30, `egui`/`egui-wgpu`/`egui-winit` 0.35→0.36, `glam` 0.30→0.33 and `pollster` 0.4→1.0 moved as one coupled set (`egui-wgpu` 0.35 pins `wgpu ^29`, 0.36 pins `^30`, so none of them could move alone). What changed, so the next person does not have to rediscover it:

- **`VertexState::buffers` is `&[Option<VertexBufferLayout>]`** — a slot can now be left unbound without shifting the ones after it.
- **`BufferSlice::get_mapped_range` returns `Result`.** Seven call sites. Only `render_to_pixels_with_format` returns `Result` and propagates; the other six are in functions whose caller has already awaited the map, so they `expect` with a message naming that invariant.
- **Presentation moved from `SurfaceTexture::present(self)` to `Queue::present(&self, texture)`.** Three sites, two of which the default Linux build never compiles (one is `cfg(wasm32)`, one is behind a GUI feature) — check them by hand or with the `feature-matrix` job.
- **`RequestAdapterOptions::apply_limit_buckets`** (new, no default): rounds reported adapter limits to coarse presets so a host exposing wgpu to *untrusted* content cannot fingerprint the machine. This renderer is the trusted application, so it is `false` — real limits, as wgpu 29 had.
- **`SurfaceConfiguration::color_space`** (new, no default): set to `SurfaceColorSpace::Auto`, the type's own default and the only value guaranteed supported for every format in `SurfaceCapabilities::formats`. Anything else (an HDR space) needs a capability check first.
- **glam 0.33 moved the camera constructors off `Mat4`** and split them by clip-space convention: `opengl` (NDC Z −1..1), `directx` (Z 0..1, Y up), `vulkan` (Z 0..1, Y down). **`directx` is the one that matches** — it reproduces the old `Mat4::perspective_rh`/`orthographic_rh`/`perspective_infinite_rh` bit for bit. That was verified by compiling both against glam 0.33.3 and comparing the matrices, not inferred from the names: the `vulkan` module is Y-**down**, and picking it would have flipped the image with no compile error. The old methods are deprecated but still present, so `-D warnings` is what forces the migration.

Guard this with the golden tests, not with the compiler: a clip-space or Y-axis mistake compiles perfectly and only shows up in pixels. See the GPU note above for how to make them actually run.

The upgrade was verified rendering-neutral: 333 tests pass, the only failure is the pre-existing instance-normal bug, and it still reports **exactly 987 differing pixels** — the same figure as before the upgrade. That number is the useful signal here; a changed clip-space or flipped Y would have moved it.

### The tract 0.22 → 0.23 migration

Dependabot offered this as `build(deps): bump tract-onnx from 0.22.3 to 0.23.4`. It is **not** a drop-in bump — it breaks in four separate ways, none of which the PR title suggests, and only `crates/inference/src/person_detection/{mod,tract_backend}.rs` are affected (the `onnx_tract` feature is off by default, so nothing else notices).

- **`SimplePlan` is gone from the prelude.** It was renamed to `RunnableModel`; the alias to use is `TypedRunnableModel`, and it is **fully applied** — `pub type TypedRunnableModel = SimplePlan<TypedFact, Box<dyn TypedOp>>`. Passing it a generic argument (the old third `TypedModel` parameter) fails with *"type alias takes 0 generic arguments but 1 generic argument was supplied"*.
- **`run` takes `self: &Arc<Self>`.** A `Box<TractPlan>` does not resolve the method at all — the error is a bare *"no method named `run`"*, which reads like a missing trait import and is not.
- **`into_runnable()` already returns an `Arc`.** So the Arc is neither ours to add nor to strip; `load_tract_model` returns `Arc<TractPlan>` and the `Backend::Tract` variant stores it directly.
- **`Tensor::as_slice` was removed.** The safe replacement is `to_plain_array_view::<f32>()`, which errors unless the storage is plain *and* the datum type matches — the same two conditions the old call checked. rustc's *"there is a method `slice` with a similar name"* suggestion points somewhere else entirely; do not follow it.

The lockfile also gains `tract-extra`, `tract-pulse`, `tract-pulse-opl`, `tract-transformers` and `typeid`. `cargo deny check licenses` passes with them (verified, exit 0) — no new `deny.toml` allowances were needed.
