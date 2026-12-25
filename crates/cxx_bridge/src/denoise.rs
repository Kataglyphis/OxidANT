//! The path tracer's denoiser per frame in the C++ namespace `kataglyphis::oxidant::denoise`:
//! `kataglyphis_render_core::denoise` behind one opaque view, which knows the view before it.
//! Matrices are column-major, from the world to the clip space the caller draws in.

use glam::Mat4;
use kataglyphis_render_core::denoise::{
    DenoiseUniforms, DenoiseView as CoreView, PASSES, PICTURES,
};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::denoise")]
pub mod ffi {
    /// `DenoiseFrame` in `denoise_passes.slang`, field for field.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct DenoiseFrame {
        size: [u32; 4],
        clip_to_world: [f32; 16],
        last_world_to_clip: [f32; 16],
        last_clip_to_world: [f32; 16],
        last: [u32; 4],
    }

    extern "Rust" {
        type DenoiseView;

        /// A view with none before it.
        fn new_denoise_view() -> Box<DenoiseView>;
        /// A mean starts over from `view_projection`; `only_the_camera` when nothing else changed since the last one, which
        /// held `samples`.
        fn start(
            self: &mut DenoiseView,
            view_projection: [f32; 16],
            only_the_camera: bool,
            samples: u64,
        );
        /// What the path tracer is told: one more than the number its first sample draws from, never 0.
        fn stream(self: &DenoiseView) -> u32;
        /// Which of the two pictures of a view the frames of this mean write, 0 or 1.
        fn written(self: &DenoiseView) -> u32;
        /// What a pass reads for a mean of `samples`: pass 0 joins, the others filter.
        fn pass_frame(
            self: &DenoiseView,
            width: u32,
            height: u32,
            samples: u64,
            pass: u32,
        ) -> DenoiseFrame;
        /// How many passes a frame takes.
        fn denoise_passes() -> u32;
        /// How many pictures of four floats a pixel the path tracer hands over.
        fn denoise_pictures() -> u32;
    }
}

pub fn new_denoise_view() -> Box<DenoiseView> {
    guarded(Box::default, nothing)
}

/// The view the C++ renderer holds between frames.
#[derive(Default)]
pub struct DenoiseView {
    view: CoreView,
}

impl DenoiseView {
    pub fn start(&mut self, view_projection: [f32; 16], only_the_camera: bool, samples: u64) {
        guarded(
            || {
                let view_projection = Mat4::from_cols_array(&view_projection);
                self.view.start(view_projection, only_the_camera, samples);
            },
            nothing,
        );
    }

    pub fn stream(&self) -> u32 {
        guarded(|| self.view.stream(), nothing)
    }

    pub fn written(&self) -> u32 {
        guarded(|| self.view.written() as u32, nothing)
    }

    pub fn pass_frame(
        &self,
        width: u32,
        height: u32,
        samples: u64,
        pass: u32,
    ) -> ffi::DenoiseFrame {
        guarded(
            || bridged(&self.view.uniforms((width, height), samples, pass as usize)),
            nothing,
        )
    }
}

pub fn denoise_passes() -> u32 {
    guarded(|| PASSES as u32, nothing)
}

pub fn denoise_pictures() -> u32 {
    guarded(|| PICTURES as u32, nothing)
}

fn bridged(uniforms: &DenoiseUniforms) -> ffi::DenoiseFrame {
    let flat = |matrix: &[[f32; 4]; 4]| Mat4::from_cols_array_2d(matrix).to_cols_array();
    ffi::DenoiseFrame {
        size: uniforms.size,
        clip_to_world: flat(&uniforms.clip_to_world),
        last_world_to_clip: flat(&uniforms.last_world_to_clip),
        last_clip_to_world: flat(&uniforms.last_clip_to_world),
        last: uniforms.last,
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::*;

    /// Mean by mean the bridge hands over what render_core's view gives, from a moved camera and another light alike.
    #[test]
    fn the_view_hands_over_render_cores_frames() {
        let (mut bridge, mut core) = (new_denoise_view(), CoreView::default());
        for (x, only_the_camera) in [(0.0, false), (1.0, true), (1.0, false), (2.0, true)] {
            let view_projection = Mat4::from_translation(Vec3::X * x);
            bridge.start(view_projection.to_cols_array(), only_the_camera, 4);
            core.start(view_projection, only_the_camera, 4);
            assert_eq!(bridge.written() as usize, core.written());
            assert_eq!(bridge.stream(), core.stream());
            for pass in 0..denoise_passes() {
                let expected = core.uniforms((640, 360), 9, pass as usize);
                assert_eq!(bridge.pass_frame(640, 360, 9, pass), bridged(&expected));
            }
        }
        let frame = bridge.pass_frame(640, 360, 9, 2);
        assert_eq!((frame.size, frame.last[0]), ([640, 360, 9, 2], 1));
        assert_eq!(frame.last_world_to_clip[12], 1.0, "the view before");
        assert_eq!(denoise_pictures(), 3);
    }
}
