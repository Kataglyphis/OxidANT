//! The Sun's defaults and ranges, which the Rust renderer starts from and the bridge reports to the C++ engine.

use std::ops::RangeInclusive;

use glam::{Vec3, Vec4};
use serde::{Deserialize, Serialize};

/// The Direction drag, per axis of the way the light travels; both editors show that way and store its opposite.
pub const DIRECTION_RANGE: RangeInclusive<f32> = -1.0..=1.0;
/// The Color picker, per channel.
pub const COLOR_RANGE: RangeInclusive<f32> = 0.0..=1.0;
/// The Radiance slider.
pub const RADIANCE_RANGE: RangeInclusive<f32> = 0.0..=50.0;
/// The Size slider: how wide the Sun looks, in degrees; 0 casts hard shadows.
pub const ANGULAR_SIZE_RANGE: RangeInclusive<f32> = 0.0..=10.0;
/// The Sky tab's Ambient slider: how strongly the sky lights the scene.
pub const AMBIENT_RANGE: RangeInclusive<f32> = 0.0..=2.0;

/// The directional light and the constant ambient beside it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SunSettings {
    /// Towards the Sun, unnormalised, as the C++ engine's `directional_light_direction` holds it.
    pub direction: Vec3,
    /// Linear RGB.
    pub color: Vec3,
    /// Scales `color`; about 5, because the BRDF divides diffuse by PI.
    pub radiance: f32,
    /// Degrees across, as seen from the ground; it widens every shadow with the distance to what casts it.
    pub angular_size: f32,
    pub ambient: f32,
}

impl Default for SunSettings {
    fn default() -> Self {
        Self {
            direction: Vec3::new(0.5, 0.8, 0.3),
            color: Vec3::new(1.0, 0.97, 0.92),
            radiance: 5.0,
            angular_size: 0.53,
            ambient: 0.35,
        }
    }
}

/// The tangent of the angular radius of a Sun `angular_size` degrees across, in the editor's range: how far a shadow's
/// edge spreads per unit of distance. The shaders read it, and 0 as a hard Sun.
pub fn tan_radius(angular_size: f32) -> f32 {
    let sun = SunSettings {
        angular_size,
        ..SunSettings::default()
    };
    (sun.sanitized().angular_size * 0.5).to_radians().tan()
}

impl SunSettings {
    /// From the renderer's two vectors, as [`Self::light_dir_ambient`] and [`Self::light_color_intensity`] pack them.
    pub fn unpacked(
        light_dir_ambient: Vec4,
        light_color_intensity: Vec4,
        angular_size: f32,
    ) -> Self {
        Self {
            direction: light_dir_ambient.truncate(),
            color: light_color_intensity.truncate(),
            radiance: light_color_intensity.w,
            angular_size,
            ambient: light_dir_ambient.w,
        }
    }

    /// The direction with the ambient in w, as the renderer's `light_dir_ambient` holds them.
    pub fn light_dir_ambient(&self) -> Vec4 {
        self.direction.extend(self.ambient)
    }

    /// The colour with the radiance in w, as the renderer's `light_color_intensity` holds them.
    pub fn light_color_intensity(&self) -> Vec4 {
        self.color.extend(self.radiance)
    }

    /// Every field in its editor range, a non-finite one at its default, as `CloudSettings`; the bridge's `sanitize`.
    /// A direction that clamps to zero points straight up, where both renderers send a light with no direction.
    pub fn sanitized(&self) -> Self {
        let defaults = Self::default();
        let within = |value: f32, fallback: f32, range: &RangeInclusive<f32>| {
            let finite = if value.is_finite() { value } else { fallback };
            finite.clamp(*range.start(), *range.end())
        };
        let axes = |value: Vec3, fallback: Vec3, range: &RangeInclusive<f32>| {
            Vec3::new(
                within(value.x, fallback.x, range),
                within(value.y, fallback.y, range),
                within(value.z, fallback.z, range),
            )
        };
        let direction = axes(self.direction, defaults.direction, &DIRECTION_RANGE);
        Self {
            direction: if direction.length_squared() < 1e-12 {
                Vec3::Y
            } else {
                direction
            },
            color: axes(self.color, defaults.color, &COLOR_RANGE),
            radiance: within(self.radiance, defaults.radiance, &RADIANCE_RANGE),
            angular_size: within(
                self.angular_size,
                defaults.angular_size,
                &ANGULAR_SIZE_RANGE,
            ),
            ambient: within(self.ambient, defaults.ambient, &AMBIENT_RANGE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_is_the_owners_warm_sun_and_packs_as_the_renderer_reads_it() {
        let sun = SunSettings::default();
        assert_eq!(sun.light_dir_ambient(), Vec4::new(0.5, 0.8, 0.3, 0.35));
        assert_eq!(sun.light_color_intensity(), Vec4::new(1.0, 0.97, 0.92, 5.0));
        assert_eq!(sun.sanitized(), sun, "the defaults are sane");
        let packed = (sun.light_dir_ambient(), sun.light_color_intensity());
        assert_eq!(SunSettings::unpacked(packed.0, packed.1, 0.53), sun);
    }

    #[test]
    fn sanitized_clamps_each_field_and_puts_a_non_finite_one_at_its_default() {
        let wild = SunSettings {
            direction: Vec3::new(f32::NAN, 7.0, -3.0),
            color: Vec3::new(-1.0, f32::INFINITY, 0.5),
            radiance: 80.0,
            angular_size: 45.0,
            ambient: f32::NEG_INFINITY,
        };
        let sane = wild.sanitized();
        assert_eq!(sane.direction, Vec3::new(0.5, 1.0, -1.0));
        assert_eq!(sane.color, Vec3::new(0.0, 0.97, 0.5));
        assert_eq!((sane.radiance, sane.ambient), (50.0, 0.35));
        assert_eq!(sane.angular_size, 10.0);
        let low = SunSettings {
            radiance: -2.0,
            angular_size: -1.0,
            ambient: -0.5,
            ..SunSettings::default()
        }
        .sanitized();
        assert_eq!(
            (low.radiance, low.angular_size, low.ambient),
            (0.0, 0.0, 0.0)
        );
        let high = SunSettings {
            ambient: 9.0,
            ..SunSettings::default()
        };
        assert_eq!(high.sanitized().ambient, 2.0);
    }

    #[test]
    fn the_suns_radius_is_what_a_shadows_edge_spreads_by() {
        // The real Sun: 696,000 km of radius from 149.6 million km away.
        assert!((tan_radius(SunSettings::default().angular_size) - 696.0 / 149_600.0).abs() < 5e-5);
        assert_eq!(tan_radius(0.0), 0.0, "a hard Sun");
        assert_eq!(tan_radius(-3.0), 0.0);
        assert_eq!(tan_radius(f32::NAN), tan_radius(0.53));
        assert_eq!(tan_radius(90.0), tan_radius(10.0));
        assert!((tan_radius(10.0) - 0.087_488_66).abs() < 1e-6, "tan(5 deg)");
    }

    #[test]
    fn a_direction_with_no_length_points_straight_up() {
        let zero = SunSettings {
            direction: Vec3::ZERO,
            ..SunSettings::default()
        };
        assert_eq!(zero.sanitized().direction, Vec3::Y);
    }
}
