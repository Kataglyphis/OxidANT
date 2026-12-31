# ObservANT, the cat cam

`crates/observant` is one service: the camera, the detector's cat boxes, a WebRTC stream
and the web page that plays it. It needs GStreamer and the chain-built ONNX Runtime, so
try it in the family `:latest` image:

```bash
cargo build --profile observant -p kataglyphis_observant
target/observant/kataglyphis_observant --camera test --print-config  # the settings in effect
target/observant/kataglyphis_observant --camera test                 # a test pattern, no camera
curl localhost:8080/healthz                    # ok or the problem, the camera, the model's backend and runs, the cat, the kept clips
curl -o frame.jpg localhost:8080/snapshot.jpg  # the current picture, boxes included
curl -o cat.jpg localhost:8080/arrival.jpg     # the frame the last cat arrival was seen on
curl -o cat.jpg 'localhost:8080/arrival.jpg?t=1791763273'  # one of the last five, by arrival time
curl -o cat.mp4 localhost:8080/arrival.mp4     # that arrival as H.264, 3 s before it to 7 s after
curl -o cat.mp4 'localhost:8080/arrival.mp4?t=1791763273'  # one of the last five, by arrival time
curl localhost:8080/settings                   # what the settings page can change
curl -X POST -H 'content-type: application/json' -d '{"rotate": 270, "score": 0.5}' localhost:8080/settings
curl -X POST -H 'content-type: application/json' -d '{"ignore": [[0.25, 0.75, 0.75, 1.0]]}' localhost:8080/settings  # "not a cat" here
curl -X POST -H 'content-type: application/json' -d '{"device": "cpu"}' localhost:8080/settings  # run the model there
curl localhost:8080/devices                    # what it can run on; the first call takes seconds with a GPU stack
curl localhost:8080/visits                     # every visit of the last 30 days
curl 'localhost:8080/summary?day=2026-11-04&tz=60'  # one local day's figures; no model runs
curl -H 'content-type: application/json' -d '{"question": "How often today?", "tz_offset_min": 60}' localhost:8080/ask
```

## Who may see and change it

A cat arrives only where something moved in the last 10 s, and a detection over a spot in
`ignore` (fractions of the picture) never counts. `/webrtc-ws` and `POST /settings` take
only the cat cam's own page (a browser's `Origin` must match a local `Host`; a reverse
proxy's name goes into `allowed_hosts`), at most `max_viewers` tabs watch at once (8), and
the origins in `peers` may read this one's status and pictures for their overview. The origins in
`read_origins` (the hosted app's, say) may read the same, status, visits and pictures, but this page
does not list them as cameras.

## Webhooks, clips and the web build

`--notify-url <http(s) URL>` (`notify_url` in the file) POSTs a JSON event there whenever
a cat arrives or leaves, a Home Assistant webhook trigger for instance, and a `clip`
event once the arrival's video is encoded. A departure names the arrival it ends
(`arrived`, `best_score`), so a receiver can update what it sent for that arrival.
`--precompress <web build>` writes a zopfli `.gz` beside each file the server gzips and
exits; a packager runs it once, and the server then sends those files as they are.
`clip_seconds` (default 10, 0 for none) sets that video's length; it needs `openh264enc`,
`h264parse` and `mp4mux`, and without them the service records none and says so at start.

## Questions about the visits

`/ask` and `POST /summary` let a language model talk about the visit log, through
[`crates/text`](text.md). Name the model in the config or with the flag of the same name:
`llm_model_dir` (a chain GenAI directory, with `llm_provider` `cpu`, `cuda`, `dml` or
`migraphx`), `llm_base_url` or `llm_backend` (an OpenAI-compatible server; `backends.json` comes from
`LLM_BACKENDS`), which exclude each other, and `llm_model` to override an endpoint's model. With
`llm_model_dir` and an endpoint both set, the local model answers first; the endpoint answers when it does not load
or fails before its first word, and every reply names which one answered (owner decision, 2026-11-30).
`llm_max_new_tokens` bounds an answer (128). `llm_threads` (1) holds `llm_model_dir`'s decoder to that many
intra-op threads beside the detector's two, laid over the model's `genai_config.json` at load; 0 takes the text
rule, half the family's ORT pool, 1 to 4 (`kataglyphis_core::config::text_threads`). On a Pi 5 one text thread
slowed the DEIM detector beside it by 36-44 % and answered fastest, the detector's rule of three by 87 % (owner
decision, 2026-11-17). Nothing loads until the first question. `llm_idle_unload_s` (600) unloads
`llm_model_dir`'s model after that many seconds without a question and the next question loads it again
(a fresh CLI process that loads SmolLM2-135M and gives one token takes 0.7 s on a Pi 5, 1.3 s with a cold
page cache, measured 2026-11-15); 0 keeps it loaded, and an endpoint holds nothing here (owner decision
2026-11-15). `llm_timeout_s` (300, at least 1) bounds one answer, an endpoint's whole stream included. Without one configured both answer 503 and say which keys to set, and `/healthz`'s
`ask` is false, which is what OmniAccelerANT's Stream page reads to offer questions.

