//! Which frames temporal anti-aliasing resolves, where in their pixels they sample, and whether what they draw changed.

use glam::{Mat4, Vec4};
use kataglyphis_render_core::atmosphere::FarAir;
use kataglyphis_render_core::debug_lines::LineSets;
use kataglyphis_render_core::fog::FogSettings;
use kataglyphis_render_core::temporal::{mip_bias, TemporalView};

use super::frame::FrameView;
use super::motion::Pose;
use super::{ForwardRenderer, RasterPath, SkyVisibilityGrid, TracedShares};
use crate::context::GpuContext;
use crate::render::clouds::{CloudParams, CloudSettings};
use crate::render::gpu_timing::TimedPass;
use crate::render::reflections::ReflectionSettings;
use crate::render::shadow_settings::ShadowSettings;
use crate::render::tracer::{RenderMode, TraceSettings};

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
    reflections: Option<ReflectionSettings>,
    /// SSAO's strength and radius, and whether it bends normals.
    occlusion: (f32, f32, bool),
    traced_shares: TracedShares,
    /// `None` without clouds; the parameters move with the wind.
    clouds: Option<(CloudSettings, CloudParams)>,
    fog: FogSettings,
    far_air: FarAir,
    seen: SkyVisibilityGrid,
    trace: TraceSettings,
    /// How many draws the last read-back occlusion cull hid: one that it lets back in changes the picture.
    hidden: u32,
    /// The switch that holds the culling view also changes what is there.
    lines: LineSets,
    /// Whether levels of detail stand in for far meshes; which ones changes with the view.
    levels: bool,
    /// Changes in place: [`TemporalState::scene`], and the traced scene's generation.
    scene: (u64, u64),
}

/// A mean set aside: its last picture, and the view and the frame it belongs to.
#[derive(Default)]
pub(super) struct TemporalMean {
    history: Option<wgpu::Texture>,
    view: TemporalView,
    drawn: Option<Drawn>,
    poses: Vec<Pose>,
}

#[derive(Default)]
pub(super) struct TemporalState {
    view: TemporalView,
    drawn: Option<Drawn>,
    /// How the last resolved frame drew each primitive; empty without a history.
    pub(super) poses: Vec<Pose>,
    /// Counts the changes to the scene in place: a pose, moved instances, a texture's finer level.
    pub(super) scene: u64,
}

impl ForwardRenderer {
    /// Whether the frame [`Self::drawn_mode`] draws joins the mean of the last ones; a path-traced one keeps its own.
    pub fn temporal_runs(&self) -> bool {
        self.temporal && !self.debug_view.is_on() && self.drawn_mode() != RenderMode::PathTraced
    }

    /// The frame's projection, moved to its sample of every pixel of the scene where the frame is resolved, for `sizes`,
    /// the scene's and the output's.
    pub(super) fn begin_temporal(
        &mut self,
        view: Mat4,
        projection: Mat4,
        sizes: ((u32, u32), (u32, u32)),
    ) -> Mat4 {
        if self.temporal_runs() {
            return self.temporal_state.view.begin(view, projection, sizes);
        }
        self.temporal_state.view.skip();
        self.temporal_state.poses.clear();
        projection
    }

    /// The level bias of the scene's textures: a mean of the output's size shows more of them than one frame samples.
    pub(super) fn mip_bias(&self) -> f32 {
        if self.temporal_runs() {
            mip_bias(self.targets.size, self.targets.output_size)
        } else {
            0.0
        }
    }

    /// The scene changed in place, so the next frame holds the history to what it shows.
    pub(super) fn scene_changed(&mut self) {
        self.temporal_state.scene += 1;
    }

    /// Another scene, or pipelines that draw it otherwise: the next frame stands alone.
    pub(super) fn restart_temporal(&mut self) {
        self.temporal_state.view.restart();
        self.temporal_state.poses.clear();
        self.restart_traced_shares();
        self.scene_changed();
    }

    /// Sets the mean aside for `mean`; the next frame goes on from that one.
    pub(super) fn exchange_temporal_mean(&mut self, mean: TemporalMean) -> TemporalMean {
        // The resolve's group reads the history, also where the targets keep their size.
        self.post.rebuild_needed = true;
        let state = &mut self.temporal_state;
        TemporalMean {
            history: self.post.temporal.exchange_history(mean.history),
            view: std::mem::replace(&mut state.view, mean.view),
            drawn: std::mem::replace(&mut state.drawn, mean.drawn),
            poses: std::mem::replace(&mut state.poses, mean.poses),
        }
    }

