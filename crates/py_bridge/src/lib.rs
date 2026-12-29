//! What OrchestrANT's PyO3 module `orchestrant._oxidant` calls: OmniAccelerANT's two tasks and its devices for Python.
//!
//! One area per file, plain Rust with no Python to link, so every lane here builds and tests it: [`detect`] loads
//! OxidANT's detector on a named device (every ORT execution provider this target has, or tract), [`text`] pulls the
//! chain GenAI's answer piece by piece or asks an endpoint, [`models`] downloads the lock's language models, [`agent`]
//! runs the agent loop over Python's tools, [`history`] keeps what it asks
//! about, and [`esp32`] queues the ESP32-S3-EYE's link events for polling. On Android `picture` reads a photo's file. The PyO3
//! bindings are OrchestrANT's own (`native/` there), since no crate here has a feature (owner, 2026-10-20). The crate
//! holds no unsafe code; the crates it links keep their FFI (owner D3).

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]

#[cfg(any(target_os = "linux", target_os = "android", target_os = "windows"))]
pub mod agent;
pub mod detect;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub mod esp32;
#[cfg(any(target_os = "linux", target_os = "android", target_os = "windows"))]
pub mod history;
#[cfg(any(target_os = "linux", target_os = "android", target_os = "windows"))]
pub mod models;
#[cfg(any(target_os = "android", test))]
pub mod picture;
#[cfg(any(target_os = "linux", target_os = "android", target_os = "windows"))]
pub mod text;

#[cfg(test)]
#[path = "../../inference/tests/common/mod.rs"]
mod two_cats;

/// OxidANT's version, which OrchestrANT's self-test reports beside its own.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
