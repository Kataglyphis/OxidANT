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

- [ ] **The NVIDIA packages have no receipt yet** (S, ★★★). On 2026-12-25 the detector ran on the owner's RTX 2080 through
      the CUDA plugin, in the `:latest` container under WSL: every operator on CUDA, `compare_detector_parity.py` passes.
      Left: the packages of a release run, in every format. Done when the hub's `gpu_hand_run.py` files the receipts of
      `linux-nvidia-x64` and `windows-nvidia-x64` ([how](docs/packaging.md#from-a-candidate-to-a-release)). A release
      waits for these receipts and the two AMD ones.

- [ ] **AMD's MIGraphX plugin has not run on a card** (S, ★★★). Hub CON231 step 2.
      Since 2026-11-12 `migraphx` registers `libmigraphx-ep.so` by path (`crates/ort/src/ort_plugin.rs`) and the
      AMD package carries the module and its texts. Proved on arm64 only: the search for the module, the option keys,
      the registration guard, and that a missing or unloadable module and a module without a device fail a named request
      and leave `auto` the CPU. Seen in `:latest-rocm` on a runner without a card (run 43345664993, 2026-11-13): the
      packaged module is found beside the packaged ONNX Runtime and registered, AMD's factory answers `HIP failure 100:
      no ROCm-capable device is detected`, the request by name is refused with that text and `auto` runs on the CPU.
      Since hub bebbfd33 the tarball, the DEB and the AppImage build and pass the package check and the clean-host job
      (run 45969846071, 2026-11-27). Since then the build stops at the run paths of the image's ONNX Runtime and plugin
      (run 51661537882, 2026-12-24); the hub corrected both on 2026-12-16, and the next `:latest-rocm` brings it.
      Never run: a session on the module, and anything on a card. Next: under native
      Ubuntu on the RX 9070 XT (the hub's command takes no AMD card under WSL so far), run the
      hub's `gpu_hand_run.py RUN_ID linux-amd-x64` on the packages of a new run. Done when it files the receipt:
      `compare_detector_parity.py` passes against the CPU for the tar, the deb and the AppImage, and each run's profile
      has model operators on the provider `MIGraphX`.

## P1 — high value

- [ ] **DirectX sees 21 of the 73 renderer test programs on Windows x64** (M, ★★). The others left WARP for lavapipe on 2026-12-29
      (`docs/ci.md`): with several devices at once WARP crashed, and it finished no test of `glass_shadows` in seven minutes. `deferred`
      and `headless` are too slow there too, at half a minute a test. The GPU candidates check DirectX on real cards, but only before
      a release. wgpu compiles with Microsoft's old FXC where it finds no `dxcompiler.dll`, the newer DXC. On one PC, on WARP, the
      clouds' reload test took 43 s with DXC and was not done after 400 s with FXC. Next: run the WARP half with the Windows SDK's DXC. No
      Windows package holds this renderer today; one that will should carry DXC too. Done when `deferred` and `headless` run on
      WARP within five minutes each.
- [ ] **The larger detector is not timed where it would run** (S, ★★). DEIM-D-FINE-M is measured on one thread of an
      arm64 CPU (`docs/running.md`), not with 2, 4 or 6 threads, nor on a Raspberry Pi 5 or a graphics card, and 50 photos are few. Next: time it on the Pi and
      on the RX 9070 XT, and look at a day of its visits beside N's. Done when `docs/running.md` says where M keeps
      ObservANT's 500 ms a picture.
- [ ] **Your own files: read a real NAS and answer 20 real questions** (M, ★★★). Small real shares were read on a
      Snapdragon, and 15 of 20 questions a model wrote found their file
      ([docs/knowledge.md](docs/knowledge.md#measuring-the-search)); no large share was read yet. Next: search by meaning (below),
      then `knowledge measure` again. Done when 16 of the first 18 have the right file among the five places; the constants in `crates/knowledge/src/query.rs` and `crates/knowledge/src/store.rs` move until then.
- [ ] **Your own files: measure the search by meaning** (S, ★★★). It is built and fast enough at three million passages
      ([docs/knowledge.md](docs/knowledge.md#search-by-meaning)). On 7,167 real passages it put the right file higher for
      questions in other words than the file ([figures](docs/knowledge.md#names-as-a-list-of-their-own)). On 255 made-up
      questions it put 211 right files among the five instead of 197, and gave as many right answers
      ([figures](docs/knowledge.md#words-names-and-meaning)). Next: the same on a larger index. Move `near_enough` of the model in
      `KNOWN` in `crates/knowledge/src/local.rs` by what it shows; the points stay. Done
      when `--against` says that it finds more files than words alone, with p below 0.05, and a search on the computer that will
      serve takes under two seconds, the first one after a start too.
- [ ] **Your own files: how fast the model for meaning is on other processors** (S, ★★). Its speed was measured on one x64 desktop
      under Windows ([docs/knowledge.md](docs/knowledge.md#the-model-for-meaning-inside-the-program)). The lanes replay its contract
      and its memory test on Linux x64, Linux ARM64, Windows x64 and Windows ARM64. In the app a Snapdragon X made the points of
      about 9 passages a second and searched in 0.10 to 0.14 s (2027-01-01). Next: time `understand` there alone, and on a
      Raspberry Pi 5. On Linux also replace the model's files during `understand`: where they are mapped, one that gets shorter ends
      the program. Under Windows the job went on. Done when the guide has a row for each.
- [ ] **Your own files: say which word of a question stands in no file** (S, ★★★). Of 11 questions whose answer stands in no file
      Qwen3-0.6B guessed at 8 on 2027-01-01: "the new bicycle costs 96 euros", from a mail about electricity. As a doubt this rule
      took back too many right answers ([docs/knowledge.md](docs/knowledge.md#the-line-behind-an-answer-and-the-doubt)). Next: a note
      beside the answer instead ("bicycle" stands in none of these files), with words alone and with meaning. Done when it stands at
      most of such guesses and at few right answers, on archives it was not made with.
- [ ] **Your own files: meaning loses answers about the newest** (S, ★★). Of 31 such questions words alone answer 27 and the model
      inside 25 ([docs/knowledge.md](docs/knowledge.md#the-model-for-meaning-inside-the-program)). Of the two it loses, one
      has the right file at place four instead of one, the other at place one and is misread. Next: see what pushes the first one
      down. Done when meaning loses none that words answer.
- [ ] **Your own files: an index made with Ollama is made anew for the model inside** (S, ★). Ollama tells a digest of the model, the
      model inside and llama-server tell none, so `must_be` in `crates/knowledge/src/meaning.rs` takes them for two models. Next: let
      a recipe in `crates/knowledge/src/inside.rs` name the digests whose points fit, once they were compared as the GGUF file of
      llama-server was. Done when such an index is searched with the model inside without a new start.
- [ ] **Your own files: a folder called like a year counts by the files' dates** (S, ★★). "How many files are in the folder 2026"
      counts only files of that year, and one without a day in its name and text has the year it was written in
      (`known` in `crates/knowledge/src/names.rs`). So a paper put there in January 2027 is not counted. Next: a folder
      that the question calls by a year limits by its path alone. Done when a test with a later file counts it.
- [ ] **Your own files: a file found only by its name can be pushed out** (S, ★★). With `--meaning` a page that words and meaning
      both find counts twice, a name once ([docs/knowledge.md](docs/knowledge.md#how-the-right-page-is-found)). The only file
      called "Impfung Hund", whose text does not say "Impfung", had place 6 behind three letters that do, and 18 behind forty.
      Without `--meaning` names and text now count in one order. Next: measure that file again, and the new order on a real
      folder, where the names had been [a list of their own](docs/knowledge.md#names-as-a-list-of-their-own). Done when that file is among the five behind forty letters, and `--against` shows no fewer right files among the
      five, also for the questions `by name`.
- [ ] **Your own files in the app** (L, ★★★). The bridge is there: `src/api/knowledge.rs`
      ([docs/knowledge.md](docs/knowledge.md#for-a-host)). Next: a folder picker in ANThology, and in OmniAccelerANT the gitlink,
      the bindings and a page that adds a folder, shows the progress and the running step, answers with sources, hands over the
      earlier questions of the chat, and stops the answer when it closes. Done when the installed app reads
      a folder and answers on Windows arm64, Windows x64 and Linux.
- [ ] **Your own files: a file that crashes its reader ends the app** (M, ★★). `knowledge read` starts its reader again; the app
      reads in its own process ([docs/knowledge.md](docs/knowledge.md#for-a-host)). Next: ship the program beside the app and let
      `src/knowledge_host` read through it. Done when a file that aborts the reader costs that file and no window.
- [ ] **Your own files: a step for words the table does not know** (M, ★★). The steps after a search know files by their names
      and by two fixed tables of about 850 things ([docs/knowledge.md](docs/knowledge.md#the-steps-after-a-search)). "Which
      insurances do we have" finds none that is called liability only, and a list of all repairs misses the paper that calls one a
      service. Naming the kinds of 13 things won no question of 281. For OmniAccelerANT's TP-W6.13 this work
      learned: rules that pick the step gave Qwen3-0.6B 37 of 60 right answers, choosing by itself 12, one search 14. Asked for
      other search words, Qwen3-4B named wrong ones. Next: let the model for meaning say which names are near a word. Done when
      questions about things outside the table count and list right, no other answer is lost, and no step takes over a second.
- [ ] **Your own files: a question the files do not answer** (S, ★★). Asked what the heating in the workshop cost, Qwen3.5-4B
      named who paid for it instead of saying that no file tells
      ([docs/knowledge.md](docs/knowledge.md#words-names-and-meaning)). Next: tell the model when no place holds the rarest word of
      the question. Done when none of the questions of the kind `no answer` gets a made-up one, and no other answer is lost.
- [ ] **Your own files: a scan is found by the end of its name only when counted** (S, ★★). "Where is the Zeugnis" shows no
      `Berufsschulzeugnis.pdf` without a text, for a search looks for the beginning of a word
      ([docs/knowledge.md](docs/knowledge.md#how-the-right-page-is-found)). `compounds` in `crates/knowledge/src/names.rs` knows such
      names, and only the steps ask it. Next: let the first search ask it for words of five letters and more. Done when that file is
      the first place, and none of the 281 questions loses its file.
- [ ] **Your own files: `measure --answers` knows few wordings** (S, ★). "Twice" for 2, "deux" and "trois" in a French answer,
      "7, 0 und 2" for "7 0 2" and "wird nicht benannt" count as wrong ([docs/knowledge.md](docs/knowledge.md#whole-answers)), and
      "there are no bills, as all four sources ..." counts as a right 4. Next: add these number words and the ways to say that
      something is not there, and read no count in a sentence that denies the thing. Done when each of the five is graded right,
      with the earlier figures measured again.
- [ ] **Your own files: a file that lies about itself** (M, ★★). An order in a wording the cut does not know can still change the
      value a model gives for its own file: two of ten with Qwen3-4B, five with Qwen3-0.6B
      ([docs/knowledge.md](docs/knowledge.md#the-steps-after-a-search)). The core now marks the line a value stands in, or doubts
      the answer: 28 of 31 recorded ones. Next: OmniAccelerANT shows the marks and `unsure.text`. Done when a reader sees for each
      of the ten where the value comes from.
- [ ] **Your own files: wrong answers nobody doubts** (M, ★★★). Of 797 recorded answers that state something wrong the rules
      doubt 45 ([docs/knowledge.md](docs/knowledge.md#the-line-behind-an-answer-and-the-doubt)). Most of the others take a real
      number from the wrong line, or leave out a part of a list; four of five show a marked line. Rules that compare the answer's
      file with the others took back as many right answers as they caught wrong ones on new files, and were taken out. Next: the
      words of the whole index, which tell a rare word from a typing error, and for a list how many files fit. Done when
      `knowledge measure --answers` on an archive no rule was made with shows at most 1 of 50 right answers in doubt and a third
      of the wrong ones.
- [ ] **Your own files: right answers that are doubted** (S, ★★). Four kinds are left: a sum whose parts the answer does not name
      ("2,370 euros with the setting up"), a difference or a date the model reckons itself, a right value beside a made-up
      detail, such as the date of its letter, and a right half beside "for 2025 the files name nobody". To accept any sum of two
      amounts of one file would have freed 3 recorded right answers and 3 wrong ones. Next: name only the detail as uncertain
      and leave the answer. Done when none of 40 new ordinary questions of each kind is doubted.
- [ ] **The bridge still has a reason nobody gives** (S, ★). `KnowledgeUnsureReason::OtherFits` is never sent since the core lost
      that rule. Next: take it out of `src/api/knowledge.rs` with the next generation of the bridge, and out of OmniAccelerANT's
      `switch`. Done when `rg OtherFits` finds nothing in either.
- [ ] **Your own files: a mark of three lines** (S, ★). Lines of 45 letters and more without a dot are read as one sentence, so a
      prescription or a list of notes is marked as a block (`lines` in `crates/knowledge/src/lines.rs`). Next: end a line where the
      first word of the next one would still have fitted. Done when such a list marks one line, and a wrapped letter still its
      sentence.
- [ ] **Your own files: tests of the erasing fail on a busy computer** (S, ★★). They hold real waits against 500 ms. In 6 runs of
      the whole crate on Windows (2026-12-31) 3 failed, each time in `settle_tests` and once also in `meaning_tests`; beside a
      container build 3 tests failed at once, and one wait took 5.4 s. `another_program_gets_in_between_two_turns` alone failed
      in 8 of 12 runs while the drive was nearly full. Next: count turns instead of time, or a clock of the test's own. Done when
      20 runs beside a build are green.
- [ ] **Your own files: the line of a counted file** (S, ★). "2 of 5 files, Miller in the text" marks the line only when the row
      shows it. A row leaves out the lines several files share (`places_of` in `crates/knowledge/src/steps.rs`), and the name is
      mostly in one. Next: keep the lines that hold the counted words. Done when each counted file shows its line.
- [ ] **Your own files: time the steps on the family's computer** (S, ★★). The limit of 45 seconds is reckoned from 20 tokens a
      second on a Snapdragon's NPU, and measured on a desktop only. Next: `knowledge measure --answers` there. Done when none of
      the 60 answers takes over 60 seconds.
- [ ] **Your own files for the family** (L, ★★★). A server over the same index with one login, for the home network and the VPN
      ([docs/knowledge.md](docs/knowledge.md)). Done when a browser on another computer gets an answer after a login, and none without.
- [ ] **The visit scenarios are synthesised** (S, ★★). `crates/observant/tests/scenarios` replays five,
      written from the hand observations in `docs/observant.md`. The owner replaces each with a
      `--record-scenario` run from the Pi.

## P2 — medium

- [ ] **A playground of inference backends** (L, ★★★; owner, 2026-12-29: after the private file search is done). The images
  carry runtimes that no app uses. A person picks a network, a backend and a device, and sees on their own machine how fast
  it is, how much memory it takes and whether its answer is right.
  - Backends beside ONNX Runtime: IREE first, then LiteRT and TVM. Networks: the detector first, since ModelANT's contract
    pictures show a wrong backend at once, then speech to text, then a small language model.
  - One trait here, with the backend as data (runtime, device, precision, model file), for OmniAccelerANT and ObservANT.
    AccelerANTgine gets the same choice in C++ under the same contract.
  - ModelANT builds each network once per backend and target, such as an IREE module for CPU, Vulkan or CUDA, with its
    checksum. A backend that cannot take a network says so in the table; it never falls back unseen.
  - The app stays small: a backend and its models are loaded on demand, checked by checksum. That is a choice of the user at
    run time, not a cargo feature.
  - Done when the app compares ONNX Runtime with IREE on the detector on Windows and Linux, on the CPU and one graphics card,
    with the time per picture, the start time, the memory and the contract's verdict side by side.

- [ ] **Your own files: what is not read yet** (L, ★★). Scanned pages (`page_todo` lists them), photos, sound and film; files over
      256 MB; archives, `pst` among them. A file a cloud drive keeps only as a placeholder is downloaded when it is read: ask first.
      Each kind is done when a test file of it answers a question.
  - Scans come first, with PP-OCRv6 (Apache-2.0, ONNX files from PaddlePaddle): the small model finds the lines (10 MB), the medium
    one reads them (77 MB). Its alphabet has the umlauts, ß, €, § and °, but no `„`. `pdf_oxide` already hands out a page's
    pictures; its own text recognition links other runtimes, so ours runs the models.
  - Measured on 2027-01-02 with three made-up German pages at 200 dpi, each clean, crooked by 2 degrees and badly copied, on 8
    processor threads: the medium reader got 95 to 100 % of the words in 0.8 to 1.5 s a page, the small one (21 MB) 85 to 100 %
    in 0.3 to 0.4 s. The small one mostly loses spaces. Both took about 1 GB of memory.
  - A page on its side or its head gives nonsense, but the reader says so: its certainty is 0.6 to 0.8 there and 0.98 or more
    on a page the right way up. So a page below 0.9 is turned and read again.
  - Left: real scans, the time on DirectML, and tables, whose columns a line by line reading mixes up.
- [ ] **Watch the weekly riscv64 GPU run's 180 minutes** (M, ★★). Four of the last five runs were cut off at the
      old 120. Run 50570110338 (2026-12-20) had only come to `feature_matrix`, the renderer's twelfth test file.
      Done when a scheduled run is green; if one hits the limit again, shards split the suites, as
      BeschleunigerBallett's `run-riscv64-tests.sh` does.

The renderer entries below come from BeschleunigerBallett's bridge and feature plan (2026-11-18; the ids are the
plan's). Its C++ and bridge work is in BB's `BACKLOG.md`.

### Quality queue

The top 5 of `logs/code-quality/queue.md` (`bash scripts/linux/quality-report.sh`), leaving out `doc-dupes-hub.allow`, which the owner keeps in every AGENTS.md,
and two rows the owner kept on 2026-11-17: `large-files.allow`'s `images/Rust.webp` (lossy VP8 already; smaller is a visibly worse hero image)
and `rust-function-size.allow`'s burn_demos `main` (the subcommand dispatch alone). Re-sync when it moves.

## P3 — ideas, chores and blocked work

- [ ] **`crates/text` asks for `log` in the browser too** (S, ★). Only `genai.rs` writes to it, which no browser builds, so clippy
      for wasm32 warns of an unused dependency. Next: move `log` to the targets of `libloading` in `crates/text/Cargo.toml`. Done
      when `ci-container-steps.sh fmt-clippy` shows no such warning.
- [ ] **Screen-space reflections reach further than the deferred path's plain surfaces** (L, ★★). Left out so far: the
      forward path, whose prepass keeps no normals and no materials, and surfaces with a coat, a sheen or stretched
      highlights, which mirror the sky alone. A mirror in a mirror strays further from the path tracer than the sky does
      in one of two views (`tests/sky_visibility.rs`), so the switch stays off by default. Done when both mirror the
      picture and the path tracer comparison covers them.

- [ ] **A GPU round proves the hub's package checks** (S). `verify-gpu-packages.sh`, `profile-gpu-packages.sh` and the
      detector parity check prove, open and start the packages with ANTfrastructure's `verify-gpu-packages.sh` and
      `gpu_package_*`. Their suites use stand-in packages; on real ones they run without a
      card in the GPU workflows, and with one only in a hand run on the owner's machine. Done when an AMD and an NVIDIA
      round pass and `inference_devices()` names each card as loading, which no run has shown yet.

- [ ] **chrono is lockfile-only: drop the last RUSTSEC-2026-0543 ignore** (S). Since 2026-11-18 `kataglyphis_core`
      and `observant` use `jiff` and `wmi` runs without its chrono default, so nothing built needs chrono and
      `deny.toml` ignores nothing. `Cargo.lock` still holds it through `cubecl-environment`'s optional `turso`
      (`turso_core` 0.8.3), which this workspace never builds, so `cargo audit` (lockfile) still needs the ignore in
      `.cargo/audit.toml`. Done when a cubecl or turso release drops chrono and that ignore goes.

- [b] **`wgpu` 31 waits for `egui-wgpu`** (S, ★). Its newest release, 0.38.1 (2026-12-25), wants `wgpu` 30. Blocked on
      that project. Then: drop `allowedVersions` in `.github/renovate.json`. Done when `Cargo.lock` holds `wgpu` 31.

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

- [ ] **Glass: what the extensions ask and no mode draws yet** (M, ★). `KHR_materials_transmission`, `_volume` and
      `_iridescence` are drawn since 2026-12-25 ([shaders.md](docs/shaders.md)). Open: (1) their textures, with the other
      layers' (more bindings than the material has). (2) In raster, other glass and blended surfaces behind glass: one
      more copy of the picture for each layer. (3) A body inside a body: the path takes the last skin it crossed for the
      medium it is in. (4) Coloured shadows in raster, and in the traced shadows of the deferred path: both cast a whole one.

- [ ] **Persist a pipeline cache in the native viewer, if it pays** (S, ★). Plan X16. Measure a cold against a warm
      start on Vulkan first (RX 9070 XT, lavapipe): drivers keep their own shader caches, and naga's parse and SPIR-V
      emission run at every start regardless. If it pays: `wgpu::Features::PIPELINE_CACHE` where offered, one
      `PipelineCache` from `pipeline_cache/<pipeline_cache_key(&adapter_info)>` with `fallback: true` through the 15
      `cache: None` sites, written on a graceful exit; the windowed native viewer only (not `new_headless`, so
      `cargo test` never writes it), and `pipeline_cache/` in `.gitignore`.

- [ ] **An amd64 crash of the GPU tests is unreproduced** (S). On 2026-10-19 the headless tests segfaulted now and
      then in parallel on the Ryzen 9950X dev host. The arm64 crash has its cause, llvmpipe at 256-bit vectors, which
      the tests now refuse ([testing.md](docs/testing.md#the-gpu-tests-must-render)); amd64 has none. When one dies,
      the JUnit record names the binary and its `ADAPTER:` line the width: loop that binary at `--test-threads 4`
      under `gdb -batch -ex run -ex "thread apply all bt"` and record the stack here.

- [ ] **Ending a run is not proven on a GPU** (S, ★). `RunStopper` ends a run between two operators, proven on the
      CPU provider. DirectML and MIGraphX may join the whole model into one operator; a stop then waits for its end.
      Done when `stopped_run.rs`'s real-model test has run on `directml` and on an AMD or NVIDIA package, with the
      time from stop to end noted in `docs/observant.md`.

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
device never falls back to the CPU.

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
- [ ] **TP-W2.4: local text on Android** (L, ★★). `text_local_available` and the GenAI path are
      `cfg(any(target_os = "linux", windows))` (`src/api/text.rs`); widen them to Android once the image builds
      GenAI for Android (hub LAI-H6). Done when the APK on the emulator decodes the tiny model locally.
- [ ] **TP-W3.7: `tensorrt` on a card** (S, ★★). The device is in source since 2026-12-31 and never ran on a card. Done
      when a receipt on the owner's RTX 2080 shows the detector's operators on `TensorRTPluginExecutionProvider`, with the
      CPU's cats on `two_cats.jpg`. It needs the hub's `:latest-nvidia` image, whose `ORT_TENSORRT_EP_ROOT` names the
      plugin, and a build of this repository without a package's own device. The hub's `verify_ort_profile.py` has no
      name for the provider yet.
- [b] **TP-W7.2: a Hailo backend through libhailort** (L, ★). libhailort directly, not GStreamer `hailonet`, which
      Windows lacks: a verified library path, `/dev/hailo0`, the HEF, decoding through `vision_core`. A `hailo` device
      is opt-in, labelled "Hailo (experimental, unverified)" on x64, offered only when a device is found, never chosen
      by `auto`, and a failing device errors instead of falling back. Blocked on the HEF (hub CON315). Done when the
      Pi 5 AI HAT+ 2 (Hailo-10H) matches the CPU's cats on `two_cats.jpg`.
- [ ] **TP-W11.1: a `qnn` device** (S, ★). In source since 2026-12-27 and measured on a Snapdragon X under Windows. Left:
      OxidANT's own arm64 packages carry no plugin yet (`Copy-ChainQnnBeside`), and Linux never ran on a Snapdragon.
- [ ] **TP-W11.3: a `migraphx` device on Windows** (M, ★). `migraphx` parses on Linux only today; register the
      `:winamd64-rocm` plugin module (hub CON314) on Windows for win-x64-amd parity. Done when a receipt on the
      RX 9070 XT under Windows shows the detector on MIGraphX.
