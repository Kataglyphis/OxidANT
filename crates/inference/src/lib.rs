//! Machine learning and inference models.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

#[cfg(any(target_os = "linux", target_os = "android", windows))]
pub mod ort_ext;
#[cfg(any(target_os = "linux", windows))]
pub mod ort_plugin;
pub mod ort_plugin_eps;
#[cfg(any(target_os = "linux", target_os = "android", windows))]
pub mod ort_runtime;

pub mod person_detection;
pub mod provider;
