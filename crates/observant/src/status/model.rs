//! The model: what it runs on, how its runs go, and what `/healthz` calls a problem with either.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use kataglyphis_inference::person_detection::{known_device, AUTO};

use super::Status;

/// A model run in flight for longer than this is a problem in `/healthz`; a run on a Pi's CPU takes about a second.
const STALE_RUN_S: u64 = 20;

/// Model runs failing in a row before `/healthz` says so; one odd frame is no outage.
const MODEL_FAILURES_REPORTED: u32 = 3;

/// What the detector runs on.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Running {
    pub backend: &'static str,
    /// The execution provider.
    pub provider: &'static str,
    /// Why ONNX Runtime did not load, when tract runs in its place.
    pub fallback: Option<String>,
}

/// The device chosen by the config or the page, and how its load went.
pub(super) struct Device {
    pub(super) chosen: String,
    /// The page chose it and the inference thread has not loaded it yet.
    pub(super) switching: bool,
    /// Why the chosen one does not run.
    pub(super) error: Option<String>,
}

impl Default for Device {
    fn default() -> Self {
        Self {
            chosen: AUTO.into(),
            switching: false,
            error: None,
        }
    }
}

/// The model as `/healthz` describes it, the clocks of its runs apart.
#[derive(Default)]
pub(super) struct Model {
    /// The file's name, such as `yolov8n.onnx`; `None` without a model.
    pub(super) file: Option<String>,
    /// What the detector runs on; `None` without a model. The page's device changes it while the service runs.
    pub(super) engine: Mutex<Option<Running>>,
    pub(super) device: Mutex<Device>,
    /// The time per run in ms, smoothed; `None` before the first run.
    ms: Mutex<Option<f64>>,
    /// The camera sees black, so the model idles: no IR at night.
    pub(super) dark: AtomicBool,
    /// Runs failed in a row, and the last one's error.
    failures: AtomicU32,
    error: Mutex<Option<String>>,
}

impl Status {
    /// A model run begins; until it records its time or its failure, `/healthz` counts how long it takes.
    pub fn run_starts(&self) {
        self.set_run_started(Some(Instant::now()));
    }

    fn set_run_started(&self, at: Option<Instant>) {
        if let Ok(mut started) = self.run_started.lock() {
            *started = at;
        }
    }

    /// A run ended on request: neither a result nor a failure.
    pub fn run_stopped(&self) {
        self.set_run_started(None);
    }

    #[cfg(test)]
    pub(crate) fn run_in_flight(&self) -> bool {
        self.run_started.lock().unwrap().is_some()
    }

    /// Moves the last run into the past, for a test of what an old run still counts for.
    #[cfg(test)]
    pub(crate) fn age_last_run(&self, by: std::time::Duration) {
        if let Ok(mut last) = self.last_run.lock() {
            *last = last.and_then(|at| at.checked_sub(by));
        }
    }

    /// How long ago the last run ended; `None` before the first.
    pub fn run_age(&self) -> Option<std::time::Duration> {
        self.last_run
            .lock()
            .ok()
            .and_then(|at| *at)
            .map(|at| at.elapsed())
    }

    /// A run that hangs or takes minutes: the camera still delivers, so nothing else would say it.
    pub(super) fn slow_run_problem(&self) -> Option<String> {
        let started = self.run_started.lock().ok().and_then(|at| *at)?;
        let seconds = started.elapsed().as_secs();
        (seconds > STALE_RUN_S).then(|| format!("the model has not answered for {seconds} s"))
    }

    /// One model run's time; the stats show a mean that weighs the last runs most.
    pub fn record_model_time(&self, took: std::time::Duration) {
        self.set_run_started(None);
        self.model.failures.store(0, Ordering::Relaxed);
        let ms = took.as_secs_f64() * 1000.0;
        if let Ok(mut mean) = self.model.ms.lock() {
            *mean = Some(mean.map_or(ms, |m| m * 0.8 + ms * 0.2));
        }
    }

