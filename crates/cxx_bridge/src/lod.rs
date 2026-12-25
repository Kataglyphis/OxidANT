//! The levels of detail's rule, in the C++ namespace `kataglyphis::oxidant::lod`: `kataglyphis_render_core::lod`'s, for
//! the levels that `gltf::GltfLoadOptions::level_chains` brings.

use glam::{Mat4, Vec3};
use kataglyphis_render_core::lod as core;

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::lod")]
pub mod ffi {
    /// The switch of the Renderer tab.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct LodRow {
        label: String,
        hint: String,
    }

    /// What a frame's levels are picked by.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct LodView {
        eye: [f32; 3],
        /// The pixels a unit of length covers at the picture's middle, one unit away.
        focal_px: f32,
    }

    /// One mesh where it is drawn: its box in the world, and the matrix, column by column, that places its vertices.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct PlacedMesh {
        min: [f32; 3],
        max: [f32; 3],
        placed: [f32; 16],
    }

    extern "Rust" {
        fn lod_row() -> LodRow;
        /// `y_scale` is the projection's, of either sign and without the frame's jitter; `height` the scene picture's.
        fn lod_view(eye: &[f32; 3], y_scale: f32, height: u32) -> LodView;
        /// 0 for the full mesh, else one more than an index into `errors`, which go from fine to coarse.
        fn pick_level(view: &LodView, mesh: &PlacedMesh, errors: &[f32]) -> u32;
    }
}

pub fn lod_row() -> ffi::LodRow {
    guarded(
        || ffi::LodRow {
            label: core::LABEL.to_owned(),
            hint: core::HINT.to_owned(),
        },
        nothing,
    )
}

pub fn lod_view(eye: &[f32; 3], y_scale: f32, height: u32) -> ffi::LodView {
    guarded(
        || {
            let view = core::LodView::new(Vec3::from_array(*eye), y_scale, height);
            ffi::LodView {
                eye: view.eye.to_array(),
                focal_px: view.focal_px,
            }
        },
        nothing,
    )
}

pub fn pick_level(view: &ffi::LodView, mesh: &ffi::PlacedMesh, errors: &[f32]) -> u32 {
    guarded(
        || {
            let view = core::LodView {
                eye: view.eye.into(),
                focal_px: view.focal_px,
            };
            let scale = core::largest_scale(&Mat4::from_cols_array(&mesh.placed));
            core::pick_level(&view, (mesh.min.into(), mesh.max.into()), scale, errors) as u32
        },
        nothing,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rule_is_render_cores() {
        let view = lod_view(&[0.0, 0.0, 3.0], -2.0, 100);
        assert_eq!((view.eye, view.focal_px), ([0.0, 0.0, 3.0], 100.0));
        // Its near side is 10 units off, where 0.1 units are a pixel, and it is drawn at twice its size.
        let mesh = ffi::PlacedMesh {
            min: [-1.0, -1.0, -9.0],
            max: [1.0, 1.0, -7.0],
            placed: Mat4::from_scale(Vec3::splat(2.0)).to_cols_array(),
        };
        assert_eq!(pick_level(&view, &mesh, &[0.01, 0.049, 0.051]), 2);
        assert_eq!(pick_level(&view, &mesh, &[]), 0);
    }

    #[test]
    fn the_switch_has_render_cores_words() {
        let row = lod_row();
        assert_eq!((&*row.label, &*row.hint), (core::LABEL, core::HINT));
    }
}
