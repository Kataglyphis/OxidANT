//! The path tracer's denoiser (`shaders/common/denoise.slang`) per frame, in both renderers: its passes, and which view's
//! light a young mean may be joined with.

use glam::Mat4;

/// `denoise.slang`'s `DENOISE_PASSES`.
pub const FILTER_PASSES: usize = 5;
/// The join, the filter, and one that settles between what both found. They write two lights in turns, from the first on.
pub const PASSES: usize = 1 + FILTER_PASSES + 1;
/// The mean, then the first hits' albedo and their normals, four floats each for every pixel.
pub const PICTURES: u64 = 3;

/// `DenoiseFrame` in `denoise_passes.slang`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct DenoiseUniforms {
    /// Width, height, the samples in the mean, how far apart the pass reads its neighbours, 0 for the one that settles.
    pub size: [u32; 4],
    pub clip_to_world: [[f32; 4]; 4],
    pub last_world_to_clip: [[f32; 4]; 4],
    pub last_clip_to_world: [[f32; 4]; 4],
    /// x: 1 when the last view's pictures count.
    pub last: [u32; 4],
}

/// The view a mean is drawn from and the one before it, whose denoised light the shader finds again on the same surfaces.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DenoiseView {
    drawn: Mat4,
    last: Option<Mat4>,
    starts: u32,
    /// The samples of the views whose light goes on in this one.
    before: u64,
}

impl DenoiseView {
    /// A mean starts over from `view_proj`. What the last one found in its `samples` goes on when nothing but the camera
    /// changed.
    pub fn start(&mut self, view_proj: Mat4, only_the_camera: bool, samples: u64) {
        self.last = (only_the_camera && self.starts > 0).then_some(self.drawn);
        self.before = self.last.map_or(0, |_| self.before + samples);
        self.drawn = view_proj;
        self.starts = self.starts.wrapping_add(1).max(1);
    }

    /// Which of the two pictures this mean's frames write; they read the other.
    pub fn written(&self) -> usize {
        (self.starts % 2) as usize
    }

    /// What tells the path tracer that a denoiser follows: one more than the number its first sample draws from. A view
    /// goes on where the last one stopped, as the same numbers would bring the same noise again, which no mean lowers.
    pub fn stream(&self) -> u32 {
        (self.before & 0x7fff_ffff) as u32 + 1
    }

    /// What `pass` of [`PASSES`] reads for a mean of `samples` in a picture of `size`.
    pub fn uniforms(
        &self,
        (width, height): (u32, u32),
        samples: u64,
        pass: usize,
    ) -> DenoiseUniforms {
        let last = self.last.unwrap_or(Mat4::IDENTITY);
        let samples = u32::try_from(samples).unwrap_or(u32::MAX);
        let step = if pass > FILTER_PASSES {
            0
        } else {
            1 << pass.saturating_sub(1)
        };
        DenoiseUniforms {
            size: [width, height, samples, step],
            clip_to_world: self.drawn.inverse().to_cols_array_2d(),
            last_world_to_clip: last.to_cols_array_2d(),
            last_clip_to_world: last.inverse().to_cols_array_2d(),
            last: [u32::from(self.last.is_some()), 0, 0, 0],
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::*;

    fn moved(x: f32) -> Mat4 {
        Mat4::from_translation(Vec3::X * x)
    }

    /// The last view's matrix, where the shader is told to read its pictures.
    fn last(view: &DenoiseView) -> Option<Mat4> {
        let uniforms = view.uniforms((8, 4), 2, 0);
        (uniforms.last[0] == 1).then(|| Mat4::from_cols_array_2d(&uniforms.last_world_to_clip))
    }

    #[test]
    fn a_moved_camera_reads_what_the_last_view_wrote() {
        let mut view = DenoiseView::default();
        view.start(moved(0.0), true, 0);
        assert_eq!(last(&view), None, "nothing was drawn yet");
        let first = view.written();
        view.start(moved(1.0), true, 4);
        assert_eq!(last(&view), Some(moved(0.0)));
        assert_eq!(view.written(), 1 - first);
        view.start(moved(2.0), true, 4);
        assert_eq!((last(&view), view.written()), (Some(moved(1.0)), first));
    }

    #[test]
    fn each_view_draws_other_numbers_than_the_ones_it_goes_on_from() {
        let mut view = DenoiseView::default();
        view.start(moved(0.0), true, 9);
        assert_eq!(view.stream(), 1, "nothing was drawn before");
        view.start(moved(1.0), true, 4);
        assert_eq!(view.stream(), 5);
        view.start(moved(2.0), true, 2);
        assert_eq!(view.stream(), 7);
        view.start(moved(2.0), false, 8);
        assert_eq!(view.stream(), 1, "another light starts over");
        view.start(moved(3.0), true, 0x7fff_ffff);
        assert_eq!(view.stream(), 0x8000_0000);
        view.start(moved(4.0), true, 1);
        assert_eq!(view.stream(), 1, "never 0, which means no denoiser");
    }

    #[test]
    fn another_light_forgets_the_last_view() {
        let mut view = DenoiseView::default();
        view.start(moved(0.0), true, 0);
        view.start(moved(0.0), false, 4);
        assert_eq!(last(&view), None);
        view.start(moved(1.0), true, 4);
        assert_eq!(last(&view), Some(moved(0.0)), "the view after it goes on");
    }

    #[test]
    fn each_filter_pass_reaches_twice_as_far_as_the_one_before() {
        let mut view = DenoiseView::default();
        view.start(moved(3.0), true, 0);
        let sizes: Vec<_> = (0..PASSES)
            .map(|pass| view.uniforms((8, 4), u64::MAX, pass).size)
            .collect();
        assert!(sizes.iter().all(|s| s[..3] == [8, 4, u32::MAX]));
        let steps: Vec<_> = sizes.iter().map(|s| s[3]).collect();
        assert_eq!(steps, [1, 1, 2, 4, 8, 16, 0]);
        let to_world = Mat4::from_cols_array_2d(&view.uniforms((8, 4), 1, 0).clip_to_world);
        assert_eq!(to_world, moved(-3.0));
    }

    #[test]
    fn the_shader_filters_as_often() {
        let source = include_str!("../../../shaders/common/denoise.slang");
        assert!(source.contains(&format!("DENOISE_PASSES = {FILTER_PASSES}u;")));
    }
}
