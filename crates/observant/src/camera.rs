//! Which camera to capture: a Raspberry Pi CSI camera when one is attached, else a USB webcam.
//! The probes are impure; [`choose`] is a pure function over their result, so the order is testable.

use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::bail;
use gstreamer as gst;
use gstreamer::prelude::*;
use kataglyphis_media::libcamera::LIBCAMERA_SOURCE;

/// What the config's `camera` key asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    Auto,
    Rpicam,
    Libcamera,
    V4l2(Option<String>),
    MediaFoundation,
    KernelStreaming,
    Test,
    Image(String),
}

impl Choice {
    pub fn parse(spec: &str) -> anyhow::Result<Self> {
        let spec = spec.trim();
        // The first colon only: `image:C:\cats\tabby.jpg` keeps its drive letter.
        let (kind, arg) = match spec.split_once(':') {
            Some((kind, arg)) => (kind, Some(arg.trim())),
            None => (spec, None),
        };
        let arg = arg.filter(|a| !a.is_empty());
        Ok(match (kind.to_ascii_lowercase().as_str(), arg) {
            ("auto", None) => Self::Auto,
            ("rpicam", None) => Self::Rpicam,
            ("libcamera", None) => Self::Libcamera,
            ("v4l2", device) => Self::V4l2(device.map(str::to_owned)),
            ("mf", None) => Self::MediaFoundation,
            ("ks", None) => Self::KernelStreaming,
            ("test", None) => Self::Test,
            ("image", Some(path)) => Self::Image(path.to_owned()),
            _ => bail!(
                "unknown camera {spec:?}: use auto, rpicam, libcamera, v4l2[:DEVICE], mf, ks, test or image:FILE"
            ),
        })
    }
}

/// One device the GStreamer device monitor reported, as plain data.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeviceInfo {
    /// The element the device creates: `v4l2src`, `libcamerasrc`, `mfvideosrc`, `ksvideosrc`, ...
    pub factory: String,
    pub name: String,
    pub path: Option<String>,
    pub driver: Option<String>,
    pub bus: Option<String>,
    /// libcamera's camera id, which names the sensor's device-tree node for a CSI camera.
    pub camera_id: Option<String>,
    /// Caps structure names, e.g. `video/x-raw`, `image/jpeg`, `video/x-bayer`.
    pub media_types: Vec<String>,
}

impl DeviceInfo {
    fn has(&self, media_type: &str) -> bool {
        self.media_types.iter().any(|t| t == media_type)
    }

    /// Unknown caps count as usable; raw Bayer only (a Pi's `rp1-cfe`/`unicam` nodes) does not.
    fn decodable(&self) -> bool {
        self.media_types.is_empty() || self.has("video/x-raw") || self.has("image/jpeg")
    }

    /// A UVC webcam; the Pi's ISP, codec and CSI receiver nodes have other drivers.
    pub fn is_usb_webcam(&self) -> bool {
        let uvc = self.driver.as_deref() == Some("uvcvideo")
            || self
                .bus
                .as_deref()
                .is_some_and(|bus| bus.starts_with("usb-"));
        self.factory == "v4l2src" && uvc && self.decodable()
    }

    /// A camera libcamera drives that is not a USB one (libcamera's UVC handler lists those too).
    pub fn is_csi_camera(&self) -> bool {
        let id = self.camera_id.as_deref().unwrap_or(&self.name);
        self.factory == LIBCAMERA_SOURCE && !id.to_ascii_lowercase().contains("usb")
    }

    /// MJPEG when the device offers JPEG but no raw format at all.
    fn wants_mjpeg(&self) -> bool {
        !self.has("video/x-raw") && self.has("image/jpeg")
    }
}

/// Everything the probes found.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Probe {
    /// Sensors `rpicam-hello --list-cameras` printed; it never lists USB cameras.
    pub rpicam_cameras: Vec<String>,
    pub rpicam_vid: bool,
    pub devices: Vec<DeviceInfo>,
}

/// How to capture, chosen from a [`Probe`].
#[derive(Debug, Clone, PartialEq)]
pub enum Plan {
    /// `rpicam-vid` piping raw I420: the host's own camera stack, whatever its libcamera version.
    Rpicam,
    /// A device-monitor device, by index into [`Probe::devices`].
    Device {
        index: usize,
        mjpeg: bool,
    },
    /// Plain `libcamerasrc`, for an explicit `libcamera` the monitor did not list.
    Libcamera,
    V4l2Path(String),
    /// A test pattern; `Some(reason)` when it stands in for a missing camera.
    Test(Option<String>),
    Image(String),
}

impl Plan {
    /// Stand-ins are re-probed periodically, so a camera plugged in later is picked up.
    pub fn is_stand_in(&self) -> bool {
        matches!(self, Self::Test(Some(_)))
    }

