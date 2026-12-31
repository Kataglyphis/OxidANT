//! The colour table the C++ engine grades its picture with, in the C++ namespace `kataglyphis::oxidant::color_lut`: a
//! `.cube` file read by `kataglyphis_assets::color_lut`, the same code the webgpu renderer reads it with.

use std::path::Path;

use kataglyphis_assets::color_lut::ColorLut;

use crate::guarded;

#[cxx::bridge(namespace = "kataglyphis::oxidant::color_lut")]
pub mod ffi {
    /// `ok` says the file holds a 3D table: `size` colours along each edge, `texels` four floats each, red running
    /// fastest and blue slowest, as a 3D image takes them. Otherwise `error` says why.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct ColorTable {
        ok: bool,
        size: u32,
        texels: Vec<f32>,
        error: String,
    }

    extern "Rust" {
        /// Reads the `.cube` file named by these UTF-8 bytes.
        fn load_color_table(path: &[u8]) -> ColorTable;
    }
}

pub fn load_color_table(path: &[u8]) -> ffi::ColorTable {
    guarded(|| read(path), failed)
}

fn failed(error: String) -> ffi::ColorTable {
    ffi::ColorTable {
        error,
        ..ffi::ColorTable::default()
    }
}

fn read(path: &[u8]) -> ffi::ColorTable {
    let loaded = std::str::from_utf8(path)
        .map_err(|error| error.to_string())
        .and_then(|path| ColorLut::load(Path::new(path)).map_err(|error| format!("{error:#}")));
    match loaded {
        Ok(table) => ffi::ColorTable {
            ok: true,
            size: table.size,
            texels: table.texels.into_flattened(),
            error: String::new(),
        },
        Err(error) => failed(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_crosses_with_its_size_and_a_broken_one_with_its_reason() {
        let path = std::env::temp_dir().join(format!("bridge-lut-{}.cube", std::process::id()));
        let name = path.to_str().expect("a UTF-8 folder").as_bytes();
        let missing = load_color_table(name);
        assert!(
            !missing.ok && missing.error.contains("bridge-lut-"),
            "{}",
            missing.error
        );
        let rows = "0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n0.5 1 1\n";
        std::fs::write(&path, format!("LUT_3D_SIZE 2\n{rows}")).expect("written");
        let table = load_color_table(name);
        assert!(table.ok && table.error.is_empty(), "{}", table.error);
        assert_eq!((table.size, table.texels.len()), (2, 32));
        assert_eq!(table.texels[4..8], [1.0, 0.0, 0.0, 1.0], "red runs fastest");
        assert_eq!(table.texels[28..], [0.5, 1.0, 1.0, 1.0]);
        std::fs::remove_file(&path).ok();
        let unreadable = load_color_table(&[0xff, 0xfe]);
        assert!(!unreadable.ok && !unreadable.error.is_empty(), "not UTF-8");
    }
}
