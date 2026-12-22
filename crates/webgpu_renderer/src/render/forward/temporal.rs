//! Which frames temporal anti-aliasing resolves, where in their pixels they sample, and whether what they draw changed.

use glam::{Mat4, Vec4};
use kataglyphis_render_core::temporal::{TemporalView, SHOT_FRAMES};

use super::{ForwardRenderer, RasterPath};
use crate::context::GpuContext;
use crate::render::clouds::{CloudParams, CloudSettings};
use crate::render::gpu_timing::TimedPass;
use crate::render::shadow_settings::ShadowSettings;
use crate::render::tracer::{RenderMode, TraceSettings};
use crate::scene::camera::OrbitCamera;

/// What a frame draws but for its camera and its size, which [`TemporalView`] compares itself. A change this misses fades
/// in over the frames a still picture's mean spans.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawn {
    mode: (RenderMode, RasterPath),
    light_dir_ambient: Vec4,
    sun: Vec4,
    sun_tan_radius: f32,
    ibl_intensity: f32,
    /// The bound environment's generation, and the drawn sky's with its mode.
    environment: u64,
    sky: (u64, u32),
    /// A fingerprint of the punctual lights.
    lights: u64,
    shadows: ShadowSettings,
    /// SSAO's strength and radius.
    occlusion: (f32, f32),
    /// `None` without clouds; the parameters move with the wind.
    clouds: Option<(CloudSettings, CloudParams)>,
    trace: TraceSettings,
    /// How many draws the last read-back occlusion cull hid: one that it lets back in changes the picture.
    hidden: u32,
    /// Changes in place: [`TemporalState::scene`], and the traced scene's generation.
    scene: (u64, u64),
}

/// A mean set aside: its last picture, and the view and the frame it belongs to.
#[derive(Default)]
struct Mean {
    history: Option<wgpu::Texture>,
    view: TemporalView,
    drawn: Option<Drawn>,
}

#[derive(Default)]
pub(super) struct TemporalState {
    view: TemporalView,
    drawn: Option<Drawn>,
    /// Counts the changes to the scene in place: a pose, moved instances, a texture's finer level.
    scene: u64,
}

impl ForwardRenderer {
    /// Whether the frame [`Self::drawn_mode`] draws joins the mean of the last ones; a path-traced one keeps its own.
    pub fn temporal_runs(&self) -> bool {
        self.temporal && self.drawn_mode() != RenderMode::PathTraced
    }

    /// The frame's projection, moved to its sample of every pixel where the frame is resolved.
    pub(super) fn begin_temporal(
        &mut self,
        view: Mat4,
        projection: Mat4,
        size: (u32, u32),
    ) -> Mat4 {
        if self.temporal_runs() {
            return self.temporal_state.view.begin(view, projection, size);
        }
        self.temporal_state.view.skip();
        projection
    }

    /// The scene changed in place, so the next frame holds the history to what it shows.
    pub(super) fn scene_changed(&mut self) {
        self.temporal_state.scene += 1;
    }

    /// Another scene, or pipelines that draw it otherwise: the next frame stands alone.
    pub(super) fn restart_temporal(&mut self) {
        self.temporal_state.view.restart();
        self.scene_changed();
    }

    /// Sets the mean aside for `mean`; the next frame goes on from that one.
    fn exchange_mean(&mut self, mean: Mean) -> Mean {
        // The resolve's group reads the history, also where the targets keep their size.
        self.post.rebuild_needed = true;
        let state = &mut self.temporal_state;
        Mean {
            history: self.post.temporal.exchange_history(mean.history),
            view: std::mem::replace(&mut state.view, mean.view),
            drawn: std::mem::replace(&mut state.drawn, mean.drawn),
        }
    }

    /// A picture off the screen, as F12 takes it, as [`Self::render_to_pixels`] returns it. It takes no time, so the
    /// exposure stays; with temporal anti-aliasing it is a mean of its own, and the screen's goes on after it.
    pub fn render_shot(
        &mut self,
        gpu: &GpuContext,
        size: (u32, u32),
        camera: &OrbitCamera,
    ) -> anyhow::Result<Vec<u8>> {
        let screen = self.exchange_mean(Mean::default());
        let step = std::mem::take(&mut self.frame_delta_seconds);
        let frames = if self.temporal_runs() { SHOT_FRAMES } else { 1 };
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let pixels = self.render_frames_to_pixels(gpu, size, camera, format, frames);
        self.frame_delta_seconds = step;
        self.exchange_mean(screen);
        pixels
    }

