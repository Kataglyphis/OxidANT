//! Loads the chain-built ONNX Runtime `ort` uses, found by `kataglyphis_core::ort_dylib`.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{anyhow, Result};

use crate::ort_ext::OrtResultExt;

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
            // News only after a search; a host that links the library knows, and its users read the line on every start.
            let level = if kataglyphis_core::ort_dylib::is_host_linked() {
                log::Level::Debug
            } else {
                log::Level::Info
            };
            log::log!(level, "ONNX Runtime loaded from {}", path.display());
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

/// A session builder that stays on the CPU until a provider is appended: the `ort` crate's own takes any NPU whose plugin is registered.
pub fn session_builder() -> Result<ort::session::builder::SessionBuilder> {
    use ort::session::builder::AutoDevicePolicy;
    ort::session::Session::builder(environment()?)
        .with_ort_context("Failed to create ORT SessionBuilder")?
        .with_auto_device(AutoDevicePolicy::PreferCPU)
        .with_ort_context("Failed to keep the ORT session on the CPU")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_session_starts_from_the_builder_that_stays_on_the_cpu() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        // The arm64 run job gets the test program without the sources; the lane that built it reads them.
        if !crates.join("ort/src/ort_runtime.rs").is_file() {
            eprintln!("no sources at {}: nothing to read", crates.display());
            return;
        }
        let (mut folders, mut own) = (vec![crates.to_owned()], Vec::new());
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else if path.extension().is_some_and(|kind| kind == "rs")
                    && std::fs::read_to_string(&path)
                        .unwrap()
                        .contains(concat!("Session::", "builder("))
                {
                    own.push(path.strip_prefix(crates).unwrap().to_owned());
                }
            }
        }
        assert_eq!(own, [Path::new("ort/src/ort_runtime.rs")]);
    }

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
