use log::error;

#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Arc, Mutex, OnceLock};

#[cfg(not(target_arch = "wasm32"))]
struct ModelCache<T> {
    current: Mutex<Option<(String, Arc<Mutex<T>>)>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl<T> ModelCache<T> {
    const fn new() -> Self {
        Self {
            current: Mutex::new(None),
        }
    }

    fn get_or_load<E>(
        &self,
        path: &str,
        load: impl FnOnce() -> Result<T, E>,
    ) -> Result<Arc<Mutex<T>>, E> {
        let lock = || self.current.lock().unwrap_or_else(|e| e.into_inner());
        {
            let guard = lock();
            if let Some((cached_path, detector)) = guard.as_ref() {
                if cached_path == path {
                    return Ok(Arc::clone(detector));
                }
            }
        }
        let detector = Arc::new(Mutex::new(load()?));
        let mut guard = lock();
        if let Some((cached_path, cached)) = guard.as_ref() {
            if cached_path == path {
                return Ok(Arc::clone(cached));
            }
        }
        *guard = Some((path.to_owned(), Arc::clone(&detector)));
        Ok(detector)
    }
}

pub use crate::Detection;

use crate::api::webcam::DetectionBox;

/// The lowest score [`detect_rgba`] returns; callers raise their own bar over it.
pub const DETECT_SCORE_FLOOR: f32 = 0.25;

/// Names the detector model the app ships itself, such as the APK's copy in its files directory (TP-W5.3); call it
/// once before the first detection. `KATAGLYPHIS_ONNX_MODEL` still wins.
#[flutter_rust_bridge::frb(sync)]
pub fn use_app_model(path: String) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        kataglyphis_inference::person_detection::set_app_model_path(&path)
            .map_err(|e| format!("{e:#}"))
    }
    #[cfg(target_arch = "wasm32")]
    {
        Err(format!("no native detector in the browser: {path}"))
    }
}

/// Fails when this package refuses the `KATAGLYPHIS_ORT_DEVICE` it was started with, and says what it takes. The app
/// asks at its start, before any detection; it loads no library.
#[flutter_rust_bridge::frb(sync)]
pub fn check_ort_device() -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    kataglyphis_inference::person_detection::check_requested_device()
        .map_err(|e| format!("{e:#}"))?;
    Ok(())
}

/// The detector's class names, at their class ids.
#[flutter_rust_bridge::frb(sync)]
pub fn detector_labels() -> Vec<String> {
    kataglyphis_core::coco::NAMES
        .iter()
        .map(|name| (*name).to_owned())
        .collect()
}

/// Detect `classes` (class ids, see [`detector_labels`]; empty keeps every class) in an RGBA frame with the default model.
#[flutter_rust_bridge::frb(sync)]
pub fn detect_rgba(
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    classes: Vec<i64>,
) -> Result<Vec<DetectionBox>, String> {
    let filter = (!classes.is_empty()).then_some(classes.as_slice());
    detect_rgba_impl("", &rgba, width, height, DETECT_SCORE_FLOOR, filter)
        .map(|found| found.into_iter().map(Into::into).collect())
        .map_err(|e| {
            error!("detect_rgba failed: {e:#}");
            format!("detect_rgba failed: {e:#}")
        })
}

/// What [`detect_rgba_on`] found, and the engine and model that ran it: `backend` and `execution_provider` as the webcam chips name them.
#[derive(Clone)]
pub struct ImageDetectionRun {
    pub boxes: Vec<DetectionBox>,
    pub backend: String,
    pub execution_provider: String,
    /// The model's file name, such as `yolov8n.onnx`.
    pub model: String,
}

/// [`detect_rgba`] on a named device from [`inference_devices`]; `auto` or an empty name follows the camera stream's rule. A named device that cannot load fails with its name, it never falls back to the CPU.
#[flutter_rust_bridge::frb(sync)]
pub fn detect_rgba_on(
    device: String,
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    classes: Vec<i64>,
) -> Result<ImageDetectionRun, String> {
    let filter = (!classes.is_empty()).then_some(classes.as_slice());
    #[cfg(not(target_arch = "wasm32"))]
    let device = crate::person_detection::engine_device(&device);
    #[cfg(target_arch = "wasm32")]
    let device = Some(device);
    detect_rgba_run_impl(
        "",
        device.as_deref(),
        &rgba,
        width,
        height,
        DETECT_SCORE_FLOOR,
        filter,
    )
    .map(|run| ImageDetectionRun {
        boxes: run.detections.into_iter().map(Into::into).collect(),
        backend: run.backend.to_owned(),
        execution_provider: run.execution_provider.to_owned(),
        model: run.model,
    })
    .map_err(|e| {
        error!("detect_rgba_on failed: {e:#}");
        format!("detect_rgba_on failed: {e:#}")
    })
}