    pub fn model_ms(&self) -> Option<f64> {
        self.model.ms.lock().ok().and_then(|m| *m)
    }

    /// Whether the picture is too dark to detect anything; not a fault, so `ok` stays.
    pub fn set_dark(&self, dark: bool) {
        self.model.dark.store(dark, Ordering::Relaxed);
    }

    /// One failed model run; returns how many failed in a row, so the caller can keep its log short.
    pub fn record_model_failure(&self, error: String) -> u32 {
        self.set_run_started(None);
        if let Ok(mut last) = self.model.error.lock() {
            *last = Some(error);
        }
        self.model.failures.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// The model's last error while it keeps failing.
    pub(super) fn model_problem(&self) -> Option<String> {
        if self.model.failures.load(Ordering::Relaxed) < MODEL_FAILURES_REPORTED {
            return None;
        }
        let error = self.model.error.lock().ok().and_then(|e| e.clone());
        Some(format!("the model fails: {}", error.unwrap_or_default()))
    }

    /// Names in `/healthz` the backend and the execution provider the detector loaded with.
    pub fn running_on(mut self, engine: Option<(&'static str, &'static str)>) -> Self {
        self.model.engine = Mutex::new(engine.map(|(backend, provider)| Running {
            backend,
            provider,
            fallback: None,
        }));
        self
    }

    /// The device the config chose; `error` is why the page's saved one, which overrides it, does not run.
    pub fn on_device(mut self, chosen: &str, error: Option<String>) -> Self {
        self.model.device = Mutex::new(Device {
            chosen: known_device(chosen).unwrap_or_else(|_| chosen.to_owned()),
            switching: false,
            error,
        });
        self
    }

    /// The device the page picked and the inference thread has still to load.
    pub(crate) fn device_to_load(&self) -> Option<String> {
        let device = self.model.device.lock().ok()?;
        device.switching.then(|| device.chosen.clone())
    }

    /// The model runs on `device` now, on what `engine` says; its times and failures so far were the old one's.
    pub(crate) fn switched(&self, device: &str, engine: Running) {
        if let Ok(mut current) = self.model.engine.lock() {
            *current = Some(engine);
        }
        if let Ok(mut mean) = self.model.ms.lock() {
            *mean = None;
        }
        self.model.failures.store(0, Ordering::Relaxed);
        self.settle(device, None);
    }

    /// `device` did not load, so the detector before it still runs.
    pub(crate) fn not_switched(&self, device: &str, reason: String) {
        self.settle(device, Some(reason));
    }

    /// Ends the switch to `device`, unless the page has picked another one since.
    fn settle(&self, device: &str, error: Option<String>) {
        if let Ok(mut current) = self.model.device.lock() {
            if current.chosen == device {
                current.switching = false;
                current.error = error;
            }
        }
    }

    /// Takes the page's device: a switch when it is another one, or the same after it failed.
    pub(super) fn choose_device(&self, device: &str) {
        if let Ok(mut current) = self.model.device.lock() {
            if current.chosen != device || current.error.is_some() {
                // Without a model nothing follows; the next start reads the saved choice.
                current.switching = self.inference;
                current.error = None;
                device.clone_into(&mut current.chosen);
            }
        }
    }

    /// The owner chose a device and the model runs on another one.
    pub(super) fn device_problem(&self) -> Option<String> {
        let device = self.model.device.lock().ok()?;
        let reason: String = device.error.as_ref()?.chars().take(200).collect();
        Some(format!(
            "the model does not run on the chosen device {}: {reason}",
            device.chosen
        ))
    }

    /// Names in `/healthz` the model the detector loaded, by its file name.
    pub fn naming_model(mut self, model: Option<String>) -> Self {
        self.model.file = model;
        self
    }

    /// ONNX Runtime did not load and tract runs in its place: a problem in `/healthz` while it lasts.
    pub fn fell_back(self, reason: Option<&str>) -> Self {
        if let Ok(mut engine) = self.model.engine.lock() {
            if let (Some(engine), Some(reason)) = (engine.as_mut(), reason) {
                engine.fallback = Some(reason.to_owned());
            }
        }
        self
    }

    /// The slower stand-in is no outage, but nobody chose it: the owner wants to see it.
    pub(super) fn fallback_problem(&self) -> Option<String> {
        let engine = self.model.engine.lock().ok()?;
        let reason: String = engine
            .as_ref()?
            .fallback
            .as_ref()?
            .chars()
            .take(200)
            .collect();
        Some(format!(
            "the model runs on tract, ONNX Runtime did not load: {reason}"
        ))
    }
}

#[cfg(test)]
mod tests {
    use gstreamer as gst;

