//! Reference pictures from the path tracer, in the C++ namespace `kataglyphis::oxidant::reference`: when a mean is done,
//! and the `.hdr` file a linear picture is saved in.

use std::path::Path;

use kataglyphis_assets::hdr_export::encode_hdr;
use kataglyphis_render_core::path_target;

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::reference")]
pub mod ffi {
    extern "Rust" {
        /// What a frame of `per_frame` samples adds to the `held` ones; none once `target` is reached, 0 being no target.
        fn frame_samples(per_frame: u32, held: u64, target: u32) -> u32;
        /// Writes `rgb`, three floats a pixel from the top row, to the file these UTF-8 bytes name. Empty when it worked,
        /// else why not.
        fn save_hdr(path: &[u8], width: u32, height: u32, rgb: &[f32]) -> String;
    }
}

/// `render_core::path_target::frame_samples`.
pub fn frame_samples(per_frame: u32, held: u64, target: u32) -> u32 {
    guarded(
        || path_target::frame_samples(per_frame, held, target),
        nothing,
    )
}

/// `assets::hdr_export::encode_hdr` into a file; the folder must exist.
pub fn save_hdr(path: &[u8], width: u32, height: u32, rgb: &[f32]) -> String {
    guarded(
        || {
            write_hdr(path, width, height, rgb)
                .err()
                .unwrap_or_default()
        },
        export_panicked,
    )
}

/// `save_hdr`'s panic fallback, named so a test can make it run.
fn export_panicked(reason: String) -> String {
    format!("the .hdr export panicked: {reason}")
}

fn write_hdr(path: &[u8], width: u32, height: u32, rgb: &[f32]) -> Result<(), String> {
    let path = Path::new(std::str::from_utf8(path).map_err(|error| error.to_string())?);
    let bytes = encode_hdr(width, height, rgb).map_err(|error| format!("{error:#}"))?;
    std::fs::write(path, bytes).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_picture_is_a_radiance_file_and_a_failure_says_why() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("licht ä.hdr");
        let name = path.to_str().unwrap().as_bytes();
        assert_eq!(save_hdr(name, 2, 1, &[1.0; 6]), "");
        assert!(std::fs::read(&path).unwrap().starts_with(b"#?RADIANCE"));
        assert!(save_hdr(name, 2, 2, &[1.0; 6]).contains("2 x 2"));
        assert!(!save_hdr(b"\xff", 2, 1, &[1.0; 6]).is_empty());
        let missing = dir.path().join("none/picture.hdr");
        assert!(save_hdr(missing.to_str().unwrap().as_bytes(), 2, 1, &[1.0; 6]).contains("none"));
    }

    #[test]
    fn a_panic_in_the_export_is_its_error() {
        let error = guarded(|| panic!("broken picture"), export_panicked);
        assert!(
            error.starts_with("the .hdr export panicked: ") && error.contains("broken picture")
        );
    }

    #[test]
    fn the_samples_are_render_cores() {
        for (per_frame, held, target) in [(8, 0, 0), (8, 16, 20), (8, 20, 20)] {
            assert_eq!(
                frame_samples(per_frame, held, target),
                path_target::frame_samples(per_frame, held, target)
            );
        }
    }
}
