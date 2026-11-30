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

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_file(name: &str, bytes: &[u8]) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("oxidant-ort-runtime-{name}-{}", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn the_wrapper_refuses_a_foreign_build_with_its_reason() {
        let path = scratch_file("foreign", b"built under /home/runner/work/onnxruntime");
        let error = verify_chain_build(&path).unwrap_err();
        std::fs::remove_file(&path).unwrap();
        assert!(
            error.to_string().contains(&path.display().to_string()),
            "{error:#}"
        );
    }

    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn the_wrapper_accepts_the_chain_build() {
        let marker = kataglyphis_core::ort_dylib::CHAIN_SOURCE_MARKER.unwrap();
        let path = scratch_file("chain", format!("\0{marker}session\0").as_bytes());
        let result = verify_chain_build(&path);
        std::fs::remove_file(&path).unwrap();
        result.unwrap();
    }

    #[test]
    fn loading_and_the_environment_agree() {
        match ensure_ort_loaded() {
            Ok(path) => {
                assert!(path.is_file(), "{}", path.display());
                environment().unwrap();
            }
            Err(error) => assert!(environment().is_err(), "{error:#}"),
        }
    }
}
