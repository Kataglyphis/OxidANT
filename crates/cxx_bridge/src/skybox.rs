//! The skybox folder the C++ engine uploads and averages, in the C++ namespace `kataglyphis::oxidant::skybox`: the six
//! faces decoded by `kataglyphis_assets::skybox`, the same code the webgpu renderer reads them with.

use std::path::Path;

use kataglyphis_assets::skybox::CubemapFaces;

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::skybox")]
pub mod ffi {
    /// `ok` says the six faces decoded: `size` texels a side, `rgba8` the faces back to back in upload order (+X, -X,
    /// +Y, -Y, +Z, -Z). Otherwise `error` says why.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct DecodedFaces {
        ok: bool,
        size: u32,
        rgba8: Vec<u8>,
        error: String,
    }

    extern "Rust" {
        /// Reads and decodes the six faces in the folder named by these UTF-8 bytes.
        fn load_faces(dir: &[u8]) -> DecodedFaces;
    }
}

/// Cannot panic on valid input; `guarded` keeps the bridge's contract all the same, as for every call.
pub fn load_faces(dir: &[u8]) -> ffi::DecodedFaces {
    guarded(|| decode_folder(dir), nothing)
}

fn decode_folder(dir: &[u8]) -> ffi::DecodedFaces {
    let loaded = std::str::from_utf8(dir)
        .map_err(|error| error.to_string())
        .and_then(|path| {
            CubemapFaces::load_dir(Path::new(path)).map_err(|error| format!("{error:#}"))
        });
    match loaded {
        Ok(faces) => ffi::DecodedFaces {
            ok: true,
            size: faces.size,
            rgba8: faces.rgba8,
            error: String::new(),
        },
        Err(error) => ffi::DecodedFaces {
            error,
            ..Default::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_folder_is_an_error_not_a_panic() {
        let decoded = load_faces(b"/no/such/skybox/folder");
        assert!(!decoded.ok);
        assert!(decoded.error.contains("cannot read"), "{}", decoded.error);
        assert!(decoded.rgba8.is_empty());
    }

    #[test]
    fn a_path_that_is_not_utf8_is_an_error() {
        let decoded = load_faces(&[0xff, 0xfe]);
        assert!(!decoded.ok);
        assert!(!decoded.error.is_empty());
    }
}
