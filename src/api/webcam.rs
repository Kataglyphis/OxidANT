//! Webcam live-inference API; frames go straight to the texture, only detections cross the bridge.

use crate::frb_generated::StreamSink;

pub struct CameraDesc {
    pub index: u32,
    pub name: String,
}

/// A detection in source-frame pixels; a field-accessible mirror of the opaque core `Detection`.
#[derive(Clone)]
pub struct DetectionBox {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub score: f32,
    pub class_id: i64,
}

impl From<crate::Detection> for DetectionBox {
    fn from(d: crate::Detection) -> Self {
        Self {
            x1: d.x1,
            y1: d.y1,
            x2: d.x2,
            y2: d.y2,
            score: d.score,
            class_id: d.class_id,
        }
    }
}

#[flutter_rust_bridge::frb]
pub struct WebcamStreamConfig {
    /// `videotestsrc` instead of a real camera (containers/CI have none).
    pub use_test_source: bool,
    /// Camera enumeration index; `None` = first available.
    pub device_index: Option<u32>,
    pub width: u32,
    pub height: u32,
    pub framerate: u32,
    pub model_path: String,
    pub score_threshold: f32,
    /// An `inference_devices` name, or `auto`: the package's `KATAGLYPHIS_ORT_DEVICE` when set, else DirectML
    /// falling back to the CPU on Windows and the CPU elsewhere. A named device that cannot load fails the start.
    #[frb(default = "auto")]
    pub device: String,
    /// Class ids to report (see `detector_labels`); empty reports every class.
    pub classes: Vec<i64>,
    /// Texture id from the native plugin's `create` call; `0` = headless.
    pub texture_id: i64,
    /// Override for the DLL exporting `knt_push_frame`.
    pub texture_library: Option<String>,
}

// Clone: the generated `StreamSink<T>` clones only where `T` does, and a failed start reports through a second handle.
#[derive(Clone)]
pub struct DetectionEvent {
    pub detections: Vec<DetectionBox>,
    /// The inference backend: `ort` or `tract`.
    pub backend: String,
    /// The execution provider: `cpu`, or e.g. `xnnpack` or `cuda`.
    pub execution_provider: String,
    /// The model's file name, such as `yolov8n.onnx`.
    pub model: String,
    pub frame_sequence: u64,
    pub pts_ms: Option<u64>,
    pub inference_ms: f64,
    pub fps: f32,
}

/// One class over a [`DetectionHistory`] window.
pub struct ClassCount {
    pub class_id: i64,
    /// Detections of the class summed over every frame in the window.
    pub detections: u64,
    /// The most the class had in one frame.
    pub peak: u32,
}

pub struct TimedDetection {
    pub detection: DetectionBox,
    /// Wall-clock time of the frame, milliseconds since the Unix epoch.
    pub unix_ms: u64,
    pub frame_sequence: u64,
    pub backend: String,
    pub execution_provider: String,
}

/// What the webcam saw over a window ending now, across sessions since the app started.
pub struct DetectionHistory {
    /// The window asked for, cut to the hour the history keeps.
    pub window_ms: u64,
    /// Inferred frames in the window, those without a detection too.
    pub frames: u64,
    /// By class id; counts have one-second resolution, so a window takes every second it overlaps.
    pub counts: Vec<ClassCount>,
    /// Newest first, at most the 256 latest boxes.
    pub recent: Vec<TimedDetection>,
    /// The newest frame's engine; `None` when the window holds no frame.
    pub backend: Option<String>,
    pub execution_provider: Option<String>,
}

/// The agent's read tool over the webcam: counts over the last `window_ms` and up to `max_recent` of its latest boxes.
pub fn detection_history(window_ms: u64, max_recent: u32) -> DetectionHistory {
    #[cfg(desktop)]
    {
        enabled::history(window_ms, max_recent)
    }
    #[cfg(not(desktop))]
    {
        let _ = max_recent;
        DetectionHistory {
            window_ms: window_ms.min(3_600_000),
            frames: 0,
            counts: Vec::new(),
            recent: Vec::new(),
            backend: None,
            execution_provider: None,
        }
    }
}

/// Forgets the detection history; the host runs it for the agent's `clear_detection_history` act, once approved.
#[flutter_rust_bridge::frb(sync)]
pub fn clear_detection_history() {
    #[cfg(desktop)]
    enabled::HISTORY.clear();
}

