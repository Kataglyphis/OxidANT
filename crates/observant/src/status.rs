//! What `/healthz` reports: which camera is live, how often the model ran, when a cat was last seen.
//! Each part of the state has a file: the page's settings, the model, the visits, their files and the picture.

mod kept;
mod model;
mod picture;
mod settings;
mod visits;

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use self::model::Model;
pub use self::model::Running;
pub use self::picture::encode_jpeg;
use self::picture::Picture;
use self::settings::Chosen;
pub use self::settings::{check_classes, saved_settings, Settings, ROTATIONS, SCORES};
use self::visits::Detected;
pub use self::visits::Stay;
use crate::config::Privacy;
use crate::presence::Zone;
use crate::stats::Stats;

/// The build: the package's version, stamped by the package script (`OBSERVANT_VERSION`, before
/// ObservANT `CATCAM_VERSION`), else the crate's.
pub const VERSION: &str = match option_env!("OBSERVANT_VERSION") {
    Some(version) => version,
    None => match option_env!("CATCAM_VERSION") {
        Some(version) => version,
        None => concat!(env!("CARGO_PKG_VERSION"), "-dev"),
    },
};

/// One browser tab connected to the stream; dropping it frees its place.
pub struct Viewer(Arc<AtomicUsize>);

impl Drop for Viewer {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// With no frame for this long `/healthz` says the camera is not ok; the capture restarts after 10 s.
const STALE_FRAME_S: u64 = 20;

pub struct Status {
    inference: bool,
    privacy: Privacy,
    /// A language model answers `/ask`, so the page offers questions.
    ask: bool,
    /// The other ObservANT cameras' origins, which the page lists.
    peers: Vec<String>,
    /// Browser tabs connected to the stream now.
    viewers: Arc<AtomicUsize>,
    /// The sampler's latest look, for `/healthz`'s `stats`.
    stats: Mutex<Stats>,
    camera: Mutex<String>,
    /// A test pattern streams because no camera was found.
    stand_in: AtomicBool,
    chosen: Chosen,
    model: Model,
    picture: Picture,
    /// When the capture last delivered a frame, and the model last ran.
    last_frame: Mutex<Option<Instant>>,
    last_run: Mutex<Option<Instant>>,
    /// When the run in flight began; `None` between runs.
    run_started: Mutex<Option<Instant>>,
    detected: Mutex<Detected>,
    /// The frames the last few arrivals were confirmed on, as JPEG, newest first.
    photos: Mutex<VecDeque<(u64, bytes::Bytes)>>,
    /// The last few arrivals as MP4, newest first, by arrival time.
    clips: Mutex<VecDeque<(u64, bytes::Bytes)>>,
    /// Where the visits, the photos, the clips and the page's settings live; `None` forgets everything at exit.
    state_dir: Option<PathBuf>,
}

impl Status {
    pub fn new(name: &str, inference: bool, width: u32, height: u32) -> Self {
        Self {
            inference,
            privacy: Privacy::Off,
            ask: false,
            peers: Vec::new(),
            viewers: Arc::new(AtomicUsize::new(0)),
            stats: Mutex::new(Stats::default()),
            camera: Mutex::new("starting".to_owned()),
            stand_in: AtomicBool::new(false),
            chosen: Chosen::new(name),
            model: Model::default(),
            picture: Picture::new(width, height),
            last_frame: Mutex::new(None),
            last_run: Mutex::new(None),
            run_started: Mutex::new(None),
            detected: Mutex::new(Detected::default()),
            photos: Mutex::new(VecDeque::new()),
            clips: Mutex::new(VecDeque::new()),
            state_dir: None,
        }
    }

    /// The other ObservANT cameras, which `/healthz` names for the page's overview.
    pub fn peered(mut self, peers: Vec<String>) -> Self {
        self.peers = peers;
        self
    }

    /// A place for one more browser tab on the stream, unless `max` (0: no limit) are connected.
    pub fn viewer(&self, max: usize) -> Option<Viewer> {
        let before = self.viewers.fetch_add(1, Ordering::AcqRel);
        if max != 0 && before >= max {
            self.viewers.fetch_sub(1, Ordering::AcqRel);
            return None;
        }
        Some(Viewer(self.viewers.clone()))
    }

    /// Says in `/healthz` that a language model answers `/ask`.
    pub fn answering(mut self, ask: bool) -> Self {
        self.ask = ask;
        self
    }

