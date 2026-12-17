//! The cloud ambient the sky lights the clouds with, in the C++ namespace `kataglyphis::oxidant::cloud_ambient`: the
//! average of the six cube faces the engine decodes, and the navy of a switched-off sky, both
//! `kataglyphis_render_core::clouds`'s, so the two renderers average one way.

use kataglyphis_render_core::clouds::CloudAmbient as CoreAmbient;

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::cloud_ambient")]
pub mod ffi {
    /// Each hemisphere's mean radiance, linear and untonemapped, channel by channel.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct AmbientRadiance {
        top_r: f32,
        top_g: f32,
        top_b: f32,
        bottom_r: f32,
        bottom_g: f32,
        bottom_b: f32,
    }

    extern "Rust" {
        /// The faces in upload order (+X, -X, +Y, -Y, +Z, -Z): square RGBA8 sRGB of `size` texels each; a short face gives zero.
        fn of_cubemap(
            px: &[u8],
            nx: &[u8],
            py: &[u8],
            ny: &[u8],
            pz: &[u8],
            nz: &[u8],
            size: u32,
        ) -> AmbientRadiance;
        /// The navy the switched-off sky shows, in both hemispheres.
        fn sky_off() -> AmbientRadiance;
    }
}

fn radiance(ambient: CoreAmbient) -> ffi::AmbientRadiance {
    ffi::AmbientRadiance {
        top_r: ambient.top.x,
        top_g: ambient.top.y,
        top_b: ambient.top.z,
        bottom_r: ambient.bottom.x,
        bottom_g: ambient.bottom.y,
        bottom_b: ambient.bottom.z,
    }
}

/// Cannot panic on valid input; `guarded` keeps the bridge's contract all the same, as for every call.
pub fn of_cubemap(
    px: &[u8],
    nx: &[u8],
    py: &[u8],
    ny: &[u8],
    pz: &[u8],
    nz: &[u8],
    size: u32,
) -> ffi::AmbientRadiance {
    guarded(
        || radiance(CoreAmbient::of_cubemap([px, nx, py, ny, pz, nz], size)),
        nothing,
    )
}

/// Cannot panic; `guarded` keeps the contract for every call.
pub fn sky_off() -> ffi::AmbientRadiance {
    guarded(|| radiance(CoreAmbient::sky_off()), nothing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_face_gives_the_zero_ambient() {
        let full = [9u8; 16];
        let short = [9u8; 8];
        let result = of_cubemap(&full, &full, &full, &full, &full, &short, 2);
        assert_eq!(result, ffi::AmbientRadiance::default());
    }

    #[test]
    fn the_bridge_hands_the_core_navy_over_field_for_field() {
        let navy = sky_off();
        let core = CoreAmbient::sky_off();
        assert_eq!(navy.top_b, core.top.z);
        assert_eq!(navy.bottom_b, core.bottom.z);
        assert_eq!((navy.top_r, navy.bottom_g), (0.0, 0.0));
    }
}
