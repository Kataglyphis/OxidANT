//! The shadow-cascade fit the C++ engine runs once a frame, in the C++ namespace `kataglyphis::oxidant::cascades`: the
//! webgpu renderer's own fit (`kataglyphis_render_core::cascades`), written into a buffer the caller owns.

use glam::{Mat4, Vec3};
use kataglyphis_render_core::cascades::{self as core_cascades, CascadeLens};
use kataglyphis_render_core::shader_limits::CASCADE_COUNT;
use kataglyphis_render_core::shadow_settings::ShadowSettings;

use crate::{guarded, nothing};

/// Floats per cascade in the output: the light matrix (column-major), its split and its bias scale.
pub const FLOATS_PER_CASCADE: usize = 18;

#[cxx::bridge(namespace = "kataglyphis::oxidant::cascades")]
pub mod ffi {
    /// One frame's inputs. `view` is the camera's world-to-view matrix, column-major; `toward_light` points at the
    /// light, so the C++ engine passes the negated direction the light travels.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct FitInput {
        view: [f32; 16],
        fov_y_deg: f32,
        aspect: f32,
        near_plane: f32,
        far_plane: f32,
        toward_light: [f32; 3],
        shadow_distance: f32,
        split_lambda: f32,
        resolution: u32,
        cascade_count: u32,
        has_bounds: bool,
        bounds_min: [f32; 3],
        bounds_max: [f32; 3],
    }

    extern "Rust" {
        /// Writes `cascade_count` cascades into `out`, `FLOATS_PER_CASCADE` floats each, and returns true. Returns
        /// false, with `out` untouched, when `out` is too short for them.
        fn fit_cascades(input: &FitInput, out: &mut [f32]) -> bool;
    }
}

/// The one body call `guarded` requires: a panic inside the fit becomes `false`, never an unwind into C++.
pub fn fit_cascades(input: &ffi::FitInput, out: &mut [f32]) -> bool {
    guarded(|| fit_into(input, out), nothing)
}

fn fit_into(input: &ffi::FitInput, out: &mut [f32]) -> bool {
    let count = input.cascade_count as usize;
    if count > CASCADE_COUNT || out.len() < count * FLOATS_PER_CASCADE {
        return false;
    }
    let lens = CascadeLens {
        view: Mat4::from_cols_array(&input.view),
        fov_y_deg: input.fov_y_deg,
        aspect: input.aspect,
        near: input.near_plane,
        far: input.far_plane,
    };
    let settings = ShadowSettings {
        cascade_count: input.cascade_count,
        distance: input.shadow_distance,
        split_lambda: input.split_lambda,
        resolution: input.resolution,
        ..ShadowSettings::default()
    };
    let bounds = input.has_bounds.then(|| {
        (
            Vec3::from_array(input.bounds_min),
            Vec3::from_array(input.bounds_max),
        )
    });
    let fit = core_cascades::fit_cascades(
        &lens,
        Vec3::from_array(input.toward_light),
        &settings,
        bounds,
    );
    let slots = out[..count * FLOATS_PER_CASCADE].chunks_mut(FLOATS_PER_CASCADE);
    for (((slot, matrix), split), bias) in slots
        .zip(&fit.matrices)
        .zip(&fit.splits)
        .zip(&fit.bias_scales)
    {
        slot[..16].copy_from_slice(&matrix.to_cols_array());
        slot[16] = *split;
        slot[17] = *bias;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(count: u32) -> ffi::FitInput {
        ffi::FitInput {
            view: Mat4::from_translation(Vec3::new(0.0, -2.0, -6.0)).to_cols_array(),
            fov_y_deg: 45.0,
            aspect: 16.0 / 9.0,
            near_plane: 0.1,
            far_plane: 200.0,
            toward_light: [0.55, 1.0, 0.35],
            shadow_distance: 60.0,
            split_lambda: 0.5,
            resolution: 2048,
            cascade_count: count,
            has_bounds: true,
            bounds_min: [-10.0, -1.0, -10.0],
            bounds_max: [10.0, 8.0, 10.0],
        }
    }

    #[test]
    fn the_bridge_writes_the_fit_it_names_field_for_field() {
        let mut out = [0.0_f32; CASCADE_COUNT * FLOATS_PER_CASCADE];
        assert!(fit_cascades(&input(CASCADE_COUNT as u32), &mut out));
        let view = Mat4::from_cols_array(&input(1).view);
        let lens = CascadeLens {
            view,
            fov_y_deg: 45.0,
            aspect: 16.0 / 9.0,
            near: 0.1,
            far: 200.0,
        };
        let settings = ShadowSettings {
            cascade_count: CASCADE_COUNT as u32,
            distance: 60.0,
            split_lambda: 0.5,
            resolution: 2048,
            ..ShadowSettings::default()
        };
        let fit = core_cascades::fit_cascades(
            &lens,
            Vec3::new(0.55, 1.0, 0.35),
            &settings,
            Some((Vec3::new(-10.0, -1.0, -10.0), Vec3::new(10.0, 8.0, 10.0))),
        );
        for cascade in 0..CASCADE_COUNT {
            let slot = &out[cascade * FLOATS_PER_CASCADE..(cascade + 1) * FLOATS_PER_CASCADE];
            assert_eq!(&slot[..16], &fit.matrices[cascade].to_cols_array());
            assert_eq!(slot[16], fit.splits[cascade]);
            assert_eq!(slot[17], fit.bias_scales[cascade]);
        }
    }

    #[test]
    fn a_short_buffer_is_refused_and_left_alone() {
        let mut out = [7.0_f32; FLOATS_PER_CASCADE];
        assert!(!fit_cascades(&input(2), &mut out));
        assert!(out.iter().all(|value| *value == 7.0));
    }

    #[test]
    fn more_cascades_than_the_shader_reads_are_refused() {
        let mut out = [0.0_f32; (CASCADE_COUNT + 1) * FLOATS_PER_CASCADE];
        assert!(!fit_cascades(&input(CASCADE_COUNT as u32 + 1), &mut out));
    }
}