    /// The privacy filter in effect, for `/healthz` and the page.
    pub fn private(mut self, privacy: Privacy) -> Self {
        self.privacy = privacy;
        self
    }

    /// Restores the visits, the last arrivals' files and the page's settings from `dir` and keeps them there from now on.
    pub fn remember_in(mut self, dir: PathBuf) -> Self {
        if let Err(err) = std::fs::create_dir_all(&dir) {
            log::warn!("{}: {err}", dir.display());
        }
        self.restore_visits(&dir);
        self.restore_kept(&dir);
        self.restore_page(&dir);
        self.state_dir = Some(dir);
        self
    }

    /// Frames pushed and model runs so far, for the stats sampler.
    pub fn counters(&self) -> (u64, u64) {
        (self.picture.frame_seq.load(Ordering::Relaxed), self.runs())
    }

    pub fn set_stats(&self, stats: Stats) {
        if let Ok(mut current) = self.stats.lock() {
            *current = stats;
        }
    }

    /// What the capture streams; `stand_in` when it is a test pattern for a camera that was not found.
    pub fn set_camera(&self, camera: &str, stand_in: bool) {
        if let Ok(mut current) = self.camera.lock() {
            camera.clone_into(&mut current);
        }
        self.stand_in.store(stand_in, Ordering::Relaxed);
    }

    /// Whether the camera delivers, and if not, why: `/healthz`'s `ok` and `problem`.
    fn health(&self) -> (bool, Option<String>, Option<u64>, Option<u64>) {
        let age = |at: &Mutex<Option<Instant>>| {
            at.lock()
                .ok()
                .and_then(|t| t.map(|t| t.elapsed().as_secs()))
        };
        let (frame_age, model_age) = (age(&self.last_frame), age(&self.last_run));
        let problem = if self.stand_in.load(Ordering::Relaxed) {
            Some("no camera found, streaming a test pattern".to_owned())
        } else {
            match frame_age {
                None => Some("waiting for the first frame".to_owned()),
                Some(s) if s > STALE_FRAME_S => Some(format!("no frame for {s} s")),
                Some(_) => self
                    .slow_run_problem()
                    .or_else(|| self.model_problem())
                    .or_else(|| self.fallback_problem())
                    .or_else(|| self.device_problem()),
            }
        };
        (problem.is_none(), problem, frame_age, model_age)
    }

    pub fn to_json(&self) -> String {
        let camera = self.camera.lock().map(|c| c.clone()).unwrap_or_default();
        let (ok, problem, frame_age, model_age) = self.health();
        let engine = self.model.engine.lock().ok().and_then(|e| e.clone());
        let picture = &self.picture;
        serde_json::json!({
            "ok": ok,
            "problem": problem,
            "version": VERSION,
            "viewers": self.viewers.load(Ordering::Acquire),
            "peers": self.peers,
            "frame_age_s": frame_age,
            "model_age_s": model_age,
            "name": self.name(),
            "rotate": self.rotation(),
            "score": self.score_rounded(),
            "frame": {"width": picture.width, "height": picture.height, "fps": picture.fps},
            "camera": camera,
            "inference": self.inference,
            "backend": engine.as_ref().map(|e| e.backend),
            "execution_provider": engine.as_ref().map(|e| e.provider),
            "model": self.model.file.clone(),
            "dark": self.model.dark.load(Ordering::Relaxed),
            "privacy": self.privacy,
            "classes": self.classes(),
            "all_classes": self.chosen.all_classes,
            "model_runs": self.runs(),
            "ask": self.ask,
            "stats": self.stats.lock().map(|s| s.clone()).unwrap_or_default(),
            "detection": self.detection_json(),
        })
        .to_string()
    }
}

/// `zones` to three places, so JSON says 0.25 rather than the `f32`'s 0.25000000372529.
fn rounded(zones: &[Zone]) -> Vec<[f64; 4]> {
    zones
        .iter()
        .map(|z| z.map(|v| (f64::from(v) * 1000.0).round() / 1000.0))
        .collect()
}

/// A rename after the write, so a crash never leaves half a file for the next start.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let partial = path.with_extension("partial");
    std::fs::write(&partial, bytes)?;
    std::fs::rename(&partial, path)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gstreamer as gst;

    use super::*;
    use crate::presence::Change;

    pub(super) fn arrived() -> Change {
        Change::Arrived {
            count: 2,
            best: 0.8,
            class: 15,
        }
    }

