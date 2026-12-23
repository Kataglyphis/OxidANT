//! The skybox folder the C++ engine uploads and averages, in the C++ namespace `kataglyphis::oxidant::skybox`: the six
//! faces decoded by `kataglyphis_assets::skybox`, the same code the webgpu renderer reads them with.

use std::path::Path;

use glam::Vec3;
use kataglyphis_assets::skybox::CubemapFaces;
use kataglyphis_render_core::photo_sun::{ground_light, photo_sun, sky_yaw};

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

    /// The photo's sun as a unit direction in the cube's frame; `found` is false for a photo that shows none.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct PhotoSun {
        found: bool,
        x: f32,
        y: f32,
        z: f32,
    }

    extern "Rust" {
        /// Reads and decodes the six faces in the folder named by these UTF-8 bytes.
        fn load_faces(dir: &[u8]) -> DecodedFaces;
        /// Searches the sun over the six faces, `size` texels a side, as the bake searches it.
        fn find_photo_sun(size: u32, rgba8: &[u8]) -> PhotoSun;
        /// The yaw about up, in radians, that turns the photo's sun under the light direction (x, y, z).
        fn photo_sky_yaw(sun: PhotoSun, light_x: f32, light_y: f32, light_z: f32) -> f32;
        /// The radiance of the ground a photo sky stands over, lit by the Sun: its colour times its radiance.
        fn photo_sky_ground(towards_sun: [f32; 3], sunlight: [f32; 3]) -> [f32; 3];
    }
}

/// Cannot panic on valid input; `guarded` keeps the bridge's contract all the same, as for every call.
pub fn load_faces(dir: &[u8]) -> ffi::DecodedFaces {
    guarded(|| decode_folder(dir), nothing)
}

/// The photo's sun over the faces `rgba8` holds back to back; short faces show no sun.
pub fn find_photo_sun(size: u32, rgba8: &[u8]) -> ffi::PhotoSun {
    guarded(|| search_photo_sun(size, rgba8), nothing)
}

/// The yaw that turns the photo's sun under the light, zero without a sun.
pub fn photo_sky_yaw(sun: ffi::PhotoSun, light_x: f32, light_y: f32, light_z: f32) -> f32 {
    guarded(
        || {
            if sun.found {
                let light = Vec3::new(light_x, light_y, light_z);
                sky_yaw(Vec3::new(sun.x, sun.y, sun.z), light)
            } else {
                0.0
            }
        },
        nothing,
    )
}

/// `render_core::photo_sun::ground_light`: the light from below under a photo sky.
pub fn photo_sky_ground(towards_sun: [f32; 3], sunlight: [f32; 3]) -> [f32; 3] {
    guarded(
        || ground_light(Vec3::from_array(towards_sun), Vec3::from_array(sunlight)).to_array(),
        nothing,
    )
}

fn search_photo_sun(size: u32, rgba8: &[u8]) -> ffi::PhotoSun {
    let face_len = (size as usize) * (size as usize) * 4;
    let faces: [&[u8]; 6] = std::array::from_fn(|face| {
        rgba8
            .get(face * face_len..(face + 1) * face_len)
            .unwrap_or(&[])
    });
    match photo_sun(faces, size) {
        Some(dir) => ffi::PhotoSun {
            found: true,
            x: dir.x,
            y: dir.y,
            z: dir.z,
        },
        None => ffi::PhotoSun::default(),
    }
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

    #[test]
    fn a_dim_photo_has_no_sun_and_no_turn() {
        let dim = vec![90u8; 6 * 4 * 4 * 4];
        let sun = find_photo_sun(4, &dim);
        assert!(!sun.found);
        assert_eq!(photo_sky_yaw(sun, 1.0, 0.0, 0.0), 0.0);
    }

    #[test]
    fn the_ground_is_lit_by_a_sun_over_it_alone() {
        let [red, green, blue] = photo_sky_ground([0.0, 2.0, 0.0], [10.0, 5.0, 0.0]);
        assert!(
            (red - 3.0 / std::f32::consts::PI).abs() < 1e-6 && (green - 0.5 * red).abs() < 1e-6
        );
        assert_eq!(blue, 0.0);
        assert_eq!(photo_sky_ground([0.0, -1.0, 0.0], [10.0; 3]), [0.0; 3]);
    }

    #[test]
    fn short_faces_show_no_sun_instead_of_panicking() {
        assert!(!find_photo_sun(64, &[0u8; 10]).found);
    }
}