/// [`detect_rgba_on`] `device` off the UI thread, for Android's camera frames, one a tick (TP-W5.3).
/// `frame` is the caller's own count, by which the app's profiling page finds this frame's steps.
pub fn detect_frame(
    device: String,
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    frame: u32,
) -> Result<ImageDetectionRun, String> {
    kataglyphis_probes::in_frame(frame.into(), || {
        detect_rgba_on(device, rgba, width, height, Vec::new())
    })
}

/// An ORT device as [`inference_devices`] found it in this package on this host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InferenceDevice {
    /// What `WebcamStreamConfig.device` takes: `cpu`, `cuda`, `tensorrt`, `migraphx`, `directml`, `xnnpack` or `dnnl`, the
    /// plain name for the default card, and `cuda:1`, `tensorrt:1` or `directml:1` for each further one.
    pub name: String,
    /// `cpu` or `gpu`; `npu` is reserved, since nothing here runs on one yet.
    pub kind: String,
    /// The graphics card's own name; `None` for a CPU and where the driver names none.
    pub adapter: Option<String>,
    pub loads: bool,
    /// Why it does not load; `None` when it does.
    pub reason: Option<String>,
}

/// Each ORT device this build registers and each further graphics card, probed once per process with one kernel and no
/// model. Not sync and never on a start path: with a GPU stack the probe takes seconds. Empty on the web, where the page's
/// own ONNX Runtime Web runs the models.
pub fn inference_devices() -> Vec<InferenceDevice> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        crate::person_detection::probed_devices()
            .iter()
            .map(|probe| InferenceDevice {
                name: probe.name.clone(),
                kind: probe.kind.as_str().to_owned(),
                adapter: probe.adapter.clone(),
                loads: probe.error.is_none(),
                reason: probe.error.clone(),
            })
            .collect()
    }
    #[cfg(target_arch = "wasm32")]
    {
        Vec::new()
    }
}

/// Times `runs` every-class [`detect_rgba`] calls on one frame as the `{"p50_ms":..,"p95_ms":..}` line of `--perf-host`.
#[flutter_rust_bridge::frb(sync)]
pub fn detector_latency_json(
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    runs: u32,
) -> Result<String, String> {
    if runs == 0 {
        return Err("detector_latency_json needs at least one timed run".into());
    }
    let samples = detector_latency_samples(&rgba, width, height, runs).map_err(|e| {
        error!("detector_latency_json failed: {e:#}");
        format!("detector_latency_json failed: {e:#}")
    })?;
    Ok(latency_json(samples))
}

#[cfg(target_arch = "wasm32")]
fn detector_latency_samples(_: &[u8], _: u32, _: u32, _: u32) -> anyhow::Result<Vec<f64>> {
    // Before the clock: wasm32-unknown-unknown has no Instant, and no model to time.
    detect_rgba_impl("", &[], 0, 0, DETECT_SCORE_FLOOR, None).map(|_| Vec::new())
}

#[cfg(not(target_arch = "wasm32"))]
fn detector_latency_samples(
    rgba: &[u8],
    width: u32,
    height: u32,
    runs: u32,
) -> anyhow::Result<Vec<f64>> {
    // Untimed first, so the model load and the first allocations stay out of the figures.
    const WARM_RUNS: u32 = 5;
    let mut samples = Vec::with_capacity(runs as usize);
    for run in 0..WARM_RUNS.saturating_add(runs) {
        let start = std::time::Instant::now();
        detect_rgba_impl("", rgba, width, height, DETECT_SCORE_FLOOR, None)?;
        if run >= WARM_RUNS {
            samples.push(start.elapsed().as_secs_f64() * 1e3);
        }
    }
    Ok(samples)
}

/// The p50 and p95 of `samples` (milliseconds) by nearest rank, as the app's Dart loop ranked them before.
fn latency_json(mut samples: Vec<f64>) -> String {
    samples.sort_by(f64::total_cmp);
    let rank = |fraction: f64| {
        let at = (fraction * samples.len() as f64).floor() as usize;
        samples[at.min(samples.len() - 1)]
    };
    format!("{{\"p50_ms\":{:?},\"p95_ms\":{:?}}}", rank(0.5), rank(0.95))
}

