//! Main entry point for Kataglyphis.

#![doc = include_str!("../README.md")]
#![doc(html_logo_url = "https://rust.jonasheinle.de/api/logo.png")]
// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

mod agent_tools;
pub mod api;
#[cfg(any(target_os = "linux", windows))]
pub mod detector_profile;
pub use kataglyphis_core::config;
pub use kataglyphis_core::detection::Detection;
pub use kataglyphis_core::logging;
pub use kataglyphis_telemetry::resource_monitor;
pub mod platform;
mod profiling_load;
#[cfg(any(target_os = "linux", target_os = "android", windows))]
mod profiling_operators;
pub mod texture_abi;
pub mod utils;

#[cfg(any(target_os = "linux", windows))]
pub use kataglyphis_inference::ort_ext;
#[cfg(any(target_os = "linux", windows))]
pub use kataglyphis_inference::ort_runtime;

// Its dispatcher has a line for every function of `api`, and the generator writes it.
#[expect(clippy::too_many_lines)]
mod frb_generated;
#[cfg(not(target_arch = "wasm32"))]
pub use kataglyphis_inference::person_detection;
#[cfg(not(target_arch = "wasm32"))]
pub use kataglyphis_text as text;

#[cfg(desktop)]
use kataglyphis_core::detection_history;
#[cfg(all(test, any(target_os = "linux", windows)))]
#[path = "../crates/inference/tests/common/endless.rs"]
#[allow(dead_code)]
mod endless;
#[cfg(any(target_os = "linux", windows))]
mod knowledge_host;
#[cfg(desktop)]
mod session_slot;
#[cfg(desktop)]
mod webcam_engine;

/// The real model's tests take turns: under QEMU on four cores three at once outran their 60 s waits.
#[cfg(test)]
pub(crate) fn model_turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// C FFI demo stub — returns a fixed integer to verify `extern "C"` linkage works.
#[unsafe(no_mangle)]
pub extern "C" fn rusty_extern_c_integer() -> i32 {
    322
}
