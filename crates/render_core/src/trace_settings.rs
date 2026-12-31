//! The path tracer's quality controls and its white-furnace mode, with the C++ editor's ranges and defaults.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::path_target::MAX_TARGET;

/// The C++ editor's "Samples / pixel" range.
pub const SAMPLES_PER_PIXEL: RangeInclusive<u32> = 1..=64;
/// The C++ editor's "Max bounces" range.
pub const MAX_BOUNCES: RangeInclusive<u32> = 1..=16;

/// Samples per pixel after which a picture is done; 0 never is.
pub const TARGET_SAMPLES: RangeInclusive<u32> = 0..=MAX_TARGET;
/// The brightest a sample may be, in scene radiance; 0 turns the firefly clamp off.
pub const CLAMP_SAMPLE: RangeInclusive<f32> = 0.0..=100.0;

/// The lens's radius in scene units; 0 is a pinhole, which has everything in focus.
pub const LENS_RADIUS: RangeInclusive<f32> = 0.0..=1.0;
/// From the near plane to what stays sharp, in scene units.
pub const FOCUS_DISTANCE: RangeInclusive<f32> = 0.1..=100.0;

/// One white surface everywhere under a uniform sky: each pixel converges to the sky times that surface's directional albedo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FurnaceSettings {
    pub radiance: f32,
    pub metallic: f32,
    pub roughness: f32,
}

impl Default for FurnaceSettings {
    /// The C++ furnace golden's white dielectric under a sky of radiance 1.
    fn default() -> Self {
        Self {
            radiance: 1.0,
            metallic: 0.0,
            roughness: 0.5,
        }
    }
}

/// What the path-traced mode traces; a change starts its accumulation over.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TraceSettings {
    /// Paths per pixel and frame.
    pub samples_per_pixel: u32,
    /// Segments per path.
    pub max_bounces: u32,
    /// The reference mode: the mean stops growing here and the frames only show it. 0 goes on for ever.
    pub target_samples: u32,
    /// `hdr_safe.slang`'s `clamp_sample`: less noise for a darker mean. 0 is off.
    pub clamp_sample: f32,
    /// Depth of field: `thin_lens.slang`'s radius, 0 for none.
    pub lens_radius: f32,
    pub focus_distance: f32,
    /// Surfaces ask the bright parts of the sky for light, not only the bounces that miss: the same mean, less noise.
    pub sample_sky: bool,
    /// They ask the glowing triangles too, as `emitters.slang` draws them: the same mean, less noise.
    pub sample_emitters: bool,
    /// Whether `denoise.slang` filters the mean along the surfaces, less and less as it grows.
    pub denoise: bool,
    /// The white furnace in place of the scene's materials, sky and sun; a test of the moment, which no file keeps.
    #[serde(skip)]
    pub furnace: Option<FurnaceSettings>,
}

impl Default for TraceSettings {
    /// The C++ editor's defaults.
    fn default() -> Self {
        Self {
            samples_per_pixel: 8,
            max_bounces: 8,
            target_samples: 0,
            clamp_sample: 0.0,
            lens_radius: 0.0,
            focus_distance: 5.0,
            sample_sky: true,
            sample_emitters: true,
            denoise: false,
            furnace: None,
        }
    }
}

impl TraceSettings {
    /// What a sample depends on: a moved target keeps the mean, which only goes on longer or shows what it has, and a
    /// pinhole has no focus.
    pub fn traced(self) -> Self {
        Self {
            target_samples: 0,
            focus_distance: if self.lens_radius > 0.0 {
                self.focus_distance
            } else {
                *FOCUS_DISTANCE.start()
            },
            ..self
        }
    }

    /// Within the C++ ranges, and a furnace with finite values in [0, 1] where the BRDF needs them.
    pub fn clamped(self) -> Self {
        let finite = |value: f32, fallback: f32| if value.is_finite() { value } else { fallback };
        let furnace = self.furnace.map(|f| FurnaceSettings {
            radiance: finite(f.radiance, 1.0).max(0.0),
            metallic: finite(f.metallic, 0.0).clamp(0.0, 1.0),
            roughness: finite(f.roughness, 0.5).clamp(0.0, 1.0),
        });
        Self {
            samples_per_pixel: self
                .samples_per_pixel
                .clamp(*SAMPLES_PER_PIXEL.start(), *SAMPLES_PER_PIXEL.end()),
            max_bounces: self
                .max_bounces
                .clamp(*MAX_BOUNCES.start(), *MAX_BOUNCES.end()),
            target_samples: self.target_samples.min(*TARGET_SAMPLES.end()),
            clamp_sample: finite(self.clamp_sample, 0.0)
                .clamp(*CLAMP_SAMPLE.start(), *CLAMP_SAMPLE.end()),
            lens_radius: finite(self.lens_radius, 0.0)
                .clamp(*LENS_RADIUS.start(), *LENS_RADIUS.end()),
            focus_distance: finite(self.focus_distance, 5.0)
                .clamp(*FOCUS_DISTANCE.start(), *FOCUS_DISTANCE.end()),
            sample_sky: self.sample_sky,
            sample_emitters: self.sample_emitters,
            denoise: self.denoise,
            furnace,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_and_ranges_are_the_c_plus_plus_editors() {
        let settings = TraceSettings::default();
        assert_eq!((settings.samples_per_pixel, settings.max_bounces), (8, 8));
        assert_eq!(settings.furnace, None);
        assert_eq!((settings.target_samples, settings.clamp_sample), (0, 0.0));
        assert_eq!((SAMPLES_PER_PIXEL, MAX_BOUNCES), (1..=64, 1..=16));
        assert_eq!(settings.clamped(), settings);
    }

    #[test]
    fn a_pinhole_traces_the_same_at_every_focus() {
        let at = |lens_radius: f32, focus_distance: f32| {
            TraceSettings {
                lens_radius,
                focus_distance,
                ..TraceSettings::default()
            }
            .traced()
        };
        assert_eq!(at(0.0, 2.0), at(0.0, 9.0));
        assert_ne!(at(0.1, 2.0), at(0.1, 9.0));
    }

    #[test]
    fn out_of_range_values_clamp_and_a_broken_furnace_heals() {
        let wild = TraceSettings {
            samples_per_pixel: 0,
            max_bounces: 99,
            target_samples: u32::MAX,
            clamp_sample: f32::NAN,
            lens_radius: -1.0,
            focus_distance: 0.0,
            sample_sky: false,
            sample_emitters: false,
            denoise: false,
            furnace: Some(FurnaceSettings {
                radiance: f32::NAN,
                metallic: 2.0,
                roughness: -1.0,
            }),
        }
        .clamped();
        assert_eq!((wild.samples_per_pixel, wild.max_bounces), (1, 16));
        assert_eq!((wild.target_samples, wild.clamp_sample), (MAX_TARGET, 0.0));
        assert_eq!((wild.lens_radius, wild.focus_distance), (0.0, 0.1));
        let furnace = wild.furnace.expect("the furnace stays on");
        assert_eq!(
            (furnace.radiance, furnace.metallic, furnace.roughness),
            (1.0, 1.0, 0.0)
        );
    }
}
