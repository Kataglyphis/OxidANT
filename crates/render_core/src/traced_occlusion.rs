//! What the deferred path finds by rays instead of the shadow maps and the depth buffer: the sun's shadow and the
//! ambient occlusion. The WebGPU renderer has neither yet and hands the settings on.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// The Rays slider: what a pixel casts a frame for each of the two.
pub const RAYS_PER_PIXEL: RangeInclusive<u32> = 1..=8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TracedOcclusionSettings {
    pub shadows: bool,
    pub ambient: bool,
    pub rays_per_pixel: u32,
}

impl Default for TracedOcclusionSettings {
    fn default() -> Self {
        Self {
            shadows: false,
            ambient: false,
            rays_per_pixel: *RAYS_PER_PIXEL.start(),
        }
    }
}

impl TracedOcclusionSettings {
    pub fn sanitized(self) -> Self {
        let (least, most) = RAYS_PER_PIXEL.into_inner();
        Self {
            rays_per_pixel: self.rays_per_pixel.clamp(least, most),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pixel_casts_at_least_one_ray_and_no_more_than_the_slider_has() {
        let rays = |rays_per_pixel| TracedOcclusionSettings {
            shadows: true,
            rays_per_pixel,
            ..Default::default()
        };
        assert_eq!(rays(0).sanitized(), rays(1));
        assert_eq!(rays(5).sanitized(), rays(5));
        assert_eq!(rays(u32::MAX).sanitized(), rays(8));
    }
}