/// The webcam session as the agent's `webcam_status` reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct WebcamStatus {
    /// `running`, `starting` (a start or stop holds the session) or `stopped`; always `stopped` without the pipeline.
    pub state: String,
    /// The running session's `ort` or `tract`.
    pub backend: Option<String>,
    pub execution_provider: Option<String>,
    /// The running session's model file name, such as `yolov8n.onnx`; `None` without a session.
    pub model: Option<String>,
    pub fps: Option<f32>,
    /// The latest inferred frame; `None` before the first.
    pub frame_sequence: Option<u64>,
    /// Its wall-clock time, milliseconds since the Unix epoch.
    pub last_frame_unix_ms: Option<u64>,
}

/// Whether the webcam runs, on which engine and how fast; never waits for a start that loads its model.
#[flutter_rust_bridge::frb(sync)]
pub fn webcam_status() -> WebcamStatus {
    #[cfg(desktop)]
    {
        enabled::status()
    }
    #[cfg(not(desktop))]
    {
        status_of(None, "stopped")
    }
}

#[cfg(desktop)]
pub(crate) fn status_of(
    engine: Option<crate::webcam_engine::EngineStatus>,
    state: &str,
) -> WebcamStatus {
    WebcamStatus {
        state: state.to_owned(),
        backend: engine.map(|e| e.backend.to_owned()),
        execution_provider: engine.map(|e| e.execution_provider.to_owned()),
        model: None,
        fps: engine.map(|e| e.fps),
        frame_sequence: engine.and_then(|e| e.frame_sequence),
        last_frame_unix_ms: engine.and_then(|e| e.unix_ms),
    }
}

#[cfg(not(desktop))]
fn status_of(_: Option<()>, state: &str) -> WebcamStatus {
    WebcamStatus {
        state: state.to_owned(),
        backend: None,
        execution_provider: None,
        model: None,
        fps: None,
        frame_sequence: None,
        last_frame_unix_ms: None,
    }
}

/// The score a detection needs unless the caller sets one (hub CON235), where a threshold slider starts.
#[flutter_rust_bridge::frb(sync)]
pub fn default_score_threshold() -> f32 {
    kataglyphis_core::DEFAULT_SCORE_THRESHOLD
}

/// Whether this target runs the webcam pipeline (desktop: GStreamer); compile-time, cheap enough for a widget's build.
#[flutter_rust_bridge::frb(sync)]
pub fn webcam_inference_available() -> bool {
    cfg!(desktop)
}

/// The engine's device for a config's `device`: `None` keeps `KATAGLYPHIS_ORT_DEVICE`, whose unset default is the CPU.
#[cfg(any(target_os = "linux", target_os = "android", windows, desktop))]
pub(super) fn engine_device(device: &str) -> Option<String> {
    let environment_names_one = std::env::var_os("KATAGLYPHIS_ORT_DEVICE").is_some();
    device_or_default(device, environment_names_one, cfg!(windows))
}

#[cfg(any(target_os = "linux", target_os = "android", windows, desktop, test))]
fn device_or_default(device: &str, environment_names_one: bool, windows: bool) -> Option<String> {
    let device = device.trim().to_ascii_lowercase();
    match device.as_str() {
        "" | "auto" if environment_names_one || !windows => None,
        "" | "auto" => Some("auto".into()),
        _ => Some(device),
    }
}

/// Not sync on purpose: the device monitor starts libcamera, about a second the UI thread must not wait out.
pub fn list_cameras() -> Result<Vec<CameraDesc>, String> {
    #[cfg(desktop)]
    {
        kataglyphis_media::list_cameras()
            .map(|cams| {
                cams.into_iter()
                    .map(|c| CameraDesc {
                        index: c.index,
                        name: c.display_name,
                    })
                    .collect()
            })
            .map_err(|e| format!("camera enumeration failed: {e:#}"))
    }
    #[cfg(not(desktop))]
    {
        Err("webcam capture needs a desktop target: Android and the web have no GStreamer".into())
    }
}

/// Streams capture + inference events to `sink` until [`stop_webcam_inference`]; errors if running.
pub fn start_webcam_inference(
    config: WebcamStreamConfig,
    sink: StreamSink<DetectionEvent>,
) -> Result<(), String> {
    #[cfg(desktop)]
    {
        // Through the stream, not the return value: Dart's stream is all the caller holds, and a returned error only closes it.
        if let Err(e) = enabled::start(config, sink.clone()) {
            log::error!("start_webcam_inference failed: {e:#}");
            let _ = sink.add_error(anyhow::anyhow!("start_webcam_inference failed: {e:#}"));
        }
        Ok(())
    }
    #[cfg(not(desktop))]
    {
        let (_, _) = (config, sink);
        Err("webcam inference needs a desktop target: Android and the web have no GStreamer".into())
    }
}