    pub fn describe(&self, probe: &Probe) -> String {
        match self {
            Self::Rpicam => format!(
                "Raspberry Pi camera via rpicam-vid ({})",
                probe
                    .rpicam_cameras
                    .first()
                    .map(String::as_str)
                    .unwrap_or("?")
            ),
            Self::Device { index, mjpeg } => {
                let device = &probe.devices[*index];
                let format = if *mjpeg { ", MJPEG" } else { "" };
                match &device.path {
                    Some(path) => format!("{} {path} ({}{format})", device.factory, device.name),
                    None => format!("{} ({}{format})", device.factory, device.name),
                }
            }
            Self::Libcamera => LIBCAMERA_SOURCE.into(),
            Self::V4l2Path(path) => format!("v4l2src {path}"),
            Self::Test(None) => "test pattern".into(),
            Self::Test(Some(reason)) => format!("test pattern ({reason})"),
            Self::Image(path) => format!("still image {path}"),
        }
    }
}

/// The capture plan for `choice`; a missing camera becomes a test pattern rather than an exit.
pub fn choose(choice: &Choice, probe: &Probe) -> Plan {
    let devices = &probe.devices;
    let device = |i: usize| Plan::Device {
        index: i,
        mjpeg: devices[i].wants_mjpeg(),
    };
    let rpicam = || (probe.rpicam_vid && !probe.rpicam_cameras.is_empty()).then_some(Plan::Rpicam);
    let csi = || {
        devices
            .iter()
            .position(DeviceInfo::is_csi_camera)
            .map(device)
    };
    let usb = || {
        devices
            .iter()
            .position(DeviceInfo::is_usb_webcam)
            .map(device)
    };
    let by_factory = |factory: &str| {
        devices
            .iter()
            .position(|d| d.factory == factory)
            .map(device)
    };
    let stand_in = |reason: &str| Plan::Test(Some(reason.to_owned()));

    match choice {
        Choice::Auto => rpicam()
            .or_else(csi)
            .or_else(usb)
            .or_else(|| by_factory("mfvideosrc"))
            .or_else(|| by_factory("ksvideosrc"))
            .unwrap_or_else(|| stand_in("no camera found")),
        Choice::Rpicam => rpicam().unwrap_or_else(|| stand_in("rpicam-hello lists no camera")),
        Choice::Libcamera => csi().unwrap_or(Plan::Libcamera),
        Choice::V4l2(Some(path)) => devices
            .iter()
            .position(|d| d.factory == "v4l2src" && d.path.as_deref() == Some(path.as_str()))
            .map(device)
            .unwrap_or_else(|| Plan::V4l2Path(path.clone())),
        Choice::V4l2(None) => usb().unwrap_or_else(|| stand_in("no USB webcam found")),
        Choice::MediaFoundation => {
            by_factory("mfvideosrc").unwrap_or_else(|| stand_in("no Media Foundation camera"))
        }
        Choice::KernelStreaming => {
            by_factory("ksvideosrc").unwrap_or_else(|| stand_in("no kernel-streaming camera"))
        }
        Choice::Test => Plan::Test(None),
        Choice::Image(path) => Plan::Image(path.clone()),
    }
}

/// Sensor names from `rpicam-hello --list-cameras`, e.g. `imx219 [3280x2464 10-bit RGGB] (...)`.
pub fn parse_rpicam_list(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| {
            let (index, rest) = line.trim().split_once(':')?;
            index.trim().parse::<u32>().ok()?;
            Some(rest.trim().to_owned())
        })
        .filter(|camera| !camera.is_empty())
        .collect()
}

/// A probe plus the monitor's devices, which [`Plan::Device`] indexes.
pub struct Found {
    pub probe: Probe,
    pub devices: Vec<gst::Device>,
}

/// Runs the probes `choice` can use; each one that cannot run (no rpicam-apps, no device provider) finds nothing.
pub fn probe(choice: &Choice) -> Found {
    let mut probe = Probe::default();
    if matches!(choice, Choice::Test | Choice::Image(_)) {
        return Found {
            probe,
            devices: Vec::new(),
        };
    }
    if matches!(choice, Choice::Auto | Choice::Rpicam) {
        (probe.rpicam_vid, probe.rpicam_cameras) = probe_rpicam(
            |program| find_on_path(program).is_some(),
            || {
                run_with_timeout("rpicam-hello", &["--list-cameras"], Duration::from_secs(15))
                    .map(|out| parse_rpicam_list(&out))
                    .unwrap_or_default()
            },
        );
    }
    if !asks_providers(choice, &probe) {
        return Found {
            probe,
            devices: Vec::new(),
        };
    }
    let devices = ask_providers(choice, &mut probe, provider_devices);
    Found { probe, devices }
}

