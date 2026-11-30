//! Loads the chain-built ONNX Runtime `ort` uses, found by `kataglyphis_core::ort_dylib`.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{anyhow, Result};

pub use kataglyphis_core::ort_dylib::DylibSearch;
pub use kataglyphis_core::provenance::embeds_marker;

/// Refuses `path` unless it was compiled from the chain's ORT checkout.
pub fn verify_chain_build(path: &Path) -> Result<()> {
    kataglyphis_core::ort_dylib::verify_chain_build(path).map_err(|e| anyhow!(e))
}

/// The loaded dylib and the process's one environment; `ort` keeps only a weak reference, so this one holds it.
static LOADED: OnceLock<std::result::Result<(PathBuf, ort::environment::Environment), String>> =
    OnceLock::new();

fn loaded() -> Result<&'static (PathBuf, ort::environment::Environment)> {
    LOADED
        .get_or_init(|| {
            let path = kataglyphis_core::ort_dylib::chain_ort_path()?;
            let environment = ort::init_from(&path)
                .map_err(|e| format!("failed to load {}: {e}", path.display()))?
                .build()
                .map_err(|e| format!("no ORT environment over {}: {e}", path.display()))?;
            log::info!("ONNX Runtime loaded from {}", path.display());
            Ok((path, environment))
        })
        .as_ref()
        .map_err(|e| anyhow!(e.clone()))
}

/// Loads the chain ONNX Runtime once and returns its path; call it before any other `ort` API.
pub fn ensure_ort_loaded() -> Result<PathBuf> {
    loaded().map(|(path, _)| path.clone())
}

/// The process's ORT environment over the chain ONNX Runtime, which every session builder takes.
pub fn environment() -> Result<&'static ort::environment::Environment> {
    loaded().map(|(_, environment)| environment)
}
