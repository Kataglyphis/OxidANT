//! ObservANT's parts, which `main.rs` wires into one service; benches and integration tests reach them here.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

pub mod ask;
mod ask_tools;
pub mod camera;
pub mod capture;
pub mod clip;
pub use kataglyphis_core::coco;
pub mod config;
pub mod device;
#[cfg(all(test, any(target_os = "linux", windows)))]
#[path = "../../inference/tests/common/endless.rs"]
#[allow(dead_code)]
mod endless;
pub mod frame;
#[cfg(test)]
mod golden;
pub mod install;
pub mod motion;
pub mod notify;
pub mod output;
pub mod precompress;
pub mod presence;
pub mod scenario;
pub mod static_files;
pub mod stats;
pub mod status;
pub mod tls;
pub mod web;

/// Tests: whether this GStreamer has every element; under `KATAGLYPHIS_REQUIRE_GST=1`, as CI sets it, a missing one fails.
#[cfg(test)]
pub(crate) fn gst_has(elements: &[&str]) -> bool {
    gstreamer::init().unwrap();
    let missing: Vec<&str> = elements
        .iter()
        .copied()
        .filter(|e| gstreamer::ElementFactory::find(e).is_none())
        .collect();
    if missing.is_empty() {
        return true;
    }
    let required = std::env::var("KATAGLYPHIS_REQUIRE_GST").as_deref() == Ok("1");
    assert!(!required, "this GStreamer lacks {missing:?}");
    eprintln!("SKIP: this GStreamer lacks {missing:?}");
    false
}