/// Stops the running session (no-op when idle). Sync, so it only asks: the session ends on a thread of its own.
#[flutter_rust_bridge::frb(sync)]
pub fn stop_webcam_inference() {
    #[cfg(desktop)]
    enabled::stop();
}

/// A log's window as the bridge and the agent's `detection_history` give it.
#[cfg(desktop)]
pub(crate) fn history_of(
    log: &crate::detection_history::DetectionLog,
    window_ms: u64,
    max_recent: u32,
) -> DetectionHistory {
    let summary = log.summary(
        std::time::Duration::from_millis(window_ms),
        usize::try_from(max_recent).unwrap_or(usize::MAX),
    );
    DetectionHistory {
        window_ms: u64::try_from(summary.window.as_millis()).unwrap_or(u64::MAX),
        frames: summary.frames,
        counts: summary
            .counts
            .into_iter()
            .map(|c| ClassCount {
                class_id: c.class_id,
                detections: c.detections,
                peak: c.peak,
            })
            .collect(),
        recent: summary
            .recent
            .into_iter()
            .map(|r| TimedDetection {
                detection: r.detection.into(),
                unix_ms: r.unix_ms,
                frame_sequence: r.frame_sequence,
                backend: r.ran_on.backend.to_owned(),
                execution_provider: r.ran_on.execution_provider.to_owned(),
            })
            .collect(),
        backend: summary.ran_on.map(|r| r.backend.to_owned()),
        execution_provider: summary.ran_on.map(|r| r.execution_provider.to_owned()),
    }
}

#[cfg(desktop)]
mod enabled {
    use std::sync::{Arc, LazyLock};

    use anyhow::Result;
    use kataglyphis_media::CameraSource;

    use super::{DetectionEvent, DetectionHistory, StreamSink, WebcamStatus, WebcamStreamConfig};
    use crate::detection_history::DetectionLog;
    use crate::session_slot::{Peek, SessionSlot};
    use crate::webcam_engine::{EngineConfig, TextureTarget, WebcamEngine};

    static ENGINE: SessionSlot<WebcamEngine> = SessionSlot::new();
    /// The running session's model file name, set when a session starts; the status reads it only while one runs.
    static MODEL: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    /// Outlives each session, so the agent can still ask once the camera is off.
    pub(super) static HISTORY: LazyLock<Arc<DetectionLog>> = LazyLock::new(Arc::default);

    pub(super) fn history(window_ms: u64, max_recent: u32) -> DetectionHistory {
        super::history_of(&HISTORY, window_ms, max_recent)
    }

    pub(super) fn status() -> WebcamStatus {
        match ENGINE.peek(WebcamEngine::status) {
            Peek::Live(engine) => {
                let mut status = super::status_of(Some(engine), "running");
                let model = MODEL
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .clone();
                status.model = (!model.is_empty()).then_some(model);
                status
            }
            Peek::Busy => super::status_of(None, "starting"),
            Peek::Idle => super::status_of(None, "stopped"),
        }
    }

    pub(super) fn start(
        config: WebcamStreamConfig,
        sink: StreamSink<DetectionEvent>,
    ) -> Result<()> {
        ENGINE.start(|| open(config, sink))
    }

    fn open(config: WebcamStreamConfig, sink: StreamSink<DetectionEvent>) -> Result<WebcamEngine> {
        let source = if config.use_test_source {
            CameraSource::Test
        } else {
            match config.device_index {
                Some(index) => CameraSource::Device(index),
                None => CameraSource::Auto,
            }
        };

        let texture = (config.texture_id != 0).then(|| TextureTarget {
            library: config
                .texture_library
                .clone()
                .unwrap_or_else(default_texture_library),
            texture_id: config.texture_id,
        });

        let model = crate::person_detection::model_file_name(
            &crate::person_detection::resolve_model_path(Some(&config.model_path)),
        );
        *MODEL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = model.clone();

        WebcamEngine::start(
            EngineConfig {
                source,
                width: config.width,
                height: config.height,
                framerate: config.framerate,
                model_path: config.model_path,
                score_threshold: config.score_threshold,
                device: super::engine_device(&config.device),
                classes: config.classes,
                texture,
                on_detections: Some(Arc::new(crate::api::esp32::notify_detections)),
                history: Some(HISTORY.clone()),
            },
            Box::new(move |event| {
                let _ = match event {
                    Ok(event) => sink.add(DetectionEvent {
                        detections: event.detections.into_iter().map(Into::into).collect(),
                        backend: event.backend.to_owned(),
                        execution_provider: event.execution_provider.to_owned(),
                        model: model.clone(),
                        frame_sequence: event.frame_sequence,
                        pts_ms: event.pts_ms,
                        inference_ms: event.inference_ms,
                        fps: event.fps,
                    }),
                    Err(reason) => sink.add_error(anyhow::anyhow!(reason)),
                };
            }),
        )
    }

