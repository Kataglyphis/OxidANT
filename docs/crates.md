# The crates

One Cargo workspace. The root `Cargo.toml` is both the workspace and the root
package `oxidant`, a `cdylib`/`staticlib`/`rlib` library. Its consumers are other
repositories, so its `[lib] name` is not free to change.
The Burn demos use Flex through a [patched `burn-dispatch`](https://github.com/Kataglyphis/OxidANT/blob/develop/third_party/burn-dispatch/PATCHED.md)
that excludes the unselected legacy Torch backend from the lockfile.

| Path | Package | What it is |
| --- | --- | --- |
| `crates/core` | `kataglyphis_core` | Config, the detection type (re-exported from `kataglyphis_vision_core`), the COCO names (the synced `coco-classes.txt`), the chain-marker search, logging, and the CPUs the thread rules count (`config::usable_cpus`: the smaller of the affinity mask and the tightest cgroup v2 CPU quota up to the root, in whole CPUs; `crates/core/tests/usable_cpus.rs` replays the hub's `third_party/ANTfrastructure/shared/contracts/usable-cpus.json`). `detection_history` keeps the detections of the last hour and answers the agent's questions about them |
| `crates/telemetry` | `kataglyphis_telemetry` | What this process, the machine and its graphics card use, and the CPU time of each thread: the `--resource-log` lines and the load on the app's Profiling page. The card's figures come from NVIDIA's NVML, from amdgpu's files on Linux or from WMI on Windows |
| `crates/speech` | `kataglyphis_speech` | CPU speech to text in pure Rust: a 16-bit PCM mono WAV reader, a resampler to 16 kHz and Whisper base on candle, with the `transcribe` binary ([README](../crates/speech/README.md)) |
| `crates/ort` | `kataglyphis_ort` | The chain-built ONNX Runtime for the detector here and for AccelerANTgine's engine (Linux, Windows; Android's CPU and XNNPACK). `ort_runtime` picks the library and verifies it. The one a host links goes first (`kataglyphis_core::ort_dylib::host_links`). `device` puts a named device's provider on a session. CUDA first runs one kernel, and MIGraphX first copies to the card. `ort_plugin` registers the vendors' plugin modules by path. `session` holds the one session builder and `ModelSession`. That runs any model of float or whole-number inputs by name, one kind in a run. Several threads may run it at once; DirectML takes them in turn |
| `crates/inference` | `kataglyphis_inference` | The detector: the chain-built ONNX Runtime first, through `kataglyphis_ort` (Linux, Windows; CUDA and, on Windows, DirectML registered), tract when ORT fails and on Android. It times the devices for `auto`. The old paths `ort_ext`, `ort_plugin`, `ort_runtime` and `provider` stay |
| `crates/vision_core` | `kataglyphis_vision_core` | The detector's shared CPU half without ORT, tract or environment reads, and without dependencies: `preprocess::preprocess_frame_into` takes a strided RGB, BGR or RGBA `Frame` (row stride, 0 for packed rows, and plane offset) and refuses with a typed `PreprocessError` what it cannot read (a zero-size frame or input, a stride shorter than a row, a last row past the buffer, a size past `checked_mul`); `preprocess_frame_to_slice` writes the same into a caller's own buffer of `tensor_len` values. `decode::decode` reads every layout ModelANT names (`OutputLayout`: `xyxy_score_class`, `cxcywh_objectness_scores`, `cxcywh_scores_by_anchor`), suppresses a raw head's overlaps on the model's own boxes and cuts the rest to the frame, with a typed `DecodeError`; `postprocess::parse_yolo_like_detections` is its end-to-end half, with an x/y swap; `decode::decode_objects` then leaves one box per object ([running.md](running.md#one-box-per-object)), by `overlap::without_extra_boxes`; `Detection` and `ImageMapping` live here. Every choice comes per call: the stretch or letterbox mode and the class count. No unsafe code and no explicit panic outside its tests. `kataglyphis_inference` re-exports the modules (`person_detection::preprocess`, `person_detection::postprocess`, `person_detection::overlap`), `kataglyphis_core` the `Detection` with `area` and `iou` (`detection`) |
| `crates/vision_core_web` | `kataglyphis_vision_core_web` | `kataglyphis_vision_core` for the browser, through wasm-bindgen (`--target web`). `new Preprocessor(inputWidth, inputHeight, mode)` keeps one model input, `stretch` or `letterbox`, and its tensor buffer; its `run(frame, format, width, height, rowStrideBytes, planeOffsetBytes)` takes an `RGBA`, `RGB` or `BGR` frame and returns the `Mapping`, and `tensor` copies the NCHW tensor out as a `Float32Array`. `decode(shape, data, scoreThreshold, mapping, swapXy, classCount)` returns six numbers per detection, x1, y1, x2, y2, score and class, in frame pixels and row order, one box per object. `decodeRows` takes the same and keeps every row, as the contract's cases expect. `decodeLayout(shape, data, layout, scoreThreshold, iouThreshold, mapping, classCount)` returns the same for any layout a model's `kataglyphis.output` metadata names, a raw head's by descending score. `classNames()` gives the 80 COCO names of `crates/core`'s synced list, so a page labels boxes without the flutter_rust_bridge core. A refusal throws an `Error` whose `name` is its kind (`BufferTooShort`, `UnknownPixelFormat`, ...) and whose `message` is the Rust error's text. No threads, so no cross-origin isolation; no unsafe code of its own (it denies it, wasm-bindgen's export glue being the allowance). [testing.md](testing.md#vision_core-in-the-browser) |
| `crates/text` | `kataglyphis_text` | Language models: the chain's ONNX Runtime GenAI in process (Linux, Windows), loaded at run time and verified like ORT, or an OpenAI-compatible endpoint by URL or `backends.json` name ([text.md](text.md)). `GenaiGenerator::start` and `pull` decode a reply piece by piece for a caller that cannot hand over a callback. `app_tools` defines the tools an app of the family offers its agent |
| `crates/knowledge` | `kataglyphis_knowledge` | Questions about the user's own folders: reads PDF, Office, mail, books and text into an SQLite index, finds the passages and lets a model on this computer answer from them, with sources ([knowledge.md](knowledge.md)). The model for the search by meaning can run in it, on `kataglyphis_ort` with the `tokenizers` crate. Linux and Windows |
| `crates/knowledge_cli` | `kataglyphis_knowledge_cli` | The program `knowledge` over it, apart from `kataglyphis_cli` because that one aborts on a panic |
| `crates/text_web` | `kataglyphis_text_web` | The chat tokenizer for the browser, through wasm-bindgen: HF tokenizers and minijinja with the model's own `chat_template.jinja`. `ChatTokenizer` gives `chatIds`, `prompt`, `encode` and `decode`; a refusal throws an `Error` named `Tokenizer`, `Template` or `Messages`. On wasm32 `WebChat` adds llguidance's mask and a chat turn, `WebAgent` the agent loop, which `crates/text_web/js/text-web-agent.mjs` drives ([text.md](text.md#the-browser)). [testing.md](testing.md#the-tokenizer-in-the-browser) |
| `crates/media` | `kataglyphis_media` | GStreamer capture, the one frame sink, and the GStreamer setup that makes a package load its own plugins only |
| `crates/gui` | `kataglyphis_gui` | The wgpu camera GUI with detector overlay and the GTK4 camera GUI on Linux (`gui-gtk`); both build wherever supported by the target |
| `crates/burn_demos` | `kataglyphis_burn_demos` | The `burn_demos` binary: Burn versions of PyTorch tasks, and the detector driven through ORT ([running.md](running.md#burn--pytorch-replacement-demos)). Its own crate, so neither consumer links Burn |
| `crates/assets` | `kataglyphis_assets` | The renderer's CPU half: glTF and KTX2/Basis loading into `CpuScene` and the `Cpu*` scene types, and the one OBJ reader (`obj`: tolerant like tinyobjloader, one mesh per `usemtl` run, OBJ, `.mtl` and texture paths confined like a glTF's, the GLB the renderer opens and the arrays the bridge hands the C++ engine), without wgpu, winit or egui; it reads regular files only, and a document's buffers and images only by a relative URI inside its directory, in both loaders (`files::confined_file`: no `../` escape, symlink out or `file:` URI). It holds no unsafe code and no `unwrap`, `expect`, `panic!`, `todo!` or `unimplemented!` outside its tests (`src/lib.rs`). Both renderers take their Sun by its `CpuScene::take_sun`; `skin` poses a vertex as `forward.slang` skins it, for the tracer and `flat`, and both loaders reverse a skinned triangle that its joints mirror at rest. `instancing` reads `EXT_mesh_gpu_instancing` for both loaders. `flat` stores a repeated still mesh once when `LoadOptions::share_meshes` asks for it. `animator` samples a file's clips into node matrices, morph weights and lights for both renderers, `bounds` boxes what they move, and `rig` hands the C++ engine each moved mesh's matrices, weights, box and winding. `qem` simplifies a mesh into levels of detail, each with how far it strays from the full one, and `mesh_levels` hands them to the C++ engine beside `flat`'s meshes; `clustering` is the cruder simplifier it is measured against. `bvh` is the tracer's bounding volume hierarchy, `trace_bvh` packs it with its triangles for the C++ engine's compute shaders, and `sky_visibility` bakes with it how much sky each place in a scene sees. `pick` finds what a click meets, at the pose on screen. `edits` holds what an inspector changes of the materials and lights: the limits, which parts share a material, whether a light or the Sun shines, and the way back to the file's values. Its row table is what both editors show. `alias_table` draws an index by its weight, and `sky_table` makes the cells the path tracers draw the sky by, `emitter_table` those they draw glowing triangles by. The renderer re-exports it under its old paths (`asset::gltf_loader`, `scene::*`). `tests/assets` holds the workspace's glTF, GLB, KTX2 and OBJ fixtures; the renderer's tests, examples and embedded web scenes and the bridge's tests read them there. Its ETC2 decoding is `kataglyphis_etc2_decode` |
| `crates/etc2_decode` | `kataglyphis_etc2_decode` | The ETC2 CPU decoder for an adapter without `TEXTURE_COMPRESSION_ETC2`: an ETC2 block's texels in the individual, differential, T, H and planar modes: RGB8 and RGB8A1 (8 bytes) and RGBA8, with its EAC alpha. `kataglyphis_assets`' `bc_decode::decode_level` calls it for a stored ETC2 level. It has no dependencies, no unsafe code and no explicit panic outside its tests (`src/lib.rs`). Its own crate, so the bridge's runtime package budget counts it |
| `crates/render_core` | `kataglyphis_render_core` | The renderers' shared CPU half without wgpu, winit or egui, which the bridge links: the cloud and shadow settings, their ranges and `sanitized` (`clouds`, `shadow_settings`), the Sun's defaults, ranges and `sanitized` (`sun`), the scene viewport and its remap (`viewport`), the camera lens (`lens::perspective`), the Model tab's transform (`model_transform`), the culling `Frustum` (`frustum`), the render scale and its Auto controller (`render_scale`), the clock an animated scene plays by (`playback`), the sky computed from the air (`atmosphere`: its tables, the one the shaders read, and the Sun's light under it), the height fog's settings and what every pass reads of it (`fog`), the debug views and how far the depth one reaches (`debug_view`), the lines over the scene and the view they hold (`debug_lines`), the path tracer's denoiser per frame (`denoise`), temporal anti-aliasing's samples, reprojection and frame counts (`temporal`), the size of F12's shot and the frames whose mean it is (`shot`), the raster path, FXAA's mode, the Renderer tab's quality presets and the one an adapter's class starts at (`raster_path`, `fxaa_mode`, `quality`, `adapter_class`), the adapter list and the card a saved name finds in it (`adapter_list`), the status bar's load lines (`load_notice`), the orbit's drag and wheel (`orbit_controls`), the punctual lights' tile binning (`tile_grid`), occlusion culling's pyramid sizes and plan of a scene's draws (`occlusion`), the rule that picks a mesh's level of detail (`lod`) and `limits.slang`'s and `alpha_mode.slang`'s values, read at compile time (`shader_limits`). Like `kataglyphis_assets` it holds no unsafe code and no explicit panic outside its tests. A renderer module moves here in the change that bridges or shares it; the renderer re-exports it under its old path (`render::clouds`, `render::shadow_settings`, `render::forward::CASCADE_COUNT`, `scene::viewport`, `render::model_transform`, `render::bounds::Frustum`, `render::render_scale`, `scene::controller::DEFAULT_RADIUS_RANGE`, `render::forward::RasterPath`, `render::fxaa::FxaaMode`, `render::quality`, `adapter::AdapterClass`, `app::loader::LoadStage`, `render::tile_grid`, `render::tonemap::Tonemapper`, `render::tracer::TraceSettings`). `views` holds a scene's saved views as JSON, `flight` the path through them and `view_book` where they are kept. `scene_tools` says what the pointer does over the scene, on `screen_view` (the camera's rays and lines), `ray` and the handles of `gizmo`. `outline` says how wide the line round a picked part is and which pixels it may touch. `history` holds the steps of undo. `preferences` is the one schema of what a user may keep, as JSON, made of the settings' own types (`picture_settings`, `layout_settings`, `trace_settings` and `traced_occlusion` beside those above), `preference_book` keeps it where they ask, and `text_store` is the folder both books write to. `crates/render_core/tests/vectors/frustum_verdicts.json` holds the frustum verdicts the C++ consumer's `frustumSuite.cpp` and the renderer's `draw_cull.slang` (`crates/webgpu_renderer/tests/draw_cull_vectors.rs`) reach too |
| `crates/webgpu_renderer` | `kataglyphis_webgpu_renderer` | wgpu glTF renderer, native and wasm32/WebGPU: PBR+IBL, cascaded shadows, SSAO, bloom, skinning, animations, LOD, headless golden tests |
| `crates/observant` | `kataglyphis_observant` | The ObservANT service (cats by default): picks the camera, burns the detection boxes into the frames, streams them through `webrtcsink` and serves OmniAccelerANT's web build itself, for its Stream page ([observant.md](observant.md)). Raspberry Pi 5 runner: `scripts/linux/observant/run-producer-pi.sh` |
| `crates/esp32-protocol` | `kataglyphis_esp32_proto` | The framed USB-serial protocol OmniAccelerANT and its ESP32-S3 firmware share; `no_std`, so the firmware builds the same crate |
| `crates/esp32-protocol-web` | `kataglyphis_esp32_proto_web` | The ESP32 protocol for Web Serial: wasm-bindgen exports that frame and parse its messages as serde JSON. A board's frame carries the app's event (`kataglyphis_esp32::Event`), and `linkRules()` gives the desktop link's numbers |
| `crates/esp32` | `kataglyphis_esp32` | The USB-serial bridge to the ESP32-S3 companion board: device discovery plus a threaded serial link. Desktop only: the root package takes it on Linux, Windows and macOS. On wasm32 it has the events and the link's numbers alone, for `crates/esp32-protocol-web` |
| `crates/cli` | `kataglyphis_cli` | The CLI binary, bin target `kataglyphis_cli`: `read` / `stats --path <file>` / `gui` / `media-check`, `chat` / `embed` ([text.md](text.md#the-cli)), and `onnx-runtime` on Linux and Windows. ([packaging.md § The bin was renamed, not the lib](packaging.md#the-bin-was-renamed-not-the-lib--do-not-undo-it)) |
| `crates/cxx_bridge` | `kataglyphis_cxx_bridge` | The cxx bridge the C++ consumer links as a staticlib through Corrosion, which generates its C++ half, one file per area in the namespace `kataglyphis::oxidant::<file stem>`: `gltf.rs`'s `load_gltf_flat` and `load_gltf_flat_with` (`kataglyphis_assets::flat`'s glTF in the engine's array shape, the Sun apart, the default morph pose and each skin's rest pose baked, and beside them the clips, the unposed vertices and deltas of what they move and the `SceneAnimator` that poses it; `GltfLoadOptions`; and `load_progress_text` and `load_failed_text`, `kataglyphis_render_core::load_notice`'s status-bar lines), `settings.rs`'s `default_scene_settings`, `setting_ranges` and `sanitize` (`kataglyphis_render_core`'s, over the whole of `preferences::Preferences`) with the `PreferenceBook` that keeps them (`user_folder`, `new_preference_book`, `read_defaults`, `kept_defaults`, `save_defaults`, `forget_defaults`) and the `SettingsHistory` that lends C++ the steps of undo, `render_scale.rs`'s `default_render_scale`, `render_scale_ranges`, `render_scale_extent` and the `AutoScaler` the C++ app steers its scale with (`new_auto_scaler`, `update`), `quality.rs`'s `quality_presets`, `matching_preset` and `native_startup_preset` (`kataglyphis_render_core::quality`'s presets in the editor's order, the one a set of knobs is at, else Custom, and the one a native viewer starts at on an `AdapterClass`), `adapters.rs`'s `AdapterList` (`kataglyphis_render_core::adapter_list`'s rows and choice over the Vulkan devices), `camera.rs`'s `orbit_controls`, `zoomed_radius` and `orbit_reach` (`kataglyphis_render_core::orbit_controls`'s drag and wheel, and `framing::orbit_reach`, where a camera orbits on a scene), `animation.rs`'s `default_playback`, `speed_range` and `advanced` (`kataglyphis_render_core::playback`, the clock the C++ app steps once a frame), `frame_math.rs`'s `viewport_remap`, `lens_projection`, `model_transform`, `cloud_wind_offset`, `sun_tan_radius`, `fog_params` and `shot` (the matrices and small sums a C++ frame takes from Rust), `cascades.rs`'s `fit_cascades`, `skybox.rs`'s `load_faces`, `photo_sky_yaw`, `photo_sky_ground` and `PhotoLight` (`read_photo`, `sun`, `sky_cells` and `sky_cells_edge`: a photo's sun, and the cells the path tracer draws the rest of it by), `cloud_ambient.rs`'s `of_cubemap` and `sky_off`, `color_lut.rs`'s `load_color_table` (`kataglyphis_assets::color_lut`'s `.cube` reader), `atmosphere.rs`'s `SkyBaker` (`new_sky_baker`, `follow`, `light`, `far_air`, `texels`, `sky_cells`, `radiance` and `sky_table_size`: `kataglyphis_render_core::atmosphere`, its tables kept between frames), `temporal.rs`'s `TemporalView` (`new_temporal_view`, `begin`, `resolve`, `restart` and `skip`: `kataglyphis_render_core::temporal`, which frame it last resolved kept between frames), `debug_view.rs`'s `debug_views`, `debug_view_named`, `depth_reach` and `edge_indices` (`kataglyphis_render_core::debug_view` and `kataglyphis_assets::wireframe`), `debug_lines.rs`'s `line_sets`, `line_ends` and `CullingView` (`kataglyphis_render_core::debug_lines`), `denoise.rs`'s `DenoiseView` (`new_denoise_view`, `start`, `written` and `pass_frame`, with `denoise_passes` and `denoise_pictures`: `kataglyphis_render_core::denoise`, the last view kept between means), `light_tiles.rs`'s `TileLightBinner` (`new_tile_light_binner`, `bin`, `write_grid`: `kataglyphis_render_core::tile_grid` once a frame, its scratch kept between frames, the grid copied into the caller's slices), `trace_scene.rs`'s `build_top_level` (the root over a scene's `TraceMesh`es, which `gltf.rs` builds when `GltfLoadOptions::trace_bvh` asks), `emitters.rs`'s `place_emitters` (the glowing meshes where they stand, which the C++ path tracer draws light from; `gltf.rs` brings their triangles' cells), `occlusion.rs`'s `hi_z_levels` and `plan_draws` (`kataglyphis_render_core::occlusion`: the depth pyramid's sizes, and a scene's draws as runs of one pipeline state in merged buffers), `lod.rs`'s `lod_row`, `lod_view` and `pick_level` (`kataglyphis_render_core::lod`: the level a mesh is drawn at, for the levels that `GltfLoadOptions::level_chains` brings), `particles.rs`'s `ParticleClock`, `particle_sparks`, `particle_smoke`, `particle_ranges` and `particle_sort` (`kataglyphis_render_core::particles`: the emitters, a step's births and uniforms, and the sort's dispatches) and `diagnostics.rs`'s `oxidant_version` and `take_log_records` (what the calling thread's calls logged), `views.rs`'s `ViewBook` and `load_view` (a scene's saved views and the flight through them), and `scene_tools.rs`'s `SceneTools` (the pointer over the scene, which `gltf.rs`'s `ScenePicker` tells what a click met). Every bridged function is one `guarded()` call (`kataglyphis_bridge_support`'s), which `crates/cxx_bridge/src/contract.rs` checks, as it checks that every workspace crate in its `[dependencies]` forbids unsafe code and denies the clippy panic lints; `[profile.bridge]` lets it catch a panic outside Debug. A caught panic is an error value (`ok == false`) from the loader's calls, and from the settings, render-scale, quality, camera, parity and diagnostics calls, which report no error, their type's zero value (`nothing`). Its own crate, so the engine links neither GStreamer, ORT nor wgpu; of the workspace it links `kataglyphis_assets` (and through it `kataglyphis_etc2_decode`), `kataglyphis_render_core` and `kataglyphis_bridge_support` only |
| `crates/bridge_support` | `kataglyphis_bridge_support` | What both C++ bridges share. `guarded()` runs one bridged call and turns a panic into the call's fallback value. `log_records` keeps the records a bridged call logs on its thread until the engine takes them. `contract` holds the source checks `crates/cxx_bridge/src/contract.rs` and `crates/accel_bridge/src/contract.rs` run. No unsafe code and no explicit panic outside its tests |
| `crates/accel_bridge` | `kataglyphis_accel_bridge` | The cxx bridge for AccelerANTgine's C++ engine, a staticlib to link through Corrosion, as BeschleunigerBallett links its own. It has one file per area, in the namespace `kataglyphis::oxidant::accel::<file stem>`. `session.rs` is the engine's ONNX Runtime session on `kataglyphis_ort`. `open` takes one of the engine's providers. A failure says which step refused and leaves nothing open. `run` borrows the engine's inputs, and its `Outputs` stay where ONNX Runtime wrote them. The rest are the names, the declared shapes, the metadata and the profile. `host_links`, `provider_available`, `register_plugin` and `shipped_threads` need no session. `text.rs` drives `kataglyphis_text`'s GenAI generator: `new_text_generator`, `initialize` with the engine's `ExecutionProvider` (XNNPACK, DNNL and the NPUs are refused before the library loads), `start`, `next_piece`, `cancel_handle` and `cancel`, plus `genai_available` and `text_intra_op_threads`. A failed load keeps the model loaded before. A pull runs on the caller's thread: it gives the answer's next text, and a last piece with the whole answer, the figures and every token id. After a late `</think>` the answer is shorter than the pieces, as the think split has it. A cancel ends the generation at the next pull, before its next token. A failure carries the C ABI's status (the engine's `TextGenError` plus one), OxidANT's sentence and GenAI's own words, which stay empty for a refusal of OxidANT's own. `vision.rs` is the engine's detector maths on `kataglyphis_vision_core`: `tensor_len`, `preprocess` into the engine's own buffer, `decode`, `layout_from_metadata` and `coco_class_name`. `diagnostics.rs` has `oxidant_version` and `take_log_records`. Text from C++ arrives as UTF-8 bytes, and every bridged function is one `guarded()` call. The crate denies unsafe code: the glue cxx generates for each bridge module is its one allowance. The crates it links may hold unsafe FFI, as `kataglyphis_ort` and `kataglyphis_text`'s GenAI binding do. `crates/accel_bridge/src/contract.rs` checks all of it |
| `crates/probes` | `kataglyphis_probes` | Timing spans of each camera frame (capture, texture push, preprocess, model, postprocess, publish) for the app's Profiling page. It records only under debug assertions, which the root `Cargo.toml` keeps on for this crate alone in `--profile profile`; every other build compiles it to nothing, and `src/api/profiling.rs`'s marker is empty there. No dependencies and no unsafe code |
| `crates/py_bridge` | `kataglyphis_py_bridge` | What OrchestrANT's PyO3 module `orchestrant._oxidant` calls, as plain Rust (the bindings are OrchestrANT's `native/`, since no crate here has a feature). `detect.rs` loads `PersonDetector` on a named device, `devices()` listing `auto`, this target's ORT devices and `tract`: a named ORT device runs or fails, and only `auto` falls back to tract with ORT's reason. `text.rs` pulls `GenaiGenerator` piece by piece with a cancel token any thread reaches, and `endpoint` asks a server instead. `agent.rs` runs the agent loop over either with the caller's tools and tells each event as JSON; `history.rs` answers its question about past detections. `models.rs` lists, finds and downloads the models of `resources/models/llm.lock`; `esp32.rs` queues the ESP32-S3-EYE link's events, flattened under the app's `Esp32Event` names, for polling. `picture.rs` reads a photo's file on Android alone, whose Python has no OpenCV. No unsafe code |
| `src/` | `oxidant` | The root package: the flutter_rust_bridge surface for OmniAccelerANT (`src/frb_generated.rs`, `src/api/{agent,esp32,knowledge,onnx,profiling,simple,speech,text,text_models,webcam}.rs`, `src/knowledge_host/`, `src/webcam_engine.rs`, `src/profiling_load.rs`, `src/session_slot.rs`) |
| `tests/` | | The CLI's integration tests ([testing.md](testing.md#where-the-suites-live)) |
| `third_party/tract-linalg` | `tract-linalg` | Vendored, with one `build.rs` line changed so the x86_64 MSVC build works with clang-cl as `CC`, routed in the same way. Temporary: its `PATCHED.md` holds the upstream report and how to remove it |
| `third_party/burn-dispatch` | `burn-dispatch` | Vendored without its optional `burn-tch` dependency, whose `tch`/`torch-sys`/`zip 0.6.6` chain locked Zstd crates with RustSec advisories although nothing enables Torch; selecting `tch` is a compile error. Temporary: its `PATCHED.md` holds the checksum, the lockfile change and how to remove it |
| `third_party/instant` | `instant` | Not the published crate: a two-line shim that re-exports web-time's `Instant` for llguidance's `wasm` feature, since `instant` is unmaintained (RUSTSEC-2024-0384). Its `PATCHED.md` says when to drop it |

## No features: the target decides

**No crate has a Cargo feature, and none may get one.** Everything is built where the target
can run it, chosen by `cfg(target_os)` and the root's `cfg(desktop)` (Linux, Windows, macOS):

| Target | Built | What it carries |
| --- | --- | --- |
| Linux (x64, arm64, riscv64), Windows (x64, arm64) | The whole workspace | tract and the chain ORT (CUDA registered, DirectML on Windows), GStreamer capture, the webcam engine, the wgpu GUI, the ESP32 bridge, the burn demos; Linux also builds GTK4 |
| `aarch64-linux-android` (Cargokit) | `oxidant` and what it depends on | The detector on tract; the webcam and ESP32 calls answer that the target has neither |
| `wasm32-unknown-unknown` (the web build) | `oxidant` and what it depends on | No detector: tract builds there, but the model is loaded from a file and the web has no file system, so it would add 15 MB of wasm that cannot run. The detection, webcam and ESP32 calls answer that |

Every dependency is unconditional or `[target.'cfg(...)'.dependencies]`, so a `--features` on the
command line fails.

## System dependencies

| Target | Needs |
| --- | --- |
| Linux and Windows | GStreamer's development files, source-built into `/opt/gstreamer` in the image; the chain ORT at run time; GTK4 >= 4.10 on Linux |
| `aarch64-linux-android` | The NDK; no GStreamer, serial port or chain ORT exists there |
| `wasm32-unknown-unknown` | The wasm target |

- The family image carries every library; do not install a distro `libgstreamer*-dev` there, since the
  image purges them. A plain Ubuntu host does need them ([getting-started.md](getting-started.md)).
- ORT is `load-dynamic` everywhere. pyke's `download-binaries` (with `openssl-sys`) is banned, and
  `scripts/linux/check-ort-chain-only.sh` fails it.
- `crates/core/src/ort_dylib.rs` finds the chain ORT: `ORT_DYLIB_PATH`, the exe's directory and its
  `lib/`, `$env:ONNX_ROOT\bin` or `ORT_LIB_LOCATION`, then `/usr/local/lib/onnxruntime-cpu/lib`. It never
  loads a bare name, and it refuses a file without the chain's source path.
- tract is the fallback: a failed ORT load warns `Falling back to tract: <ORT's reason>`
  ([running.md](running.md)).
- The camera GUI's wgpu has no GL backend, since `opengl32.dll` is missing in Windows Server Core
  ([testing.md](testing.md#on-windows-the-renderers-tests-run-outside-the-container)).

## Consumers

[OmniAccelerANT](https://github.com/Kataglyphis/OmniAccelerANT),
[BeschleunigerBallett](https://github.com/Kataglyphis/BeschleunigerBallett),
[OrchestrANT](https://github.com/Kataglyphis/OrchestrANT) and
[AccelerANTgine](https://github.com/Kataglyphis/AccelerANTgine) build this repository as a submodule, so a
rename goes into each of them. The hub lists
[who uses whom](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/repository-family.md#who-uses-whom)
for the whole family. What each one names here, file by file:

- OmniAccelerANT builds the root package through flutter_rust_bridge: Cargokit, its podspecs and the
  committed `frb_generated.dart` loader stem. Its Stream page uses `crates/observant`.
- BeschleunigerBallett imports `crates/cxx_bridge` through Corrosion in its `CMakeLists.txt`:
  `corrosion_import_crate(MANIFEST_PATH ../third_party/OxidANT/Cargo.toml CRATE_TYPES staticlib CRATES
  kataglyphis_cxx_bridge)`, then `corrosion_add_cxxbridge(oxidant_bridge ...)` over the bridge files.
  There is one file per area: `crates/cxx_bridge/src/gltf.rs`, `crates/cxx_bridge/src/settings.rs`, `crates/cxx_bridge/src/render_scale.rs`, `crates/cxx_bridge/src/quality.rs`,
  `crates/cxx_bridge/src/camera.rs`, `crates/cxx_bridge/src/frame_math.rs` and `crates/cxx_bridge/src/diagnostics.rs`, each in the C++ namespace `kataglyphis::oxidant::<file stem>`.
  The package name, the staticlib and those file names are part of that build. Its non-Debug builds
  select `[profile.bridge]`. The bridge is its own crate because the root package links GStreamer and the
  ORT loader, which the engine would otherwise link and ship for one function. It also runs
  `crates/webgpu_renderer`'s test suite with its own `run-cargo-tests.sh`. Its docs site publishes the web demo that
  `scripts/linux/webgpu-demo-site.sh` builds here.
- OrchestrANT uses `crates/py_bridge` (`kataglyphis_py_bridge`) for OmniAccelerANT's two tasks and devices
  in Python. Its PyO3 module `orchestrant._oxidant` (OrchestrANT's `native/`) calls it through a path
  dependency on the submodule. `devices()`, `Detector`, `Generator` and `Board` are OrchestrANT's API, and
  the module's own lock starts from this one. A path dependency brings no patch along. So the module's
  manifest names the folder `third_party/tract-linalg` in a patch entry of its own.
- AccelerANTgine imports `crates/accel_bridge` (`kataglyphis_accel_bridge`) through Corrosion. Its text generation, its
  detector maths and its ONNX Runtime sessions come from here. The files are `crates/accel_bridge/src/session.rs`,
  `crates/accel_bridge/src/text.rs`, `crates/accel_bridge/src/vision.rs` and `crates/accel_bridge/src/diagnostics.rs`.
  Their C++ namespace is `kataglyphis::oxidant::accel::<file stem>`. The crate holds no unsafe code of its own. It links
  `crates/ort` and `crates/text`, whose bindings are unsafe FFI. `guarded()` and the per-thread log records of both
  bridges live in `crates/bridge_support`.

## The WebGPU renderer

`crates/webgpu_renderer` runs natively (Vulkan/DX12/Metal) and in the browser (wasm32 +
WebGPU); its features, demos and tests are in its
[README](../crates/webgpu_renderer/README.md). OxidANT owns the WebGPU Slang entry points
and shared mathematics under `shaders/`; BeschleunigerBallett consumes the mathematics
from its recorded OxidANT pin and owns its Vulkan-specific stages. Fresh output is
checked against committed WGSL, `histogram.wgsl` included. See
[shaders.md](shaders.md) for regeneration and ownership.

## Literature

The shading references behind the renderer's metallic-roughness BRDF (GGX, Smith,
Fresnel-Schlick, multiple-scattering compensation) and its split-sum image-based lighting:

- [Real Shading in Unreal Engine 4](https://blog.selfshadow.com/publications/s2013-shading-course/karis/s2013_pbs_epic_notes_v2.pdf) (Karis)
- [Physically Based Shading at Disney](https://blog.selfshadow.com/publications/s2012-shading-course/burley/s2012_pbs_disney_brdf_notes_v3.pdf) (Burley)
- [Understanding the Masking-Shadowing Function in Microfacet-Based BRDFs](https://hal.inria.fr/hal-01024289/) (Heitz)
- [Practical multiple scattering compensation for microfacet models](https://blog.selfshadow.com/publications/turquin/ms_comp_final.pdf) (Turquin)
- [Physically Based Rendering, microfacet models](https://pbr-book.org/3ed-2018/Reflection_Models/Microfacet_Models)
- [Real-Time Rendering](https://www.realtimerendering.com/)

## Where the renderer's design documents live

This repo owns the renderer, its code and its design pages. Four pages describe both renderers
and live in BeschleunigerBallett.

| Document | Owner |
| --- | --- |
| `renderer-bounds-invariant.md` | **here**, `crates/webgpu_renderer/docs/` |
| `webgpu-renderer-roadmap.md` | **here**, `crates/webgpu_renderer/docs/` |
| `webgpu-gltf-rust-plan.md` | **here**, `crates/webgpu_renderer/docs/` |
| `tracer.md` | **here**, `crates/webgpu_renderer/docs/` |
| `particles.md` | **here**, `crates/webgpu_renderer/docs/` |
| `gpu-golden-testing.md` | stays in BeschleunigerBallett |
| `model-loading.md` | stays in BeschleunigerBallett |
| `shader-sharing.md` | stays in BeschleunigerBallett |
| `webgpu-srgb-audit.md` | stays in BeschleunigerBallett |

**The two halves are referenced differently, on purpose.** The three that live here
are referenced by relative path: `docs/<name>.md` from `crates/webgpu_renderer/README.md`,
and relative to the file in code, `../docs/…` in `crates/webgpu_renderer/src/lib.rs` and `../../docs/…` twice
in `crates/webgpu_renderer/src/render/bounds.rs` (the docs cross-reference gate resolves a bare `docs/…` in code
from the repo root). Those paths resolve in every checkout, standalone or as a submodule
([Consumers](#consumers)). The four in BeschleunigerBallett are absolute URLs
(`https://github.com/Kataglyphis/BeschleunigerBallett/blob/develop/docs/<name>.md`) for
the same reason, and must stay absolute.

## Large tracked files

One large file is tracked deliberately, not in git-lfs; `large-files.allow` freezes it
for the hub's `large-files` gate. A checkout from before the family's history rewrite follows
[§ *After a history rewrite*](../third_party/ANTfrastructure/docs/adopting-in-a-new-project.md#after-a-history-rewrite).

| File | Size | Why it is tracked |
| --- | --- | --- |
| `images/Rust.webp` | ~2 MiB | The README hero image, rendered by GitHub |

**Models are data, not code, and are never tracked.** The detector is DEIM-D-FINE-N
(Apache-2.0), built from its pinned upstream and released by [ModelANT](https://github.com/Kataglyphis/ModelANT).
`resources/models/models.lock` names each file with its URL and SHA-256, and
`scripts/linux/fetch-models.sh` (Windows: `scripts/windows/Get-Models.ps1`, the *Fetch
Models* build step) puts them beside it, its license and notice included. Both only run the
hub's [`fetch-data-lock.py`](../third_party/ANTfrastructure/docs/data-repositories.md#the-hubs-fetcher)
on that lock, so Windows needs `python` on `PATH`, as both Windows images have
it. A checked copy waits in `KATAGLYPHIS_MODEL_CACHE`, else `~/.cache/kataglyphis-models`
(Windows: `%LOCALAPPDATA%\kataglyphis-models`), so only the first run needs the network. A new
model goes into ModelANT first, and only the lock changes here: the Rust crate compiles the
`.onnx` row into `MODEL_FILE`, `scripts/linux/lib/models-lock.sh` reads it for packaging, and
`scripts/windows/Get-ModelLockFile.ps1` and `scripts/windows/check_gpu_detector_parity.py` go through
[the hub's readers](../third_party/ANTfrastructure/docs/data-repositories.md#names-from-the-lock).
The larger detector has its own `crates/inference/models/detector-m.lock`, because every row of `models.lock` is packaged.
Whisper base has `resources/models/speech.lock`, from OpenAI's own repository: an app fetches it on request
([README](../crates/speech/README.md#model-files)).
The model for the search by meaning has `resources/models/meaning.lock`, apart from `llm.lock`, whose models talk
([knowledge.md](knowledge.md#the-model-for-meaning-inside-the-program)).
`test-models-lock.sh` fails a second tracked file that names the model outside tests and docs.

**Scenes are data too.** `resources/scenes/scenes.lock` pins AssetANT's two Colosseum archives,
the glTF the native viewer opens and the lighter GLB the browser demo fetches. It pins that demo's sky too.
`fetch-models.sh --scenes` (Windows: `Get-Models.ps1 -Scenes`) unpacks each beside the lock, and
nothing packages them. The viewer's lookup order: [`running.md`](running.md#the-webgpu-viewer-and-its-scenes).

**One owner per fact.** The 80 class names are the hub's `coco-classes.txt`, copied to
`crates/core/src/coco-classes.txt` and held there by the lint gates' shared-config check; refresh
the copy with `sync-shared-config.sh --write`, never by hand. `kataglyphis_core::provenance` owns
the chain-marker search ORT and GenAI share, and only `crates/media` makes the frame sink
(`kataglyphis_media::frame_sink`).

**Nothing new joins them.** `.gitignore`'s *Large binaries* block excludes model weights,
video, packaging artefacts, archives and signing material. A file kept despite it gets a
negation rather than a narrower pattern, so the rule still bites if the file is moved or
renamed (e.g. `!/resources/models/models.lock`). If another large file really is
necessary, add it to the table above in the same commit that force-adds it. Build outputs
(`/target`, `/debug`, `/profile`, `/release`, `logs/`) are ignored and never committed.