/// Run the packaged detector twice in one profiled session on a real image.
#[flutter_rust_bridge::frb(sync)]
pub fn profile_detector_image(
    image_path: String,
    output: String,
    repeat_output: String,
    profile: String,
) -> Result<(), String> {
    #[cfg(any(target_os = "linux", windows))]
    {
        use std::path::Path;
        crate::detector_profile::run(
            Path::new(&image_path),
            Path::new(&output),
            Path::new(&profile),
            Some(Path::new(&repeat_output)),
        )
        .map_err(|error| format!("profile_detector_image failed: {error:#}"))
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        let _ = (image_path, output, repeat_output, profile);
        Err("Profiled image inference requires Linux or Windows".into())
    }
}

/// Run the desktop detector on a blank frame and return its completed ORT profile path.
#[flutter_rust_bridge::frb(sync)]
pub fn profile_person_detection(
    model_path: String,
    profile_prefix: String,
) -> Result<String, String> {
    profile_person_detection_impl(&model_path, &profile_prefix)
        .map_err(|error| format!("{error:#}"))
}

#[cfg(any(target_os = "linux", windows))]
fn profile_person_detection_impl(model_path: &str, profile_prefix: &str) -> anyhow::Result<String> {
    use crate::person_detection::{resolve_model_path, PersonDetector};
    let model_path = resolve_model_path(Some(model_path));
    let mut detector = PersonDetector::with_ort_profiling(
        &model_path,
        std::path::Path::new(profile_prefix),
        None,
    )?;
    detector.infer_persons_rgba(&[0; 64 * 64 * 4], 64, 64, 0.5)?;
    detector.end_ort_profiling()
}

#[cfg(not(any(target_os = "linux", windows)))]
fn profile_person_detection_impl(
    _model_path: &str,
    _profile_prefix: &str,
) -> anyhow::Result<String> {
    anyhow::bail!("ONNX Runtime profiling requires Linux or Windows")
}

#[flutter_rust_bridge::frb(sync)]
pub fn detect_persons_rgba(
    model_path: String,
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    score_threshold: f32,
) -> Result<Vec<Detection>, String> {
    detect_rgba_impl(
        &model_path,
        &rgba,
        width,
        height,
        score_threshold,
        Some(&[0]),
    )
    .map_err(|e| {
        error!("detect_persons_rgba failed: {e:#}");
        format!("detect_persons_rgba failed: {e:#}")
    })
}

/// One run's boxes and the engine that ran them; [`detect_rgba_on`] hands both to Dart.
struct DetectionRun {
    detections: Vec<Detection>,
    backend: &'static str,
    execution_provider: &'static str,
    model: String,
}

// The detector loads its model from a file, and wasm32-unknown-unknown has no file system.
#[cfg(target_arch = "wasm32")]
fn detect_rgba_impl(
    _model_path: &str,
    _rgba: &[u8],
    _width: u32,
    _height: u32,
    _score_threshold: f32,
    _classes: Option<&[i64]>,
) -> anyhow::Result<Vec<Detection>> {
    anyhow::bail!("ONNX inference needs a file system for its model, which the web build lacks")
}

#[cfg(target_arch = "wasm32")]
fn detect_rgba_run_impl(
    _model_path: &str,
    _device: Option<&str>,
    _rgba: &[u8],
    _width: u32,
    _height: u32,
    _score_threshold: f32,
    _classes: Option<&[i64]>,
) -> anyhow::Result<DetectionRun> {
    anyhow::bail!("ONNX inference needs a file system for its model, which the web build lacks")
}

#[cfg(not(target_arch = "wasm32"))]
fn detect_rgba_impl(
    model_path: &str,
    rgba: &[u8],
    width: u32,
    height: u32,
    score_threshold: f32,
    classes: Option<&[i64]>,
) -> anyhow::Result<Vec<Detection>> {
    detect_rgba_run_impl(
        model_path,
        None,
        rgba,
        width,
        height,
        score_threshold,
        classes,
    )
    .map(|run| run.detections)
}