| Request | Answer |
| --- | --- |
| `POST /ask` `{"question", "tz_offset_min"?, "language"?}` | `answer`, the `facts` it was given, `answered_by` (`local` or `endpoint`), `model`, `steps`, `tool_calls` (`name`, `arguments`, `ok`, `error`), `finish_reason` (`stop`, `length`, `budget`), `prompt_tokens` and the other figures of the last turn, `completion_tokens` over all turns; or 202 with `approval_needed` (`run_id`, `call_id`, `name`, `arguments`) when an act waits |
| The same with `Accept: application/x-ndjson` | One JSON object per line: `{"facts": ...}`, then per turn `{"step": ...}`, its `{"piece": ...}`s, `{"tool_call": ...}`s and `{"tool_result": ...}`s, then `{"done": {...}}` with the fields above but `facts`, `{"approval_needed": {...}}`, or `{"error": ..., "status": ...}` |
| `POST /ask/approve` `{"run_id", "call_id", "approve", "reason"?}` | The run goes on as `/ask` would, either way; 409 when no run waits for that call; 503 while the model answers something else, and the act waits on |
| `GET /summary?day=YYYY-MM-DD&tz=<minutes>` | `day`, `visits`, `first`, `last`, `longest_stay_s`, `total_stay_s`; no model runs |
| `POST /summary` `{"day"?, "tz_offset_min"?, "language"?}` | The same figures plus `summary`, `finish_reason`, `time_to_first_token_ms` and `decode_tokens_per_second`; a day without visits has `summary: null` and asks no model |

- **A streamed answer shows its words as they come.** A refusal before the model starts (busy, no model, a model
  that does not load) keeps its status and text, as the JSON reply has them; once the stream is open, a failure, a
  timeout or a reply without words is its last line, `error` with the status the JSON reply would have had. A
  client that closes the connection cancels the answer.
- **The model sees the log, not the picture.** It reads the log only through tools, so a month of history cannot
  outgrow its context. An answer is the model's reading and may be wrong. The figures in `GET /summary` are computed,
  not generated.
- **`facts` is one line**: the camera's name, what it watches for, and the dates of today and yesterday. Keep figures
  of single days out of it: Qwen3 4B took a summary of seven days for the whole log and did not look up the others.
  Keep the clock out too. Without it nothing changes within a day, and a model server with a prompt cache reads its
  instructions once.
- **`/ask` is the family's agent loop** ([text.md](text.md#tool-calls-and-the-agent-loop)), over four read tools
  (`crates/observant/src/ask_tools.rs`): `camera_status`, `visits` (`days` up to 30, `max` up to 50),
  `day_summary` (`day`) and `detection_history` (the latest 20 arrivals with their class). `visits` counts whole local
  days, today included, and its `note` says what the list leaves out: a model reads a missing day as
  a day without visits. Keep that note to facts: LFM2.5 followed an instruction in it until its turns were over. An
  empty list or day names the `latest_visit_before` it. A question gets 4 turns,
  4 × `llm_max_new_tokens` tokens and `llm_timeout_s`, the wait for an approval included. Reads run at once; an
  act waits: the reply is `approval_needed`, and `/ask/approve` with `approve: false` hands the model `denied by the
  user` and the reason instead. One run waits at a time; a new question drops it. The one act is
  `set_observant_settings` (`rotate`, `score`, `name`, `classes`), named as in OmniAccelerANT's web agent. It
  changes only the fields given. `POST /settings`' checks apply, all or none.
- **A day is local to the caller.** `tz_offset_min` (`tz`) is minutes east of UTC, default 0, within
  14 hours. A daylight-saving change inside a day is not modelled. `language` is `de` or `en`.
- **One answer at a time.** A second question while one runs gets 503. A client that leaves, and
  `llm_timeout_s` (504), cancel the answer after its current token. A run out of time before any words is
  that 504, whichever timer fires first. Without words, the end of its turns or tokens is a 502 (`budget`).
  An endpoint that does not connect within 5 s or stays silent for 120 s is a 504 too, carrying its message. Invalid settings are a 400,
  a model, library or provider that cannot load a 503, and any other failure of the model or endpoint
  a 502 carrying its message, never an empty answer; a model that returns no words is a 502 naming
  its finish reason. A body that does not arrive within 10 s is a 408.
  A panic inside an answer is a 502 as well when the service is built with its own profile,
  `cargo build --profile observant -p kataglyphis_observant` (release with `panic = "unwind"`);
  a plain `--release` build aborts on any panic, and systemd restarts the camera after 5 s.
