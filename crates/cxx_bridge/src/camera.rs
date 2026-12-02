//! The orbit both editors share, in the C++ namespace `kataglyphis::oxidant::camera`: its drag, zoom and reach.

use glam::Vec3;
use kataglyphis_render_core::framing;
use kataglyphis_render_core::orbit_controls::{
    self, DEFAULT_RADIUS_RANGE, ROTATE_DEG_PER_POINT, ZOOM_STEP,
};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::camera")]
pub mod ffi {
    /// Both ends included.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct RadiusRange {
        min: f32,
        max: f32,
    }

    /// How a drag turns the orbit and the wheel zooms it.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct OrbitControls {
        /// Degrees per logical pixel of drag.
        rotate_deg_per_point: f32,
        /// The share of the radius one notch takes off.
        zoom_step: f32,
        /// The wheel's range while a camera has none of its own.
        default_radius_range: RadiusRange,
    }

    /// Where a camera stands, the way it looks and its clip planes.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct OrbitView {
        eye: [f32; 3],
        forward: [f32; 3],
        near_plane: f32,
        far_plane: f32,
    }

    /// The scene's world-space box; `valid` false while it has none.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct OrbitBounds {
        valid: bool,
        min: [f32; 3],
        max: [f32; 3],
    }

    /// The orbit's target distance ahead of the eye and the radius the wheel keeps to.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct OrbitReach {
        radius: f32,
        radius_range: RadiusRange,
    }

    extern "Rust" {
        fn orbit_controls() -> OrbitControls;
        /// The radius after `notches` of the wheel, positive zooming in; a broken `range` holds to the default one.
        fn zoomed_radius(radius: f32, notches: f32, range: RadiusRange) -> f32;
        /// Where a camera at `view` orbits on a scene in `bounds`: ahead at the depth of its centre.
        fn orbit_reach(view: &OrbitView, bounds: &OrbitBounds) -> OrbitReach;
    }
}

/// Cannot panic; `guarded` keeps the bridge's contract all the same, as for every call.
pub fn orbit_controls() -> ffi::OrbitControls {
    guarded(
        || ffi::OrbitControls {
            rotate_deg_per_point: ROTATE_DEG_PER_POINT,
            zoom_step: ZOOM_STEP,
            default_radius_range: range(DEFAULT_RADIUS_RANGE),
        },
        nothing,
    )
}

pub fn zoomed_radius(radius: f32, notches: f32, range: ffi::RadiusRange) -> f32 {
    guarded(
        || orbit_controls::zoomed_radius(radius, notches, ZOOM_STEP, (range.min, range.max)),
        nothing,
    )
}

pub fn orbit_reach(view: &ffi::OrbitView, bounds: &ffi::OrbitBounds) -> ffi::OrbitReach {
    guarded(
        || {
            let reach = framing::orbit_reach(
                Vec3::from(view.eye),
                Vec3::from(view.forward),
                (view.near_plane, view.far_plane),
                bounds
                    .valid
                    .then(|| (Vec3::from(bounds.min), Vec3::from(bounds.max))),
            );
            ffi::OrbitReach {
                radius: reach.radius,
                radius_range: range(reach.radius_range),
            }
        },
        nothing,
    )
}

fn range((min, max): (f32, f32)) -> ffi::RadiusRange {
    ffi::RadiusRange { min, max }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_controls_are_render_cores() {
        assert_eq!(
            orbit_controls(),
            ffi::OrbitControls {
                rotate_deg_per_point: 0.25,
                zoom_step: 0.1,
                default_radius_range: ffi::RadiusRange {
                    min: 0.2,
                    max: 500.0
                },
            }
        );
        let range = ffi::RadiusRange {
            min: 1.0,
            max: 20.0,
        };
        assert!((zoomed_radius(10.0, 1.0, range) - 9.0).abs() < 1e-5);
        assert_eq!(zoomed_radius(10.0, 50.0, range), 1.0);
        assert_eq!(zoomed_radius(10.0, -50.0, range), 20.0);
        assert_eq!(zoomed_radius(1e4, 0.0, ffi::RadiusRange::default()), 500.0);
    }

    #[test]
    fn a_view_orbits_at_the_depth_of_the_scenes_centre() {
        let view = ffi::OrbitView {
            eye: [0.0, 2.0, 0.0],
            forward: [0.0, 0.0, -1.0],
            near_plane: 0.1,
            far_plane: 4000.0,
        };
        let room = ffi::OrbitBounds {
            valid: true,
            min: [-5.0, 0.0, -25.0],
            max: [5.0, 4.0, -15.0],
        };
        let reach = orbit_reach(&view, &room);
        assert!((reach.radius - 20.0).abs() < 1e-4, "{reach:?}");
        assert_eq!(reach.radius_range, range((0.2, 2000.0)));
        let unbounded = orbit_reach(
            &view,
            &ffi::OrbitBounds {
                valid: false,
                ..room
            },
        );
        assert_eq!(unbounded.radius, 1.0);
    }
}
