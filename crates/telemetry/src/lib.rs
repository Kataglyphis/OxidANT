//! Telemetry and resource monitoring.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

mod gpu;
#[cfg(target_os = "linux")]
mod gpu_amd;
#[cfg(any(target_os = "linux", windows))]
mod gpu_nvml;
#[cfg(target_os = "windows")]
pub mod gpu_wmi;
mod machine_cpu;
mod process_cpu;
pub mod resource_monitor;
mod threads;
mod usage;

pub use gpu::GpuSample;
pub use resource_monitor::*;
pub use threads::{ThreadLoad, ThreadTimes};
pub use usage::{Sampling, Usage};