    use super::*;
    use crate::stats::Stats;

    #[test]
    fn healthz_says_when_a_model_run_does_not_come_back() {
        gst::init().unwrap();
        let status = Status::new("Cam", true, 4, 4);
        let health = |s: &Status| serde_json::from_str::<serde_json::Value>(&s.to_json()).unwrap();
        status.set_camera("v4l2src /dev/video0 (C920)", false);
        status.set_frame(&gst::Buffer::from_mut_slice(vec![
            0u8;
            crate::frame::size(4, 4)
        ]));
        assert_eq!(status.run_age(), None);
        status.run_starts();
        assert!(status.run_in_flight(), "the run's start is kept");
        assert_eq!(
            health(&status)["ok"],
            true,
            "a run that just began is no problem"
        );
        let ago = |s| Instant::now().checked_sub(std::time::Duration::from_secs(s));
        *status.run_started.lock().unwrap() = ago(20);
        assert_eq!(
            health(&status)["ok"],
            true,
            "20 s is the limit, not past it"
        );
        *status.run_started.lock().unwrap() = ago(21);
        let hung = health(&status);
        assert_eq!(hung["ok"], false);
        assert_eq!(hung["problem"], "the model has not answered for 21 s");
        // The run came back after all: its time ends the problem, and so does its failure.
        status.record_model_time(std::time::Duration::from_secs(21));
        assert_eq!(health(&status)["ok"], true);
        *status.run_started.lock().unwrap() = ago(60);
        assert_eq!(status.record_model_failure("ort: gave up".into()), 1);
        assert_eq!(health(&status)["ok"], true);
        status.set_detection(false, None, None);
        assert!(status.run_age().unwrap() < std::time::Duration::from_secs(5));
    }

    #[test]
    fn a_run_is_in_flight_until_its_time_its_failure_or_its_stop() {
        let status = Status::new("Cam", true, 4, 4);
        assert!(!status.run_in_flight());
        let ends: [&dyn Fn(); 3] = [
            &|| status.record_model_time(std::time::Duration::from_secs(1)),
            &|| assert_eq!(status.record_model_failure("ort: gave up".into()), 1),
            &|| status.run_stopped(),
        ];
        for end in ends {
            status.run_starts();
            assert!(status.run_in_flight());
            end();
            assert!(!status.run_in_flight());
        }
        // The stop counted as neither: the next failure is still the second in a row.
        assert_eq!(status.record_model_failure("ort: gave up".into()), 2);
    }

