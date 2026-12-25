//! Height fog, in both renderers: the editors' settings, and the numbers `fog.slang` draws a frame's fog from.

use std::ops::RangeInclusive;

use glam::{Mat4, Vec3};
use serde::{Deserialize, Serialize};

use crate::atmosphere::FarAir;

/// The Density slider: the share of what stands a scene's size away that the fog hides at its base.
pub const DENSITY_RANGE: RangeInclusive<f32> = 0.0..=0.95;
/// The Height slider: how far up the fog has thinned to 1/e, in scene sizes.
pub const HEIGHT_RANGE: RangeInclusive<f32> = 0.02..=2.0;
/// The Glow slider: Henyey-Greenstein's g, 0 for a sun that lights the fog alike from every side.
pub const GLOW_RANGE: RangeInclusive<f32> = 0.0..=0.9;

/// How large a scene without anything in it counts.
const EMPTY_SCENE: (Vec3, Vec3) = (Vec3::splat(-5.0), Vec3::splat(5.0));

/// Fog that lies over the scene's bottom, measured in the scene's own size, so one setting fits a table and a town.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FogSettings {
    pub enabled: bool,
    pub density: f32,
    pub height: f32,
    /// How much brighter the fog is towards the Sun than away from it.
    pub glow: f32,
}

impl Default for FogSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            density: 0.4,
            height: 0.2,
            glow: 0.6,
        }
    }
}

/// What a frame sees its fog with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogView {
    /// The scene's world box, whose bottom is the fog's base.
    pub bounds: Option<(Vec3, Vec3)>,
    pub eye: Vec3,
    /// World to view, right-handed.
    pub view: Mat4,
    /// The lens, its shift included, with clip Y up or down; without temporal anti-aliasing's jitter, so the volume
    /// stands still.
    pub projection: Mat4,
    /// How deep into the view something may shadow the Sun; 0 when nothing does.
    pub reach: f32,
    /// The share of the Sun's light a shadow takes away.
    pub shade: f32,
    /// The sky's mean radiance over its upper and its lower hemisphere.
    pub sky: [Vec3; 2],
    /// Towards the Sun, of any length.
    pub towards_sun: Vec3,
    /// The Sun's colour times its radiance, where it meets the scene.
    pub sun: Vec3,
    /// The computed sky's air before the scene, there with or without fog.
    pub far_air: FarAir,
}

/// `fog.slang`'s struct of this name, which says what each number is.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct FogParams {
    pub air: [f32; 4],
    pub sky: [f32; 4],
    pub eye: [f32; 4],
    pub axis: [f32; 4],
    pub corner: [f32; 4],
    pub across: [f32; 4],
    pub down: [f32; 4],
    pub to_sun: [f32; 4],
    pub sun: [f32; 4],
    pub far_takes: [f32; 4],
    pub far_molecules: [f32; 4],
    pub far_haze: [f32; 4],
    pub far_glow: [f32; 4],
}

impl FogSettings {
    /// Every field in its editor range, a non-finite one at its default, as `SunSettings::sanitized`.
    pub fn sanitized(&self) -> Self {
        let defaults = Self::default();
        let within = |value: f32, fallback: f32, range: &RangeInclusive<f32>| {
            let finite = if value.is_finite() { value } else { fallback };
            finite.clamp(*range.start(), *range.end())
        };
        Self {
            enabled: self.enabled,
            density: within(self.density, defaults.density, &DENSITY_RANGE),
            height: within(self.height, defaults.height, &HEIGHT_RANGE),
            glow: within(self.glow, defaults.glow, &GLOW_RANGE),
        }
    }

    /// The frame's fog; switched off it is air of no density, which every shader passes over.
    pub fn params(&self, view: &FogView) -> FogParams {
        let fog = self.sanitized();
        let (bottom, top) = view.bounds.unwrap_or(EMPTY_SCENE);
        let size = (top - bottom).length().max(1e-3);
        let density = if fog.enabled {
            -(1.0 - fog.density).ln() / size
        } else {
            0.0
        };
        let thins = 1.0 / (fog.height * size);
        let picture = Picture::of(view.view, view.projection);
        let sky = (view.sky[0] + view.sky[1]) * 0.5;
        FogParams {
            air: [
                density,
                (view.eye.y - bottom.y) * thins,
                thins,
                view.reach.max(0.0),
            ],
            sky: sky.extend(fog.glow).to_array(),
            eye: view.eye.extend(view.shade).to_array(),
            axis: picture.axis.extend(0.0).to_array(),
            corner: picture.corner.extend(0.0).to_array(),
            across: with_inverse_square(picture.across),
            down: with_inverse_square(picture.down),
            to_sun: view
                .towards_sun
                .normalize_or(Vec3::Y)
                .extend(0.0)
                .to_array(),
            sun: view.sun.extend(0.0).to_array(),
            far_takes: (view.far_air.takes / size).extend(0.0).to_array(),
            far_molecules: view.far_air.molecules.extend(0.0).to_array(),
            far_haze: view.far_air.haze.extend(0.0).to_array(),
            far_glow: view.far_air.glow.extend(0.0).to_array(),
        }
    }
}