#[cfg(not(target_arch = "wasm32"))]
fn detect_rgba_run_impl(
    model_path: &str,
    device: Option<&str>,
    rgba: &[u8],
    width: u32,
    height: u32,
    score_threshold: f32,
    classes: Option<&[i64]>,
) -> anyhow::Result<DetectionRun> {
    use crate::person_detection::PersonDetector;

    let resolved = crate::person_detection::resolve_model_path(Some(model_path));
    let model_path = resolved.as_str();
    let model = crate::person_detection::model_file_name(model_path);

    static DETECTOR: OnceLock<ModelCache<PersonDetector>> = OnceLock::new();
    // One cached detector per model and device: a named device is a session of its own.
    let key = match device {
        Some(device) => format!("{model_path}\u{1f}{device}"),
        None => model_path.to_owned(),
    };
    // Pin this request's detector even if another request replaces the one-entry cache.
    let detector = DETECTOR
        .get_or_init(ModelCache::new)
        .get_or_load(&key, || match device {
            Some(device) => load_on_device(model_path, device),
            None => PersonDetector::new(model_path),
        })?;
    let mut guard = detector.lock().unwrap_or_else(|e| e.into_inner());
    let found = guard.infer_rgba(rgba, width, height, score_threshold, classes)?;
    let backend = guard.backend_name();
    let execution_provider = guard.execution_provider();
    crate::agent_tools::record_image(crate::agent_tools::ImageDetection {
        unix_ms: crate::utils::unix_ms_now(),
        width,
        height,
        class_ids: found.iter().map(|d| d.class_id).collect(),
        backend,
        execution_provider,
    });
    Ok(DetectionRun {
        detections: found,
        backend,
        execution_provider,
        model,
    })
}

/// A detector on `device` as the webcam engine loads one: a named device runs or fails, it never falls back to the CPU.
#[cfg(any(target_os = "linux", target_os = "android", windows))]
fn load_on_device(
    model_path: &str,
    device: &str,
) -> anyhow::Result<crate::person_detection::PersonDetector> {
    crate::person_detection::PersonDetector::on_device(model_path, device)
}

