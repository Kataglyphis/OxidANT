# Running

Every build carries everything its target can run, with no features to name
([crates.md § No features](crates.md#no-features-the-target-decides)); the system libraries:
[crates.md § System dependencies](crates.md#system-dependencies).
ObservANT, the cat cam service, has its own page: [observant.md](observant.md).

## The CLI

The CLI is its own package, not the root one, so `cargo run` needs `-p kataglyphis_cli`:

```bash
cargo run -p kataglyphis_cli -- read --path README.md
```

## The camera GUI with ONNX detection (wgpu)

```bash
cargo run -p kataglyphis_cli -- gui
```

The detector runs on the chain-built ONNX Runtime, loaded at run time; nothing is
downloaded at build time. When ORT cannot load, it says why in a warning and runs on tract
instead (`KATAGLYPHIS_ONNX_BACKEND=tract` picks tract, `ort` refuses the fallback). The only
ORT it may load is the family's chain build (owner rule 2026-09-23): inside the images
`$env:ONNX_ROOT\bin\onnxruntime.dll` (Windows) or `/usr/local/lib/onnxruntime-cpu/lib`
(Linux), found automatically; anywhere else, stage it (on Windows plus `DirectML.dll` and
`onnxruntime_providers_shared.dll`) next to the exe or in its `lib/`, or point
`ORT_DYLIB_PATH` at it. There is no fallback to the `onnxruntime.dll` Windows ships in
System32, and a file that is not the chain build (a pip wheel's, a GitHub release's) is
refused at load time. Every package carries the chain copy: the Windows bundle
(`dist\windows-<x64|arm64>\bundle`), MSIX and MSI, and the Linux tarball, `.deb`, AppImage
and flatpak.

The `onnx-runtime` subcommand (Linux and Windows) prints the path of the ONNX Runtime the
exe loaded, without starting the GUI, or fails when no chain ORT loads. Both Windows lanes
run it on the packaged exe, the Linux lanes on every package:

```bash
cargo run -p kataglyphis_cli -- onnx-runtime
```

The GUI captures through `kataglyphis_media`'s session, as the app's engine does, at the camera's own size: its
GStreamer elements are created by name (`mfvideosrc`, else `ksvideosrc`, `autovideosrc` or `v4l2src`, then
`videoconvert`, `videoscale`, the frame sink), and a camera that ends, fails or sends nothing for 10 s ends the
window with that reason. Every package carries their plugins in `lib/gstreamer-1.0/` (Windows:
`Build.GStreamerPlugins` in
`scripts/windows/Build-Windows.config.psd1`; Linux: `plugins` in
`scripts/linux/package-linux.sh`; how: [ci.md](ci.md#lanes)).
The `media-check` subcommand builds that pipeline without starting it, so with no camera
and no window, and prints the plugin file behind each element:

```bash
cargo run -p kataglyphis_cli -- media-check
```

ONNX inference uses the CPU by default. To request a GPU execution provider, set
`KATAGLYPHIS_ORT_DEVICE` before starting the application:

```bash
# PowerShell
$env:KATAGLYPHIS_ORT_DEVICE="cuda"
cargo run -p kataglyphis_cli -- gui --backend dx12

# bash
KATAGLYPHIS_ORT_DEVICE=cuda cargo run -p kataglyphis_cli -- gui --backend vulkan
```

CUDA first runs one kernel on the card. On a card the images' ONNX Runtime has no kernel for
(older than an RTX 20xx, or an A100), `cuda` fails and names the card and its compute capability. `auto` moves on,
to the CPU in the end. An NVIDIA package defaults to `cuda`, so such a card sets `cpu` or `auto`.
`auto` times DirectML on Windows, or CUDA and MIGraphX on Linux, against the CPU on an empty picture and takes the
fastest. It keeps the answer in `kataglyphis/auto-device` in the user's cache directory and times again when the cards,
the model, ONNX Runtime or the version changes. Delete the file to time again. On Android `auto` stays XNNPACK, untimed.

On an AMD card under Linux the first start compiles the model, which can take ten minutes. The result stays in
`kataglyphis/migraphx` beside that file, and later starts load it.

To check the selected ONNX Runtime and device without a camera, run `oxidant onnx-check`.
It loads the configured model and runs one synthetic frame. Set
`KATAGLYPHIS_ORT_DEVICE=cpu` to check CPU inference in a GPU package.

Flutter consumers detect any class through `detect_rgba(rgba, width, height, classes)`: the
default model, scores from 0.25, and only the given class ids (empty keeps every class).
`detector_labels()` returns the class names at their ids, and `default_score_threshold()` the
0.25 a slider starts at (hub CON235). `detector_latency_json(rgba, width, height, runs)` times
`runs` such detections after five untimed ones and returns `{"p50_ms":..,"p95_ms":..}`, the line
OmniAccelerANT's `--detect-latency` prints. `WebcamStreamConfig.classes` filters
the live stream the same way, and each `DetectionEvent` names its `backend` (`ort` or `tract`)
and `execution_provider` (`cpu`, `xnnpack`, `cuda`, ...). `detect_persons_rgba` and
`start_webcam_inference` stay; the person filter is `classes: [0]`.
`stop_webcam_inference()` only asks: it returns at once on Dart's UI thread, the session ends on a
thread of its own, and the next start waits until the camera is free.
`detection_history(window_ms, max_recent)` is the agent's read tool over the stream.
It counts each class over the window, in one-second buckets for up to an hour.
It returns the newest boxes with their time, and the engine that ran them.
It lives in memory for one app run, up to 1 h. It spans webcam sessions. A restart empties it.
The inference worker writes it, never the texture path.
`clear_detection_history()` forgets it.
`webcam_status()` says whether the stream runs, its engine, its rate and its latest frame.
`inference_devices()` lists this target's ORT devices: `name`, `kind` (`cpu` or `gpu`), the card's name in `adapter`,
`loads` and a `reason`. It runs one `Relu` per device, no model, once per process.
`npu` is a kind too, for later: no provider here runs on an NPU yet, so no entry has it.
A host with several graphics cards has an entry for each: the plain name is the default card, `cuda:1`, `tensorrt:1` or `directml:0`
another one. Every place that takes a device name takes these ([§ Which card a number names](#which-card-a-number-names)).
With a GPU stack that takes seconds, so a settings page calls it, never a stream's start.
`WebcamStreamConfig.device` takes such a name or `auto`, the Dart default.
`auto` is `KATAGLYPHIS_ORT_DEVICE` when set, else the package's own device.
Without either, it is the faster of DirectML and the CPU on Windows, and the CPU elsewhere.
A named device that cannot load fails the start with `ProviderUnavailable`.

Desktop Flutter consumers can call `profile_person_detection` through the Rust
bridge to run the same detector on a synthetic frame and receive the completed
ORT profile path. It uses `KATAGLYPHIS_ORT_DEVICE`; inspect the profile's model
node providers to establish where inference ran. The call requires Linux or
Windows and propagates model and provider errors. Regenerate the matching Dart
bindings when updating a consumer to this Rust bridge: the bridge rejects
different Rust and Dart content hashes at startup.

Optional environment variables:

- `KATAGLYPHIS_ONNX_MODEL` – path to the ONNX model. Unset, the app takes
  `resources\models\deim_dfine_n_coco.onnx` beside its exe, where the portable bundle,
  the MSIX and the MSI all put it. Next comes the same path in `data` beside the exe, as in a
  Flutter bundle on Linux. Last comes the checkout's
  `resources/models/deim_dfine_n_coco.onnx`, a path fixed at compile time. Models are
  not tracked: `scripts/linux/fetch-models.sh` (Windows: `scripts/windows/Get-Models.ps1`)
  downloads what `resources/models/models.lock` names and checks its SHA-256
- `KATAGLYPHIS_ONNX_BACKEND` – `tract` or `ort` (default: automatic)
- `KATAGLYPHIS_ORT_DEVICE` – `cpu` | `auto` | `cuda` | `tensorrt` (x64, arm64 Linux) | `migraphx` (Linux) | `directml` (Windows) |
  `xnnpack` | `dnnl` | `spacemit` (riscv64 Linux) | `qnn` (arm64 Windows and Linux), or a further card as `cuda:1`; default: `cpu`. Every value but `cpu` and `auto` names one provider: when it
  is missing or cannot load, the load fails with `ProviderUnavailable`, never a CPU session.
  The chain ONNX Runtime builds XNNPACK on every arch and DNNL on x86_64 only, so `dnnl` is
  `ProviderUnavailable` on arm64. A host without oneDNN's library (`libdnnl.so.3`, on Windows `dnnl.dll`
  beside ONNX Runtime) gets the same answer on x86_64.
- `KATAGLYPHIS_PACKAGE_ORT_DEVICE` – read at build time only: the device of a package with one provider, such as `cuda`.
  It is the default of `KATAGLYPHIS_ORT_DEVICE`, which then takes only this device, a card of it, `cpu` and `auto`.
  An app asks `check_ort_device()` at its start. The answer is the refusal as text; no library is loaded
- `KATAGLYPHIS_DIRECTML_DEVICE_ID` – optional non-negative Windows DXGI adapter index for DirectML; unset uses ONNX Runtime's default GPU selection
- `KATAGLYPHIS_ORT_THREADS` – ONNX Runtime's intra-op threads (default: the usable CPUs but one, 1 to 8, the
  family's rule since 2026-11-15; `0` keeps ORT's own one per core). A usable CPU is in the affinity mask and
  within the cgroup's CPU quota: a container started with `--cpus 3` on a Pi 5 has 3, not 4
- `KATAGLYPHIS_ORT_SPIN` – `0` stops idle ONNX Runtime threads spin-waiting for the next run
  (default: ORT's, spinning); for inference at a capped rate, so the cat cam sets it itself
- `KATAGLYPHIS_PREPROCESS` – `letterbox` | `stretch` (default: `stretch`). A model that names
  the other one in its metadata (`kataglyphis.preprocess`) is refused at load, and so is one whose
  `kataglyphis.output` is not `xyxy_score_class`, the one layout this detector decodes: either
  would give wrong boxes on every frame. A model that carries neither key loads as before.
- `KATAGLYPHIS_SWAP_XY` – set to `1` if the model output swaps X and Y (default: `0`)
- `KATAGLYPHIS_SCORE_THRESHOLD` – detection score threshold (default: `0.25`, the family's one default)
- `KATAGLYPHIS_INFER_EVERY_MS` – minimum interval between inference requests in ms (default: `0`: the next frame goes out as soon as the previous result is back)

GPU inference notes:

- The inference crate's `[package.metadata.kataglyphis].ort-devices` lists the GPU
  devices its source supports. Consumers can check it before enabling a device; the
  marker does not prove that the installed ONNX Runtime or hardware supports it.
- `cuda` requires NVIDIA drivers, compatible CUDA/cuDNN runtime libraries and a
  chain-built ONNX Runtime with the CUDA provider. That provider is a plugin beside the runtime.
- `tensorrt` runs the model on NVIDIA's TensorRT, through the plugin `libonnxruntime_ep_tensorrt.so`
  (on Windows `onnxruntime_ep_tensorrt.dll`). It comes from `$ORT_TENSORRT_EP_ROOT/lib`, on Windows from the root
  itself, or lies beside ONNX Runtime. The hub's `:latest-nvidia` (amd64) and `:winamd64-nvidia` images set the variable.
  The host also needs an NVIDIA driver, CUDA and TensorRT 11. No package carries the plugin, and an NVIDIA package
  refuses the name. Without the plugin the load fails with `ProviderUnavailable: TensorRTPluginExecutionProvider`, which
  names the file and the variable. TensorRT builds an engine for the model at every load, so a start takes longer than
  with `cuda`, and `auto` never picks it. Not run on a card yet: [BACKLOG.md](../BACKLOG.md).
- `directml` uses the DirectML provider on Windows. It supports GPUs from multiple vendors.
- `migraphx` (Linux) runs on AMD's plugin module `libmigraphx-ep.so`; the chain ONNX Runtime has
  no MIGraphX provider of its own. It needs an AMD GPU and the ROCm/MIGraphX runtime on the host.
  The module is taken from `$ORT_AMDGPU_EP_ROOT/lib` when that variable is not empty (the
  `:latest-rocm` image); a root without the module is an error, never a fallback. With the variable
  empty or unset it comes from the directory of the loaded ONNX Runtime library, where an AMD package
  carries it. The policy is the hub's `ort_plugin_eps.rs`. It is registered once per process under the
  name `MIGraphX`, or a registration another library of the process made is used.
  AMD's module takes that name as its provider name, so an ONNX Runtime profile should say
  `MIGraphX` too; on the RX 9070 XT it does (2026-11-25). A missing module, a failed
  registration and a module that lists no device are each `ProviderUnavailable: MIGraphX` with
  the paths tried or ONNX Runtime's reason. Before the registration four bytes are copied to the
  GPU in a child process; the load fails with `ProviderUnavailable` if that takes over
  30 seconds, as it does under WSL on an RX 9070 XT beside processor graphics with ROCm 10.2's own `librocdxg`.
  ANTfrastructure's [linux-amd-wsl.md](../third_party/ANTfrastructure/docs/linux-amd-wsl.md)
  has the fix. Not run on a card yet: [BACKLOG.md](../BACKLOG.md).
- `spacemit` runs a model on the AI cores of a SpacemiT K3, through SpacemiT's plugin. The module comes from
  `$ORT_SPACEMIT_EP_ROOT/lib`, which the hub's riscv64 image has, or lies beside ONNX Runtime. Its folder also needs
  `libspacemit_core.so.2` and `libspert.so.1`. `auto` never picks it. The plugin brings its own workers. So
  ONNX Runtime's pool has one thread, and `KATAGLYPHIS_ORT_THREADS` has no effect.
- `qnn` runs a model on the NPU of a Snapdragon, through Qualcomm's plugin. The plugin comes from `$ORT_QNN_EP_ROOT` or lies
  beside ONNX Runtime. A float32 model needs no change. The first load compiles it. That takes 9 s for the detector on a
  Snapdragon X. The result stays in the user's cache folder, in `kataglyphis/qnn`. Later loads take 0.25 s. `auto` times the NPU
  on Windows. On Linux nobody ran it yet.
- These options select an execution provider; they do not install its libraries.
  The current CPU packages do not include the GPU runtime closure.
- `auto` takes the fastest device and leaves out one whose registration, session creation
  or run fails. An explicit GPU request fails instead
  of silently switching to tract if the provider cannot be registered. ORT may
  still execute unsupported model operators on its CPU provider. An explicit GPU
  request cannot be combined with `KATAGLYPHIS_ONNX_BACKEND=tract`.
- Provider registration alone does not prove that inference ran on a GPU; verify
  it on a supported device with the vendor's monitoring tools.

The overlay shows FPS, inference latency, CPU/RSS and a CPU history, and inference
can be toggled from it.

### One box per object

The model often boxes one animal twice. A box goes when it overlaps a better box of its class by more than half (IoU above
0.5, `kataglyphis_vision_core::overlap`). The app, the browser's `decode`
and `decodeLayout`, ObservANT, the CLI, the GUI, the Python bridge and AccelerANTgine all do it. A raw head's boxes are
suppressed in its decode instead, by the caller's own limit. The decode before it keeps every row, as ModelANT's contract asks.

A program with box rules of its own applies them first. ObservANT takes every box (`infer_every_box`). It drops those over
`max_box_area` and on spots marked "not a cat", then the extra ones. In the other order, a false box over the whole picture
removes the cat's own box. The limit then drops the false box too, and nothing is left.

Measured at score 0.25 on the 50 labelled photos of the next section, N / M:

| A box goes when | Cats found | False boxes | Labelled cats with a box of any animal class |
| --- | --- | --- | --- |
| never | 30 / 38 | 16 / 12 | 42 / 44 |
| it shares over 0.5 of the area the two cover together | 30 / 38 | 12 / 8 | 42 / 44 |
| over 0.9 of the smaller box is shared | 30 / 37 | 12 / 6 | 39 / 43 |

Measured against the smaller box, one box round two animals removes each animal's own. The limit 0.5 lies between two real
cats, one behind the other (0.47, ModelANT's `two_cats.png`), and the weakest second box (0.53, the app's example picture).
A sure box round two animals can still remove one of theirs, if that one fills more than half of it.

### The larger detector

The packages carry DEIM-D-FINE-N, and it stays the default. DEIM-D-FINE-M finds more cats and takes fewer other
animals for one, but needs about six times the computing time. Fetch it and name it:

```bash
scripts/linux/fetch-models.sh --detector-m   # Windows: scripts\windows\Get-Models.ps1 -DetectorM
export KATAGLYPHIS_ONNX_MODEL="$PWD/crates/inference/models/deim_dfine_m_coco.onnx" KATAGLYPHIS_SCORE_THRESHOLD=0.5
```

The CLI and the camera GUI read `KATAGLYPHIS_ONNX_MODEL`. ObservANT also takes `model` and `score` in its settings, or
`--model` and `--score`. Without a checkout, download `deim_dfine_m_coco.onnx` from
[ModelANT's releases](https://github.com/Kataglyphis/ModelANT/releases). Use score 0.5 with M.

Measured on the 50 labelled photos ([testing.md](testing.md)), 29 with 47 cats and 21 without:

| Model | Score | Cats found | False boxes | Cat photos noticed | Photos without a cat, but an alarm |
| --- | --- | --- | --- | --- | --- |
| N | 0.25 | 30 | 12 | 25 | 6 |
| N | 0.5 | 25 | 7 | 22 | 4 |
| M | 0.25 | 38 | 8 | 29 | 1 |
| M | 0.5 | 35 | 5 | 29 | 1 |

On one thread of a Qualcomm Oryon CPU a picture takes N 144 ms and M 847 ms on ONNX Runtime, and 861 ms and 2819 ms on tract.
ObservANT allows a picture 500 ms (`inference_fps` 2), so give M more `inference_threads` or a lower `inference_fps`.
Fifty photos are few, and neither a Raspberry Pi nor a graphics card is measured.

### Which card a number names

| Provider | The number after the colon | The plain name |
| --- | --- | --- |
| `cuda:N` | CUDA's own number for the card, `CUDA_VISIBLE_DEVICES` applied | Card 0 |
| `tensorrt:N` | The same number as `cuda:N` | Card 0 |
| `directml:N` | The card's place in DXGI's list (`EnumAdapters1`), as in `KATAGLYPHIS_DIRECTML_DEVICE_ID` | That variable's card when set, else the one ONNX Runtime picks: the fastest that can draw |

Software adapters keep their place in DXGI's list and get no entry, since ONNX Runtime refuses them. So a number may be
missing. When the default DirectML card of several cannot be told, only the plain `directml` is listed.
MIGraphX has one entry: which card its plugin gives a number to was never checked on a machine with two.
`text_providers()` stays per provider, because GenAI's provider names carry no card.

## The GUI's backends

```bash
# Auto-select (wgpu PRIMARY: Vulkan, DX12 or Metal; also the default)
cargo run -p kataglyphis_cli -- gui --backend auto

# Vulkan backend
cargo run -p kataglyphis_cli -- gui --backend vulkan

# DirectX 12 (Windows only)
cargo run -p kataglyphis_cli -- gui --backend dx12
```

## The GTK4 camera GUI (Linux)

```bash
cargo run -p kataglyphis_cli -- gui-gtk
```

GTK4 >= 4.10 is required at build time. The new family image supplies it; both GUIs
build on Linux without a feature switch. The GTK window uses `gtk4paintablesink` when
available, with Play, Pause and Stop controls. It retains the GStreamer bus watch for
the window session and stops the pipeline when the window/application closes.
The wgpu GUI above owns the detector overlay; the GTK GUI presents camera video.
For a headless GUI check use Xvfb; set `GTK_A11Y=none` where no accessibility bus runs.

## Resource usage logging (CPU/GPU/RAM)

```bash
cargo run -p kataglyphis_cli -- --resource-log --resource-log-interval-ms 1000 --resource-log-gpu=true gui
```

Also to a file:

```bash
cargo run -p kataglyphis_cli -- --resource-log --resource-log-file .\resource.log gui
```

The GPU figures are the whole card's. They come from the first NVIDIA card, on Linux and Windows; else
from the first AMD card on Linux, and from WMI on Windows. Without any of these the line has none.

## Burn / PyTorch-replacement demos

Their own crate and binary, `crates/burn_demos`, so the library the consumers link carries
no Burn. The ORT detector demo exists on Linux and Windows.

```bash
cargo run -p kataglyphis_burn_demos -- --help
```

Examples:

```bash
cargo run -p kataglyphis_burn_demos -- tensor-demo

cargo run -p kataglyphis_burn_demos -- linear-regression --epochs 50 --steps-per-epoch 50 --lr 0.02 --batch-size 256

cargo run -p kataglyphis_burn_demos -- xor --epochs 2000 --lr 0.05

cargo run -p kataglyphis_burn_demos -- two-moons --epochs 200 --steps-per-epoch 50 --lr 0.01 --batch-size 256

# ONNX Runtime detector demo (default model: resources/models/deim_dfine_n_coco.onnx; fetch it first)
scripts/linux/fetch-models.sh
cargo run -p kataglyphis_burn_demos -- onnx-detector --runs 1 --print-topk 3
```

## The WebGPU viewer and its scenes

The native viewer opens AssetANT's Colosseum by default (CC BY 4.0, Sulo456). Scenes are data,
never tracked: `resources/scenes/scenes.lock` pins each archive by SHA-256, and the fetch unpacks
it into `resources/scenes/<name>/` through the hub's `KATAGLYPHIS_ASSET_CACHE`, the cache
BeschleunigerBallett's scene fetch uses too. No package holds them. The lock also names the web demo's sky, which
[`webgpu-demo-site.sh`](testing.md#the-web-demo-in-a-browser) puts beside the page with the lighter Colosseum.

```bash
scripts/linux/fetch-models.sh --scenes   # Windows: scripts\windows\Get-Models.ps1 -Scenes
cargo run -p kataglyphis_webgpu_renderer --example viewer [scene.gltf|scene.glb|model.obj] [--adapter <name>] [--view <file>#<name>] [--no-preferences]
```

**The adapter.** The viewer logs every adapter at startup (`RUST_LOG=info`), with its PCI bus id where the driver
tells one. It takes the one whose `name (API)` label or bus id the name is, case-insensitively, else the best-ranked
usable one whose label it is a part of. The name comes from:

1. `--adapter <name>` (or `--adapter=<name>`);
2. `KATAGLYPHIS_ADAPTER`, else wgpu's `WGPU_ADAPTER_NAME`;
3. else the best usable one: discrete, integrated, virtual, unknown, then a CPU rasterizer, never
   a CPU one while hardware is usable. wgpu's `WGPU_POWER_PREF=low` puts integrated first, and
   `WGPU_BACKEND` narrows Vulkan, Metal and Direct3D 12; GL stays refused.

A name that matches nothing logs a warning and falls back to 3. The Renderer tab's ADAPTER list
marks the one in use; *Use* on another starts the viewer again with `--adapter <label>` and the
original arguments, the flag before a `--`, then exits.

Identical cards are `name (API) #1` and `#2` in the list, in the driver's order. That order can change, so *Use* passes
`name (API) [0000:41:00.0]` for one of them, with its bus id. A `#2` typed or saved earlier still means the second one
listed, and *Use* passes it too where the driver tells no bus id for each card. If the named card is gone, an identical
one takes its place and the log says so. The rule is `kataglyphis_render_core::adapter_list`, and the C++
engine follows it too.

The browser offers one adapter: Chrome ignores the page's power
preference on Windows (crbug.com/369219127) and takes the GPU set under Windows Settings > System >
Display > Graphics > Chrome. The status bar names it from `GPUAdapterInfo` (`WebGPU · intel
gen-12lp`) and marks an integrated one with that hint.

**Quality.** The Renderer tab's presets: Low (deferred and FXAA instead of 4x MSAA, no SSAO or
bloom, one 1024 cascade, Auto scale from 0.75), Medium (deferred and FXAA, SSAO and bloom, two 1024
cascades, Auto scale from 1), High (the defaults: forward at 4x MSAA, FXAA on every frame, three 2048
cascades whose edges soften by the sun's size, scale 1) and Ultra (High with temporal anti-aliasing, 4096 cascades and PCF radius 3). Editing a setting a
preset owns shows Custom. The browser starts at Medium on an integrated, virtual or unknown GPU,
Low on a CPU one and High on a discrete one; the viewer starts at High. Your own defaults go over either.
Temporal AA averages the last frames, each sampled at another place in its pixels: up to 64 while the
picture stands still, 10 while the camera moves. It runs in FXAA's place in the forward, deferred and
ray-traced modes, off by default. The path tracer has a mean of its own. F12 averages 16 frames under it,
`headless_render --temporal N` as many as it is told. A path-traced F12 takes as many samples a pixel as the screen's
mean holds, in at most 64 frames. In both cases the screen's mean goes on after the shot.
Rays can take the place of the deferred path's shadow maps and SSAO. Pick "Traced" as the Sun tab's "Shadows" or the
Renderer tab's "AO". "Rays" is how many a pixel casts a frame. Both are off by default.
A debug view, from the Renderer tab's DEBUG section, shows one value of the surfaces, or their edges, in place of the lit
picture. The values are as stored, so a pixel can be read off: 128 is a roughness of 0.5. The background is black. A
traced mode rasters meanwhile. The wireframe draws blended surfaces such as glass without faces, so what lies behind them
shows. `headless_render --debug-view NAME` writes the same picture to a file.
Four switches below it draw lines over the scene. "Boxes" is the scene's box in white and each part's in blue. "Light
ranges" is a ball for a point light and a cone for a spot, in amber. A light without a range gets a small star. "Cascade
boxes" is what each shadow map covers: red, green, blue, the finest first. "Culling frustum" holds the view that culls
where the camera stands and shows it in magenta. Move on, and what it leaves out is gone. Switch it off to let go. A line
behind something is faint. The traced modes show the lines too. They cull nothing, so there nothing is left out.
The profiler's Memory tab shows what this renderer holds on the GPU, as wgpu's allocator reports it on Vulkan
and Direct3D 12, and the largest labels. "Pass targets" are the textures that a frame's passes share. wgpu tells neither
the card's size nor what other programs hold. A browser and Metal report nothing, so there only the pass targets show.
A click on the scene picks a part of the model. A line runs round it, also where something stands before it, with three
arrows and three rings in the middle. They move and turn the whole model along the world's axes. A drag beside them still
turns the camera. A click beside the model hides them. Screenshots never show the line.
The Model tab's MATERIAL section edits the picked part's material, on every part that shares it. LIGHTS lists the scene's
own lights. Click one to edit it. Its eye turns it off and on, as "Shines" on the Sun tab does the Sun. A cut-out material
has a "Cutoff". "Reset" brings the file's values back. An edit lasts until a load, and nothing writes to
the model's file. A clip goes on moving a light that you edited. The baked sky visibility keeps the file's base colour.
The Edit menu takes changes of the settings back and makes them again, with Ctrl+Z and Ctrl+Y. The camera
is no such change, and loading a scene starts the list anew.

"Save this view" in the Camera tab keeps the camera, the sun and the render mode. The file is `views/<scene>.json` below
the working directory. A scene goes by its file's folder and name, such as `Sponza/Sponza`. In a browser it is the
page's storage. A row shows its view again. "Fly through" moves the camera
from view to view, and moving it yourself ends the flight. You may edit the file: rename a view, or leave out its sun or
its mode. `seconds` is how long the flight takes to reach a view.

`--view <file>#<name>` starts the viewer there, and `headless_render --view` draws it. Without a name both take the
file's first view. The C++ engine reads the same files.

"Save as my defaults" in the View menu keeps every setting that belongs to no scene, the docks and the UI's scale. The
next start takes them up, and "Forget my defaults" removes them. Nothing is saved by itself. Left out are the model's
place, its clip, its edited materials and lights, the render mode, the debug view, the camera, the shadows' distance and
the white furnace. A scene that brings its own sun still sets it. The file is `preferences.json` in the folder
`kataglyphis`, below `%APPDATA%` on Windows and below `$XDG_CONFIG_HOME` or `~/.config` elsewhere; a browser keeps it in
the page's storage. `--no-preferences` starts the viewer without it. A file that does not read is reported, and replaced
only when you ask twice. "Reset layout" returns to the program's own docks.

**VSync** is on (Fifo), as in the C++ engine; the Renderer tab's DISPLAY switch or the Render menu
turns it off, which presents Mailbox where the surface offers it, else Immediate, else Fifo. The
browser always presents in step with the display, so its switch stays on.
HDR output shows highlights brighter than white. POST's switch is off by default. It is greyed where the display, its
driver or the browser offers none. Turn the system's own HDR mode on first. Paper white is how bright white and
the editor show, Peak the display's brightest, both in nits. Screenshots stay SDR.
**Render scale** renders the scene at 0.25 to 1 of the viewport's size. Temporal anti-aliasing fills
the viewport's pixels up over the frames; without it the tonemap upsamples. The chip shows the internal size. **Auto** steers it toward a target frame rate (60 FPS by
default) on raster frames: down by the root of the over-run when a frame takes 15 % over the
target, up a 0.05 step after two seconds of headroom, at most once a second and 40 frames. It
reads the GPU's pass times where timestamps exist (Chrome included), else the median frame time,
which vsync caps, so a frame that meets the target counts as headroom there; a step up taken back
within four seconds doubles the wait before the next (up to 32 s).

The startup scene is the first that exists of:

1. the command line's file;
2. `KATAGLYPHIS_MODEL_OVERRIDE`, the C++ engine's variable: a path under BeschleunigerBallett's
   `Resources/`, absolute, or from the working directory;
3. `resources/scenes/Colosseum-gltf/`, then BeschleunigerBallett's `Resources/Models/Colosseum-gltf/`
   when run from that checkout;
4. the embedded cube, with the fetch command in the status bar.

`KATAGLYPHIS_COLOR_LUT` names a `.cube` file whose colours grade the picture, and the POST panel's Grade mixes them in
([shaders.md](shaders.md)). One that does not load leaves the picture as it is, and the log says why.

A missing or broken file never stops the viewer: the status bar says why, and the scene on screen
stays. The library lists `.gltf`, `.glb` and `.obj` (converted in memory) under BeschleunigerBallett's
`Resources/Models` (found from the working directory up, as the C++ finds it), under
`resources/scenes`, and in the command line file's folder. A load parses on a worker thread and
uploads when it is done; the status bar and the viewport chip show it. A scene starts at the camera
its glTF names in `scenes[0].extras.active_camera`, else at its first camera, else fitted to its
bounds, with near and far planes from its size. Its first directional light becomes the Sun: its
direction and colour, at the Sun's own intensity, since glTF gives lux and the renderer has no
exposure for it (the Colosseum's sun is 4098 lx). A scene's `asset.copyright` shows in the status bar
and in About while it is loaded.

The browser demo starts on its embedded cube. The library's `Colosseum` row fetches
`Colosseum-web.glb` beside the page, or from `?scene-base=<folder URL>`: GitHub release downloads
send no CORS header, so the site that serves the demo must serve the file. The page opens on the library
scene its link names, for example `?scene=Colosseum`, and keeps its start screen until that scene is there. A
visitor's own file comes from the page's button or a drop. The page's look is DocumANTation's `brand.css` and
`sky-compass.js`, taken through the hub's shared assets; the editor wears the same dark colours.

In the browser the profiler starts hidden, and a narrow canvas gives up the inspector before the scene dock, the
reverse of the C++ order, so a canvas of about 800 px keeps the library. Under 520 points
wide, or 480 high under a finger, the editor turns compact: one Menu in the bar, which opens the Scene,
Inspector or Profiler as a sheet over the scene. A finger (`(pointer: coarse)`) gets 44-point rows, one finger
orbits, two pinch to zoom and pan when dragged together, and a phone's canvas starts with Auto render scale.
`scripts/linux/webgpu-demo-site.sh` builds the page's whole site
([testing.md](testing.md#the-web-demo-in-a-browser)). There the page is installable (`manifest.json`) and its service
worker (`sw.js`) keeps the build, and each scene once loaded, for offline use; a new build or a new scene beside it is a
new content hash.

## Checking the wasm32 and Android builds

The root package alone, as OmniAccelerANT's web build and Cargokit build it:

```bash
cargo build -p oxidant --lib --locked --target wasm32-unknown-unknown
cargo build -p oxidant --lib --locked --target aarch64-linux-android   # with the NDK's clang as linker and CC
```

## Cameras

Raw `gst-launch-1.0` pipelines (listing a device's formats, bisecting a capture problem
below the application, Raspberry Pi CSI and V4L2 sources, MJPEG, hardware encoders that
under-declare their caps) are ANTfrastructure's:
[`third_party/ANTfrastructure/docs/runtime-services.md`](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/runtime-services.md)
§ *Raw `gst-launch-1.0` pipelines (debugging below the app)*. Three of them once sat in
the README as bare commands, with no word on when to reach for them.