impl FogParams {
    /// The same air as the camera of `other` sees it, so that what still differs from `other` is not the camera's doing.
    pub fn seen_from(&self, other: &Self) -> Self {
        let ([density, _, thins, reach], [x, y, z, _]) = (self.air, other.eye);
        Self {
            air: [density, other.air[1], thins, reach],
            eye: [x, y, z, self.eye[3]],
            axis: other.axis,
            corner: other.corner,
            across: other.across,
            down: other.down,
            ..*self
        }
    }
}

/// The picture a camera sees, one unit deep into its view: the way to its corner at clip (-1, 1) and its two edges.
struct Picture {
    axis: Vec3,
    corner: Vec3,
    across: Vec3,
    down: Vec3,
}

impl Picture {
    fn of(view: Mat4, projection: Mat4) -> Self {
        let axis_of = |row: usize| view.row(row).truncate();
        let (right, up, axis) = (axis_of(0), axis_of(1), -axis_of(2));
        let (scale_x, scale_y) = (projection.x_axis.x, projection.y_axis.y);
        // A right-handed view looks along -Z, so the lens shift stands in the third column with its sign turned.
        let (shift_x, shift_y) = (-projection.z_axis.x, -projection.z_axis.y);
        Self {
            axis,
            corner: axis + right * ((-1.0 - shift_x) / scale_x) + up * ((1.0 - shift_y) / scale_y),
            across: right * (2.0 / scale_x),
            down: up * (-2.0 / scale_y),
        }
    }
}

