//! Webcam → ONNX person-detection engine (native only): frames to the texture, detections out.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use kataglyphis_media::{CameraSource, CaptureConfig, CaptureSession};
use kataglyphis_probes::{self as probes, Stage};

use crate::detection_history::{DetectionLog, RanOn};
use crate::person_detection::{PersonDetector, RunStopped, RunStopper};
use crate::texture_abi::{ApiVersionFn, PushFrameFn, API_VERSION, OK};
use crate::Detection;

/// Consecutive failed runs after which the engine gives up: a model that fails every frame will not recover.
const MAX_FAILED_RUNS: u32 = 30;

pub struct EngineEvent {
    pub detections: Vec<Detection>,
    pub backend: &'static str,
    pub execution_provider: &'static str,
    pub frame_sequence: u64,
    pub pts_ms: Option<u64>,
    pub inference_ms: f64,
    pub fps: f32,
}

/// Runs on the inference worker thread, once per inferred frame.
/// The running session's engine and its latest frame, for the agent's `webcam_status`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineStatus {
    pub backend: &'static str,
    pub execution_provider: &'static str,
    pub fps: f32,
    /// `None` until the first frame is inferred.
    pub frame_sequence: Option<u64>,
    /// The latest inferred frame's wall-clock time, milliseconds since the Unix epoch.
    pub unix_ms: Option<u64>,
}

pub type DetectionsHook = Arc<dyn Fn(&[Detection]) + Send + Sync>;

pub struct EngineConfig {
    pub source: CameraSource,
    pub width: u32,
    pub height: u32,
    pub framerate: u32,
    pub model_path: String,
    pub score_threshold: f32,
    /// An ORT device name; `None` takes `KATAGLYPHIS_ORT_DEVICE`.
    pub device: Option<String>,
    /// Class ids to keep; empty keeps every class.
    pub classes: Vec<i64>,
    /// Flutter texture to feed; `None` runs headless (container CI, tests).
    pub texture: Option<TextureTarget>,
    /// Called with every inference result; the ESP32 bridge hooks in here, so a
    /// detection reaches the board without a round trip through Dart.
    pub on_detections: Option<DetectionsHook>,
    /// Where every inferred frame's detections are kept for the agent's read tools.
    pub history: Option<Arc<DetectionLog>>,
}

pub struct TextureTarget {
    /// DLL exporting the `knt_*` C ABI (the native inference plugin).
    pub library: String,
    pub texture_id: i64,
}

struct TexturePusher {
    /// Keeps the plugin DLL pinned while `push` is callable.
    _lib: libloading::Library,
    push: PushFrameFn,
    texture_id: i64,
}

impl TexturePusher {
    fn new(target: &TextureTarget) -> Result<Self> {
        // The Flutter engine already loaded the plugin DLL; this only bumps its refcount.
        unsafe {
            let lib = libloading::Library::new(&target.library)
                .with_context(|| format!("failed to open texture library `{}`", target.library))?;
            let version: libloading::Symbol<ApiVersionFn> = lib
                .get(b"knt_api_version\0")
                .context("`knt_api_version` not exported by texture library")?;
            let actual = version();
            anyhow::ensure!(
                actual == API_VERSION,
                "texture ABI version {actual}, expected {API_VERSION}"
            );
            let sym: libloading::Symbol<PushFrameFn> = lib
                .get(b"knt_push_frame\0")
                .context("`knt_push_frame` not exported by texture library")?;
            let push = *sym;
            Ok(Self {
                _lib: lib,
                push,
                texture_id: target.texture_id,
            })
        }
    }

    fn push(&self, rgba: &[u8], width: u32, height: u32) -> bool {
        // The plugin reads width * height * 4 bytes through the pointer, so a shorter slice never reaches it.
        if !holds_frame(rgba.len(), width, height) {
            return false;
        }
        unsafe { (self.push)(self.texture_id, rgba.as_ptr(), width, height) == OK }
    }

    /// Pushes every captured frame, so the preview keeps the camera's rate while the model is busy with one.
    fn into_observer(self) -> kataglyphis_media::FrameObserver {
        let mut rejected = false;
        Box::new(move |frame| {
            let pushing = probes::span(Stage::Display);
            let pushed = self.push(&frame.rgba, frame.width, frame.height);
            drop(pushing);
            // Once per streak: a texture that is gone rejects every frame.
            if !pushed && !rejected {
                log::warn!("texture push rejected frame {}", frame.sequence);
            }
            rejected = !pushed;
        })
    }
}

