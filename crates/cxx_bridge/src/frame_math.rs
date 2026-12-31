//! The maths of a frame the C++ engine has no copy of, in the C++ namespace `kataglyphis::oxidant::frame_math`: the
//! viewport remap, the lens, the Model tab's transform, the clouds' drift, the Sun's radius, F12's picture and the fog,
//! each called at most once a frame.
//! Matrices are column-major in WebGPU's clip space (Y up, depth 0..1); the engine's `FrameMath.cpp` negates Y for Vulkan.

use glam::{Mat4, Vec3};
use kataglyphis_render_core::atmosphere::FarAir;
use kataglyphis_render_core::clouds::CloudSettings;
use kataglyphis_render_core::fog::{self, FogSettings};
use kataglyphis_render_core::lens;
use kataglyphis_render_core::model_transform::ModelTransform;
use kataglyphis_render_core::shot;
use kataglyphis_render_core::sun;
use kataglyphis_render_core::viewport::SceneViewport;

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::frame_math")]
pub mod ffi {
    /// A 4x4 matrix, column after column as glm and glam store it.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct Matrix4 {
        columns: [f32; 16],
    }

    /// The scene's share of the frame, in fractions from its top-left corner: the C++ `ViewportFraction`.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ViewportRect {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
    }

    /// A rect as the renderer reads it, and the remap that centres the lens on it.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ViewportRemap {
        sanitized: ViewportRect,
        remap: Matrix4,
    }

    /// A perspective lens on part of the frame; `frame_aspect` is the whole frame's width over its height.
    /// The planes are not `near` and `far`, which windows.h defines as macros.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct Lens {
        fov_y_deg: f32,
        frame_aspect: f32,
        near_plane: f32,
        far_plane: f32,
        viewport: ViewportRect,
    }

    /// The Model tab's pose: a translation, and rotations about X, Y and Z in degrees.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ModelPose {
        position: [f32; 3],
        rotation_deg: [f32; 3],
    }

    /// F12's picture: its size in pixels, and how many frames it averages.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct Shot {
        width: u32,
        height: u32,
        frames: u32,
    }

    /// The FOG section and what a frame sees its fog with, `kataglyphis_render_core::fog`'s `FogSettings` and `FogView`.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct FogView {
        enabled: bool,
        density: f32,
        height: f32,
        glow: f32,
        /// The scene's world box, `box_min` over `box_max` for a scene with nothing in it.
        box_min: [f32; 3],
        box_max: [f32; 3],
        eye: [f32; 3],
        view: Matrix4,
        /// The lens and the remap, in either renderer's clip Y.
        projection: Matrix4,
        /// How deep into the view something may shadow the Sun; 0 when nothing does.
        reach: f32,
        /// The share of the Sun's light a shadow takes away.
        shade: f32,
        /// The sky's mean radiance over its upper and its lower hemisphere.
        sky_top: [f32; 3],
        sky_bottom: [f32; 3],
        /// Towards the Sun, of any length.
        towards_sun: [f32; 3],
        /// The Sun's colour times its radiance, where it meets the scene.
        sun: [f32; 3],
        /// The computed sky's air before the scene, `atmosphere`'s `FarAir`; zeros under another sky.
        far_takes: [f32; 3],
        far_molecules: [f32; 3],
        far_haze: [f32; 3],
        far_glow: [f32; 3],
    }

    /// `fog.slang`'s struct of this name, which says what each row is.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct FogParams {
        air: [f32; 4],
        sky: [f32; 4],
        eye: [f32; 4],
        axis: [f32; 4],
        corner: [f32; 4],
        across: [f32; 4],
        down: [f32; 4],
        to_sun: [f32; 4],
        sun: [f32; 4],
        far_takes: [f32; 4],
        far_molecules: [f32; 4],
        far_haze: [f32; 4],
        far_glow: [f32; 4],
    }

    extern "Rust" {
        /// `rect` as the renderer reads it and its remap.
        fn viewport_remap(rect: ViewportRect) -> ViewportRemap;
        /// The projection of `lens`, the remap included.
        fn lens_projection(lens: Lens) -> Matrix4;
        /// T * Rz * Ry * Rx, a non-finite field counting as zero.
        fn model_transform(pose: ModelPose) -> Matrix4;
        /// How far a wind of `velocity` units a second has moved the clouds' noise after `time_s`, wrapped to its period.
        fn cloud_wind_offset(velocity: [f32; 3], time_s: f64) -> [f32; 3];
        /// The tangent of the angular radius of a Sun `angular_size` degrees across, clamped to the editor's range.
        fn sun_tan_radius(angular_size: f32) -> f32;
        /// F12's picture under temporal anti-aliasing, or of a screen whose path-traced mean holds `screen_samples`.
        fn shot(temporal: bool, screen_samples: u64, samples_per_frame: u32) -> Shot;
        /// What the shaders draw a frame's fog from, its settings clamped to the editor's ranges.
        fn fog_params(view: FogView) -> FogParams;
        /// Whether two frames' fogs differ at most by the camera that sees them.
        fn same_air(last: FogParams, now: FogParams) -> bool;
    }
}

