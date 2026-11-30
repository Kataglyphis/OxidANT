//! OxidANT's detector on a device Python names: an ORT execution provider, `tract`, or `auto` for ORT with tract after
//! it, the one name that may fall back.

use anyhow::{bail, Result};
use kataglyphis_core::detection::Detection;
use kataglyphis_inference::person_detection::PersonDetector;

/// The lowest score a detection may have, as the app's `detect_rgba` floor.
pub const SCORE_FLOOR: f32 = 0.25;

/// The ORT devices this target's `KATAGLYPHIS_ORT_DEVICE` parses, `cpu` first.
#[cfg(target_os = "linux")]
const ORT_DEVICES: &[&str] = &["cpu", "cuda", "migraphx", "xnnpack", "dnnl"];
#[cfg(windows)]
const ORT_DEVICES: &[&str] = &["cpu", "cuda", "directml", "xnnpack", "dnnl"];
// No chain ORT exists here (Android, macOS), so tract is the only backend.
#[cfg(not(any(target_os = "linux", windows)))]
const ORT_DEVICES: &[&str] = &[];

/// Every device name [`Detector::load`] takes on this target: `auto`, the ORT devices, then `tract`.
pub fn devices() -> Vec<&'static str> {
    let mut names = vec!["auto"];
    names.extend_from_slice(ORT_DEVICES);
    names.push("tract");
    names
}

/// The detector's class names, at their class ids.
pub fn labels() -> Vec<String> {
    kataglyphis_core::coco::NAMES
        .iter()
        .map(|name| (*name).to_owned())
        .collect()
}

/// A loaded model and what it runs on.
pub struct Detector {
    inner: PersonDetector,
    device: String,
    fallback: Option<String>,
}

impl Detector {
    /// Loads `model_path` on `device`; a named ORT device runs or fails, never a silent CPU session.
    pub fn load(model_path: &str, device: &str) -> Result<Self> {
        let device = device.trim().to_ascii_lowercase();
        if !devices().contains(&device.as_str()) {
            bail!(
                "unknown device '{device}'; this build takes {}",
                devices().join(", ")
            );
        }
        let (inner, fallback) = match device.as_str() {
            "tract" => (
                PersonDetector::with_backend(model_path, Some("tract"))?,
                None,
            ),
            "auto" => load_auto(model_path)?,
            named => (load_ort(model_path, named)?, None),
        };
        Ok(Self {
            inner,
            device,
            fallback,
        })
    }

    /// The device asked for.
    pub fn device(&self) -> &str {
        &self.device
    }

    /// `ort` or `tract`.
    pub fn backend(&self) -> &'static str {
        self.inner.backend_name()
    }

    /// The execution provider the model runs on: `cpu` for tract and plain ORT, else e.g. `cuda` or `directml`.
    pub fn execution_provider(&self) -> &'static str {
        self.inner.execution_provider()
    }

    /// ORT's reason when `auto` loaded tract in its place.
    pub fn fallback_reason(&self) -> Option<&str> {
        self.fallback.as_deref()
    }

    /// Detections in an RGBA frame at `score_threshold` or above, of `classes` only when given.
    pub fn detect(
        &mut self,
        rgba: &[u8],
        width: u32,
        height: u32,
        score_threshold: f32,
        classes: Option<&[i64]>,
    ) -> Result<Vec<Detection>> {
        let expected = u64::from(width) * u64::from(height) * 4;
        if rgba.len() as u64 != expected {
            bail!(
                "an RGBA frame of {width}x{height} holds {expected} bytes, not {}",
                rgba.len()
            );
        }
        let threshold = score_threshold.max(SCORE_FLOOR);
        self.inner
            .infer_rgba(rgba, width, height, threshold, classes)
    }
}

#[cfg(any(target_os = "linux", windows))]
fn load_ort(model_path: &str, device: &str) -> Result<PersonDetector> {
    PersonDetector::with_ort_device(model_path, device)
}

#[cfg(not(any(target_os = "linux", windows)))]
fn load_ort(_model_path: &str, device: &str) -> Result<PersonDetector> {
    bail!("this build has no ONNX Runtime for device '{device}'")
}

/// ORT's own `auto` (the GPU it probes, else the CPU), then tract with ORT's reason.
#[cfg(any(target_os = "linux", windows))]
fn load_auto(model_path: &str) -> Result<(PersonDetector, Option<String>)> {
    match PersonDetector::with_ort_device(model_path, "auto") {
        Ok(detector) => Ok((detector, None)),
        Err(ort_error) => {
            log::warn!("Falling back to tract: {ort_error:#}");
            let detector = PersonDetector::with_backend(model_path, Some("tract"))
                .map_err(|tract_error| anyhow::anyhow!("{ort_error:#}; {tract_error:#}"))?;
            Ok((detector, Some(format!("{ort_error:#}"))))
        }
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
fn load_auto(model_path: &str) -> Result<(PersonDetector, Option<String>)> {
    Ok((
        PersonDetector::with_backend(model_path, Some("tract"))?,
        None,
    ))
}

#[cfg(test)]
mod tests;
