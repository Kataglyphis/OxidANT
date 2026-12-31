//! Service settings: built-in defaults, then a TOML file, then command-line flags.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context as _};
use kataglyphis_inference::person_detection::{known_device, AUTO};
use serde::{Deserialize, Serialize};

/// Environment variable naming the config file, for installs that keep it elsewhere.
pub const CONFIG_ENV: &str = "KATAGLYPHIS_OBSERVANT_CONFIG";

/// The variable's name before ObservANT (2026-10-14), still read when the new one is unset.
const LEGACY_CONFIG_ENV: &str = "KATAGLYPHIS_CATCAM_CONFIG";

/// Where a packaged install keeps its config, read only when it exists: `%ProgramData%` on Windows,
/// `/etc` elsewhere. An install from before ObservANT keeps `catcam.toml`, read when this is absent.
pub fn system_config() -> PathBuf {
    config_in(&config_dir())
}

/// `observant.toml` in `dir`, or `catcam.toml` there when only that exists.
fn config_in(dir: &Path) -> PathBuf {
    let current = dir.join("observant.toml");
    let legacy = dir.join("catcam.toml");
    if !current.is_file() && legacy.is_file() {
        return legacy;
    }
    current
}

fn config_dir() -> PathBuf {
    #[cfg(windows)]
    {
        std::env::var_os("ProgramData")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"))
            .join("omni-accelerant")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/etc/omni-accelerant")
    }
}

/// Whether the detection model runs: `auto` skips it on a small board or when it does not load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Inference {
    Auto,
    On,
    Off,
}

