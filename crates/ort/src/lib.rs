//! The chain-built ONNX Runtime, for the detector (`kataglyphis_inference`) and for AccelerANTgine's engine
//! (`kataglyphis_accel_bridge`): [`ort_runtime`] loads it, [`device`] puts a device's provider on a session,
//! [`ort_plugin`] registers the vendors' plugin modules and [`session`] runs any model that gives float tensors.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

#[cfg(any(target_os = "linux", target_os = "android", windows))]
mod cuda_probe;
#[cfg(any(target_os = "linux", target_os = "android", windows))]
pub mod device;
#[cfg(target_os = "linux")]
mod hip_probe;
#[cfg(any(target_os = "linux", target_os = "android", windows))]
pub mod ort_ext;
#[cfg(any(target_os = "linux", windows))]
pub mod ort_plugin;
pub mod ort_plugin_eps;
#[cfg(any(target_os = "linux", target_os = "android", windows))]
pub mod ort_runtime;
pub mod provider;
#[cfg(any(target_os = "linux", target_os = "android", windows))]
pub mod session;

#[cfg(any(target_os = "linux", target_os = "android", windows))]
pub use cuda_probe::{cards as cuda_cards, run_one_kernel};