/// Whether `len` bytes hold a packed RGBA frame of `width` x `height`; a size past `usize` holds in no slice.
fn holds_frame(len: usize, width: u32, height: u32) -> bool {
    (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .is_some_and(|needed| len >= needed)
}

/// Events per second over the kept instants: intervals over their span, 0 until two exist.
fn rolling_fps(recent: &VecDeque<Instant>) -> f32 {
    match (recent.front(), recent.back()) {
        (Some(first), Some(last)) if recent.len() >= 2 => {
            let span = last.duration_since(*first).as_secs_f32();
            if span > 0.0 {
                (recent.len() - 1) as f32 / span
            } else {
                0.0
            }
        }
        _ => 0.0,
    }
}

pub struct WebcamEngine {
    capture: CaptureSession,
    status: Arc<Mutex<EngineStatus>>,
    stop: Arc<AtomicBool>,
    stopper: RunStopper,
    worker: Option<JoinHandle<()>>,
}

/// One frame through the model: the detector in the app, a stand-in where a test needs a model that fails.
pub(crate) type Detect =
    Box<dyn FnMut(&[u8], u32, u32, f32, Option<&[i64]>) -> Result<Vec<Detection>> + Send>;

/// Hears every result, and once an `Err` when the session ends by itself.
type OnEvent = Box<dyn Fn(Result<EngineEvent, String>) + Send + 'static>;

/// What the inference worker keeps once the capture runs.
struct Inference {
    detect: Detect,
    /// Ends a run of `detect` in flight.
    stopper: RunStopper,
    backend: &'static str,
    execution_provider: &'static str,
    score_threshold: f32,
    classes: Vec<i64>,
    on_detections: Option<DetectionsHook>,
    history: Option<Arc<DetectionLog>>,
}

fn open_detector(model_path: &str, device: Option<&str>) -> Result<PersonDetector> {
    match device {
        #[cfg(any(target_os = "linux", windows))]
        Some(device) => PersonDetector::on_device(model_path, device),
        #[cfg(not(any(target_os = "linux", windows)))]
        Some(device) => anyhow::bail!("no ORT device '{device}' on this target"),
        None => PersonDetector::new(model_path),
    }
}

impl WebcamEngine {
    /// Starts capture and inference; `on_event` gets every result, and once an `Err` when the session ends by itself.
    pub fn start(config: EngineConfig, on_event: OnEvent) -> Result<Self> {
        let model_path = crate::person_detection::resolve_model_path(Some(&config.model_path));
        let stopper = RunStopper::default();
        let mut detector =
            open_detector(&model_path, config.device.as_deref())?.stopped_by(&stopper);

        let pusher = config
            .texture
            .as_ref()
            .map(TexturePusher::new)
            .transpose()?;

        let capture = CaptureSession::start_observed(
            CaptureConfig {
                source: config.source,
                width: config.width,
                height: config.height,
                framerate: config.framerate,
            },
            pusher.map(TexturePusher::into_observer),
        )?;
        let (backend, execution_provider) =
            (detector.backend_name(), detector.execution_provider());
        let inference = Inference {
            detect: Box::new(move |rgba, width, height, score, filter| {
                detector.infer_rgba(rgba, width, height, score, filter)
            }),
            stopper,
            backend,
            execution_provider,
            score_threshold: config.score_threshold,
            classes: config.classes,
            on_detections: config.on_detections,
            history: config.history,
        };
        Self::run(capture, inference, on_event)
    }

    /// The inference worker over `capture`'s frames.
    fn run(capture: CaptureSession, inference: Inference, on_event: OnEvent) -> Result<Self> {
        let frames = capture.frames();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_worker = stop.clone();
        let stopper = inference.stopper.clone();
        let status = Arc::new(Mutex::new(EngineStatus {
            backend: inference.backend,
            execution_provider: inference.execution_provider,
            fps: 0.0,
            frame_sequence: None,
            unix_ms: None,
        }));
        let status_worker = status.clone();
        let worker = std::thread::Builder::new()
            .name("webcam-inference".into())
            .spawn(move || {
                infer_until_done(&frames, &stop_worker, inference, &status_worker, &on_event);
            })
            .context("failed to spawn webcam inference worker")?;
        Ok(Self {
            capture,
            status,
            stop,
            stopper,
            worker: Some(worker),
        })
    }

    pub fn status(&self) -> EngineStatus {
        *self
            .status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Whether the session ended by itself: its worker left after a capture or model failure.
    pub fn is_finished(&self) -> bool {
        self.worker.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// Ends the worker and its model run in flight without waiting for them; `stop` and the drop wait.
    pub fn request_stop(&self) {
        self.stop.store(true, Ordering::Release);
        self.stopper.stop();
    }

    pub fn stop(&mut self) {
        self.request_stop();
        self.capture.stop();
        if let Some(worker) = self.worker.take() {
            let _ = self.stopper.join(worker);
        }
    }
}

/// Infers the latest frame until a stop, the end of the camera or `MAX_FAILED_RUNS` failures in a row.
fn infer_until_done(
    frames: &kataglyphis_media::FrameSlot,
    stop: &AtomicBool,
    mut inference: Inference,
    status: &Mutex<EngineStatus>,
    on_event: &OnEvent,
) {
    let mut recent: VecDeque<Instant> = VecDeque::with_capacity(32);
    let mut failed_runs = 0u32;
    while !stop.load(Ordering::Acquire) {
        let Some(frame) = frames.take_latest(Duration::from_millis(200)) else {
            if frames.is_closed() {
                report_closed(frames, stop, on_event);
                break;
            }
            continue;
        };

        probes::set_frame(frame.sequence);
        let started = Instant::now();
        let filter = (!inference.classes.is_empty()).then_some(inference.classes.as_slice());
        let detections = match (inference.detect)(
            &frame.rgba,
            frame.width,
            frame.height,
            inference.score_threshold,
            filter,
        ) {
            Ok(d) => d,
            Err(e) if e.is::<RunStopped>() => break,
            Err(e) => {
                failed_runs += 1;
                // The first of a streak: every frame of a broken model would say the same.
                if failed_runs == 1 {
                    log::error!("inference failed on frame {}: {e:#}", frame.sequence);
                }
                if failed_runs >= MAX_FAILED_RUNS {
                    on_event(Err(format!("inference keeps failing: {e:#}")));
                    break;
                }
                continue;
            }
        };
        failed_runs = 0;
        let inference_ms = started.elapsed().as_secs_f64() * 1000.0;

        let _publishing = probes::span(Stage::Publish);
        if let Some(on_detections) = &inference.on_detections {
            on_detections(&detections);
        }
        if let Some(history) = &inference.history {
            let ran_on = RanOn {
                backend: inference.backend,
                execution_provider: inference.execution_provider,
            };
            history.record(frame.sequence, ran_on, &detections);
        }

        recent.push_back(Instant::now());
        while recent.len() > 30 {
            recent.pop_front();
        }
        let fps = rolling_fps(&recent);
        note_frame(status, fps, frame.sequence);

        on_event(Ok(EngineEvent {
            detections,
            backend: inference.backend,
            execution_provider: inference.execution_provider,
            frame_sequence: frame.sequence,
            pts_ms: frame.pts_ms,
            inference_ms,
            fps,
        }));
    }
}

/// Closed by `stop()` there is nothing to say; closed by the pipeline, the viewer must hear why.
fn report_closed(frames: &kataglyphis_media::FrameSlot, stop: &AtomicBool, on_event: &OnEvent) {
    if !stop.load(Ordering::Acquire) {
        let reason = frames.error();
        on_event(Err(
            reason.unwrap_or_else(|| "the camera stream ended".into())
        ));
    }
}
/// The latest frame into the session's status, for the agent's `webcam_status`.
fn note_frame(status: &Mutex<EngineStatus>, fps: f32, sequence: u64) {
    let mut latest = status
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    latest.fps = fps;
    latest.frame_sequence = Some(sequence);
    latest.unix_ms = Some(crate::utils::unix_ms_now());
}

impl crate::session_slot::Session for WebcamEngine {
    fn is_finished(&self) -> bool {
        WebcamEngine::is_finished(self)
    }

    fn request_stop(&self) {
        WebcamEngine::request_stop(self);
    }
}

impl Drop for WebcamEngine {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::mpsc;

    use super::*;

    /// The model `scripts/linux/fetch-models.sh` puts in the checkout; `None` skips, unless CI demands it.
    fn model() -> Option<String> {
        let path = crate::person_detection::resolve_model_path(None);
        if std::path::Path::new(&path).is_file() {
            return Some(path);
        }
        let required = std::env::var("KATAGLYPHIS_REQUIRE_MODEL").as_deref() == Ok("1");
        assert!(
            !required,
            "no model at {path}: scripts/linux/fetch-models.sh fetches it"
        );
        eprintln!("SKIP: no model at {path}");
        None
    }

    fn config(model_path: String, texture: Option<TextureTarget>) -> EngineConfig {
        EngineConfig {
            source: CameraSource::Test,
            width: 320,
            height: 240,
            framerate: 15,
            model_path,
            score_threshold: 0.5,
            device: None,
            classes: vec![0],
            texture,
            on_detections: None,
            history: None,
        }
    }

    fn start_err(config: EngineConfig) -> String {
        match WebcamEngine::start(config, Box::new(|_| {})) {
            Ok(_) => panic!("the engine started"),
            Err(e) => format!("{e:#}"),
        }
    }

    #[test]
    fn fps_needs_two_instants_and_a_span() {
        let t = Instant::now();
        assert_eq!(rolling_fps(&VecDeque::new()), 0.0);
        assert_eq!(rolling_fps(&VecDeque::from([t])), 0.0);
        assert_eq!(rolling_fps(&VecDeque::from([t, t])), 0.0);
    }

    #[test]
    fn fps_counts_intervals_over_the_span() {
        let t = Instant::now();
        let recent: VecDeque<Instant> = (0..31)
            .map(|i| t + Duration::from_millis(100 * i))
            .collect();
        assert!(
            (rolling_fps(&recent) - 10.0).abs() < 1e-3,
            "{}",
            rolling_fps(&recent)
        );
    }

    #[test]
    fn a_missing_model_fails_the_start() {
        let err = start_err(config("/nonexistent/model.onnx".into(), None));
        assert_eq!(err, "no ONNX model at /nonexistent/model.onnx");
    }

    #[test]
    fn a_missing_texture_library_names_itself() {
        let Some(model) = model() else { return };
        let _turn = crate::model_turn();
        let target = TextureTarget {
            library: "/nonexistent/libplugin.so".into(),
            texture_id: 1,
        };
        let err = start_err(config(model, Some(target)));
        assert!(
            err.contains("failed to open texture library `/nonexistent/libplugin.so`"),
            "{err}"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_library_without_the_texture_abi_is_refused() {
        let target = TextureTarget {
            library: "libc.so.6".into(),
            texture_id: 1,
        };
        let err = match TexturePusher::new(&target) {
            Ok(_) => panic!("accepted a library without the texture ABI"),
            Err(err) => format!("{err:#}"),
        };
        assert!(err.contains("`knt_api_version` not exported"), "{err}");
    }

    /// `source` compiled into a shared library in `directory`: a stand-in for the native plugin.
    #[cfg(target_os = "linux")]
    fn texture_stub(directory: &std::path::Path, source: &str) -> String {
        let (file, library) = (directory.join("stub.c"), directory.join("stub.so"));
        std::fs::write(&file, source).unwrap();
        let cross_compiler = if cfg!(target_arch = "riscv64") {
            std::env::var_os("CC_riscv64gc_unknown_linux_gnu")
        } else {
            None
        };
        let compiler = cross_compiler
            .or_else(|| std::env::var_os("CC"))
            .unwrap_or_else(|| "cc".into());
        assert!(std::process::Command::new(compiler)
            .args(["-shared", "-fPIC"])
            .arg(&file)
            .arg("-o")
            .arg(&library)
            .status()
            .unwrap()
            .success());
        library.to_string_lossy().into_owned()
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_wrong_texture_version_is_refused_before_loading_the_callback() {
        let directory = tempfile::tempdir().unwrap();
        let source = format!(
            "int knt_api_version(void) {{ return {}; }}",
            API_VERSION + 1
        );
        let library = texture_stub(directory.path(), &source);
        let target = TextureTarget {
            library,
            texture_id: 1,
        };
        let err = match TexturePusher::new(&target) {
            Ok(_) => panic!("accepted an incompatible texture ABI"),
            Err(err) => format!("{err:#}"),
        };
        assert!(
            err.contains(&format!(
                "texture ABI version {}, expected {API_VERSION}",
                API_VERSION + 1
            )),
            "{err}"
        );
        assert!(!err.contains("`knt_push_frame` not exported"), "{err}");
    }

    #[test]
    fn a_frame_holds_width_times_height_times_four_bytes_and_an_overflowing_size_holds_none() {
        assert!(holds_frame(24, 3, 2));
        assert!(holds_frame(25, 3, 2));
        assert!(!holds_frame(23, 3, 2));
        assert!(!holds_frame(usize::MAX, u32::MAX, u32::MAX));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_slice_shorter_than_its_frame_never_reaches_the_plugin() {
        let directory = tempfile::tempdir().unwrap();
        // The stub accepts every frame, so a refused push is one the pusher stopped before the call.
        let source = format!(
            "int knt_api_version(void) {{ return {API_VERSION}; }}\n\
             int knt_push_frame(long long id, const unsigned char *rgba, unsigned w, unsigned h) {{ return 0; }}"
        );
        let library = texture_stub(directory.path(), &source);
        let pusher = TexturePusher::new(&TextureTarget {
            library,
            texture_id: 7,
        })
        .unwrap();
        assert!(!pusher.push(&[0; 23], 3, 2));
        assert!(pusher.push(&[0; 24], 3, 2));
    }

    pub(crate) type Events = mpsc::Receiver<Result<EngineEvent, String>>;

    /// A session over a launch line with `detect` in place of the model, and the events it sends.
    fn fake_session(launch: &str, detect: Detect) -> (WebcamEngine, Events) {
        fake_session_with(
            launch,
            detect,
            kataglyphis_media::capture::STALL_AFTER,
            None,
        )
    }

    /// As [`fake_session`], counting a source silent for `stall` as gone.
    fn fake_session_stalling(
        launch: &str,
        detect: Detect,
        stall: Duration,
    ) -> (WebcamEngine, Events) {
        fake_session_with(launch, detect, stall, None)
    }

    /// As [`fake_session_stalling`], keeping detections in `history`.
    pub(crate) fn fake_session_with(
        launch: &str,
        detect: Detect,
        stall: Duration,
        history: Option<Arc<DetectionLog>>,
    ) -> (WebcamEngine, Events) {
        let (tx, rx) = mpsc::channel();
        let capture = CaptureSession::from_launch(
            launch,
            &CaptureConfig {
                source: CameraSource::Test,
                width: 64,
                height: 48,
                framerate: 30,
            },
            None,
        )
        .unwrap();
        capture.frames().set_stall_after(stall);
        let inference = Inference {
            detect,
            stopper: RunStopper::default(),
            backend: "fake",
            execution_provider: "none",
            score_threshold: 0.5,
            classes: Vec::new(),
            on_detections: None,
            history,
        };
        let engine = WebcamEngine::run(
            capture,
            inference,
            Box::new(move |event| {
                let _ = tx.send(event);
            }),
        )
        .unwrap();
        (engine, rx)
    }

    /// Why the session ended by itself, within 20 s, and that its worker is gone then.
    fn ending(engine: &WebcamEngine, events: &Events) -> String {
        let deadline = Instant::now() + Duration::from_secs(20);
        let reason = loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match events
                .recv_timeout(left)
                .expect("the session never ended by itself")
            {
                Ok(_) => continue,
                Err(reason) => break reason,
            }
        };
        while !engine.is_finished() {
            assert!(
                Instant::now() < deadline,
                "the worker outlived its last event"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        reason
    }

    #[test]
    fn a_camera_that_ends_ends_the_session_and_says_so() {
        let (engine, events) = fake_session(
            "videotestsrc num-buffers=5",
            Box::new(|_, _, _, _, _| Ok(Vec::new())),
        );
        assert_eq!(ending(&engine, &events), "the camera stream ended");
    }

    #[test]
    fn a_camera_that_goes_silent_ends_the_session_with_the_stall() {
        let (engine, events) = fake_session_stalling(
            "videotestsrc is-live=true ! valve drop=true",
            Box::new(|_, _, _, _, _| Ok(Vec::new())),
            Duration::from_millis(300),
        );
        assert_eq!(ending(&engine, &events), "no frame for 0.3 s");
    }

    #[test]
    fn a_model_that_fails_every_frame_ends_the_session_after_thirty_runs() {
        let runs = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let counted = runs.clone();
        let (engine, events) = fake_session(
            "videotestsrc is-live=true",
            Box::new(move |_, _, _, _, _| {
                counted.fetch_add(1, Ordering::SeqCst);
                Err(anyhow::anyhow!("a broken model"))
            }),
        );
        assert_eq!(
            ending(&engine, &events),
            "inference keeps failing: a broken model"
        );
        assert_eq!(runs.load(Ordering::SeqCst), MAX_FAILED_RUNS);
    }

    #[test]
    fn one_good_run_starts_the_failure_count_again() {
        // Every 25th run succeeds, so no streak reaches 30 and the session outlives 100 runs.
        let runs = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let counted = runs.clone();
        let (mut engine, events) = fake_session(
            "videotestsrc is-live=true",
            Box::new(move |_, _, _, _, _| {
                if (counted.fetch_add(1, Ordering::SeqCst) + 1).is_multiple_of(25) {
                    Ok(Vec::new())
                } else {
                    Err(anyhow::anyhow!("a flaky model"))
                }
            }),
        );
        let deadline = Instant::now() + Duration::from_secs(30);
        while runs.load(Ordering::SeqCst) < 100 {
            assert!(Instant::now() < deadline, "100 runs did not come in 30 s");
            std::thread::sleep(Duration::from_millis(20));
        }
        engine.stop();
        let ended: Vec<String> = events.try_iter().filter_map(Result::err).collect();
        assert!(
            ended.is_empty(),
            "ended though no streak reached 30: {ended:?}"
        );
    }

    /// The endless model on the test picture's white bar: its first run would last for centuries.
    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn a_stop_ends_a_model_run_that_hangs_and_reports_no_failure() {
        let dir = tempfile::tempdir().unwrap();
        let model = crate::endless::endless_model(dir.path());
        let (tx, rx) = mpsc::channel();
        let mut engine = WebcamEngine::start(
            EngineConfig {
                device: Some("cpu".into()),
                ..config(model.to_str().unwrap().into(), None)
            },
            Box::new(move |event| {
                let _ = tx.send(event.map(|event| event.frame_sequence));
            }),
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(60);
        while !engine.stopper.runs() {
            assert!(Instant::now() < deadline, "no run started");
            std::thread::sleep(Duration::from_millis(5));
        }
        engine.request_stop();
        while !engine.is_finished() {
            assert!(Instant::now() < deadline, "the run outlived its stop");
            std::thread::sleep(Duration::from_millis(5));
        }
        engine.stop();
        assert_eq!(rx.recv(), Err(mpsc::RecvError), "an event for no result");
    }

    #[test]
    fn headless_on_the_test_source_reports_frames_in_order_until_stopped() {
        let Some(model) = model() else { return };
        let _turn = crate::model_turn();
        let (tx, rx) = mpsc::channel();
        let mut engine = WebcamEngine::start(
            config(model, None),
            Box::new(move |event| {
                let _ = tx.send(event.expect("the session ended by itself"));
            }),
        )
        .unwrap();

        let events: Vec<EngineEvent> = (0..5)
            .map(|_| {
                rx.recv_timeout(Duration::from_secs(60))
                    .expect("no event within 60 s")
            })
            .collect();
        engine.stop();

        for pair in events.windows(2) {
            assert!(
                pair[1].frame_sequence > pair[0].frame_sequence,
                "sequence not rising"
            );
        }
        assert!(events.iter().all(|e| e.inference_ms > 0.0));
        assert!(events.last().unwrap().fps > 0.0);
        // Joined: the worker dropped its callback, so after the backlog the channel reports closed.
        let _backlog = rx.try_iter().count();
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(1)).err(),
            Some(mpsc::RecvTimeoutError::Disconnected),
            "the worker outlived stop()"
        );
    }

    #[test]
    fn events_name_the_backend_and_the_cpu_provider_and_keep_only_the_classes() {
        let Some(model) = model() else { return };
        let _turn = crate::model_turn();
        let (tx, rx) = mpsc::channel();
        let mut engine = WebcamEngine::start(
            EngineConfig {
                classes: vec![15, 16],
                ..config(model, None)
            },
            Box::new(move |event| {
                let _ = tx.send(event.expect("the session ended by itself"));
            }),
        )
        .unwrap();
        let event = rx
            .recv_timeout(Duration::from_secs(60))
            .expect("no event within 60 s");
        engine.stop();
        let primary = if cfg!(any(target_os = "linux", windows)) {
            "ort"
        } else {
            "tract"
        };
        assert_eq!((event.backend, event.execution_provider), (primary, "cpu"));
        assert!(event
            .detections
            .iter()
            .all(|d| [15, 16].contains(&d.class_id)));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_texture_gets_every_captured_frame_not_only_the_inferred_ones() {
        let Some(model) = model() else { return };
        let _turn = crate::model_turn();
        let directory = tempfile::tempdir().unwrap();
        // Counts the frames of texture 7 at the asked size; anything else is refused.
        let source = format!(
            "static int pushed;\n\
             int knt_api_version(void) {{ return {API_VERSION}; }}\n\
             int knt_push_frame(long long id, const unsigned char *rgba, unsigned w, unsigned h) {{\n\
                 if (id != 7 || !rgba || w != 320 || h != 240) return -1;\n\
                 pushed++;\n\
                 return 0;\n\
             }}\n\
             int knt_pushed(void) {{ return pushed; }}"
        );
        let library = texture_stub(directory.path(), &source);
        // The same handle the engine opens, so the counter is the one its pushes move.
        let stub = unsafe { libloading::Library::new(&library).unwrap() };
        let pushed: libloading::Symbol<unsafe extern "C" fn() -> i32> =
            unsafe { stub.get(b"knt_pushed\0").unwrap() };

        let (tx, rx) = mpsc::channel();
        let target = TextureTarget {
            library: library.clone(),
            texture_id: 7,
        };
        let mut engine = WebcamEngine::start(
            config(model, Some(target)),
            Box::new(move |event| {
                let _ = tx.send(event.map(|event| event.frame_sequence));
            }),
        )
        .unwrap();
        let inferred: Vec<u64> = (0..3)
            .map(|_| {
                rx.recv_timeout(Duration::from_secs(60))
                    .expect("no event within 60 s")
                    .expect("the session ended by itself")
            })
            .collect();
        assert!(!engine.is_finished());
        engine.stop();
        assert!(engine.is_finished());

        // The model skips frames while it is busy; the preview must not.
        let last = *inferred.last().unwrap();
        let pushed = unsafe { pushed() } as u64;
        assert!(pushed >= last, "{pushed} pushed, frame {last} inferred");
    }

    // The one test that records: the probes are shared by the whole process.
    #[cfg(all(target_os = "linux", debug_assertions))]
    #[test]
    fn a_recording_times_every_stage_of_the_frames_it_infers() {
        let Some(model) = model() else { return };
        let _turn = crate::model_turn();
        let directory = tempfile::tempdir().unwrap();
        let source = format!(
            "int knt_api_version(void) {{ return {API_VERSION}; }}\n\
             int knt_push_frame(long long id, const unsigned char *rgba, unsigned w, unsigned h) {{ return 0; }}"
        );
        let target = TextureTarget {
            library: texture_stub(directory.path(), &source),
            texture_id: 1,
        };

        probes::set_recording(true);
        let (tx, rx) = mpsc::channel();
        let mut engine = WebcamEngine::start(
            config(model, Some(target)),
            Box::new(move |event| {
                let _ = tx.send(event.map(|event| event.frame_sequence));
            }),
        )
        .unwrap();
        let inferred: Vec<u64> = (0..3)
            .map(|_| {
                rx.recv_timeout(Duration::from_secs(60))
                    .expect("no event within 60 s")
                    .expect("the session ended by itself")
            })
            .collect();
        engine.stop();
        // Android's page hands its frames in one by one instead, each under its own number.
        let handed_in = u32::MAX;
        crate::api::onnx::detect_frame(String::new(), vec![0; 64 * 48 * 4], 64, 48, handed_in)
            .unwrap();
        probes::set_recording(false);

        let spans = probes::drain();
        for stage in [Stage::Preprocess, Stage::Model, Stage::Postprocess] {
            assert!(
                spans
                    .iter()
                    .any(|span| span.stage == stage && span.frame == u64::from(handed_in)),
                "no {stage:?} span for the frame handed in"
            );
        }
        for stage in [
            Stage::Capture,
            Stage::Display,
            Stage::Preprocess,
            Stage::Model,
            Stage::Postprocess,
            Stage::Publish,
        ] {
            assert!(
                spans
                    .iter()
                    .any(|span| span.stage == stage && inferred.contains(&span.frame)),
                "no {stage:?} span for an inferred frame"
            );
        }
    }

    #[test]
    fn the_history_counts_a_test_pattern_streams_detections_over_a_window() {
        let history = Arc::new(DetectionLog::default());
        // One cat and two dogs a frame, so the counts follow from the frames alone.
        let detect: Detect = Box::new(|_, _, _, _, _| {
            Ok([15, 16, 16]
                .map(|class_id| Detection {
                    class_id,
                    score: 0.9,
                    ..Detection::default()
                })
                .to_vec())
        });
        let (mut engine, events) = fake_session_with(
            "videotestsrc is-live=true",
            detect,
            kataglyphis_media::capture::STALL_AFTER,
            Some(history.clone()),
        );
        let inferred: Vec<u64> = (0..10)
            .map(|_| {
                events
                    .recv_timeout(Duration::from_secs(20))
                    .expect("no event within 20 s")
                    .expect("the session ended by itself")
                    .frame_sequence
            })
            .collect();
        engine.stop();
        let frames = 10 + events.try_iter().filter(Result::is_ok).count() as u64;

        let summary = history.summary(Duration::from_secs(60), 4);
        assert_eq!(summary.frames, frames);
        let counts: Vec<(i64, u64, u32)> = summary
            .counts
            .iter()
            .map(|c| (c.class_id, c.detections, c.peak))
            .collect();
        assert_eq!(counts, [(15, frames, 1), (16, 2 * frames, 2)]);
        let ran_on = RanOn {
            backend: "fake",
            execution_provider: "none",
        };
        assert_eq!(summary.ran_on, Some(ran_on));
        assert_eq!(summary.recent.len(), 4);
        assert!(summary.recent.iter().all(|r| r.ran_on == ran_on));
        assert!(summary.recent[0].frame_sequence >= *inferred.last().unwrap());
        assert!(summary.recent[0].unix_ms > 0);
        assert_eq!(history.summary(Duration::ZERO, 4).recent.len(), 0);
    }

    #[test]
    fn the_history_names_the_models_backend_and_provider() {
        let Some(model) = model() else { return };
        let _turn = crate::model_turn();
        let history = Arc::new(DetectionLog::default());
        let (tx, rx) = mpsc::channel();
        let mut engine = WebcamEngine::start(
            EngineConfig {
                classes: Vec::new(),
                history: Some(history.clone()),
                ..config(model, None)
            },
            Box::new(move |event| {
                let _ = tx.send(
                    event
                        .expect("the session ended by itself")
                        .execution_provider,
                );
            }),
        )
        .unwrap();
        let provider = rx
            .recv_timeout(Duration::from_secs(60))
            .expect("no event within 60 s");
        engine.stop();
        let summary = history.summary(Duration::from_secs(600), 0);
        assert!(summary.frames >= 1);
        assert_eq!(summary.ran_on.map(|r| r.execution_provider), Some(provider));
    }

    #[derive(Debug)]
    enum Seen {
        Hook(Vec<Detection>),
        Event(Vec<Detection>),
    }

    #[test]
    fn the_detections_hook_sees_each_frames_detections_before_its_event() {
        let Some(model) = model() else { return };
        let _turn = crate::model_turn();
        let (tx, rx) = mpsc::channel();
        let hook_tx = tx.clone();
        let hook: DetectionsHook = Arc::new(move |detections: &[Detection]| {
            let _ = hook_tx.send(Seen::Hook(detections.to_vec()));
        });
        let mut engine = WebcamEngine::start(
            EngineConfig {
                on_detections: Some(hook),
                ..config(model, None)
            },
            Box::new(move |event| {
                let event = event.expect("the session ended by itself");
                let _ = tx.send(Seen::Event(event.detections));
            }),
        )
        .unwrap();

        let seen: Vec<Seen> = (0..6)
            .map(|_| {
                rx.recv_timeout(Duration::from_secs(60))
                    .expect("nothing within 60 s")
            })
            .collect();
        engine.stop();

        for pair in seen.chunks(2) {
            let [Seen::Hook(hooked), Seen::Event(reported)] = pair else {
                panic!("the hook did not run once before each event: {seen:?}");
            };
            assert_eq!(hooked, reported);
        }
    }
}