    /// The resolve's uniforms, after everything that may still change what the frame draws.
    pub(super) fn write_temporal(&mut self, gpu: &GpuContext, view: &FrameView) {
        if !self.temporal_runs() {
            return;
        }
        let drawn = self.drawn();
        let state = &mut self.temporal_state;
        let unchanged = state.drawn.replace(drawn) == Some(drawn);
        let resolve = state.view.resolve(unchanged);
        let moves = self.post.motion.runs();
        self.post
            .temporal
            .write_uniforms(&gpu.queue, &resolve, moves);
        self.prepare_motion(gpu, view, &resolve);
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
            reflections: self.frame_reflections(),
            occlusion: (self.ssao_strength, self.ssao_radius, self.bent_normals),
            traced_shares: self.traced_shares(),
            clouds: clouds
                .enabled
                .then(|| (clouds, clouds.params_at(self.cloud_time_seconds))),
            fog: self.fog,
            far_air: self.far_air(),
            seen: self.sky_visibility_uniforms(),
            trace: self.trace_settings,
            hidden: considered.saturating_sub(drawn),
            lines: self.debug_lines,
            levels: self.lod_enabled,
            scene: (self.temporal_state.scene, self.tracer.generation()),
        }
    }

    /// The scene, under its clouds, into the mean the post chain reads; the graph adds the row where the frame resolves.
    pub(super) fn encode_temporal(&self, encoder: &mut wgpu::CommandEncoder, view: &FrameView) {
        let moves = self.post.motion.runs();
        if moves {
            self.encode_motion(encoder, view);
        }
        let subs = if moves { (1, 2) } else { (0, 1) };
        self.post.temporal.encode(
            encoder,
            (self.gpu_timing.scope(TimedPass::Temporal), subs),
            self.clouds.enabled,
        );
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use glam::Vec3;

    use super::*;
    use crate::render::ibl::EquirectImage;
    use crate::scene::camera::OrbitCamera;
    use crate::scene::CpuScene;

    type Edit = (&'static str, fn(&mut ForwardRenderer, &GpuContext));

    fn moving_parts() -> CpuScene {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets/moving_parts.gltf");
        crate::load_gltf(&path).expect("moving_parts.gltf must load")
    }

    const EDITS: [Edit; 27] = [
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
        ("the air before the scene", |r, _| {
            r.atmosphere.distance = 9.0;
        }),
        ("the skybox", |r, _| r.skybox_enabled = false),
        ("what the scene hides of the sky", |r, gpu| {
            r.set_sky_visibility_source(Arc::new(moving_parts()));
            assert!(r.finish_sky_visibility(gpu, Duration::from_secs(60)));
        }),
        ("the shadows", |r, _| r.shadows.strength = 0.5),
        ("the levels of detail", |r, _| r.lod_enabled = true),
        ("SSAO's strength", |r, _| r.ssao_strength = 0.2),
        ("SSAO's radius", |r, _| r.ssao_radius = 1.5),
        ("the bent normals", |r, _| r.bent_normals = !r.bent_normals),
        ("the reflections", |r, _| r.reflections.enabled = true),
        ("how rough a mirror is", |r, _| {
            r.reflections.roughness = 0.7
        }),
        ("the clouds", |r, _| r.clouds.enabled = true),
        ("the wind", |r, _| r.cloud_time_seconds = 90.0),
        ("the clouds' march", |r, _| r.clouds.march_steps = 7),
        ("the fog", |r, _| r.fog.enabled = true),
        ("its density", |r, _| r.fog.density = 0.8),
        ("an instance", |r, gpu| {
            r.set_instances(gpu, 0, &[Mat4::from_translation(Vec3::X)]);
        }),
        ("the model's place", |r, _| {
            r.model_transform.position = Vec3::X;
        }),
        ("the pose", |r, _| r.set_animation_time(0.4_f32)),
        ("what finds the shadows", |r, gpu| {
            r.set_trace_source(Arc::new(moving_parts()));
            assert!(r.tracer_mut().finish_build(gpu, Duration::from_secs(60)));
            r.traced_occlusion.shadows = true;
        }),
    ];

    /// The frame after an edit holds the history to what it shows; the one behind it, in which nothing changed, does not.
    #[test]
    fn every_change_of_what_a_frame_draws_is_noticed_once() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let mut renderer = ForwardRenderer::new(&gpu, 16, 16);
        renderer.upload_scene(&gpu, &moving_parts());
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
