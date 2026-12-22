//! F12's picture: drawn off the screen from means of its own, after which the screen's go on.

use kataglyphis_render_core::shot;

use super::temporal::TemporalMean;
use super::traced::TracedMean;
use super::ForwardRenderer;
use crate::context::GpuContext;
use crate::scene::camera::OrbitCamera;

impl ForwardRenderer {
    /// A picture off the screen, as [`Self::render_to_pixels`] returns it. It takes no time, so the exposure stays. With
    /// temporal anti-aliasing it averages frames of its own, and path-traced it takes as many samples as the screen has.
    pub fn render_shot(
        &mut self,
        gpu: &GpuContext,
        size: (u32, u32),
        camera: &OrbitCamera,
    ) -> anyhow::Result<Vec<u8>> {
        let per_frame = self.trace_settings.clamped().samples_per_pixel;
        let frames = shot::frames(self.temporal_runs(), self.accumulated_samples(), per_frame);
        let step = std::mem::take(&mut self.frame_delta_seconds);
        let temporal = self.exchange_temporal_mean(TemporalMean::default());
        let traced = self.exchange_traced_mean(&gpu.device, TracedMean::default());
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let pixels = self.render_frames_to_pixels(gpu, size, camera, format, frames);
        self.exchange_traced_mean(&gpu.device, traced);
        self.exchange_temporal_mean(temporal);
        self.frame_delta_seconds = step;
        pixels
    }
}