/// What of the scene leaves the camera: `pixelate` hides everything but the detection boxes in
/// the stream, the snapshot, the arrival photos and the clips. Set here only, so no page turns it off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Privacy {
    #[default]
    Off,
    Pixelate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// `auto`, `rpicam`, `libcamera`, `v4l2[:DEVICE]`, `mf`, `ks`, `test` or `image:FILE`.
    pub camera: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    /// 0, 90, 180 or 270 degrees.
    pub rotate: u32,
    /// Producer name shown to viewers; this machine's host name unless set.
    pub name: String,
    pub inference: Inference,
    /// `auto`, or a device `GET /devices` lists, such as `cpu`, `directml`, `tensorrt` or `cuda:1`; one the page saved wins.
    pub device: String,
    /// ONNX model; unset means `KATAGLYPHIS_ONNX_MODEL`, then the one beside the binary.
    pub model: Option<String>,
    pub score: f32,
    /// A box over more of the picture than this share is dropped before it counts; 1 keeps them all.
    pub max_box_area: f32,
    /// Detections per second at most; 0 runs the model on every frame it can take.
    pub inference_fps: f32,
    /// The model's rate while nothing moves and no cat is in view; at `inference_fps` or above the motion gate is off.
    pub idle_inference_fps: f32,
    /// ONNX Runtime threads for the model; 0 takes one per core.
    pub inference_threads: u32,
    /// The COCO classes that count, by name; the Camera page changes them while it runs.
    pub classes: Vec<String>,
    /// Keep every COCO class, whatever `classes` says.
    pub all_classes: bool,
    pub privacy: Privacy,
    pub http_host: String,
    /// 0 turns the built-in web server off.
    pub http_port: u16,
    /// The Flutter web build; unset means `$KATAGLYPHIS_WEB_ROOT`, then `web/` beside the binary.
    pub web_root: Option<PathBuf>,
    /// The built-in signalling server; the web server proxies `/webrtc-ws` to it.
    pub signalling_host: String,
    pub signalling_port: u16,
    /// TLS for the signalling server itself, for clients that connect to it directly.
    pub cert: Option<String>,
    pub key: Option<String>,
    /// TLS for the page (PEM chain and key): the web server speaks HTTPS, so a LAN browser gets a secure context.
    pub web_cert: Option<PathBuf>,
    pub web_key: Option<PathBuf>,
    /// `stun://host:port`; empty or unset keeps the stream LAN-only, with no outside lookup.
    pub stun_server: Option<String>,
    /// An http(s) URL POSTed a JSON event whenever a cat arrives or leaves; empty or unset sends nothing.
    pub notify_url: Option<String>,
    /// Seconds of H.264 clip per arrival at `/arrival.mp4`, three of them before it; 0 records none.
    pub clip_seconds: u32,
    /// UDP range for WebRTC media, so a firewall can open exactly it; 0..0 leaves it free.
    pub ice_port_min: u16,
    pub ice_port_max: u16,
    /// Host names besides IPs and local names (`cat`, `*.local`, `*.fritz.box`, ...) under which the
    /// page may open the stream and change settings, such as a reverse proxy's.
    pub allowed_hosts: Vec<String>,
    /// Browser tabs connected to the stream at once; each one the ObservANT encodes for costs CPU.
    /// 0 means no limit.
    pub max_viewers: u32,
    /// The other ObservANT cameras, as origins (`http://192.168.1.20:8080`): their pages may read this one's
    /// status and pictures, and this one's page lists them.
    pub peers: Vec<String>,
    /// Origins that may only read status, visits and pictures (`https://site.example`), such as the
    /// hosted app's; unlike `peers` this page does not list them as cameras.
    pub read_origins: Vec<String>,
    /// A GenAI model directory `/ask` and `/summary` run in process on the chain's ONNX Runtime GenAI.
    pub llm_model_dir: Option<PathBuf>,
    /// `cpu`, `cuda`, `dml` or `migraphx`, for `llm_model_dir`.
    pub llm_provider: String,
    /// An OpenAI-compatible server for `/ask` and `/summary`; beside `llm_model_dir` it answers when that one cannot.
    pub llm_base_url: Option<String>,
    /// A backend named in `backends.json` (`LLM_BACKENDS`), the same as `llm_base_url`.
    pub llm_backend: Option<String>,
    /// Overrides the endpoint's or backend's model.
    pub llm_model: Option<String>,
    pub llm_max_new_tokens: u32,
    /// Intra-op threads of `llm_model_dir`'s decoder, 1 beside the detector (owner decision); 0 takes the text rule.
    pub llm_threads: u32,
    /// Seconds without a question after which `llm_model_dir`'s model is unloaded; 0 keeps it loaded.
    pub llm_idle_unload_s: u32,
    /// Seconds one answer may take, an endpoint's whole stream included; a slower one is a 504.
    pub llm_timeout_s: u32,
    /// A file each model run's boxes go to as scenario JSON lines (`scenario.rs`); unset records none.
    pub record_scenario: Option<PathBuf>,
}

/// A host name as a camera's default name, so two unnamed cameras still differ; "ObservANT" where there is none.
fn name_from(host: Option<String>) -> String {
    host.map(|h| h.trim().to_owned())
        .filter(|h| !h.is_empty() && h != "localhost")
        .unwrap_or_else(|| "ObservANT".into())
}

impl Default for Config {
    fn default() -> Self {
        Self {
            camera: "auto".into(),
            width: 640,
            height: 480,
            fps: 30,
            rotate: 0,
            name: name_from(
                std::fs::read_to_string("/proc/sys/kernel/hostname")
                    .ok()
                    .or_else(|| std::env::var("COMPUTERNAME").ok()),
            ),
            inference: Inference::Auto,
            device: AUTO.into(),
            model: None,
            score: 0.25,
            max_box_area: 0.9,
            // Unbounded, the detector (YOLO then) held a Pi 5's four cores at 380 %; two boxes a second still follow a cat.
            inference_fps: 2.0,
            idle_inference_fps: 0.2,
            // At 2 Hz a Pi 5 ran at 183 % with ORT's four spinning threads, 81 % with two that sleep (2026-10-11).
            inference_threads: 2,
            classes: vec!["cat".into()],
            all_classes: false,
            privacy: Privacy::Off,
            http_host: "0.0.0.0".into(),
            http_port: 8080,
            web_root: None,
            signalling_host: "127.0.0.1".into(),
            signalling_port: 8443,
            cert: None,
            key: None,
            web_cert: None,
            web_key: None,
            stun_server: None,
            notify_url: None,
            clip_seconds: 10,
            ice_port_min: 40000,
            ice_port_max: 40099,
            allowed_hosts: Vec::new(),
            max_viewers: 8,
            peers: Vec::new(),
            read_origins: Vec::new(),
            llm_model_dir: None,
            llm_provider: "cpu".into(),
            llm_base_url: None,
            llm_backend: None,
            llm_model: None,
            llm_max_new_tokens: 128,
            llm_threads: 1,
            llm_idle_unload_s: 600,
            llm_timeout_s: 300,
            record_scenario: None,
        }
    }
}