    #[test]
    fn healthz_calls_a_tract_that_stands_in_for_onnx_runtime_a_problem() {
        gst::init().unwrap();
        let health = |s: &Status| serde_json::from_str::<serde_json::Value>(&s.to_json()).unwrap();
        let delivering = |status: Status| {
            status.set_camera("v4l2src /dev/video0 (C920)", false);
            status.set_frame(&gst::Buffer::from_mut_slice(vec![
                0u8;
                crate::frame::size(4, 4)
            ]));
            status
        };
        let reason = format!("ORT could not load m.onnx: {}", "x".repeat(300));
        let stand_in = delivering(
            Status::new("Cam", true, 4, 4)
                .running_on(Some(("tract", "cpu")))
                .fell_back(Some(&reason)),
        );
        let said = health(&stand_in);
        assert_eq!(said["ok"], false);
        assert_eq!(said["backend"], "tract");
        let problem = said["problem"].as_str().unwrap();
        assert!(
            problem.starts_with(
                "the model runs on tract, ONNX Runtime did not load: ORT could not load m.onnx: x"
            ),
            "{problem}"
        );
        assert_eq!(
            problem.len(),
            "the model runs on tract, ONNX Runtime did not load: ".len() + 200
        );
        // A model that fails outright is the more urgent word.
        for _ in 0..MODEL_FAILURES_REPORTED {
            stand_in.record_model_failure("tract: bad shape".into());
        }
        assert_eq!(
            health(&stand_in)["problem"],
            "the model fails: tract: bad shape"
        );
        // A tract that was asked for is no problem.
        let chosen = delivering(Status::new("Cam", true, 4, 4).running_on(Some(("tract", "cpu"))));
        assert_eq!(health(&chosen)["ok"], true);
        let no_reason = delivering(Status::new("Cam", true, 4, 4).fell_back(None));
        assert_eq!(health(&no_reason)["ok"], true);
    }

    #[test]
    fn healthz_names_the_backend_and_the_provider() {
        let healthz =
            |status: Status| serde_json::from_str::<serde_json::Value>(&status.to_json()).unwrap();
        let off = healthz(Status::new("Cam", false, 4, 4));
        assert!(off["backend"].is_null() && off["execution_provider"].is_null());
        assert!(off["model"].is_null());
        for (backend, provider) in [("tract", "cpu"), ("ort", "xnnpack")] {
            let status = Status::new("Cam", true, 4, 4)
                .running_on(Some((backend, provider)))
                .naming_model(Some("yolov8n.onnx".into()));
            let on = healthz(status);
            assert_eq!(on["backend"], backend);
            assert_eq!(on["execution_provider"], provider);
            assert_eq!(on["model"], "yolov8n.onnx");
        }
    }

    #[test]
    fn healthz_says_when_the_picture_is_too_dark_and_stays_ok() {
        let status = Status::new("Cam", true, 16, 8);
        let json = |s: &Status| serde_json::from_str::<serde_json::Value>(&s.to_json()).unwrap();
        assert_eq!(json(&status)["dark"], false);
        status.set_dark(true);
        assert_eq!(json(&status)["dark"], true);
        // Dark is a fact about the scene, not a fault: an outage alert must not fire every night.
        assert_eq!(
            json(&status)["problem"],
            json(&Status::new("Cam", true, 16, 8))["problem"]
        );
    }

    #[test]
    fn healthz_carries_the_stats_and_the_model_time_weighs_the_last_runs_most() {
        let status = Status::new("Cam", true, 4, 4);
        assert_eq!(status.model_ms(), None);
        status.record_model_time(std::time::Duration::from_millis(100));
        status.record_model_time(std::time::Duration::from_millis(50));
        assert!((status.model_ms().unwrap() - 90.0).abs() < 1e-9);
        status.set_stats(Stats {
            capture_fps: Some(29.8),
            cores: 4,
            uptime_s: 61,
            ..Stats::default()
        });
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        assert_eq!(json["stats"]["capture_fps"], 29.8);
        assert_eq!(json["stats"]["cores"], 4);
        assert_eq!(json["stats"]["uptime_s"], 61);
        assert!(json["stats"]["temperature_c"].is_null());
        status.set_detection(false, None, None);
        assert_eq!(status.counters().1, 1);
    }

    #[test]
    fn a_failing_model_counts_its_failures_in_a_row() {
        let status = Status::new("Cam", true, 4, 4);
        let counts: Vec<u32> = (0..3)
            .map(|i| status.record_model_failure(format!("run {i}")))
            .collect();
        assert_eq!(counts, [1, 2, 3]);
    }
}
