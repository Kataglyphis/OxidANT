//! Camera enumeration via the GStreamer device monitor.

use anyhow::{Context, Result};
use gstreamer as gst;
use gstreamer::prelude::*;

use crate::ensure_gst_initialized;

#[derive(Debug, Clone)]
pub struct CameraInfo {
    /// Enumeration order: the index `CameraSource::Device` takes.
    pub index: u32,
    pub display_name: String,
    /// Provider element class, e.g. `Source/Video`.
    pub device_class: String,
}

/// Whether Windows made the camera up, by the path GStreamer gives: a DirectShow filter or a device on no real bus.
/// Graphics drivers bring such cameras along. Other systems' paths never look like these.
fn is_made_up(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    path.starts_with("@device:sw:")
        || path
            .split_once(r"\\?\")
            .is_some_and(|(_, bus)| bus.starts_with("swd#") || bus.starts_with("root#"))
}

fn path_of(device: &gst::Device) -> Option<String> {
    device.properties()?.get("device.path").ok()
}

/// The video sources the device monitor finds, in the order every index here refers to: what a driver made up comes last,
/// so the first one is a camera.
fn video_sources() -> Result<Vec<gst::Device>> {
    ensure_gst_initialized()?;

    let monitor = gst::DeviceMonitor::new();
    monitor.add_filter(Some("Video/Source"), None);
    monitor
        .start()
        .context("failed to start GStreamer device monitor")?;
    let mut devices: Vec<_> = monitor.devices().into_iter().collect();
    monitor.stop();
    devices.sort_by_key(|device| path_of(device).is_some_and(|path| is_made_up(&path)));
    Ok(devices)
}

/// The source element of the `index`-th listed camera, built by the provider that listed it.
pub(crate) fn camera_element(index: u32) -> Result<gst::Element> {
    let devices = video_sources()?;
    let device = devices
        .get(index as usize)
        .with_context(|| format!("no camera with index {index}: {} listed", devices.len()))?;
    device
        .create_element(None)
        .with_context(|| format!("failed to open camera `{}`", device.display_name()))
}

/// Lists video capture devices. Empty inside containers (no camera devices).
pub fn list_cameras() -> Result<Vec<CameraInfo>> {
    let devices = video_sources()?;

    Ok(devices
        .iter()
        .enumerate()
        .map(|(i, device)| CameraInfo {
            index: i as u32,
            display_name: device.display_name().to_string(),
            device_class: device.device_class().to_string(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::is_made_up;

    #[test]
    fn a_camera_on_a_real_bus_is_told_from_one_a_driver_made_up() {
        for real in [
            r"\\?\usb#vid_046d&pid_0892&mi_00#9&1&0&0000#{e5323777-f976-4f5b-9b55-b94699c46e44}\global",
            r"\\?\DISPLAY#QCOM0C5D#4&1#{e5323777-f976-4f5b-9b55-b94699c46e44}\global",
            r"@device:pnp:\\?\usb#vid_046d&pid_0892&mi_00#9&1&0&0000#{65e8773d-8f56-11d0-a3b9-00a0c9223196}\global",
            "/dev/video0",
            "",
        ] {
            assert!(!is_made_up(real), "{real}");
        }
        for made_up in [
            r"@device:sw:{860BB310-5D01-11D0-BD3B-00A0C911CE86}\{A3FCE0F5-3493-419F-958A-ABA1250EC20B}",
            r"\\?\SWD#VCAMDEVAPI#1#{e5323777-f976-4f5b-9b55-b94699c46e44}\global",
            r"\\?\root#image#0000#{e5323777-f976-4f5b-9b55-b94699c46e44}\global",
        ] {
            assert!(is_made_up(made_up), "{made_up}");
        }
    }
}