/// `edge`, and what turns a way along it into a share of it.
fn with_inverse_square(edge: Vec3) -> [f32; 4] {
    edge.extend(1.0 / edge.length_squared()).to_array()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lens;
    use crate::viewport::SceneViewport;
    use glam::{Vec2, Vec4};

    const EYE: Vec3 = Vec3::new(3.0, 4.0, 9.0);

    fn camera() -> (Mat4, Mat4) {
        let view = glam::camera::rh::view::look_at_mat4(EYE, Vec3::new(-1.0, 1.5, 2.0), Vec3::Y);
        // A docked viewport, so the lens is shifted both ways.
        let docked = SceneViewport {
            x0: 0.155,
            y0: 0.04,
            x1: 0.79,
            y1: 0.77,
        };
        (view, lens::perspective(50.0, 1.6, 0.1, 500.0, docked))
    }

    fn seen() -> FogView {
        let (view, projection) = camera();
        FogView {
            bounds: Some((Vec3::new(-3.0, -2.0, -6.0), Vec3::new(3.0, 1.0, 6.0))),
            eye: EYE,
            view,
            projection,
            reach: 40.0,
            shade: 0.8,
            sky: [Vec3::new(0.2, 0.4, 0.8), Vec3::new(0.4, 0.2, 0.0)],
            towards_sun: Vec3::new(0.0, 3.0, 4.0),
            sun: Vec3::new(5.0, 4.0, 3.0),
            far_air: FarAir {
                takes: Vec3::new(0.1, 0.2, 0.4),
                molecules: Vec3::new(1.0, 2.0, 3.0),
                haze: Vec3::new(4.0, 5.0, 6.0),
                glow: Vec3::new(7.0, 8.0, 9.0),
            },
        }
    }

    fn on() -> FogSettings {
        FogSettings {
            enabled: true,
            ..FogSettings::default()
        }
    }

    #[test]
    fn the_fog_hides_the_set_share_a_scenes_size_away() {
        let size = (36.0f32 + 9.0 + 144.0).sqrt();
        for share in [0.0, 0.4, 0.95] {
            let fog = FogSettings {
                density: share,
                height: 0.5,
                ..on()
            };
            let [density, eye_height, thins, reach] = fog.params(&seen()).air;
            assert!(
                ((-density * size).exp() - (1.0 - share)).abs() < 1e-5,
                "{share}"
            );
            assert!((thins * 0.5 * size - 1.0).abs() < 1e-5, "half its size up");
            assert!(
                (eye_height - 6.0 * thins).abs() < 1e-5,
                "over its bottom at -2"
            );
            assert_eq!(reach, 40.0);
        }
    }

    #[test]
    fn the_far_air_is_there_without_fog_and_takes_its_share_a_scenes_size_away() {
        let size = (36.0f32 + 9.0 + 144.0).sqrt();
        let params = FogSettings::default().params(&seen());
        let takes = Vec4::from(params.far_takes) * size;
        assert!(takes.abs_diff_eq(Vec4::new(0.1, 0.2, 0.4, 0.0), 1e-6));
        assert_eq!(params.far_molecules, [1.0, 2.0, 3.0, 0.0]);
        assert_eq!(params.far_haze, [4.0, 5.0, 6.0, 0.0]);
        assert_eq!(params.far_glow, [7.0, 8.0, 9.0, 0.0]);
    }

    #[test]
    fn from_the_same_camera_only_other_air_differs() {
        let (here, mut moved) = (seen(), seen());
        moved.eye += Vec3::new(1.0, 2.0, 3.0);
        moved.view = Mat4::from_rotation_y(0.4) * moved.view;
        moved.projection.x_axis.x *= 1.5;
        let (first, second) = (on().params(&here), on().params(&moved));
        assert_ne!(second, first);
        assert_eq!(second.seen_from(&first), first);
        let mut denser = on();
        denser.density *= 0.5;
        assert_ne!(denser.params(&moved).seen_from(&first), first);
        moved.shade *= 0.5;
        assert_ne!(on().params(&moved).seen_from(&first), first);
    }

    #[test]
    fn a_fog_switched_off_is_air_of_no_density() {
        let off = FogSettings::default().params(&seen());
        assert_eq!(off.air[0], 0.0);
        assert!(off.air[2] > 0.0, "no shader divides by zero");
        let empty = FogView {
            bounds: None,
            ..seen()
        };
        let [density, .., thins, _] = on().params(&empty).air;
        assert!(
            density > 0.0 && thins > 0.0,
            "an empty scene's sky is foggy"
        );
    }

    /// Each corner of the volume lies on the picture's, for WebGPU's clip space and for Vulkan's, whose Y points down.
    #[test]
    fn the_volumes_corners_are_the_pictures() {
        let flip = Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0));
        let (view, projection) = camera();
        for projection in [projection, flip * projection] {
            let fog = on().params(&FogView {
                projection,
                ..seen()
            });
            let [axis, corner, across, down] =
                [fog.axis, fog.corner, fog.across, fog.down].map(|v| Vec4::from(v).truncate());
            for (uv, depth) in [
                (Vec2::ZERO, 1.0),
                (Vec2::X, 7.0),
                (Vec2::Y, 0.3),
                (Vec2::new(0.3, 0.9), 60.0),
            ] {
                let way = (corner + across * uv.x + down * uv.y) * depth;
                assert!((way.dot(axis) - depth).abs() < 1e-4 * depth, "{uv}");
                let clip = projection * view * (EYE + way).extend(1.0);
                let ndc = Vec2::new(clip.x, clip.y) / clip.w;
                let expected = Vec2::new(2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y);
                assert!((ndc - expected).length() < 1e-4, "{uv}: {ndc}");
                let aside = way / depth - corner;
                let place = Vec2::new(
                    aside.dot(across) * fog.across[3],
                    aside.dot(down) * fog.down[3],
                );
                assert!((place - uv).length() < 1e-5, "{uv}: {place}");
            }
        }
    }

    #[test]
    fn the_sky_and_the_sun_light_it_as_they_light_the_scene() {
        let fog = on().params(&seen());
        assert!(Vec4::from(fog.sky).abs_diff_eq(Vec4::new(0.3, 0.3, 0.4, 0.6), 1e-6));
        assert!(Vec4::from(fog.to_sun).abs_diff_eq(Vec4::new(0.0, 0.6, 0.8, 0.0), 1e-6));
        assert_eq!(fog.sun, [5.0, 4.0, 3.0, 0.0]);
        assert_eq!(fog.eye, [3.0, 4.0, 9.0, 0.8]);
    }

    #[test]
    fn sanitized_clamps_each_field_and_puts_a_non_finite_one_at_its_default() {
        let wild = FogSettings {
            enabled: true,
            density: 2.0,
            height: f32::NAN,
            glow: -1.0,
        };
        let sane = FogSettings {
            enabled: true,
            density: 0.95,
            height: 0.2,
            glow: 0.0,
        };
        assert_eq!(wild.sanitized(), sane);
        let defaults = FogSettings::default();
        assert_eq!(defaults.sanitized(), defaults, "the defaults are sane");
    }
}