/// Whether `rpicam-vid` exists, and the sensors `rpicam-hello` lists, which is asked only when both exist.
fn probe_rpicam(
    on_path: impl Fn(&str) -> bool,
    list: impl FnOnce() -> Vec<String>,
) -> (bool, Vec<String>) {
    let vid = on_path("rpicam-vid");
    let cameras = if vid && on_path("rpicam-hello") {
        list()
    } else {
        Vec::new()
    };
    (vid, cameras)
}

/// Whether the camera providers are worth asking: not once rpicam-apps found a sensor, nor for `rpicam` alone.
fn asks_providers(choice: &Choice, probe: &Probe) -> bool {
    let rpicam_wins = probe.rpicam_vid && !probe.rpicam_cameras.is_empty();
    !rpicam_wins && *choice != Choice::Rpicam
}

/// The device providers whose cameras can satisfy `choice`, in the order [`choose`] prefers them. A device monitor
/// would start every provider instead, NDI and PipeWire included, each probe.
fn camera_providers(choice: &Choice) -> &'static [&'static str] {
    match choice {
        Choice::Auto => &[
            "libcameraprovider",
            "v4l2deviceprovider",
            "mfdeviceprovider",
            "ksdeviceprovider",
        ],
        Choice::Libcamera => &["libcameraprovider"],
        Choice::V4l2(_) => &["v4l2deviceprovider"],
        Choice::MediaFoundation => &["mfdeviceprovider"],
        Choice::KernelStreaming => &["ksdeviceprovider"],
        Choice::Rpicam | Choice::Test | Choice::Image(_) => &[],
    }
}

/// Asks `choice`'s providers in turn until one lists a camera [`choose`] takes; the later ones are not even loaded.
fn ask_providers<D>(
    choice: &Choice,
    probe: &mut Probe,
    mut ask: impl FnMut(&str) -> Vec<(DeviceInfo, D)>,
) -> Vec<D> {
    let mut devices = Vec::new();
    for name in camera_providers(choice) {
        let (infos, listed): (Vec<_>, Vec<_>) = ask(name).into_iter().unzip();
        probe.devices.extend(infos);
        devices.extend(listed);
        if matches!(choose(choice, probe), Plan::Device { .. }) {
            break;
        }
    }
    devices
}

/// The cameras the GStreamer provider `name` lists now; none when this GStreamer lacks it.
fn provider_devices(name: &str) -> Vec<(DeviceInfo, gst::Device)> {
    let Some(provider) = gst::DeviceProviderFactory::find(name).and_then(|f| f.get()) else {
        return Vec::new();
    };
    provider
        .devices()
        .into_iter()
        .filter(|device| device.has_classes("Video/Source"))
        .map(|device| (describe_device(&device), device))
        .collect()
}

fn describe_device(device: &gst::Device) -> DeviceInfo {
    let element = device.create_element(None).ok();
    let factory = element
        .as_ref()
        .and_then(gstreamer::prelude::ElementExt::factory)
        .map(|f| f.name().to_string())
        .unwrap_or_default();
    let props = device.properties();
    // The provider's keys moved from `v4l2.device.*` to `api.v4l2.*` in newer GStreamer.
    let get = |keys: &[&str]| {
        keys.iter().find_map(|key| {
            props
                .as_ref()
                .and_then(|s| s.get::<String>(*key).ok())
                .filter(|v| !v.is_empty())
        })
    };
    let camera_id = element
        .as_ref()
        .filter(|_| factory == LIBCAMERA_SOURCE)
        .and_then(|e| e.find_property("camera-name").map(|_| e))
        .and_then(|e| e.property::<Option<String>>("camera-name"));
    let mut media_types: Vec<String> = device
        .caps()
        .map(|caps| caps.iter().map(|s| s.name().to_string()).collect())
        .unwrap_or_default();
    media_types.sort();
    media_types.dedup();
    DeviceInfo {
        factory,
        name: device.display_name().to_string(),
        path: get(&["device.path", "api.v4l2.path"]),
        driver: get(&["v4l2.device.driver", "api.v4l2.cap.driver"]),
        bus: get(&["v4l2.device.bus_info", "api.v4l2.cap.bus_info"]),
        camera_id,
        media_types,
    }
}

/// `name` on `PATH`, the way a shell would find it.
pub fn find_on_path(name: &str) -> Option<PathBuf> {
    let candidates: Vec<String> = if cfg!(windows) {
        vec![format!("{name}.exe"), name.to_owned()]
    } else {
        vec![name.to_owned()]
    };
    std::env::split_paths(&std::env::var_os("PATH")?)
        .flat_map(|dir| candidates.iter().map(move |c| dir.join(c)))
        .find(|path| path.is_file())
}

