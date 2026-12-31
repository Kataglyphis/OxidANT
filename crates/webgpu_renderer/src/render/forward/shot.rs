//! F12's picture: drawn off the screen with means, culling and a mode of its own, after which the screen's go on.

use kataglyphis_render_core::shot;

use super::culling::Culling;
use super::temporal::TemporalMean;
use super::traced::TracedMean;
use super::ForwardRenderer;
use crate::context::GpuContext;
use crate::render::gpu_timing::GpuTiming;
use crate::scene::camera::OrbitCamera;

impl ForwardRenderer {
    /// A picture off the screen, as [`Self::render_to_pixels`] returns it. It takes no time, so the exposure stays. With
    /// temporal anti-aliasing or traced shadows it averages frames of its own, and path-traced it takes as many samples as
    /// the screen has.
    pub fn render_shot(
        &mut self,
        gpu: &GpuContext,
        size: (u32, u32),
        camera: &OrbitCamera,
    ) -> anyhow::Result<Vec<u8>> {
        let per_frame = self.trace_settings.clamped().samples_per_pixel;
        let frames = shot::frames(self.temporal_runs(), self.accumulated_samples(), per_frame);
        let step = std::mem::take(&mut self.frame_delta_seconds);
        // A traced scene that gets ready meanwhile would give the last few frames another mode.
        let drawn = self.drawn_mode();
        let picked = std::mem::replace(&mut self.render_mode, drawn);
        // The automatic render scale goes by the screen's timings, not by a picture of another size.
        let timing = std::mem::replace(&mut self.gpu_timing, GpuTiming::unavailable());
        let (shares, least) = self.set_aside_traced_shares();
        let culling = self.exchange_culling(Culling::new(&gpu.device));
        let temporal = self.exchange_temporal_mean(TemporalMean::default());
        let traced = self.exchange_traced_mean(&gpu.device, TracedMean::default());
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let pixels = self.render_frames_to_pixels(gpu, size, camera, format, frames.max(least));
        self.exchange_traced_mean(&gpu.device, traced);
        self.exchange_temporal_mean(temporal);
        self.exchange_culling(culling);
        self.take_back_traced_shares(shares);
        self.gpu_timing = timing;
        self.render_mode = picked;
        self.frame_delta_seconds = step;
        pixels
    }
}
