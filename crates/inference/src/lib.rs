//! Machine learning and inference models.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

pub mod person_detection;

// Moved to the crate a C++ engine links without the detector; these paths stay for every caller of the old ones.
#[cfg(any(target_os = "linux", windows))]
pub use kataglyphis_ort::ort_plugin;
#[cfg(any(target_os = "linux", target_os = "android", windows))]
pub use kataglyphis_ort::{ort_ext, ort_runtime};
pub use kataglyphis_ort::{ort_plugin_eps, provider};
