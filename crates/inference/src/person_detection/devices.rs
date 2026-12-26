//! The devices a host offers, by the names every entry point takes: `cpu`, `directml`, `directml:1`.

use anyhow::Result;
use kataglyphis_core::config;

/// The device name that lets the host decide; [`engine_device`] says how.
pub const AUTO: &str = "auto";

/// What a device is, for a list a person picks from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Cpu,
    Gpu,
    /// The AI cores of a SpacemiT K3 (`spacemit`).
    Npu,
}

impl DeviceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
            Self::Npu => "npu",
        }
    }
}

/// A device [`probe_devices`] tried; `error` is `None` when it loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceProbe {
    /// A `KATAGLYPHIS_ORT_DEVICE` name: one of [`ort_devices`], or `directml:1`, `cuda:1` and `tensorrt:1` for a further card.
    pub name: String,
    pub kind: DeviceKind,
    /// The graphics card's own name; `None` for a CPU and where the driver names none.
    pub adapter: Option<String>,
    pub error: Option<String>,
}

/// The ORT devices this target registers, `cpu` first; none where no chain ORT exists.
pub fn ort_devices() -> &'static [&'static str] {
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    {
        super::ort_backend::NAMED
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
    {
        &[]
    }
}

/// `name` as the device lists write it, trimmed and in lower case; an error when this target has no such device.
/// It says nothing about the hardware: only a load does.
pub fn known_device(name: &str) -> Result<String> {
    let name = name.trim().to_ascii_lowercase();
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    let known = super::ort_backend::Device::parse(&name).is_ok();
    #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
    let known = name == AUTO;
    if !known {
        let mut takes = format!("{AUTO}, {}", ort_devices().join(", "));
        for cards in ort_devices()
            .iter()
            .filter(|d| ["cuda", "tensorrt", "directml"].contains(d))
        {
            takes += &format!(", {cards}:N for its card N");
        }
        anyhow::bail!("no device {name:?} on this platform; it takes {takes}");
    }
    Ok(name)
}

/// Why this package refuses the `KATAGLYPHIS_ORT_DEVICE` it was started with, if it does; it loads no library.
pub fn check_requested_device() -> Result<()> {
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    super::ort_backend::Device::check_at_start(config::ort_device(), config::package_ort_device())?;
    Ok(())
}

/// Runs one kernel on each device of this host, loading no model; seconds with a GPU stack, so never on a start path.
pub fn probe_devices() -> Vec<DeviceProbe> {
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    {
        super::ort_backend::probe()
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
    {
        Vec::new()
    }
}

/// [`probe_devices`], once per process: the app's device picker and ObservANT's `/devices` share the answer.
pub fn probed_devices() -> &'static [DeviceProbe] {
    static PROBED: std::sync::OnceLock<Vec<DeviceProbe>> = std::sync::OnceLock::new();
    PROBED.get_or_init(probe_devices)
}

/// What a setting's `device` loads: a name for `PersonDetector::on_device`, or `None` for [`super::PersonDetector::new`],
/// which takes the environment's device, else the package's, else the CPU. The app and ObservANT share this rule.
pub fn engine_device(device: &str) -> Option<String> {
    let chosen =
        config::ort_device_is_chosen() || config::onnx_backend().as_deref() == Some("tract");
    device_or_default(device, chosen, cfg!(windows))
}

/// `auto` is the faster of DirectML and the CPU on Windows, and the CPU elsewhere, unless the environment or the package chose.
fn device_or_default(device: &str, chosen: bool, windows: bool) -> Option<String> {
    let device = device.trim().to_ascii_lowercase();
    match device.as_str() {
        "" | AUTO if chosen || !windows => None,
        "" | AUTO => Some(AUTO.into()),
        _ => Some(device),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_keeps_the_package_s_device_and_is_directml_then_the_cpu_on_windows() {
        for windows in [false, true] {
            assert_eq!(
                device_or_default("auto", true, windows),
                None,
                "the package's"
            );
            assert_eq!(
                device_or_default(" CUDA:1 ", true, windows).as_deref(),
                Some("cuda:1")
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

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn a_known_device_is_written_as_the_lists_write_it_and_an_unknown_one_names_the_choice() {
        assert_eq!(known_device(" Auto ").unwrap(), "auto");
        assert_eq!(known_device("CUDA:1").unwrap(), "cuda:1");
        #[cfg(not(target_arch = "riscv64"))]
        {
            assert_eq!(known_device("TensorRT:1").unwrap(), "tensorrt:1");
            let help = known_device("gpu").unwrap_err().to_string();
            assert!(help.contains("tensorrt:N for its card N"), "{help}");
        }
        for name in ort_devices() {
            assert_eq!(known_device(name).unwrap(), *name);
        }
        for bad in ["", "gpu", "hailo", "cpu:1", "cuda:", "cuda:-1"] {
            let error = known_device(bad).unwrap_err().to_string();
            assert!(error.contains("it takes auto, cpu, cuda"), "{error}");
        }
    }

    #[test]
    fn the_kinds_are_the_words_the_lists_send() {
        let words = [DeviceKind::Cpu, DeviceKind::Gpu, DeviceKind::Npu].map(DeviceKind::as_str);
        assert_eq!(words, ["cpu", "gpu", "npu"]);
    }
}