/// The family builds an ONNX Runtime for Linux, Windows and Android; elsewhere there is no named device to load.
#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(target_os = "linux", target_os = "android", windows))
))]
fn load_on_device(
    _model_path: &str,
    device: &str,
) -> anyhow::Result<crate::person_detection::PersonDetector> {
    anyhow::bail!("the device {device} needs Linux, Windows or Android, which this build lacks")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn the_devices_name_each_registered_device_and_the_cpu_loads_with_the_chain_ort() {
        let devices = inference_devices();
        // A second card adds a `cuda:1`; the plain names are always there, in their order.
        let names = devices.iter().map(|d| d.name.as_str());
        let plain: Vec<_> = names.filter(|name| !name.contains(':')).collect();
        assert_eq!(plain, crate::person_detection::ort_devices());
        assert_eq!(
            (devices[0].kind.as_str(), &devices[0].adapter),
            ("cpu", &None)
        );
        for device in &devices {
            assert_eq!(device.loads, device.reason.is_none(), "{device:?}");
        }
        let ort = crate::ort_runtime::ensure_ort_loaded();
        assert_eq!(devices[0].loads, ort.is_ok(), "{:?}", devices[0]);
        assert_eq!(inference_devices(), devices, "probed once");
    }

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn profiling_reports_a_missing_model_without_creating_a_profile() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing.onnx");
        let prefix = dir.path().join("profile");
        let error = profile_person_detection(
            missing.to_string_lossy().into_owned(),
            prefix.to_string_lossy().into_owned(),
        )
        .unwrap_err();
        assert!(error.contains("missing.onnx"), "{error}");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_model_is_named_by_its_file_name() {
        use crate::person_detection::model_file_name;
        assert_eq!(
            model_file_name("/models/yolo/detector.onnx"),
            "detector.onnx"
        );
        assert_eq!(model_file_name("detector.onnx"), "detector.onnx");
        assert_eq!(model_file_name(""), "");
    }

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn a_named_device_that_does_not_exist_fails_with_its_name() {
        let error = detect_rgba_on("no-such-device".into(), vec![0; 4], 1, 1, Vec::new())
            .err()
            .expect("an unknown device must not load");
        assert!(error.contains("no-such-device"), "{error}");
        let error = detect_frame("no-such-device".into(), vec![0; 4], 1, 1, 7)
            .err()
            .expect("a frame's unknown device must not load");
        assert!(error.contains("no-such-device"), "{error}");
    }

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn a_frame_runs_on_the_device_it_names() {
        let path = crate::person_detection::resolve_model_path(None);
        if !std::path::Path::new(&path).is_file() {
            let required = std::env::var("KATAGLYPHIS_REQUIRE_MODEL").as_deref() == Ok("1");
            assert!(!required, "no model at {path}");
            eprintln!("SKIP: no model at {path}");
            return;
        }
        let _turn = crate::model_turn();
        // XNNPACK is on no platform's list for the default device but Android's, so the name must have reached the session.
        for device in ["cpu", "xnnpack"] {
            if !inference_devices()
                .iter()
                .any(|d| d.name == device && d.loads)
            {
                eprintln!("SKIP: {device} does not load here");
                continue;
            }
            let run = detect_frame(device.into(), vec![0; 64 * 48 * 4], 64, 48, 7).unwrap();
            assert_eq!(run.execution_provider, device);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_request_keeps_its_model_when_another_thread_replaces_the_cache() {
        let cache = Arc::new(ModelCache::new());
        let first = cache.get_or_load("first", || Ok::<_, ()>(1)).unwrap();
        let other = Arc::clone(&cache);
        std::thread::spawn(move || {
            let second = other.get_or_load("second", || Ok::<_, ()>(2)).unwrap();
            assert_eq!(*second.lock().unwrap(), 2);
        })
        .join()
        .unwrap();
        assert_eq!(*first.lock().unwrap(), 1);
        let second = cache.get_or_load("second", || Err::<i32, _>(())).unwrap();
        assert_eq!(*second.lock().unwrap(), 2);
    }

    #[test]
    fn a_missing_model_is_named_in_the_error() {
        let err = detect_persons_rgba("/nonexistent/model.onnx".into(), vec![0; 4], 1, 1, 0.5)
            .unwrap_err();
        assert_eq!(
            err,
            "detect_persons_rgba failed: no ONNX model at /nonexistent/model.onnx"
        );
    }

    #[test]
    fn the_latency_line_ranks_its_samples_as_perf_host_reads_them() {
        let samples = (1..=20).rev().map(f64::from).collect();
        assert_eq!(latency_json(samples), r#"{"p50_ms":11.0,"p95_ms":20.0}"#);
        assert_eq!(latency_json(vec![2.5]), r#"{"p50_ms":2.5,"p95_ms":2.5}"#);
    }

    #[test]
    fn latency_needs_a_timed_run_and_names_a_failed_detection() {
        assert!(detector_latency_json(vec![0; 4], 1, 1, 0)
            .unwrap_err()
            .contains("at least one"));
        // A short frame fails at the model or its preprocessing, before any sample is taken.
        let _turn = crate::model_turn();
        assert!(detector_latency_json(vec![0; 3], 1, 1, 1)
            .unwrap_err()
            .starts_with("detector_latency_json failed: "));
    }

    #[test]
    fn labels_are_the_detector_classes_by_id() {
        let labels = detector_labels();
        assert_eq!(labels.len(), 80);
        assert_eq!((labels[0].as_str(), labels[15].as_str()), ("person", "cat"));
    }

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn the_class_list_picks_the_cats_and_not_a_person() {
        let path = crate::person_detection::resolve_model_path(None);
        if !std::path::Path::new(&path).is_file() {
            let required = std::env::var("KATAGLYPHIS_REQUIRE_MODEL").as_deref() == Ok("1");
            assert!(!required, "no model at {path}");
            eprintln!("SKIP: no model at {path}");
            return;
        }
        let photo = image::load_from_memory(include_bytes!(
            "../../third_party/ModelANT/contracts/fixtures/two_cats.jpg"
        ))
        .unwrap()
        .to_rgba8();
        let (w, h) = photo.dimensions();
        let rgba = photo.into_raw();
        let _turn = crate::model_turn();
        let labels = detector_labels();
        let cats = detect_rgba(rgba.clone(), w, h, vec![15]).unwrap();
        assert!(
            cats.iter().all(|d| labels[d.class_id as usize] == "cat"),
            "{:?}",
            cats.iter().map(|d| d.class_id).collect::<Vec<_>>()
        );
        assert!(cats.iter().filter(|d| d.score >= 0.25).count() >= 2);
        assert!(detect_rgba(rgba, w, h, vec![0]).unwrap().is_empty());
    }

    #[test]
    fn the_real_model_sees_no_person_in_a_black_frame() {
        let path = crate::person_detection::resolve_model_path(None);
        if !std::path::Path::new(&path).is_file() {
            let required = std::env::var("KATAGLYPHIS_REQUIRE_MODEL").as_deref() == Ok("1");
            assert!(!required, "no model at {path}");
            eprintln!("SKIP: no model at {path}");
            return;
        }
        let _turn = crate::model_turn();
        // The second call takes the cached detector.
        for _ in 0..2 {
            let found =
                detect_persons_rgba(path.clone(), vec![0; 64 * 64 * 4], 64, 64, 0.5).unwrap();
            assert!(found.is_empty(), "{found:?}");
        }
    }
}