/// stdout of `program args`, or `None` when it fails or outlives `timeout`.
fn run_with_timeout(program: &str, args: &[&str], timeout: Duration) -> Option<String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut output = Vec::new();
        let _ = tx.send(stdout.read_to_end(&mut output).map(|_| output));
    });
    let deadline = Instant::now() + timeout;
    let output = rx.recv_timeout(timeout).ok().and_then(Result::ok);
    // The child stays here, not on the reader thread: a probe that hangs is killed and reaped, or every retry leaves one more.
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if output.is_some() && Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(5));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    match (output, status) {
        (Some(output), Some(status)) if status.success() => {
            Some(String::from_utf8_lossy(&output).into_owned())
        }
        (_, Some(status)) => {
            log::warn!("{program} failed: {status}");
            None
        }
        _ => {
            log::warn!("{program} did not answer within {timeout:?}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uvc(path: &str) -> DeviceInfo {
        DeviceInfo {
            factory: "v4l2src".into(),
            name: "HD Pro Webcam C920".into(),
            path: Some(path.into()),
            driver: Some("uvcvideo".into()),
            bus: Some("usb-xhci-hcd.1-1".into()),
            media_types: vec!["video/x-raw".into(), "image/jpeg".into()],
            ..DeviceInfo::default()
        }
    }

    fn pi_node(driver: &str) -> DeviceInfo {
        DeviceInfo {
            factory: "v4l2src".into(),
            name: driver.into(),
            path: Some("/dev/video0".into()),
            driver: Some(driver.into()),
            bus: Some("platform:1f00110000.csi".into()),
            media_types: vec!["video/x-bayer".into()],
            ..DeviceInfo::default()
        }
    }

    fn csi() -> DeviceInfo {
        DeviceInfo {
            factory: "libcamerasrc".into(),
            name: "imx219".into(),
            camera_id: Some("/base/axi/pcie@120000/rp1/i2c@88000/imx219@10".into()),
            ..DeviceInfo::default()
        }
    }

    const RPICAM_LIST: &str = "Available cameras\n-----------------\n\
        0 : imx219 [3280x2464 10-bit RGGB] (/base/axi/pcie@120000/rp1/i2c@88000/imx219@10)\n    \
        Modes: 'SRGGB10_CSI2P' : 640x480 [206.65 fps - (1000, 752)/1280x960 crop]\n                             \
        1640x1232 [41.85 fps - (0, 0)/3280x2464 crop]\n";

    #[test]
    fn parses_the_choices_the_config_documents() {
        assert_eq!(Choice::parse("auto").unwrap(), Choice::Auto);
        assert_eq!(Choice::parse(" RPICAM ").unwrap(), Choice::Rpicam);
        assert_eq!(Choice::parse("v4l2").unwrap(), Choice::V4l2(None));
        assert_eq!(
            Choice::parse("v4l2:/dev/video2").unwrap(),
            Choice::V4l2(Some("/dev/video2".into()))
        );
        assert_eq!(
            Choice::parse(r"image:C:\cats\tabby.jpg").unwrap(),
            Choice::Image(r"C:\cats\tabby.jpg".into())
        );
        for bad in ["", "webcam", "image:", "auto:1", "test:x"] {
            assert!(Choice::parse(bad).is_err(), "accepted {bad:?}");
        }
    }

    #[test]
    fn rpicam_list_yields_sensors_and_ignores_mode_lines() {
        assert_eq!(
            parse_rpicam_list(RPICAM_LIST),
            ["imx219 [3280x2464 10-bit RGGB] (/base/axi/pcie@120000/rp1/i2c@88000/imx219@10)"]
        );
        assert!(parse_rpicam_list("No cameras available!\n").is_empty());
    }

    #[test]
    fn auto_prefers_the_pi_camera_over_a_usb_webcam() {
        let probe = Probe {
            rpicam_cameras: parse_rpicam_list(RPICAM_LIST),
            rpicam_vid: true,
            devices: vec![uvc("/dev/video8"), csi()],
        };
        assert_eq!(choose(&Choice::Auto, &probe), Plan::Rpicam);
    }

    #[test]
    fn auto_uses_libcamera_where_rpicam_apps_are_missing() {
        let probe = Probe {
            devices: vec![uvc("/dev/video8"), csi()],
            ..Probe::default()
        };
        assert_eq!(
            choose(&Choice::Auto, &probe),
            Plan::Device {
                index: 1,
                mjpeg: false
            }
        );
    }

    #[test]
    fn auto_falls_back_to_the_usb_webcam_and_skips_the_pi_isp_nodes() {
        let probe = Probe {
            devices: vec![pi_node("rp1-cfe"), pi_node("pispbe"), uvc("/dev/video8")],
            ..Probe::default()
        };
        assert_eq!(
            choose(&Choice::Auto, &probe),
            Plan::Device {
                index: 2,
                mjpeg: false
            }
        );
    }

    #[test]
    fn a_libcamera_usb_camera_is_not_mistaken_for_a_csi_one() {
        let usb_via_libcamera = DeviceInfo {
            camera_id: Some("/base/scb/pcie@7d500000/pci@0,0/usb@0,0-1:1.0-046d:0825".into()),
            ..csi()
        };
        let probe = Probe {
            devices: vec![usb_via_libcamera, uvc("/dev/video8")],
            ..Probe::default()
        };
        assert_eq!(
            choose(&Choice::Auto, &probe),
            Plan::Device {
                index: 1,
                mjpeg: false
            }
        );
    }

    #[test]
    fn a_jpeg_only_webcam_is_decoded_as_mjpeg() {
        let jpeg_only = DeviceInfo {
            media_types: vec!["image/jpeg".into()],
            ..uvc("/dev/video0")
        };
        let probe = Probe {
            devices: vec![jpeg_only],
            ..Probe::default()
        };
        assert_eq!(
            choose(&Choice::Auto, &probe),
            Plan::Device {
                index: 0,
                mjpeg: true
            }
        );
    }

    #[test]
    fn nothing_attached_streams_a_stand_in_that_is_re_probed() {
        let plan = choose(
            &Choice::Auto,
            &Probe {
                devices: vec![pi_node("rp1-cfe")],
                ..Probe::default()
            },
        );
        assert!(plan.is_stand_in(), "{plan:?}");
        assert!(!choose(&Choice::Test, &Probe::default()).is_stand_in());
    }

    #[test]
    fn explicit_choices_win_over_the_auto_order() {
        let probe = Probe {
            rpicam_cameras: parse_rpicam_list(RPICAM_LIST),
            rpicam_vid: true,
            devices: vec![csi(), uvc("/dev/video8")],
        };
        assert_eq!(
            choose(&Choice::V4l2(None), &probe),
            Plan::Device {
                index: 1,
                mjpeg: false
            }
        );
        assert_eq!(
            choose(&Choice::V4l2(Some("/dev/video5".into())), &probe),
            Plan::V4l2Path("/dev/video5".into())
        );
        assert_eq!(
            choose(&Choice::Libcamera, &Probe::default()),
            Plan::Libcamera
        );
        assert!(choose(&Choice::Rpicam, &Probe::default()).is_stand_in());
    }

    #[test]
    fn each_plan_describes_itself_as_healthz_shows_it() {
        let probe = Probe {
            rpicam_cameras: vec!["imx708 [4608x2592 10-bit RGGB]".into()],
            rpicam_vid: true,
            devices: vec![uvc("/dev/video2"), csi()],
        };
        let cases = [
            (
                Plan::Rpicam,
                "Raspberry Pi camera via rpicam-vid (imx708 [4608x2592 10-bit RGGB])",
            ),
            (
                Plan::Device {
                    index: 0,
                    mjpeg: true,
                },
                "v4l2src /dev/video2 (HD Pro Webcam C920, MJPEG)",
            ),
            (
                Plan::Device {
                    index: 1,
                    mjpeg: false,
                },
                "libcamerasrc (imx219)",
            ),
            (Plan::Libcamera, "libcamerasrc"),
            (Plan::V4l2Path("/dev/video9".into()), "v4l2src /dev/video9"),
            (Plan::Test(None), "test pattern"),
            (
                Plan::Test(Some("no camera found".into())),
                "test pattern (no camera found)",
            ),
            (Plan::Image("cat.jpg".into()), "still image cat.jpg"),
        ];
        for (plan, text) in cases {
            assert_eq!(plan.describe(&probe), text);
        }
        assert!(Plan::Rpicam.describe(&Probe::default()).ends_with("(?)"));
    }

    #[test]
    fn a_test_pattern_or_an_image_probes_nothing() {
        for choice in [Choice::Test, Choice::Image("cat.jpg".into())] {
            let found = probe(&choice);
            assert_eq!(found.probe, Probe::default());
            assert!(found.devices.is_empty());
        }
    }

    #[test]
    fn find_on_path_finds_a_shell_and_not_a_made_up_name() {
        let shell = if cfg!(windows) { "cmd" } else { "sh" };
        assert!(find_on_path(shell).is_some_and(|p| p.is_file()));
        assert_eq!(find_on_path("no-such-program-kataglyphis-cat"), None);
    }

    #[cfg(unix)]
    #[test]
    fn run_with_timeout_returns_stdout_and_none_for_a_failure_a_hang_or_a_missing_program() {
        let secs = Duration::from_secs;
        let out = run_with_timeout("sh", &["-c", "echo imx708"], secs(10));
        assert_eq!(out.as_deref(), Some("imx708\n"));
        // What it printed before failing is no answer: rpicam-hello without a camera exits non-zero.
        assert_eq!(
            run_with_timeout("sh", &["-c", "echo half; exit 3"], secs(10)),
            None
        );
        // Done with stdout, not yet ended: its answer counts once it exits, and not when it outlives the timeout.
        assert_eq!(
            run_with_timeout("sh", &["-c", "echo late; exec >&-; sleep 0.3"], secs(10)).as_deref(),
            Some("late\n")
        );
        let started = Instant::now();
        assert_eq!(
            run_with_timeout(
                "sh",
                &["-c", "echo stuck; exec >&-; sleep 30"],
                Duration::from_millis(500)
            ),
            None
        );
        assert!(started.elapsed() < secs(10), "waited for the stuck probe");
        // Through sh: under the riscv64 lane's QEMU a bare `sleep` exits at once instead of hanging.
        let hang = run_with_timeout("sh", &["-c", "sleep 5"], Duration::from_millis(200));
        assert_eq!(hang, None);
        // The hung probe is gone when the call returns: `exec` keeps the pid the file names.
        let pid_file = std::env::temp_dir().join(format!("observant-probe-{}", std::process::id()));
        let script = format!("echo $$ > {}; exec sleep 30", pid_file.display());
        let started = Instant::now();
        assert_eq!(
            run_with_timeout("sh", &["-c", &script], Duration::from_millis(500)),
            None
        );
        assert!(started.elapsed() < secs(10), "waited for the hung probe");
        let pid = std::fs::read_to_string(&pid_file).expect("the probe's pid");
        std::fs::remove_file(&pid_file).expect("remove the pid file");
        let alive = std::path::Path::new("/proc").join(pid.trim()).exists();
        assert!(!alive, "probe {} outlived its timeout", pid.trim());
        assert_eq!(
            run_with_timeout("no-such-program-kataglyphis-cat", &[], secs(1)),
            None
        );
    }

    /// Its output is complete before the program is gone: the exit code decides, and only until the deadline.
    #[cfg(unix)]
    #[test]
    fn a_program_that_closed_its_output_has_until_the_deadline_to_exit() {
        let late = "echo imx708; exec >&-; sleep 0.3";
        let out = run_with_timeout("sh", &["-c", late], Duration::from_secs(20));
        assert_eq!(out.as_deref(), Some("imx708\n"));
        let started = Instant::now();
        let never = "echo imx708; exec sleep 30 >&-";
        let out = run_with_timeout("sh", &["-c", never], Duration::from_millis(500));
        assert_eq!(out, None);
        assert!(started.elapsed() < Duration::from_secs(15));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_v4l2_webcam_is_described_by_its_providers_properties() {
        if !crate::gst_has(&["v4l2src"]) {
            return;
        }
        let info = describe_device(&webcam::listed("image/jpeg; video/x-raw; image/jpeg"));
        let expected = DeviceInfo {
            factory: "v4l2src".into(),
            name: "C920".into(),
            path: Some("/dev/video0".into()),
            driver: Some("uvcvideo".into()),
            bus: Some("usb-0000:01:00.0-1.2".into()),
            camera_id: None,
            media_types: vec!["image/jpeg".into(), "video/x-raw".into()],
        };
        assert_eq!(info, expected);
    }

    #[test]
    fn a_webcam_counts_by_its_driver_or_its_usb_bus_and_needs_a_format_it_can_decode() {
        let by_driver = DeviceInfo {
            bus: None,
            ..uvc("/dev/video0")
        };
        let by_bus = DeviceInfo {
            driver: None,
            ..uvc("/dev/video0")
        };
        assert!(by_driver.is_usb_webcam() && by_bus.is_usb_webcam());
        let with = |types: &[&str]| DeviceInfo {
            media_types: types.iter().map(|t| (*t).to_owned()).collect(),
            ..uvc("/dev/video0")
        };
        // Caps the provider did not report count as usable; Bayer or H.264 alone is not decoded here.
        assert!(with(&[]).is_usb_webcam());
        assert!(with(&["video/x-raw"]).is_usb_webcam());
        assert!(!with(&["video/x-bayer"]).is_usb_webcam());
        assert!(!with(&["video/x-h264"]).is_usb_webcam());
    }

    #[test]
    fn rpicam_vid_without_a_listed_sensor_leaves_the_choice_to_libcamera() {
        let probe = Probe {
            rpicam_vid: true,
            devices: vec![uvc("/dev/video8"), csi()],
            ..Probe::default()
        };
        assert_eq!(
            choose(&Choice::Auto, &probe),
            Plan::Device {
                index: 1,
                mjpeg: false
            }
        );
        assert!(choose(&Choice::Rpicam, &probe).is_stand_in());
        // A sensor listed by an rpicam-hello without rpicam-vid streams nothing either.
        let listed_only = Probe {
            rpicam_cameras: parse_rpicam_list(RPICAM_LIST),
            ..Probe::default()
        };
        assert!(choose(&Choice::Rpicam, &listed_only).is_stand_in());
    }

    #[test]
    fn a_v4l2_path_the_providers_list_is_that_device() {
        let probe = Probe {
            devices: vec![csi(), uvc("/dev/video8")],
            ..Probe::default()
        };
        assert_eq!(
            choose(&Choice::V4l2(Some("/dev/video8".into())), &probe),
            Plan::Device {
                index: 1,
                mjpeg: false
            }
        );
    }

    #[test]
    fn rpicam_hello_is_asked_only_where_rpicam_vid_exists_too() {
        let unasked = || -> Vec<String> { panic!("rpicam-hello asked") };
        assert_eq!(probe_rpicam(|_| false, unasked), (false, vec![]));
        assert_eq!(
            probe_rpicam(|p| p == "rpicam-hello", unasked),
            (false, vec![])
        );
        assert_eq!(probe_rpicam(|p| p == "rpicam-vid", unasked), (true, vec![]));
        assert_eq!(
            probe_rpicam(|_| true, || vec!["imx708".into()]),
            (true, vec!["imx708".to_owned()])
        );
    }

    #[test]
    fn the_providers_are_asked_unless_rpicam_found_a_sensor_or_was_asked_for() {
        let sensor = Probe {
            rpicam_vid: true,
            rpicam_cameras: vec!["imx708".into()],
            ..Probe::default()
        };
        let no_sensor = Probe {
            rpicam_vid: true,
            ..Probe::default()
        };
        let listed_only = Probe {
            rpicam_cameras: vec!["imx708".into()],
            ..Probe::default()
        };
        assert!(!asks_providers(&Choice::Auto, &sensor));
        assert!(asks_providers(&Choice::Auto, &no_sensor));
        assert!(asks_providers(&Choice::Auto, &listed_only));
        assert!(asks_providers(&Choice::V4l2(None), &Probe::default()));
        assert!(!asks_providers(&Choice::Rpicam, &Probe::default()));
    }

    fn listed_by(factory: &str) -> DeviceInfo {
        DeviceInfo {
            factory: factory.into(),
            name: "Webcam".into(),
            media_types: vec!["video/x-raw".into()],
            ..DeviceInfo::default()
        }
    }

    /// The providers asked while `attached` is all there is, what they listed, and the plan [`choose`] makes of it.
    fn asked_and_planned(
        choice: &Choice,
        attached: &[(&str, DeviceInfo)],
    ) -> (Vec<String>, Probe, Plan) {
        let mut asked = Vec::new();
        let mut probe = Probe::default();
        let devices = ask_providers(choice, &mut probe, |name| {
            asked.push(name.to_owned());
            attached
                .iter()
                .filter(|(provider, _)| *provider == name)
                .map(|(_, info)| (info.clone(), info.name.clone()))
                .collect()
        });
        assert_eq!(devices.len(), probe.devices.len());
        let plan = choose(choice, &probe);
        (asked, probe, plan)
    }

    #[test]
    fn auto_never_asks_kernel_streaming_once_media_foundation_lists_the_webcam() {
        let both = [
            ("mfdeviceprovider", listed_by("mfvideosrc")),
            ("ksdeviceprovider", listed_by("ksvideosrc")),
        ];
        let (asked, probe, plan) = asked_and_planned(&Choice::Auto, &both);
        assert_eq!(
            asked,
            [
                "libcameraprovider",
                "v4l2deviceprovider",
                "mfdeviceprovider"
            ]
        );
        assert_eq!(plan.describe(&probe), "mfvideosrc (Webcam)");
        // A camera only kernel streaming lists is still found.
        let (asked, probe, plan) = asked_and_planned(&Choice::Auto, &both[1..]);
        assert_eq!(asked.last().map(String::as_str), Some("ksdeviceprovider"));
        assert_eq!(plan.describe(&probe), "ksvideosrc (Webcam)");
    }

    #[test]
    fn a_provider_whose_devices_are_no_camera_does_not_end_the_search() {
        let attached = [
            ("v4l2deviceprovider", pi_node("rp1-cfe")),
            ("v4l2deviceprovider", uvc("/dev/video8")),
        ];
        let (asked, probe, plan) = asked_and_planned(&Choice::Auto, &attached);
        assert_eq!(asked, ["libcameraprovider", "v4l2deviceprovider"]);
        assert_eq!(
            plan.describe(&probe),
            "v4l2src /dev/video8 (HD Pro Webcam C920)"
        );
        let (asked, _, plan) = asked_and_planned(&Choice::Auto, &attached[..1]);
        assert_eq!(asked.len(), 4);
        assert!(plan.is_stand_in(), "{plan:?}");
    }

    #[test]
    fn a_named_kind_of_camera_asks_its_own_provider_alone() {
        for (spec, provider) in [
            ("libcamera", "libcameraprovider"),
            ("v4l2", "v4l2deviceprovider"),
            ("v4l2:/dev/video2", "v4l2deviceprovider"),
            ("mf", "mfdeviceprovider"),
            ("ks", "ksdeviceprovider"),
        ] {
            let choice = Choice::parse(spec).unwrap();
            assert_eq!(asked_and_planned(&choice, &[]).0, [provider], "{spec}");
        }
    }

    /// What [`choose`] takes from every provider's list at once, it takes from the shortened one.
    #[test]
    fn asking_in_turn_picks_the_camera_that_asking_everyone_picked() {
        let attached = [
            ("libcameraprovider", csi()),
            ("v4l2deviceprovider", pi_node("rp1-cfe")),
            ("v4l2deviceprovider", uvc("/dev/video8")),
            ("mfdeviceprovider", listed_by("mfvideosrc")),
            ("ksdeviceprovider", listed_by("ksvideosrc")),
        ];
        for spec in ["auto", "libcamera", "v4l2", "v4l2:/dev/video8", "mf", "ks"] {
            let choice = Choice::parse(spec).unwrap();
            for present in 0u32..1 << attached.len() {
                let attached: Vec<_> = attached
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| present & (1 << i) != 0)
                    .map(|(_, device)| device.clone())
                    .collect();
                let everyone = Probe {
                    devices: attached.iter().map(|(_, info)| info.clone()).collect(),
                    ..Probe::default()
                };
                let (_, probe, plan) = asked_and_planned(&choice, &attached);
                assert_eq!(
                    plan.describe(&probe),
                    choose(&choice, &everyone).describe(&everyone),
                    "{spec}: {attached:?}"
                );
            }
        }
    }

    #[test]
    fn a_probe_lists_what_the_device_providers_see_and_a_plan_follows() {
        gst::init().unwrap();
        // Test and image sources need no probe at all.
        assert_eq!(probe(&Choice::Test).probe, Probe::default());
        // Auto asks rpicam-apps and the camera providers; whatever this host has, the lists agree.
        let found = probe(&Choice::Auto);
        assert_eq!(found.probe.devices.len(), found.devices.len());
        assert!(found.probe.devices.iter().all(|d| !d.factory.is_empty()));
        let plan = choose(&Choice::Auto, &found.probe);
        if found.probe.devices.is_empty() && found.probe.rpicam_cameras.is_empty() {
            assert!(plan.is_stand_in(), "{plan:?}");
        }
        assert!(!plan.describe(&found.probe).is_empty());
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn any_camera_spec_parses_or_lists_the_choices(spec in "\\PC{0,40}") {
                if let Err(e) = Choice::parse(&spec) {
                    prop_assert!(e.to_string().contains("use auto, rpicam"), "{e}");
                }
            }

            #[test]
            fn a_camera_kind_ignores_case_and_padding(kind in "(auto|rpicam|libcamera|v4l2|mf|ks|test)", upper: bool, pad in " {0,3}") {
                let spelled = if upper { kind.to_uppercase() } else { kind.clone() };
                prop_assert_eq!(Choice::parse(&format!("{pad}{spelled}{pad}")).unwrap(), Choice::parse(&kind).unwrap());
            }
        }
    }
}