- **A thinking model's reasoning is not the answer.** `answer` and `summary` leave it out, and
  `/ask`'s `thinking_chars` says how many characters of the reply it was, 0 for none; what counts
  as thinking, and what is not recognised: [text.md](text.md#generating). When the reply was
  thinking only, the 502 says so: `the model gave no answer (finish_reason length): it spent its
  budget thinking (412 characters of thinking, 128 tokens); set a larger llm_max_new_tokens or
  switch thinking off`, or `it only thought (...)` without the budget advice when
  the model ended by itself. `/ask` switches thinking off for a model in `llm_model_dir` whose template reads
  `enable_thinking` (Qwen3's). `/summary` leaves it on. An endpoint switches it off at the server, or with
  `llm_backend` through that backend's `request_extra` (`{"chat_template_kwargs": {"enable_thinking": false}}` on a
  Qwen server). `llm_base_url` sends no such key.
- **Only the page itself.** The POSTs spend the board's CPU, so `own_page` guards them like
  `POST /settings`, and they take JSON only, up to 4 KiB and a 1000-character question. Peers read
  neither endpoint.
- **What is not here.** Nothing sends a summary on a schedule, and no OmniAccelerANT package carries
  the GenAI library, so a packaged service reaches a model through an endpoint unless
  `ONNX_GENAI_ROOT` names a chain install. The `crates/observant` tests are not on the hosted
  mutation lane, which has no GStreamer.

## Settings

The settings come from a TOML file, `--config` or `$KATAGLYPHIS_OBSERVANT_CONFIG` (or
the older `$KATAGLYPHIS_CATCAM_CONFIG`), else `/etc/omni-accelerant/observant.toml`
(Windows: `%ProgramData%\omni-accelerant\observant.toml`, `config::system_config`; a
`catcam.toml` from before the rename is read when it is the only one there), with the
flags on top. Unknown keys are errors, `--print-config` prints the effective set, and
every earlier flag still works. `inference = "auto"` skips the model below 768 MiB of RAM
(a 512 MB board; a 1 GB Pi 3 reports 905 MiB) or when it does not load. `--web-root`
names OmniAccelerANT's web build, served on `:8080`. `device` (or `--device`) names what the
model runs on ([§ The device](#the-device)). `width` must be a multiple of 8 and
`height` even: GStreamer pads the rows of any other I420 width, and the service reads them
tightly packed.

`model` and `score` choose another detector, such as the larger DEIM-D-FINE-M at 0.5. What it finds and how long
it takes: [running.md](running.md#the-larger-detector).

### The device

`device` is `"auto"` or a name `GET /devices` lists, such as `"cpu"`, `"directml"` or `"cuda:1"`
([running.md](running.md#which-card-a-number-names)). `auto` follows the app's rule for its
stream ([running.md](running.md#the-camera-gui-with-onnx-detection-wgpu)).

| The device | When it does not load |
| --- | --- |
| Named in the file or by `--device`, `inference = "on"` | The service stops with the error |
| Named in the file or by `--device`, `inference = "auto"` | The log names it, and the camera streams without boxes |
| Saved by the page | The model runs on `auto`, so a camera keeps detecting after a driver update breaks its GPU |
| Picked on the page while the camera streams | The model stays where it runs |

In the last two cases `GET /settings` keeps the chosen `device`, with the reason in `device_error`, and `/healthz` says it
in `problem`. Picking the same device again tries it again.

`GET /devices` answers `{"devices": [{"name", "kind", "adapter", "loads", "reason"}]}`. It probes each device with one
kernel, once per start and only when asked. It is the page's own, like `/settings`: `peers` and `read_origins` cannot
read it.

OmniAccelerANT packages the service as a .deb, AppImage, flatpak, MSI and MSIX. How it
picks the camera and paces the model, and the measurements behind both:
[§ The cat cam service](#the-cat-cam-service); its Raspberry Pi 5
runner: [§ The cat producer on a Raspberry Pi 5](#the-cat-producer-on-a-raspberry-pi-5).

The Pi runner and OmniAccelerANT's small-board bundle packager source the same
[container probe and Cargo build helper](https://github.com/Kataglyphis/OxidANT/blob/develop/scripts/linux/observant/lib/producer-container.sh).
The helper owns the shared `nerdctl` volumes and command boundaries; the Pi
runner still requires `--build` for a missing binary, while the bundle packager
builds it automatically and can select `--platform`.

## A fresh registry and webrtcsink

webrtcsink fills a process-wide codec list (gst-plugins-rs `CODECS` in
[`utils.rs`](https://gitlab.freedesktop.org/gstreamer/gst-plugins-rs/-/blob/main/net/webrtc/src/utils.rs)) from the encoders and payloaders registered when its pad
templates are first built. An in-process scan (`GST_REGISTRY_FORK=no`) builds them while it
registers the plugin, and it registers plugins in directory order, so on a fresh registry
webrtcsink can register before `vpx`, `openh264` and the RTP payloaders.
The list then stays empty for that process, and the stream fails with
`No codec available for encoding stream video_0`; the next start reads the finished
registry and works. Directory order differs between filesystems, which is why one host
passes and another fails. A package that carries `gst-plugin-scanner` names it in
`GST_PLUGIN_SCANNER` (the Linux launcher, or `install::adopt` on Windows), and
`kataglyphis_media::ensure_gst_initialized` then leaves `GST_REGISTRY_FORK` unset, so the
scanner builds the registry out of process.
OxidANT's own packages carry neither webrtcsink nor a scanner, and a unit test in
`crates/media/src/runtime.rs` keeps it so; OmniAccelerANT's `test-observant-package.sh` forces the
worst order on the package that carries both.
On Windows the service lists H.264 before the other codecs in its offer, and a viewer takes the
first one it knows: the Windows chain's VP8 reaches a viewer's decoder and never becomes a picture.
Other systems keep webrtcsink's own order, VP8 first.

## Windows encoders

At each start webrtcsink opens and closes an encoder for every codec it may offer. NVIDIA's Media Foundation encoders
can crash the process with `0xC0000005` right after such a close: work they queued runs on freed memory. Measured
2026-12-24 on an RTX 2080 (driver 32.0.16.2147): 2 of 120 starts on a still image, both in `nvEncMFTH264x.dll` as a codec
test ended, and one start with a webcam, in `nvEncMFThevcx.dll`.

So `output.rs` ranks NVIDIA's `mfh264enc` last and takes its `mfh265enc` out; Windows' own H.264 encoder does the work.
With both encoders switched off, 120 starts on the same image had no crash. GStreamer still opens NVIDIA's encoders
once while it reads its plugins; no crash was seen there.

## The cat cam service

`kataglyphis_observant` is one process doing everything an ObservANT board needs, so a
board runs it as one service unit. How to run and configure it:
[`docs/observant.md`](observant.md).

- **The camera is chosen, and chosen again.** `camera = "auto"` (the default) takes a
  Raspberry Pi camera through `rpicam-vid` piping raw I420 when `rpicam-hello
  --list-cameras` lists one, which keeps the host's own libcamera whatever its ABI;
  otherwise a CSI camera libcamera lists, then a UVC webcam (`v4l2src`, MJPEG only when
  it offers no raw format), then Media Foundation or kernel streaming on Windows. The
  Pi's `rp1-cfe`, `unicam` and ISP nodes never qualify. With no camera it streams a test
  pattern and probes again every 30 s. The model rests on that pattern, once a visit that the lost
  camera left open has ended; `--camera test` runs it. A capture that ends, errors or delivers nothing
  for 10 s is rebuilt with backoff, so an unplugged or late camera needs no restart.
- **Probes start only the camera device providers** (`libcameraprovider`,
  `v4l2deviceprovider`, `mfdeviceprovider`, `ksdeviceprovider`); a device monitor would
  start every provider, NDI and PipeWire included, on each probe.
  - **One after the other, until one lists the camera to use** (`camera::ask_providers`). So on Windows kernel
    streaming is not loaded, and does not open the webcam, once Media Foundation lists it. A named kind (`mf`, `v4l2`)
    asks its own provider alone.
  - **And only for the choice that needs them.** When `rpicam-hello` lists a camera, no
    provider starts: `libcameraprovider` loads the host's libcamera into the service,
    and on the test Pi (2026-10-05) that brought the host's abseil, TensorFlow Lite and
    lttng into a process that runs its own glibc.
  - `test` and `image:` probe nothing.
- **`rpicam-vid` belongs to a guard** (`RpicamProcess`), which kills and reaps the
  process however the capture setup fails. Before it, a missing `rawvideoparse` (the
  `rawparse` plugin, not `videoparsersbad`) left one zombie per retry.
- **Inference is capped at `inference_fps`** (default 2) frames a second; `0` removes the
  cap. Uncapped, the detector (YOLO then) held a Pi 5's four cores at 380 %. The stream
  keeps the camera's rate.
- **Frames stay I420 from capture to output** (`frame.rs`). A Pi camera delivers I420 and
  the encoder takes it, so neither end converts. Boxes are drawn into the three planes,
  the inference thread converts only the frames it takes to RGBA (BT.601 limited range,
  what `videoconvert` assumes for these caps), and `/snapshot.jpg` converts on request.
  Asking the capture for RGBA again would convert every frame: on the test Pi (2026-10-12)
  I420 took the idle service from 13 % to 9 % of a core, its capture thread from 5.2 %
  to 1.7 %.
- **A still, empty room idles the model** (`motion.rs`). At most once an inference period
  the capture compares a thumbnail of 8x8-block mean luma (80x60 at 640x480) with the
  last one. A frame goes to the model when at least 0.5 % of the blocks moved by more
  than 12 levels, once `idle_inference_fps` (default 0.2) allows, or, while a cat is in
  view or the last run saw one, once a `still_period` (twice the full period, since
  2026-10-13): a still cat, asleep or a false one, costs half the runs, and leaving is
  motion, which restores the full rate. `Presence` lingers past the still period, so one
  missed run never ends a visit; the test Pi's drying rack, a false cat at 0.34, went from
  69 % to 36 %. An `idle_inference_fps` at or above `inference_fps`, or an uncapped
  model, turns the gate off.
  - On the test Pi (2026-10-11, 2 Hz, 60 s per row) a still scene without a cat took 12 %
    CPU and 11 runs, against 74 % and 100 with the gate off. The cat photo and the moving
    test pattern kept the full rate. `/healthz` counts the runs (`model_runs`).
  - A black frame, every block at luma 20 or less, skips the idle run too: a camera
    without IR sees nothing at night. Light coming on is motion. In the test Pi's dark room
    (2026-10-12) the service went from 9 % to 2 % of a core, and the model ran once in a
    minute instead of eleven times.
- **ORT runs two threads that sleep between runs.** `main` sets `KATAGLYPHIS_ORT_SPIN=0`
  unless the caller set it, and `inference_threads` (default 2, `0` one per core) becomes
  `KATAGLYPHIS_ORT_THREADS`, both before anything starts a thread. ORT's own default,
  four threads that spin-wait between runs, is for back-to-back inference; every other
  caller that sets no count gets the family's rule, the usable CPUs but one, 1 to 8 (owner decision
  2026-11-15; on a Pi 5 the detector took 234-242 ms p50 at 3 threads against 237-247 ms at ORT's default). Measured on the test Pi (Pi 5,
  2026-10-11; ANThology's photo at 2 Hz, 45 s per row, the live service beside it):

  | ORT setting | process CPU |
  | --- | --- |
  | spinning, 4 threads (ORT's default) | 183 % |
  | sleeping, 4 threads | 106 % |
  | sleeping, 2 threads (the default) | 81 % |
  | sleeping, 1 thread | 71 % |
  | no inference | 10 % |

  Every row found both cats, best score 0.72. Letterboxing (`KATAGLYPHIS_PREPROCESS`)
  scored the same photo 0.61, so the preprocessing stays the crate's default, stretch.
- **`/healthz` names what runs the model.** `backend` is `ort` or `tract` and
  `execution_provider` is `cpu`, `xnnpack` or another provider
  ([running.md](running.md#the-camera-gui-with-onnx-detection-wgpu)), both read from the
  detector that runs now, so they follow a device picked on the page; without a model (`inference` is false) both are
  `null`. When ONNX Runtime cannot load, the detector logs one warning and runs on tract.
  The camera goes on detecting, slower, and `/healthz` says so for as long as it lasts:
  `ok: false` with `the model runs on tract, ONNX Runtime did not load: <ORT's reason>`.
  A tract that was asked for (`KATAGLYPHIS_ONNX_BACKEND=tract`) is no problem.
- **A model run that does not come back is a problem.** A run in flight for more than 20 s
  gives `ok: false` and `the model has not answered for N s` until it ends. Its boxes are
  gone long before: they count for two runs at the slowest rate a cat in view is looked at
  (2 s at least), then the list is emptied. With `privacy = "pixelate"` that blurs the
  whole frame, so a hung model leaves no area sharp.
  A device picked on the page ends the run in flight, and so does a stop of the service.
  A hung GPU run then does not keep the CPU from taking over.
  An ended run counts as neither a result nor a failure.
  ONNX Runtime itself logs one error line for it.
  ONNX Runtime looks for the request between two operators. A run stuck inside one goes on.
  A run on tract always goes on.
  No timer ends a run, since a slow machine can need a minute for a good one.
- **A cat counts after two hits in a row** (`presence.rs`), and leaves once no hit came
  for 3 s, or 2.5 inference periods when that is longer. Until then no box is drawn and
  nothing is logged. A lone detection near `score` is mostly noise: of the 72 arrivals
  the old rule logged on the test Pi (2026-10-09 to -11, 2 Hz), 52 were a single hit, and
  42 of the 72 scored 0.2x. The journal keeps its words, `cat in view: …` on arrival and
  `no cat in view (stayed N s)`, because OmniAccelerANT's package tests grep the first.
- **The visit rules replay against scenarios** (2026-11-16). `--record-scenario FILE`
  (`record_scenario`, off by default) writes each model run as a JSON line: first a header (size,
  `inference_fps`, the spots marked not a cat at the start, `floor`, `provenance`), then per run
  `t` in seconds, the boxes (`x1`..`y2` in pixels, `score`, `class`) and the blocks that moved
  lately as runs (`moving`, `null` with the motion gate off). While it records, the model is asked
  down to 0.1 and the service applies `score` itself, so a replay can try a lower threshold.
  The boxes are all the model gave, often several on one cat; the replay leaves one, as the service does.
  `crates/observant/tests/scenarios.rs` replays every `tests/scenarios/*.jsonl` through the default `score` and
  `max_box_area`, the ignored spots, `counted` and `Presence` (`capture::replay`) and asserts the
  visits and stays its `EXPECTED` lists, within 1 s. The five there are synthesised from the
  observations on this page by `synthesise.py`, not recorded, and say so in `provenance`: the
  drying rack still and with a cat in front, the cat behind the sofa, the feeding hour, the dark
  room. A recording replaces one: put the file there and write the visits seen into `EXPECTED`.
- **It can serve the page over HTTPS** (TP-W8.10). With `web_cert` and `web_key` (`--web-cert`, `--web-key`; PEM,
  both or neither) the same port speaks TLS 1.2 and 1.3 and refuses plain http. A browser on the LAN then has a
  secure context, and the web build's model loader can use `crypto.subtle` to verify its downloads. The certificate
  must be a leaf (`CA:FALSE`) naming the board's host name or address, for example
  `openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -keyout key.pem -out cert.pem -days 825
  -subj /CN=cat.local -addext "subjectAltName=DNS:cat.local,IP:192.168.1.20" -addext "basicConstraints=critical,CA:FALSE"`.
  Each browser trusts it once by hand. `crates/observant/tests/web_tls.rs` checks `/healthz` over HTTPS and that plain http gets no
  page, on a pair `openssl` makes per run.
- **It serves the page itself.** `http_port` (8080) serves `web_root`, the OmniAccelerANT
  web build, with the MIME types and COOP/COEP that `serve.sh` adds, plus an SPA fallback
  and ETags; a revalidation reads no file. A client that accepts gzip gets the
  compressible files over 1 KB gzipped (`GzipCache`): compressed on first request, kept in
  memory while the file is unchanged, with an ETag of their own and
  `Vary: accept-encoding`. On the test Pi (2026-10-12) the boot's main files went from 20.2 MB to
  7.5 MB; the first request for the 7 MB CanvasKit spent 614 ms compressing, later ones
  2 ms. It also answers `/healthz` (camera, the model's backend and runs, the cat's presence),
  serves `/snapshot.jpg` (the latest frame, boxes included, encoded on request) and forwards
  `/webrtc-ws` byte for byte to the signalling server, which listens on `127.0.0.1` by
  default now. `run-producer-pi.sh` keeps the old shape (`--signalling-host 0.0.0.0
  --http-port 0`) because `serve.sh` is that setup's web half.
- **The settings page changes `rotate`, `score` and `name` at run time** (2026-10-13).
  `POST /settings` (JSON only, any subset) goes through `Status::apply`, which validates the
  whole update before it stores any of it; `settings.json` in the state directory keeps what
  the page set and wins over the config file, key by key. Each reader takes the live value:
  the capture loop compares the angle each frame and sets the method of its `videoflip`,
  which is always in the pipeline (a pass-through at 0), so a turn needs no rebuild; the
  inference thread reads `Status::score` each run; the notifier reads `Status::name` each
  event. `webrtcsink`'s `meta` keeps the name it started with. The frame caps say square
  pixels, so `videoscale` borders a quarter turn instead of stretching it; do not drop
  `pixel-aspect-ratio` from `frame::caps`.
- **The page's `device` switches while the camera streams** (2026-12-24, `device::follow`). The inference thread loads the
  new detector before it drops the old one, so for a moment both are in memory. It looks for a picked device every 500 ms
  even when no frame comes. `device_switching` in `GET /settings` is true until it is done. A device picked while
  no model runs is saved for the next start.
- **Who may read a cat cam from another origin** (2026-10-14): only the origins in its
  `peers` or `read_origins` (2026-11-28), and only the reads (`web::handle`'s `reads`). The page's COOP/COEP stay, so a
  peer's pictures need `Cross-Origin-Resource-Policy: cross-origin` as well as CORS. Acting endpoints never get CORS headers; `own_page` still guards them.
- **What a cat cam on a LAN must refuse** (2026-10-13). `web::own_page` guards the two
  endpoints that act, `/webrtc-ws` and `POST /settings`: a browser's `Origin` must equal the
  request's `Host`, and the host must be an IP, a dotless name, a local suffix (`.local`,
  `.lan`, `.home`, `.internal`, `.home.arpa`, `.fritz.box`) or in `allowed_hosts`. Reads stay
  open. A reverse proxy under a public name needs its name in `allowed_hosts`.
- **A helper only a `#[cfg(unix)]` path uses needs `#[cfg(unix)]` itself** (2026-10-14). The
  Windows lanes lint with `clippy --all-targets -- -D warnings`, and there an unused struct is
  an error: `I420Layout` (the rpicam path's) failed Windows arm64 run 38496162066 while every
  Linux lane passed. The Windows lint also runs on a Linux box, in about 5 minutes against
  the Windows lane's hour: `bash scripts/linux/clippy-windows.sh` in `:latest`
  (`--package` for another crate) runs clippy with `-D warnings` for `x86_64-pc-windows-gnu`,
  with the image's mingw for aws-lc-sys's C. It installs nothing: a host without either stops with a message.
- **`rpicam-vid --codec yuv420` pads its rows** (2026-10-14) to 128 bytes, so a 480-wide
  frame has 512-byte rows, 276480 bytes. `I420Layout::rpicam` hands `rawvideoparse` the
  strides; a width that is a multiple of 128 (640) needs none, which is why 640x480 never
  showed it. Read as tight rows, the picture turns into green stripes and the motion gate
  sees motion everywhere.
- **What may start a visit** (2026-10-14, `capture::counted`): only a detection with motion
  near it (`motion::Moving`, from the pacer's looks), after `presence::outside` dropped the
  spots marked "not a cat". Test inputs that never move, such as `image:FILE`, still arrive
  once: the pacer's first look stamps every block. With the motion gate off there is no
  `Moving`, and every detection counts.
- **Per-arrival files** (`crates/observant/src/status/kept.rs`, `Kept`): clips (`clip-<t>.mp4`) and pictures
  (`arrival-<t>.jpg`) both keep the last five by the visit log's arrival time, so `?t=`
  names the visit's own; set them after `set_cat`, which writes that time.
- **A webhook hears about every visit** (`notify.rs`). With `notify_url` set, each
  arrival and departure is POSTed as JSON (`ureq` with rustls, so https too) from the
  `cat-notify` thread, so a slow receiver cannot slow detection. Before the
  arrival goes out, `/arrival.jpg` is set to the frame the model confirmed it on, boxes
  drawn. Logs name only the URL's origin: a Home Assistant webhook's path is its secret.
- **The cat outlives a restart.** When systemd sets `$STATE_DIRECTORY` (the unit's
  `StateDirectory=`; the first of its colon-separated folders, on Windows the whole value), every arrival and departure writes `visits.json` (last seen, visits,
  last score) and the arrival pictures there, each through a rename so a crash leaves no torn
  file, and the next start reads them back (a `cat.json` from before the rename too). Without
  it nothing is kept. Where no systemd provides it, the installer does: the Windows exe's
  `install::adopt` sets it to `%LOCALAPPDATA%\omni-observant` (taking over an older
  `omni-accelerant-catcam`), OmniAccelerANT's flatpak launcher to its `$XDG_STATE_HOME`.
- **The network is pinned.** Media uses UDP `ice_port_min..ice_port_max`
  (40000-40099), set on every viewer's ICE agent from `consumer-added`, and STUN is off
  unless `stun_server` names one, so a LAN stream needs nothing outside it.
- **Settings**: where they come from, unknown keys, `--print-config` and
  `inference = "auto"`: [`docs/observant.md` § *Settings*](observant.md#settings).
- **A Windows install is one folder, and the exe finds everything in it** (`install.rs`).
  - When `lib\gstreamer-1.0` sits beside the exe, `install::adopt` sets the variables the
    folder implies, first thing in `main`: `GST_PLUGIN_PATH`, an empty
    `GST_PLUGIN_SYSTEM_PATH[_1_0]`, `GST_PLUGIN_SCANNER`, `GST_REGISTRY` under
    `%LOCALAPPDATA%`, `ORT_DYLIB_PATH` and `KATAGLYPHIS_ONNX_MODEL` (`models\deim_dfine_n_coco.onnx`).
  - A variable the caller already set wins.
  - A supplied `GST_PLUGIN_SCANNER` keeps the registry scan out of process:
    `ensure_gst_initialized` then adds no `GST_REGISTRY_FORK=no`. An in-process scan can
    register webrtcsink before the encoders its codec list needs, and the stream dies with
    `No codec available for encoding stream video_0` on a fresh registry
    ([`docs/observant.md` § *A fresh registry and webrtcsink*](observant.md#a-fresh-registry-and-webrtcsink)).
  - On Linux the bundle's `observant` launcher does the same job, so `adopt` is a no-op there.
  - `build.rs` gives the exe its icon and version resource, with the image's `llvm-rc`: product ObservANT, company
    Kataglyphis, version `OBSERVANT_VERSION`. `OBSERVANT_ICON` names the ICO by absolute path, so a packager uses its
    own logo without a copy here; without it the exe carries `images/logo.ico`.
  - OmniAccelerANT's [`Package-ObservANT.ps1`](https://github.com/Kataglyphis/OmniAccelerANT/blob/develop/scripts/windows/observant/Package-ObservANT.ps1) builds that folder
    and the MSI around it.
- **Logs and exit:** it logs at info (`KATAGLYPHIS_LOG_LEVEL`) and quiets the signalling
  server's per-message INFO (`WEBRTCSINK_SIGNALLING_SERVER_LOG=warn` unless set). It
  stops cleanly on SIGTERM and exits non-zero only when the output pipeline fails.

## The cat producer on a Raspberry Pi 5

`scripts/linux/observant/run-producer-pi.sh` builds and runs `crates/observant` from the
family CI image against a Pi 5 CSI camera. It moved here from OmniAccelerANT on
2026-09-15 under decision D12, because the crate it drives is this repo's;
OmniAccelerANT keeps a pointer and still owns the web half
([`serve.sh`](https://github.com/Kataglyphis/OmniAccelerANT/blob/develop/scripts/linux/observant/serve.sh) over there).
The producer's container probe and Cargo build live in
`scripts/linux/observant/lib/producer-container.sh`, which OmniAccelerANT also
sources. This runner still requires `--build` before compiling a missing binary
and keeps the image's entrypoint; Omni's bundle packager builds a missing binary
automatically and overrides that entrypoint for cross-platform runs.

```bash
scripts/linux/observant/run-producer-pi.sh --build       # first run: cargo build in the image
scripts/linux/observant/run-producer-pi.sh               # start the producer
scripts/linux/observant/run-producer-pi.sh --libs-only   # refresh build/observant/hostlibs
```

Two things it deliberately does **not** spell out, because ANTfrastructure owns both and
a copy here goes stale:

- **The image reference**: it asks `third_party/ANTfrastructure/linux/scripts/ci-image-ref.sh`,
  which reads the fleet's `versions.env`. A literal `ghcr.io/…:latest` in a tracked `*.sh`
  is what the lint lane's CI-image-ref gate fails on.
- **`LD_LIBRARY_PATH`**: the runner hands in only `/hostlibs`, and the rest comes from the
  image. Its normal entrypoint restores GStreamer, appends `/opt/libcamera` and puts
  `${GCC_PREFIX}`'s runtime first; the container prologue appends what a caller-set value
  dropped (`/usr/local/lib`, OpenCV, FFmpeg) from the image's own
  `/opt/scripts/03-media/final/media-env.sh`, the same file the Dockerfiles source. The
  retyped list this replaced had `/opt/gcc-16.2.0` hard-coded, so a GCC bump upstream
  would have silently dropped the C++ runtime out of the search path.

The script's own contribution to the loader path is only `/hostlibs` (the host's
Raspberry Pi OS libcamera closure, which must win over the image's older upstream copy)
and the host multiarch directory, appended last. `collect_hostlibs` copies libcamera,
libcamera-base, libpisp and the PiSP IPA under their SONAMEs and the hub's
`elf-closure.sh --ldd` adds what they load but the C runtime (2026-10-19); a library ldd
cannot find stops the collection, where the old walk left it out.

**It runs through the image's entrypoint, not around it** (2026-09-29). Before
ANTfrastructure CON23 the entrypoint's `libcamera-env.sh` *prepended* `/opt/libcamera`
over the caller's `LD_LIBRARY_PATH`, so this runner started `bash` with `--entrypoint` to
keep `/hostlibs` ahead. Since `:latest` of 2026-09-29 the image's libcamera goes *after*
the caller's entries and GCC's runtime before them, so the bypass is gone from all three
`nerdctl run`s. The prologue refuses an older image that still puts `/opt/libcamera`
ahead of `/hostlibs`, with `pull :latest` in the message. It was proven under QEMU
first: the arm64 child, the runner's recorded `nerdctl run` with an empty stand-in
`/hostlibs`, gives GCC → GStreamer → `/hostlibs` → `/opt/libcamera` → media paths → host
multiarch, `libgstlibcamera.so` resolves `libcamera.so.0.7` from a stubbed `/hostlibs`,
and `gst-inspect-1.0 libcamerasrc` and `webrtcsink` load. The Pi 5 board run followed on
2026-10-06: `--build`, then a stream from the test Pi's CSI camera (`CHANGELOG.md`).