    pub(super) fn left(seconds: u64) -> Change {
        Change::Left {
            stayed: Duration::from_secs(seconds),
        }
    }

    /// A thread that holds `clips` and then wants `detected` must not meet a `to_json` that holds them the other way.
    #[test]
    fn to_json_holds_no_lock_while_it_waits_for_another() {
        let status = Arc::new(Status::new("Cam", true, 4, 4));
        let (held, holding) = std::sync::mpsc::channel();
        let holder = status.clone();
        std::thread::spawn(move || {
            let clips = holder.clips.lock().unwrap();
            held.send(()).unwrap();
            // Long enough for to_json to reach `clips`; had it kept `detected`, both threads would wait forever here.
            std::thread::sleep(Duration::from_millis(200));
            drop(holder.detected.lock().unwrap());
            drop(clips);
        });
        holding.recv().unwrap();
        let (done, finished) = std::sync::mpsc::channel();
        let reader = status.clone();
        std::thread::spawn(move || {
            let _ = done.send(reader.to_json());
        });
        let json = finished
            .recv_timeout(Duration::from_secs(5))
            .expect("to_json deadlocked against a thread holding clips");
        assert!(json.contains("\"detection\""), "{json}");
    }

    #[test]
    fn reports_the_camera_last_set() {
        let status = Status::new("Detected \"Cam\"", true, 4, 4);
        status.set_camera("v4l2src /dev/video0 (C920)", false);
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        assert_eq!(json["camera"], "v4l2src /dev/video0 (C920)");
        assert_eq!(json["name"], "Detected \"Cam\"");
        assert_eq!(json["inference"], true);
        assert_eq!(json["detection"]["in_view"], false);
        assert!(json["detection"]["last_seen"].is_null());
    }

    #[test]
    fn healthz_says_whether_a_language_model_answers() {
        let says = |status: Status| {
            serde_json::from_str::<serde_json::Value>(&status.to_json()).unwrap()["ask"].clone()
        };
        assert_eq!(says(Status::new("Cam", false, 4, 4)), false);
        assert_eq!(says(Status::new("Cam", false, 4, 4).answering(true)), true);
    }

    #[test]
    fn healthz_is_ok_only_while_a_real_camera_delivers_frames() {
        gst::init().unwrap();
        let status = Status::new("Cam", true, 4, 4);
        let health = |s: &Status| serde_json::from_str::<serde_json::Value>(&s.to_json()).unwrap();
        let fresh = health(&status);
        assert_eq!(fresh["ok"], false);
        assert_eq!(fresh["problem"], "waiting for the first frame");
        assert!(fresh["frame_age_s"].is_null() && fresh["model_age_s"].is_null());
        status.set_camera("v4l2src /dev/video0 (C920)", false);
        status.set_frame(&gst::Buffer::from_mut_slice(vec![
            0u8;
            crate::frame::size(4, 4)
        ]));
        status.set_detection(false, None, None);
        let running = health(&status);
        assert_eq!(running["ok"], true);
        assert!(running["problem"].is_null());
        assert_eq!(
            (
                running["frame_age_s"].clone(),
                running["model_age_s"].clone()
            ),
            (0.into(), 0.into())
        );
        // The camera went away and a test pattern stands in: still frames, but not ok.
        status.set_camera("test pattern (no camera found)", true);
        let stand_in = health(&status);
        assert_eq!(stand_in["ok"], false);
        assert_eq!(
            stand_in["problem"],
            "no camera found, streaming a test pattern"
        );
    }

    #[test]
    fn viewers_are_counted_and_capped_and_a_closed_tab_frees_its_place() {
        let status = Status::new("Cam", true, 4, 4).peered(vec!["http://10.0.0.2:8080".into()]);
        let health = |s: &Status| serde_json::from_str::<serde_json::Value>(&s.to_json()).unwrap();
        let first = status.viewer(2).unwrap();
        let second = status.viewer(2).unwrap();
        assert!(status.viewer(2).is_none());
        assert_eq!(health(&status)["viewers"], 2);
        drop(first);
        assert_eq!(health(&status)["viewers"], 1);
        let third = status.viewer(2).unwrap();
        // 0 is no limit.
        let more: Vec<Viewer> = (0..20).map(|_| status.viewer(0).unwrap()).collect();
        assert_eq!(health(&status)["viewers"], 22);
        drop((second, third, more));
        let json = health(&status);
        assert_eq!(json["viewers"], 0);
        assert_eq!(json["peers"], serde_json::json!(["http://10.0.0.2:8080"]));
        assert!(json["version"].as_str().is_some_and(|v| !v.is_empty()));
    }