impl Config {
    /// Parses a config file's text; unknown keys are errors, so a typo cannot silently fall back.
    pub fn parse(text: &str) -> anyhow::Result<Self> {
        Ok(toml::from_str(text)?)
    }

    /// `explicit`, else `$KATAGLYPHIS_OBSERVANT_CONFIG` (or its old name), else [`system_config`] when
    /// present, else defaults.
    pub fn load(explicit: Option<&Path>) -> anyhow::Result<(Self, Option<PathBuf>)> {
        let path = explicit
            .map(Path::to_path_buf)
            .or_else(|| std::env::var_os(CONFIG_ENV).map(PathBuf::from))
            .or_else(|| std::env::var_os(LEGACY_CONFIG_ENV).map(PathBuf::from))
            .or_else(|| {
                let system = system_config();
                system.is_file().then_some(system)
            });
        let Some(path) = path else {
            return Ok((Self::default(), None));
        };
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("read config {}", path.display()))?;
        let config =
            Self::parse(&text).with_context(|| format!("parse config {}", path.display()))?;
        Ok((config, Some(path)))
    }

    /// The STUN server to hand to webrtcsink, if any.
    pub fn stun(&self) -> Option<&str> {
        self.stun_server
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    /// The webhook to POST cat events to, if any.
    pub fn notify(&self) -> Option<&str> {
        self.notify_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    /// Whether `/ask` and `/summary` have a model to run.
    pub fn names_a_language_model(&self) -> bool {
        self.llm_model_dir.is_some() || self.llm_base_url.is_some() || self.llm_backend.is_some()
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        if ![0, 90, 180, 270].contains(&self.rotate) {
            bail!("rotate must be 0, 90, 180 or 270 (got {})", self.rotate);
        }
        let even = |n: u32| n != 0 && n.is_multiple_of(2);
        if !even(self.width) || !even(self.height) {
            bail!(
                "width and height must be even and non-zero (got {}x{})",
                self.width,
                self.height
            );
        }
        // GStreamer pads I420 rows to four bytes, luma and half-width chroma alike; frame.rs reads them tightly packed.
        if !self.width.is_multiple_of(8) {
            bail!("width must be a multiple of 8 (got {})", self.width);
        }
        if self.fps == 0 {
            bail!("fps must be non-zero");
        }
        crate::status::check_classes(&self.classes)?;
        known_device(&self.device).context("device")?;
        if !(0.0..=1.0).contains(&self.score) {
            bail!("score must lie in 0..=1 (got {})", self.score);
        }
        if !(self.max_box_area > 0.0 && self.max_box_area <= 1.0) {
            bail!(
                "max_box_area must lie in (0, 1] (got {})",
                self.max_box_area
            );
        }
        if !self.inference_fps.is_finite() || self.inference_fps < 0.0 {
            bail!(
                "inference_fps must be 0 or positive (got {})",
                self.inference_fps
            );
        }
        if !self.idle_inference_fps.is_finite() || self.idle_inference_fps <= 0.0 {
            bail!(
                "idle_inference_fps must be positive (got {})",
                self.idle_inference_fps
            );
        }
        if self.signalling_port == 0 {
            bail!("signalling_port must be non-zero");
        }
        // A clip is held in memory until encoded: 60 s at 640x480 is about 280 MB of frames.
        if self.clip_seconds > 60 {
            bail!(
                "clip_seconds must lie in 0..=60 (got {})",
                self.clip_seconds
            );
        }
        let range = (self.ice_port_min, self.ice_port_max);
        if range != (0, 0) && (range.0 == 0 || range.0 > range.1) {
            bail!(
                "ice_port_min..ice_port_max must be an ascending range or 0..0 (got {}..{})",
                range.0,
                range.1
            );
        }
        if self.cert.is_some() != self.key.is_some() {
            bail!("cert and key go together");
        }
        if self.web_cert.is_some() != self.web_key.is_some() {
            bail!("web_cert and web_key go together");
        }
        if let Some(url) = self.notify() {
            if !url.starts_with("http://") && !url.starts_with("https://") {
                bail!("notify_url must be an http:// or https:// URL (got {url:?})");
            }
        }
        validate_origins("a peer", &self.peers)?;
        validate_origins("a read origin", &self.read_origins)?;
        crate::camera::Choice::parse(&self.camera)?;
        self.validate_language()
    }

    fn validate_language(&self) -> anyhow::Result<()> {
        if !["cpu", "cuda", "dml", "migraphx"].contains(&self.llm_provider.as_str()) {
            bail!(
                "llm_provider must be cpu, cuda, dml or migraphx (got {:?})",
                self.llm_provider
            );
        }
        if self.llm_max_new_tokens == 0 {
            bail!("llm_max_new_tokens must be non-zero");
        }
        if self.llm_timeout_s == 0 {
            bail!("llm_timeout_s must be non-zero");
        }
        if self.llm_base_url.is_some() && self.llm_backend.is_some() {
            bail!("llm_base_url and llm_backend exclude each other");
        }
        Ok(())
    }
}

/// Each entry is a bare http(s) origin; `what` names the list in the error.
fn validate_origins(what: &str, origins: &[String]) -> anyhow::Result<()> {
    for origin in origins {
        let rest = origin
            .strip_prefix("http://")
            .or_else(|| origin.strip_prefix("https://"));
        if rest.is_none_or(|r| r.is_empty() || r.trim_end_matches('/').contains('/')) {
            bail!("{what} is an origin such as \"http://192.168.1.20:8080\", no path (got {origin:?})");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_device_is_auto_or_one_this_platform_has() {
        assert_eq!(Config::parse("").unwrap().device, "auto");
        for device in ["auto", "cpu", "CUDA:1"] {
            let config = Config::parse(&format!("device = {device:?}")).unwrap();
            assert_eq!(config.validate().map_err(|e| e.to_string()), Ok(()));
        }
        let tensorrt = Config::parse("device = \"tensorrt:1\"").unwrap();
        let here = kataglyphis_inference::person_detection::ort_devices().contains(&"tensorrt");
        assert_eq!(tensorrt.validate().is_ok(), here);
        let error = Config::parse("device = \"hailo\"").unwrap().validate();
        let error = format!("{:#}", error.unwrap_err());
        assert!(error.contains("device: no device \"hailo\""), "{error}");
    }

    #[test]
    fn the_language_settings_are_validated() {
        let with = |config: Config| config.validate_language().map_err(|e| e.to_string());
        assert_eq!(with(Config::default()), Ok(()));
        let parsed = Config::parse(
            "llm_model_dir = \"/m\"\nllm_provider = \"cuda\"\nllm_max_new_tokens = 9\nllm_threads = 3\n",
        )
        .unwrap();
        assert_eq!(
            (
                parsed.llm_model_dir.as_deref(),
                parsed.llm_max_new_tokens,
                parsed.llm_threads
            ),
            (Some(Path::new("/m")), 9, 3)
        );
        assert_eq!(Config::default().llm_threads, 1);
        assert_eq!(with(parsed), Ok(()));
        let url = Some("http://x".to_string());
        let both = Config {
            llm_model_dir: Some("/m".into()),
            llm_base_url: url.clone(),
            ..Config::default()
        };
        assert_eq!(
            with(both),
            Ok(()),
            "the endpoint answers when the local model cannot"
        );
        for (bad, says) in [
            (
                Config {
                    llm_provider: "tpu".into(),
                    ..Config::default()
                },
                "llm_provider",
            ),
            (
                Config {
                    llm_max_new_tokens: 0,
                    ..Config::default()
                },
                "llm_max_new_tokens",
            ),
            (
                Config {
                    llm_timeout_s: 0,
                    ..Config::default()
                },
                "llm_timeout_s",
            ),
            (
                Config {
                    llm_base_url: url.clone(),
                    llm_backend: Some("b".into()),
                    ..Config::default()
                },
                "exclude each other",
            ),
        ] {
            let err = with(bad).unwrap_err();
            assert!(err.contains(says), "{err}");
        }
    }

    #[test]
    fn an_empty_file_is_the_defaults() {
        assert_eq!(Config::parse("").unwrap(), Config::default());
    }

    #[test]
    fn load_reads_the_file_it_is_given_and_names_it_in_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("catcam.toml");
        std::fs::write(&file, "fps = 15\nname = \"Garden\"\n").unwrap();
        let (config, source) = Config::load(Some(&file)).unwrap();
        assert_eq!((config.fps, config.name.as_str()), (15, "Garden"));
        assert_eq!(source.as_deref(), Some(file.as_path()));

        // An unreadable file and a typo are different mistakes; both say which file.
        let missing = dir.path().join("nope.toml");
        let err = format!("{:#}", Config::load(Some(&missing)).unwrap_err());
        assert!(
            err.contains("read config") && err.contains("nope.toml"),
            "{err}"
        );
        std::fs::write(&file, "fsp = 15\n").unwrap();
        let err = format!("{:#}", Config::load(Some(&file)).unwrap_err());
        assert!(
            err.contains("parse config") && err.contains("catcam.toml"),
            "{err}"
        );
    }

    #[test]
    fn an_unnamed_camera_takes_its_host_name() {
        assert_eq!(
            name_from(Some("himbeergsaelzweckle\n".into())),
            "himbeergsaelzweckle"
        );
        assert_eq!(name_from(Some("DESKTOP-CAT".into())), "DESKTOP-CAT");
        for none in [
            None,
            Some(String::new()),
            Some(" \n".into()),
            Some("localhost".into()),
        ] {
            assert_eq!(name_from(none), "ObservANT");
        }
        assert!(!Config::default().name.is_empty());
        let named = Config::parse("name = \"Garden\"\n").unwrap();
        assert_eq!(named.name, "Garden");
    }

    #[test]
    fn a_partial_file_overrides_only_what_it_names() {
        let config = Config::parse("camera = \"v4l2:/dev/video2\"\nrotate = 180\n").unwrap();
        assert_eq!(config.camera, "v4l2:/dev/video2");
        assert_eq!(config.rotate, 180);
        assert_eq!(config.http_port, Config::default().http_port);
    }

    #[test]
    fn inference_threads_reads_from_the_file() {
        assert_eq!(Config::default().inference_threads, 2);
        assert_eq!(
            Config::parse("inference_threads = 0")
                .unwrap()
                .inference_threads,
            0
        );
    }

    #[test]
    fn a_misspelt_key_is_an_error_not_a_default() {
        assert!(Config::parse("camra = \"rpicam\"\n").is_err());
    }

    #[test]
    fn inference_reads_lowercase_modes() {
        assert_eq!(
            Config::parse("inference = \"off\"").unwrap().inference,
            Inference::Off
        );
        assert!(Config::parse("inference = \"sometimes\"").is_err());
    }

    #[test]
    fn a_blank_stun_server_means_none() {
        let mut config = Config::default();
        assert_eq!(config.stun(), None);
        config.stun_server = Some("  ".into());
        assert_eq!(config.stun(), None);
        config.stun_server = Some("stun://stun.example:3478".into());
        assert_eq!(config.stun(), Some("stun://stun.example:3478"));
    }

    #[test]
    fn a_blank_notify_url_sends_nothing() {
        let mut config = Config::default();
        assert_eq!(config.notify(), None);
        config.notify_url = Some(" ".into());
        assert_eq!(config.notify(), None);
        assert!(config.validate().is_ok());
        config.notify_url = Some("http://localhost:8123/api/webhook/cats".into());
        assert_eq!(
            config.notify(),
            Some("http://localhost:8123/api/webhook/cats")
        );
    }

    #[test]
    fn an_empty_or_odd_picture_size_is_refused() {
        for (width, height) in [(0, 480), (640, 0), (640, 481)] {
            let config = Config {
                width,
                height,
                ..Config::default()
            };
            let why = config.validate().unwrap_err().to_string();
            assert!(why.contains(&format!("(got {width}x{height})")), "{why}");
        }
    }

    #[test]
    fn validation_rejects_what_the_pipeline_cannot_take() {
        assert!(Config::default().validate().is_ok());
        let bad = [
            Config {
                rotate: 45,
                ..Config::default()
            },
            Config {
                inference_fps: -1.0,
                ..Config::default()
            },
            Config {
                idle_inference_fps: 0.0,
                ..Config::default()
            },
            Config {
                max_box_area: 0.0,
                ..Config::default()
            },
            Config {
                max_box_area: 1.5,
                ..Config::default()
            },
            Config {
                width: 641,
                ..Config::default()
            },
            // Even, but GStreamer pads its I420 rows: 854 gives 856-byte luma rows.
            Config {
                width: 854,
                ..Config::default()
            },
            Config {
                width: 500,
                ..Config::default()
            },
            Config {
                fps: 0,
                ..Config::default()
            },
            Config {
                ice_port_min: 50000,
                ice_port_max: 40000,
                ..Config::default()
            },
            Config {
                cert: Some("cert.pem".into()),
                ..Config::default()
            },
            Config {
                camera: "webcam".into(),
                ..Config::default()
            },
            Config {
                notify_url: Some("mqtt://broker/cats".into()),
                ..Config::default()
            },
            Config {
                score: 1.5,
                ..Config::default()
            },
            Config {
                signalling_port: 0,
                ..Config::default()
            },
            Config {
                clip_seconds: 61,
                ..Config::default()
            },
        ];
        for config in bad {
            assert!(config.validate().is_err(), "accepted {config:?}");
        }
        let unrestricted = Config {
            ice_port_min: 0,
            ice_port_max: 0,
            ..Config::default()
        };
        assert!(unrestricted.validate().is_ok());
    }

    #[test]
    fn an_odd_or_zero_side_is_refused_whichever_it_is() {
        for (width, height) in [(640, 479), (640, 0), (641, 480), (0, 480)] {
            let config = Config {
                width,
                height,
                ..Config::default()
            };
            let err = config.validate().unwrap_err().to_string();
            assert!(err.contains("must be even and non-zero"), "{err}");
        }
    }

    #[test]
    fn validation_takes_each_limit_itself() {
        let good = [
            Config {
                inference_fps: 0.0,
                ..Config::default()
            },
            Config {
                clip_seconds: 60,
                ..Config::default()
            },
            Config {
                ice_port_min: 50000,
                ice_port_max: 50000,
                ..Config::default()
            },
            Config {
                notify_url: Some("http://homeassistant.local:8123/api/webhook/cat".into()),
                ..Config::default()
            },
            Config {
                notify_url: Some("https://hooks.example.org/cat".into()),
                ..Config::default()
            },
        ];
        for config in good {
            assert!(config.validate().is_ok(), "refused {config:?}");
        }
    }

    #[test]
    fn a_packaged_install_reads_its_config_from_the_system_directory() {
        let path = system_config();
        let name = path.file_name().and_then(|n| n.to_str());
        assert!(
            matches!(name, Some("observant.toml" | "catcam.toml")),
            "{path:?}"
        );
        assert!(
            path.parent()
                .is_some_and(|dir| dir.ends_with("omni-accelerant")),
            "{path:?}"
        );
        #[cfg(not(windows))]
        assert!(path.starts_with("/etc"), "{path:?}");
    }

    #[test]
    fn a_peer_is_an_origin_and_nothing_more() {
        let peers = |list: &[&str]| Config {
            peers: list.iter().map(|p| (*p).to_owned()).collect(),
            ..Config::default()
        };
        assert!(peers(&["http://192.168.1.51:8080", "https://cat.local/"])
            .validate()
            .is_ok());
        for bad in [
            "192.168.1.51:8080",
            "ftp://cat.local",
            "http://",
            "http://cat.local/stream",
        ] {
            assert!(peers(&[bad]).validate().is_err(), "accepted {bad}");
        }
        let reads = |list: &[&str]| Config {
            read_origins: list.iter().map(|p| (*p).to_owned()).collect(),
            ..Config::default()
        };
        assert!(
            reads(&["https://kataglyphisinferenceengine.jonasheinle.de"])
                .validate()
                .is_ok()
        );
        let refused = reads(&["https://site.example/app/"])
            .validate()
            .unwrap_err();
        assert!(refused.to_string().contains("a read origin"), "{refused}");
        // Unset, none are listed and eight tabs may watch.
        let text = toml::to_string(&Config::default()).unwrap();
        let back = Config::parse(&text).unwrap();
        assert!(back.peers.is_empty());
        assert!(back.read_origins.is_empty());
        assert_eq!(back.max_viewers, 8);
    }

    #[test]
    fn the_effective_config_round_trips_through_toml() {
        let config = Config {
            camera: "rpicam".into(),
            model: Some("/opt/models/detector.onnx".into()),
            ..Config::default()
        };
        let text = toml::to_string(&config).unwrap();
        assert_eq!(Config::parse(&text).unwrap(), config);
    }

    #[test]
    fn an_install_from_before_observant_keeps_its_catcam_toml_until_observant_toml_exists() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(config_in(dir.path()), dir.path().join("observant.toml"));
        std::fs::write(dir.path().join("catcam.toml"), "").unwrap();
        assert_eq!(config_in(dir.path()), dir.path().join("catcam.toml"));
        std::fs::write(dir.path().join("observant.toml"), "").unwrap();
        assert_eq!(config_in(dir.path()), dir.path().join("observant.toml"));
    }

    /// A config file is the owner's, but a typo in it must end in an error, never a panic or a value out of range.
    mod properties {
        use super::*;
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn any_text_parses_or_fails_without_panic(text in "\\PC{0,200}") {
                if let Ok(config) = Config::parse(&text) {
                    let _ = config.validate();
                }
            }

            #[test]
            fn a_config_that_validates_keeps_its_numbers_in_range(
                rotate in 0u32..400, width in 0u32..5000, height in 0u32..5000, fps in 0u32..120,
                score in -1.0f64..2.0, clip_seconds in 0u32..200, ice in (0u16..70, 0u16..70),
            ) {
                let text = format!(
                    "rotate = {rotate}\nwidth = {width}\nheight = {height}\nfps = {fps}\nscore = {score}\n\
                     clip_seconds = {clip_seconds}\nice_port_min = {}\nice_port_max = {}\n",
                    ice.0, ice.1
                );
                let config = Config::parse(&text).unwrap();
                if config.validate().is_ok() {
                    prop_assert!([0, 90, 180, 270].contains(&config.rotate));
                    prop_assert!(width > 0 && width % 8 == 0 && height > 0 && height % 2 == 0);
                    prop_assert!(fps > 0 && (0.0..=1.0).contains(&score) && clip_seconds <= 60);
                    prop_assert!(ice == (0, 0) || (ice.0 > 0 && ice.0 <= ice.1));
                }
            }
        }
    }
}