/// Tests: a USB webcam as `v4l2deviceprovider` lists it, on a machine without one.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod webcam {
    use gstreamer::glib;
    use gstreamer::prelude::*;
    use gstreamer::subclass::prelude::*;

    #[derive(Default)]
    pub struct Listed;

    #[glib::object_subclass]
    impl ObjectSubclass for Listed {
        const NAME: &'static str = "ObservantTestWebcam";
        type Type = Webcam;
        type ParentType = gstreamer::Device;
    }

    impl ObjectImpl for Listed {}
    impl GstObjectImpl for Listed {}

    impl DeviceImpl for Listed {
        fn create_element(
            &self,
            _name: Option<&str>,
        ) -> Result<gstreamer::Element, gstreamer::LoggableError> {
            let made = gstreamer::ElementFactory::make("v4l2src").build();
            Ok(made.expect("the test asked for v4l2src first"))
        }
    }

    glib::wrapper! {
        pub struct Webcam(ObjectSubclass<Listed>) @extends gstreamer::Device, gstreamer::Object;
    }

    /// The webcam with `caps`; one key of the older kind is empty, so the newer one has to answer.
    pub fn listed(caps: &str) -> gstreamer::Device {
        let properties = gstreamer::Structure::builder("v4l2deviceprovider")
            .field("device.path", "")
            .field("api.v4l2.path", "/dev/video0")
            .field("v4l2.device.driver", "uvcvideo")
            .field("v4l2.device.bus_info", "usb-0000:01:00.0-1.2")
            .build();
        glib::Object::builder::<Webcam>()
            .property("display-name", "C920")
            .property("device-class", "Video/Source")
            .property("caps", caps.parse::<gstreamer::Caps>().unwrap())
            .property("properties", properties)
            .build()
            .upcast()
    }
}
