//! The debug lines over the scene, in the C++ namespace `kataglyphis::oxidant::debug_lines`: the editor's switches, the
//! view that culls while a switch holds it, and the lines' ends, all `kataglyphis_render_core::debug_lines`'.

use glam::{Mat4, Vec3};
use kataglyphis_render_core::debug_lines::{self as core, LineScene, LineSet, LineSets};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::debug_lines")]
pub mod ffi {
    /// One switch of the Renderer tab: its bit in `sets`, its label and its hover text.
    #[derive(Clone, Debug, PartialEq)]
    struct LineSetRow {
        bit: u8,
        label: String,
        hint: String,
    }

    /// The numbers of a frame's lines, its matrices column by column.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct LineFrame {
        /// The bits of the switches that are on.
        sets: u8,
        /// World to the clip space the scene is drawn in, its depth reversed.
        view_proj: [f32; 16],
        /// What `culling_view` returned for this frame.
        culling: [f32; 16],
        /// The picture's exposure, which the colours take back.
        exposure_ev: f32,
        /// The scene's box, unless its corners are the wrong way round.
        scene_min: [f32; 3],
        scene_max: [f32; 3],
    }

    /// An end of a line as the vertex shader takes it: its place in clip space, and its colour as light.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct LineEnd {
        clip: [f32; 4],
        light: [f32; 4],
    }

    extern "Rust" {
        type CullingView;

        /// Every switch in the editor's order.
        fn line_sets() -> Vec<LineSetRow>;
        fn new_culling_view() -> Box<CullingView>;
        /// What this frame culls with: `camera`, or the camera's view from when the culling frustum's bit came on.
        fn culling_view(self: &mut CullingView, sets: u8, camera: [f32; 16]) -> [f32; 16];
        /// Takes the camera's view anew with the next frame, as for another scene.
        fn forget_scene(self: &mut CullingView);
        /// Two ends a line. A mesh box is six numbers, its lower and its upper corner; a light the four rows
        /// `punctual_light.slang` reads; a cascade its world to clip matrix, the finest first.
        fn line_ends(
            frame: &LineFrame,
            mesh_boxes: &[f32],
            lights: &[f32],
            cascades: &[f32],
        ) -> Vec<LineEnd>;
    }
}

/// `render_core`'s held view, kept by the C++ renderer.
#[derive(Default)]
pub struct CullingView(core::CullingView);

pub fn line_sets() -> Vec<ffi::LineSetRow> {
    guarded(
        || {
            let row = |set: LineSet| ffi::LineSetRow {
                bit: set as u8,
                label: set.label().to_owned(),
                hint: set.hint().to_owned(),
            };
            LineSet::ALL.map(row).into()
        },
        nothing,
    )
}

pub fn new_culling_view() -> Box<CullingView> {
    guarded(Box::<CullingView>::default, nothing)
}

impl CullingView {
    pub fn culling_view(&mut self, sets: u8, camera: [f32; 16]) -> [f32; 16] {
        guarded(
            || {
                let camera = Mat4::from_cols_array(&camera);
                self.0.of_frame(LineSets(sets), camera).to_cols_array()
            },
            |_| camera,
        )
    }

    pub fn forget_scene(&mut self) {
        guarded(|| self.0.let_go(), nothing)
    }
}

pub fn line_ends(
    frame: &ffi::LineFrame,
    mesh_boxes: &[f32],
    lights: &[f32],
    cascades: &[f32],
) -> Vec<ffi::LineEnd> {
    guarded(
        || {
            let boxes = mesh_boxes.as_chunks::<6>().0.iter();
            let boxes: Vec<[Vec3; 2]> = boxes
                .map(|b| [Vec3::from_slice(&b[..3]), Vec3::from_slice(&b[3..])])
                .collect();
            let cascades = cascades.as_chunks::<16>().0.iter();
            let cascades: Vec<Mat4> = cascades.map(Mat4::from_cols_array).collect();
            let scene = LineScene {
                sets: LineSets(frame.sets),
                scene_box: Some([frame.scene_min.into(), frame.scene_max.into()]),
                mesh_boxes: &boxes,
                lights: lights.as_chunks::<4>().0,
                cascades: &cascades,
                culling: Mat4::from_cols_array(&frame.culling),
            };
            let view_proj = Mat4::from_cols_array(&frame.view_proj);
            let ends = scene.vertices(&view_proj, frame.exposure_ev).into_iter();
            ends.map(|[clip, light]| ffi::LineEnd { clip, light })
                .collect()
        },
        nothing,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDENTITY: [f32; 16] = Mat4::IDENTITY.to_cols_array();

    fn frame(sets: u8) -> ffi::LineFrame {
        ffi::LineFrame {
            sets,
            view_proj: IDENTITY,
            culling: IDENTITY,
            exposure_ev: 0.0,
            scene_min: [0.0; 3],
            scene_max: [1.0; 3],
        }
    }

    #[test]
    fn the_rows_are_render_cores_switches_with_their_bits() {
        let rows = line_sets();
        assert_eq!(rows.len(), LineSet::ALL.len());
        for (row, set) in rows.iter().zip(LineSet::ALL) {
            assert!(LineSets(row.bit).has(set) && row.bit.is_power_of_two());
            assert_eq!([&row.label, &row.hint], [set.label(), set.hint()]);
        }
    }

    #[test]
    fn each_slice_becomes_its_own_lines() {
        let mesh_boxes = [2.0, 2.0, 2.0, 3.0, 4.0, 5.0];
        let boxes = line_ends(&frame(1), &mesh_boxes, &[], &[]);
        assert_eq!(boxes.len(), 2 * 2 * 12, "the mesh's and the scene's");
        assert_eq!(boxes[0].clip[..2], [2.0, 2.0]);
        assert_eq!(boxes[24].light, [1.0; 4], "the scene's is white");

        let mut light = [0.0; 16];
        light[3] = 1.0;
        light[7] = 2.0;
        let lights = line_ends(&frame(2), &[], &[light, light].concat(), &[]);
        assert!(!lights.is_empty() && lights.len().is_multiple_of(4));

        let cascades = line_ends(&frame(4), &[], &[], &[IDENTITY, IDENTITY].concat());
        assert_eq!(cascades.len(), 2 * 24);
        assert_ne!(cascades[0].light, cascades[24].light);

        let exposed = ffi::LineFrame {
            exposure_ev: 1.0,
            ..frame(8)
        };
        let culling = line_ends(&exposed, &mesh_boxes, &light, &IDENTITY);
        assert_eq!(culling.len(), 24, "one switch, one kind");
        assert_eq!(culling[0].light[0], 0.5);
        assert_eq!(
            line_ends(&frame(0), &mesh_boxes, &light, &IDENTITY),
            Vec::new()
        );
    }

    #[test]
    fn the_view_that_culls_is_held_until_its_bit_goes_or_the_scene_does() {
        let mut view = new_culling_view();
        let other = [2.0; 16];
        assert_eq!(view.culling_view(1, IDENTITY), IDENTITY);
        assert_eq!(view.culling_view(8, IDENTITY), IDENTITY);
        assert_eq!(view.culling_view(8, other), IDENTITY);
        view.forget_scene();
        assert_eq!(view.culling_view(8, other), other);
        assert_eq!(view.culling_view(0, IDENTITY), IDENTITY);
    }
}