    #[test]
    fn healthz_names_the_privacy_filter() {
        let off: serde_json::Value =
            serde_json::from_str(&Status::new("Cam", true, 4, 4).to_json()).unwrap();
        assert_eq!(off["privacy"], "off");
        let on = Status::new("Cam", true, 4, 4).private(Privacy::Pixelate);
        let on: serde_json::Value = serde_json::from_str(&on.to_json()).unwrap();
        assert_eq!(on["privacy"], "pixelate");
    }

    #[test]
    fn a_frame_older_than_20_s_is_a_problem_and_one_at_20_s_is_not() {
        gst::init().unwrap();
        let status = Status::new("Cam", true, 4, 4);
        status.set_camera("v4l2src /dev/video0 (C920)", false);
        let ago = |s: u64| Instant::now().checked_sub(Duration::from_secs(s));
        *status.last_frame.lock().unwrap() = ago(20);
        assert_eq!(status.health().1, None);
        *status.last_frame.lock().unwrap() = ago(21);
        assert_eq!(status.health().1.as_deref(), Some("no frame for 21 s"));
    }

    #[test]
    fn the_counters_count_every_frame_pushed() {
        gst::init().unwrap();
        let status = Status::new("Cam", true, 4, 4);
        let frame = gst::Buffer::with_size(16).unwrap();
        for _ in 0..3 {
            status.set_frame(&frame);
        }
        assert_eq!(status.counters(), (3, 0));
    }

    /// One camera delivering frames to an ONNX Runtime model, as the goldens describe it.
    fn golden_camera() -> Status {
        let status = Status::new("Cat Cam", true, 640, 480)
            .running_on(Some(("onnxruntime", "cpu")))
            .watching(vec!["cat".to_owned()], false)
            .at_fps(30);
        status.set_camera("v4l2src /dev/video0 (C920)", false);
        status.set_frame(&gst::Buffer::from_mut_slice(vec![
            0u8;
            crate::frame::size(
                640, 480
            )
        ]));
        status.set_stats(Stats {
            capture_fps: Some(30.0),
            model_runs_per_s: Some(4.0),
            model_ms: Some(212.5),
            cpu_percent: Some(180.0),
            cores: 4,
            rss_mb: Some(310.0),
            load_1m: Some(1.5),
            temperature_c: Some(52.0),
            uptime_s: 3600,
        });
        status
    }

    /// `/healthz` with the fields that move with the clock or the build set to fixed values.
    fn golden_text(status: &Status) -> String {
        let mut json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        json["version"] = "golden".into();
        for age in ["frame_age_s", "model_age_s"] {
            if json[age].is_number() {
                json[age] = 0.into();
            }
        }
        let detection = &mut json["detection"];
        if detection["last_seen"].is_number() {
            detection["last_seen"] = 1_767_225_600_u64.into();
        }
        for visit in detection["recent"].as_array_mut().into_iter().flatten() {
            visit["arrived"] = 1_767_225_600_u64.into();
        }
        crate::golden::pretty(&json)
    }

    /// OmniAccelerANT parses these files, so a key renamed here fails at once; OBSERVANT_UPDATE_GOLDEN=1 rewrites them.
    #[test]
    fn healthz_matches_its_goldens() {
        gst::init().unwrap();
        let idle = golden_camera();
        idle.set_detection(false, None, None);
        let visit = golden_camera();
        visit.set_boxes(vec![[0.25, 0.3, 0.6, 0.9]]);
        visit.set_detection(true, Some(0.75), Some(&arrived()));
        visit.set_clip(b"mp4".to_vec(), 1_767_225_600);
        let problem = golden_camera();
        *problem.run_started.lock().unwrap() = Instant::now().checked_sub(Duration::from_secs(30));
        // Embedded at build time: a cross-built test runs where no checkout sits beside it.
        let goldens = [
            (
                "idle",
                idle,
                include_str!("../tests/fixtures/healthz/idle.json"),
            ),
            (
                "visit",
                visit,
                include_str!("../tests/fixtures/healthz/visit.json"),
            ),
            (
                "problem",
                problem,
                include_str!("../tests/fixtures/healthz/problem.json"),
            ),
        ];
        for (name, status, embedded) in goldens {
            crate::golden::check("healthz", name, &golden_text(&status), embedded);
        }
    }
}