    pub(super) fn stop() {
        ENGINE.stop();
    }

    pub(super) fn default_texture_library() -> String {
        if cfg!(windows) {
            "kataglyphis_native_inference_plugin.dll".into()
        } else {
            "libkataglyphis_native_inference_plugin.so".into()
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_probe_answers_for_the_target() {
        assert_eq!(super::webcam_inference_available(), cfg!(desktop));
    }

    #[cfg(desktop)]
    #[test]
    fn cameras_list_and_an_idle_stop_is_a_no_op() {
        // A container has no camera; the enumeration must still succeed.
        let cameras = super::list_cameras().unwrap();
        assert!(cameras.iter().all(|c| !c.name.is_empty()));
        super::stop_webcam_inference();
    }

    /// The tests that write the shared history take turns, so a clear cannot empty another's window.
    #[cfg(desktop)]
    fn history_turn() -> std::sync::MutexGuard<'static, ()> {
        static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
        TURN.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    #[cfg(desktop)]
    #[test]
    fn a_clear_empties_the_history_the_agent_reads() {
        let _turn = history_turn();
        let ran_on = crate::detection_history::RanOn {
            backend: "ort",
            execution_provider: "cpu",
        };
        super::enabled::HISTORY.record(7, ran_on, &[crate::Detection::default()]);
        super::clear_detection_history();
        let history = super::detection_history(60_000, 10);
        assert_eq!((history.frames, history.recent.len()), (0, 0));
        assert_eq!(history.backend, None);
    }

    #[cfg(desktop)]
    #[test]
    fn the_history_call_reads_the_engines_log() {
        use crate::detection_history::RanOn;
        let _turn = history_turn();
        let ran_on = RanOn {
            backend: "ort",
            execution_provider: "cpu",
        };
        let cat = crate::Detection {
            class_id: 15,
            score: 0.8,
            ..crate::Detection::default()
        };
        super::enabled::HISTORY.record(41, ran_on, &[cat, cat]);
        let history = super::detection_history(u64::MAX, 1);
        assert_eq!(history.window_ms, 3_600_000);
        assert!(history.frames >= 1);
        let cats = history.counts.iter().find(|c| c.class_id == 15).unwrap();
        assert!(cats.detections >= 2 && cats.peak >= 2);
        assert_eq!(history.recent.len(), 1);
        assert_eq!(history.recent[0].frame_sequence, 41);
        assert_eq!(history.recent[0].detection.class_id, 15);
        assert_eq!(history.execution_provider.as_deref(), Some("cpu"));
    }

    #[test]
    fn auto_keeps_the_package_s_device_and_is_directml_then_the_cpu_on_windows() {
        use super::device_or_default;
        for windows in [false, true] {
            assert_eq!(
                device_or_default("auto", true, windows),
                None,
                "the package's"
            );
            assert_eq!(
                device_or_default(" CUDA ", true, windows).as_deref(),
                Some("cuda")
            );
            assert_eq!(
                device_or_default("cpu", false, windows).as_deref(),
                Some("cpu")
            );
        }
        assert_eq!(
            device_or_default("auto", false, false),
            None,
            "the CPU default"
        );
        assert_eq!(device_or_default("", false, false), None);
        assert_eq!(
            device_or_default("auto", false, true).as_deref(),
            Some("auto")
        );
        assert_eq!(device_or_default("", false, true).as_deref(), Some("auto"));
    }

    #[test]
    fn an_idle_webcam_reports_stopped_with_no_engine() {
        let status = super::webcam_status();
        assert_eq!(status.state, "stopped");
        assert_eq!((status.backend, status.fps), (None, None));
    }

    #[cfg(desktop)]
    #[test]
    fn the_default_texture_library_is_the_native_plugin() {
        let name = super::enabled::default_texture_library();
        assert!(
            name.contains("kataglyphis_native_inference_plugin"),
            "{name}"
        );
    }
}