pub fn viewport_remap(rect: ffi::ViewportRect) -> ffi::ViewportRemap {
    guarded(
        || {
            let sanitized = viewport(rect).sanitized();
            ffi::ViewportRemap {
                sanitized: ffi::ViewportRect {
                    x0: sanitized.x0,
                    y0: sanitized.y0,
                    x1: sanitized.x1,
                    y1: sanitized.y1,
                },
                remap: matrix(sanitized.remap()),
            }
        },
        nothing,
    )
}

pub fn lens_projection(lens: ffi::Lens) -> ffi::Matrix4 {
    guarded(
        || {
            matrix(lens::perspective(
                lens.fov_y_deg,
                lens.frame_aspect,
                lens.near_plane,
                lens.far_plane,
                viewport(lens.viewport),
            ))
        },
        nothing,
    )
}

pub fn model_transform(pose: ffi::ModelPose) -> ffi::Matrix4 {
    guarded(
        || {
            let transform = ModelTransform {
                position: pose.position.into(),
                rotation_deg: pose.rotation_deg.into(),
            };
            matrix(transform.matrix())
        },
        nothing,
    )
}

pub fn cloud_wind_offset(velocity: [f32; 3], time_s: f64) -> [f32; 3] {
    guarded(
        || {
            let clouds = CloudSettings {
                wind: velocity.into(),
                ..CloudSettings::default()
            };
            clouds.wind_offset(time_s).to_array()
        },
        nothing,
    )
}

pub fn sun_tan_radius(angular_size: f32) -> f32 {
    guarded(|| sun::tan_radius(angular_size), nothing)
}

pub fn shot(temporal: bool, screen_samples: u64, samples_per_frame: u32) -> ffi::Shot {
    guarded(
        || {
            let (width, height) = shot::SIZE;
            ffi::Shot {
                width,
                height,
                frames: shot::frames(temporal, screen_samples, samples_per_frame),
            }
        },
        nothing,
    )
}

pub fn fog_params(view: ffi::FogView) -> ffi::FogParams {
    guarded(
        || {
            let settings = FogSettings {
                enabled: view.enabled,
                density: view.density,
                height: view.height,
                glow: view.glow,
            };
            let (bottom, top) = (Vec3::from(view.box_min), Vec3::from(view.box_max));
            let params = settings.params(&fog::FogView {
                bounds: bottom.cmple(top).all().then_some((bottom, top)),
                eye: view.eye.into(),
                view: Mat4::from_cols_array(&view.view.columns),
                projection: Mat4::from_cols_array(&view.projection.columns),
                reach: view.reach,
                shade: view.shade,
                sky: [view.sky_top.into(), view.sky_bottom.into()],
                towards_sun: view.towards_sun.into(),
                sun: view.sun.into(),
                far_air: FarAir {
                    takes: view.far_takes.into(),
                    molecules: view.far_molecules.into(),
                    haze: view.far_haze.into(),
                    glow: view.far_glow.into(),
                },
            });
            ffi::FogParams {
                air: params.air,
                sky: params.sky,
                eye: params.eye,
                axis: params.axis,
                corner: params.corner,
                across: params.across,
                down: params.down,
                to_sun: params.to_sun,
                sun: params.sun,
                far_takes: params.far_takes,
                far_molecules: params.far_molecules,
                far_haze: params.far_haze,
                far_glow: params.far_glow,
            }
        },
        nothing,
    )
}

pub fn same_air(last: ffi::FogParams, now: ffi::FogParams) -> bool {
    guarded(
        || {
            let last = core_fog(last);
            core_fog(now).seen_from(&last) == last
        },
        nothing,
    )
}