    /// The resolve's uniforms, after everything that may still change what the frame draws.
    pub(super) fn write_temporal(&mut self, gpu: &GpuContext) {
        if !self.temporal_runs() {
            return;
        }
        let drawn = self.drawn();
        let state = &mut self.temporal_state;
        let unchanged = state.drawn.replace(drawn) == Some(drawn);
        let resolve = state.view.resolve(unchanged);
        self.post.temporal.write_uniforms(&gpu.queue, &resolve);
    }

    fn drawn(&self) -> Drawn {
        let clouds = self.clouds;
        let (drawn, considered) = self.occlusion_cull_stats();
        Drawn {
            mode: (self.drawn_mode(), self.raster_path),
            light_dir_ambient: self.light_dir_ambient,
            sun: self.sun_light(),
            sun_tan_radius: self.sun_tan_radius(),
            ibl_intensity: self.ibl_intensity,
            environment: self.ibl.generation,
            sky: (self.sky.generation(), self.sky_mode() as u32),
            lights: self.lights.fingerprint(),
            shadows: self.shadows,
            occlusion: (self.ssao_strength, self.ssao_radius),
            clouds: clouds
                .enabled
                .then(|| (clouds, clouds.params_at(self.cloud_time_seconds))),
            trace: self.trace_settings,
            hidden: considered.saturating_sub(drawn),
            scene: (self.temporal_state.scene, self.tracer.generation()),
        }
    }

    /// The scene, under its clouds, into the mean the post chain reads; the graph adds the row where the frame resolves.
    pub(super) fn encode_temporal(&self, encoder: &mut wgpu::CommandEncoder) {
        self.post.temporal.encode(
            encoder,
            self.gpu_timing.scope(TimedPass::Temporal),
            self.clouds.enabled,
        );
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::*;
    use crate::render::ibl::EquirectImage;

    type Edit = (&'static str, fn(&mut ForwardRenderer, &GpuContext));

    const EDITS: [Edit; 18] = [
        ("the raster path", |r, _| {
            r.raster_path = RasterPath::Deferred;
        }),
        ("the Sun's direction", |r, _| r.light_dir_ambient.x += 0.1),
        ("the ambient light", |r, _| r.light_dir_ambient.w += 0.1),
        ("the Sun's colour", |r, _| r.light_color_intensity.y *= 0.5),
        ("the Sun's size", |r, _| r.sun_angular_size = 4.0),
        ("the environment", |r, gpu| {
            r.set_environment(gpu, &EquirectImage::constant(64, 32, [1.0; 3]));
        }),
        ("its strength", |r, _| r.ibl_intensity = 0.5),
        // Before the next one: it shows in the skybox's place.
        ("the computed sky", |r, _| r.atmosphere.enabled = true),
        ("the skybox", |r, _| r.skybox_enabled = false),
        ("the shadows", |r, _| r.shadows.strength = 0.5),
        ("SSAO's strength", |r, _| r.ssao_strength = 0.2),
        ("SSAO's radius", |r, _| r.ssao_radius = 1.5),
        ("the clouds", |r, _| r.clouds.enabled = true),
        ("the wind", |r, _| r.cloud_time_seconds = 90.0),
        ("the clouds' march", |r, _| r.clouds.march_steps = 7),
        ("an instance", |r, gpu| {
            r.set_instances(gpu, 0, &[Mat4::from_translation(Vec3::X)]);
        }),
        ("the model's place", |r, _| {
            r.model_transform.position = Vec3::X;
        }),
        ("the pose", |r, _| r.set_animation_time(0.4_f32)),
    ];

    /// The frame after an edit holds the history to what it shows; the one behind it, in which nothing changed, does not.
    #[test]
    fn every_change_of_what_a_frame_draws_is_noticed_once() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets/moving_parts.gltf");
        let scene = crate::load_gltf(&path).expect("moving_parts.gltf must load");
        let mut renderer = ForwardRenderer::new(&gpu, 16, 16);
        renderer.upload_scene(&gpu, &scene);
        renderer.temporal = true;
        let draw = |renderer: &mut ForwardRenderer| {
            renderer
                .render_to_pixels(&gpu, 16, 16, &OrbitCamera::default())
                .expect("the frame reads back");
            renderer.temporal_state.drawn
        };
        let mut before = draw(&mut renderer);
        assert!(before.is_some());
        for (what, edit) in EDITS {
            edit(&mut renderer, &gpu);
            let after = draw(&mut renderer);
            assert_ne!(after, before, "{what} changed");
            assert_eq!(draw(&mut renderer), after, "nothing after {what} did");
            before = after;
        }
    }
}