fn core_fog(fog: ffi::FogParams) -> fog::FogParams {
    fog::FogParams {
        air: fog.air,
        sky: fog.sky,
        eye: fog.eye,
        axis: fog.axis,
        corner: fog.corner,
        across: fog.across,
        down: fog.down,
        to_sun: fog.to_sun,
        sun: fog.sun,
        far_takes: fog.far_takes,
        far_molecules: fog.far_molecules,
        far_haze: fog.far_haze,
        far_glow: fog.far_glow,
    }
}

fn viewport(rect: ffi::ViewportRect) -> SceneViewport {
    SceneViewport {
        x0: rect.x0,
        y0: rect.y0,
        x1: rect.x1,
        y1: rect.y1,
    }
}

fn matrix(m: Mat4) -> ffi::Matrix4 {
    ffi::Matrix4 {
        columns: m.to_cols_array(),
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec4;

    use super::*;

    const DOCKED: ffi::ViewportRect = ffi::ViewportRect {
        x0: 0.155,
        y0: 0.04,
        x1: 0.79,
        y1: 0.77,
    };

    fn mat4(m: ffi::Matrix4) -> Mat4 {
        Mat4::from_cols_array(&m.columns)
    }

    #[test]
    fn the_remap_is_render_cores_for_the_sanitized_rect() {
        let docked = viewport_remap(DOCKED);
        assert_eq!(docked.sanitized, DOCKED);
        assert_eq!(mat4(docked.remap), viewport(DOCKED).remap());
        // Column 3 is the lens shift: x0 + x1 - 1, and Y negated for WebGPU's clip Y.
        assert_eq!(
            docked.remap.columns[12..14],
            [0.155f32 + 0.79 - 1.0, 1.0 - (0.04f32 + 0.77)]
        );
        let wild = viewport_remap(ffi::ViewportRect {
            x0: f32::NAN,
            y0: -0.5,
            x1: 1.5,
            y1: 0.6,
        });
        let expected = ffi::ViewportRect {
            x0: 0.0,
            y0: 0.0,
            x1: 1.0,
            y1: 0.6,
        };
        assert_eq!(wild.sanitized, expected, "NaN to 0, edges into the frame");
        let sliver = viewport_remap(ffi::ViewportRect {
            x1: 0.04,
            ..expected
        });
        assert_eq!(mat4(sliver.remap), Mat4::IDENTITY, "a sliver is the frame");
    }

    #[test]
    fn the_lens_is_render_cores_and_lands_on_the_rect() {
        let docked = ffi::Lens {
            fov_y_deg: 45.0,
            frame_aspect: 1600.0 / 900.0,
            near_plane: 0.1,
            far_plane: 1000.0,
            viewport: DOCKED,
        };
        let projection = mat4(lens_projection(docked));
        let expected = lens::perspective(45.0, 1600.0 / 900.0, 0.1, 1000.0, viewport(DOCKED));
        assert_eq!(projection, expected);
        let clip = projection * Vec4::new(0.0, 0.0, -5.0, 1.0);
        let centre: [f32; 2] = [(0.155 + 0.79) * 0.5, (0.04 + 0.77) * 0.5];
        let fraction = [(clip.x / clip.w + 1.0) * 0.5, (1.0 - clip.y / clip.w) * 0.5];
        assert!((fraction[0] - centre[0]).abs() < 1e-5 && (fraction[1] - centre[1]).abs() < 1e-5);
        assert!(
            (0.0..=1.0).contains(&(clip.z / clip.w)),
            "depth 0..1 between the planes"
        );
        let unit =
            glam::camera::rh::proj::directx::perspective(45f32.to_radians(), 1.0, 1000.0, 0.1);
        let square = viewport(DOCKED).remap() * unit;
        for (width, height) in [(1600.0f32, 0.0f32), (0.0, 768.0)] {
            let empty = ffi::Lens {
                frame_aspect: width / height,
                ..docked
            };
            let what = format!("{width}x{height}: aspect 1, as the C++ engine");
            assert_eq!(mat4(lens_projection(empty)), square, "{what}");
        }
    }

    #[test]
    fn the_model_transform_rotates_x_first_and_zeroes_garbage() {
        let pose = ffi::ModelPose {
            position: [1.0, 2.0, 3.0],
            rotation_deg: [90.0, 90.0, 0.0],
        };
        let moved = mat4(model_transform(pose)).transform_point3(Vec3::Y);
        assert!(moved.abs_diff_eq(Vec3::new(2.0, 2.0, 3.0), 1e-5), "{moved}");
        let garbage = ffi::ModelPose {
            position: [f32::NAN, 0.0, f32::INFINITY],
            rotation_deg: [f32::NAN; 3],
        };
        assert_eq!(mat4(model_transform(garbage)), Mat4::IDENTITY);
    }

    #[test]
    fn the_wind_offset_is_the_clouds_own() {
        assert_eq!(
            cloud_wind_offset([4.0, -2.0, 0.5], 10.0),
            [40.0, 236.0, 5.0]
        );
    }

    #[test]
    fn the_shot_is_render_cores() {
        for (temporal, samples, per_frame) in [(false, 0, 8), (true, 0, 8), (false, 40, 8)] {
            let expected = ffi::Shot {
                width: shot::SIZE.0,
                height: shot::SIZE.1,
                frames: shot::frames(temporal, samples, per_frame),
            };
            assert_eq!(shot(temporal, samples, per_frame), expected);
        }
    }

    fn bridged_rows(p: ffi::FogParams) -> [[f32; 4]; 13] {
        [
            p.air,
            p.sky,
            p.eye,
            p.axis,
            p.corner,
            p.across,
            p.down,
            p.to_sun,
            p.sun,
            p.far_takes,
            p.far_molecules,
            p.far_haze,
            p.far_glow,
        ]
    }

    fn core_rows(p: fog::FogParams) -> [[f32; 4]; 13] {
        [
            p.air,
            p.sky,
            p.eye,
            p.axis,
            p.corner,
            p.across,
            p.down,
            p.to_sun,
            p.sun,
            p.far_takes,
            p.far_molecules,
            p.far_haze,
            p.far_glow,
        ]
    }

    /// Each field crosses to its own place, a scene without a box as none, and the box's bottom is the fog's base.
    #[test]
    fn the_fog_is_render_cores() {
        let docked = ffi::Lens {
            fov_y_deg: 45.0,
            frame_aspect: 1.6,
            near_plane: 0.1,
            far_plane: 1000.0,
            viewport: DOCKED,
        };
        let eye = Vec3::new(3.0, 4.0, 9.0);
        let seen = glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
        let mut view = ffi::FogView {
            enabled: true,
            density: 0.5,
            height: 0.3,
            glow: 0.7,
            box_min: [-3.0, -2.0, -6.0],
            box_max: [3.0, 1.0, 6.0],
            eye: eye.to_array(),
            view: matrix(seen),
            projection: lens_projection(docked),
            reach: 40.0,
            shade: 0.8,
            sky_top: [0.2, 0.4, 0.8],
            sky_bottom: [0.4, 0.2, 0.0],
            towards_sun: [0.0, 3.0, 4.0],
            sun: [5.0, 4.0, 3.0],
            far_takes: [0.1, 0.2, 0.4],
            far_molecules: [1.0, 2.0, 3.0],
            far_haze: [4.0, 5.0, 6.0],
            far_glow: [7.0, 8.0, 9.0],
        };
        let expected = |view: &ffi::FogView, bounds: Option<(Vec3, Vec3)>| {
            let settings = FogSettings {
                enabled: true,
                density: 0.5,
                height: 0.3,
                glow: 0.7,
            };
            settings.params(&fog::FogView {
                bounds,
                eye,
                view: seen,
                projection: mat4(view.projection),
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
            })
        };
        let file = Some((view.box_min.into(), view.box_max.into()));
        let params = fog_params(view);
        assert_eq!(bridged_rows(params), core_rows(expected(&view, file)));
        let base = params.eye[1] - params.air[1] / params.air[2];
        assert!((base + 2.0).abs() < 1e-5, "the box's bottom, not {base}");
        (view.box_min, view.box_max) = ([1.0; 3], [-1.0; 3]);
        assert_eq!(
            bridged_rows(fog_params(view)),
            core_rows(expected(&view, None))
        );
        let mut moved = view;
        moved.eye[1] += 2.0;
        assert!(same_air(fog_params(view), fog_params(moved)));
        moved.density *= 0.5;
        assert!(!same_air(fog_params(view), fog_params(moved)));
        view.enabled = false;
        assert_eq!(fog_params(view).air[0], 0.0, "clear air");
    }

    #[test]
    fn the_suns_radius_is_render_cores() {
        assert_eq!(sun_tan_radius(0.0), 0.0, "a hard Sun");
        for size in [0.53, 3.0, 90.0, f32::NAN] {
            assert_eq!(sun_tan_radius(size), sun::tan_radius(size), "{size}");
        }
    }
}
