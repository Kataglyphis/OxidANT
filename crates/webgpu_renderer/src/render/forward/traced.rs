//! The renderer's traced scene and modes: the CPU scene it builds from, the build a traced mode starts, and a traced frame.

use std::sync::Arc;

use glam::{Mat4, Vec3};
use kataglyphis_render_core::denoise::PICTURES;
use kataglyphis_render_core::path_target::frame_samples;

use super::frame::FrameView;
use super::sky_table::SkyTable;
use super::traced_occlusion::TracedOcclusionState;
use super::{sky, ForwardRenderer, RasterPath};
use crate::context::GpuContext;
use crate::render::gpu_timing::TimedPass;
use crate::render::graph::Resource;
use crate::render::tracer::modes::{
    accumulation_bytes, accumulation_limit, cloud_shadow_shape, plan, Accumulation,
    AccumulationBuffer, AccumulationKey, DenoiseFrame, Kernel, TraceDispatch, TraceFrameUniforms,
    TraceLights, TraceResolve, TracedFrame, TracedPasses,
};
use crate::render::tracer::{RenderMode, TraceScene, TraceSettings, TraceStatus, Tracer};
use crate::scene::CpuScene;

/// The traced modes' GPU half, built on first use, and the path tracer's running mean.
#[derive(Default)]
pub(super) struct TracedState {
    pub(super) passes: Option<TracedPasses>,
    /// The sky at one sample, which the ray-traced mode draws where its primary rays missed.
    pub(super) sky: Option<wgpu::RenderPipeline>,
    accumulation: Accumulation,
    /// The tracer generation and animated transforms its instances were last moved to.
    synced: (u64, Vec<Mat4>),
    /// The output an accumulation was refused for, so the refusal is logged once.
    refused: Option<(u32, u32)>,
    /// The largest accumulation the device binds, in bytes; an output past it rasters.
    pub(super) accumulation_limit: u64,
    /// The kind of frame the timings last measured.
    timed_as: Option<FrameKind>,
    /// The kernel this frame recorded, whose accumulation the resolve row reads; `None` when it recorded none.
    resolve_pending: Option<Kernel>,
    /// What the path tracer draws the sky by.
    pub(super) sky_table: SkyTable,
    /// The rays that find a deferred frame's sun shadows and ambient occlusion.
    pub(super) occlusion: TracedOcclusionState,
}

impl TracedState {
    pub(super) fn new(limits: &wgpu::Limits) -> Self {
        Self {
            accumulation_limit: accumulation_limit(limits),
            ..Self::default()
        }
    }
}

/// The path tracer's running mean, set aside: what it holds, and the buffer it is in.
#[derive(Default)]
pub(super) struct TracedMean {
    accumulation: Accumulation,
    buffer: Option<AccumulationBuffer>,
}

/// What decides which passes a frame times: the drawn mode, the raster path while it rasters, and its anti-aliasing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FrameKind {
    pub(super) mode: RenderMode,
    pub(super) path: RasterPath,
    pub(super) temporal: bool,
    /// The scene has a particle emitter.
    pub(super) particles: bool,
    pub(super) reflections: bool,
    pub(super) fxaa: bool,
    /// The fog's volume is filled.
    pub(super) fog: bool,
    /// The frame shows the lit picture and no debug view.
    pub(super) lit: bool,
    /// Rays find a share of its light.
    pub(super) traced_shares: bool,
}

/// Whether a frame of `kind` records `pass`, with its other optional passes on.
pub(super) fn records(pass: TimedPass, kind: FrameKind) -> bool {
    if !kind.lit && belongs_to_light(pass) {
        return false;
    }
    match (kind.mode, pass) {
        (_, TimedPass::Fxaa) => kind.fxaa,
        (_, TimedPass::Temporal) => kind.temporal,
        (_, TimedPass::Particles) => kind.particles,
        (RenderMode::Raster, TimedPass::Reflections) => {
            kind.reflections && kind.path == RasterPath::Deferred
        }
        (_, TimedPass::FogVolume) => kind.fog,
        (_, TimedPass::TracedOcclusion) => kind.traced_shares,
        (RenderMode::Raster, TimedPass::Forward) => kind.path == RasterPath::Forward,
        (RenderMode::Raster, TimedPass::GBuffer | TimedPass::DeferredLighting) => {
            kind.path == RasterPath::Deferred
        }
        (RenderMode::Raster, pass) => !pass.is_traced(),
        (mode, TimedPass::RayTrace) => mode == RenderMode::RayTraced,
        (mode, TimedPass::PathTrace) => mode == RenderMode::PathTraced,
        (_, TimedPass::DrawCull | TimedPass::ShadowCascades) => kind.fog,
        (_, pass) => matches!(
            pass,
            TimedPass::Main
                | TimedPass::Histogram
                | TimedPass::ExposureReduce
                | TimedPass::Bloom
                | TimedPass::CloudShadow
                | TimedPass::Clouds
                | TimedPass::Tonemap
        ),
    }
}

/// Whether only a lit picture needs `pass`.
fn belongs_to_light(pass: TimedPass) -> bool {
    matches!(
        pass,
        TimedPass::Histogram
            | TimedPass::ExposureReduce
            | TimedPass::Bloom
            | TimedPass::Ssao
            | TimedPass::CloudShadow
            | TimedPass::Clouds
    )
}

/// Why a traced pick rasters while a debug view is on.
const DEBUG_VIEW_RASTERS: &str = "a debug view is drawn by the rasteriser";

impl ForwardRenderer {
    /// The scene the traced modes build from, the one [`Self::upload_scene`] took; kept until the next upload.
    pub fn set_trace_source(&mut self, scene: Arc<CpuScene>) {
        self.tracer.set_source(scene);
    }

    pub fn trace_status(&self) -> TraceStatus {
        self.tracer.status()
    }

    pub fn tracer(&self) -> &Tracer {
        &self.tracer
    }

    pub fn tracer_mut(&mut self) -> &mut Tracer {
        &mut self.tracer
    }

    /// What a frame draws: the picked traced mode once its scene is on the GPU and its accumulation fits, raster otherwise
    /// and under a debug view.
    pub fn drawn_mode(&self) -> RenderMode {
        if self.tracer.gpu_scene().is_some() && self.traced_fallback().is_none() {
            self.render_mode
        } else {
            RenderMode::Raster
        }
    }

    /// Why a traced pick whose scene is ready rasters anyway: a debug view is on, or this output's accumulation does not
    /// fit the device.
    pub fn traced_fallback(&self) -> Option<String> {
        if !self.render_mode.is_traced() || self.tracer.gpu_scene().is_none() {
            return None;
        }
        if self.debug_view.is_on() {
            return Some(DEBUG_VIEW_RASTERS.to_owned());
        }
        accumulation_bytes(self.targets.size, 1, self.traced.accumulation_limit).err()
    }

    /// Whether a path-traced frame's mean goes through the denoiser, whose pictures the device must hold as well.
    pub fn denoises(&self) -> bool {
        let limit = self.traced.accumulation_limit;
        self.trace_settings.denoise
            && accumulation_bytes(self.targets.size, PICTURES, limit).is_ok()
    }

    /// Lowers the accumulation limit below the device's, so a test can refuse an output without a huge one.
    #[doc(hidden)]
    pub fn cap_accumulation_bytes(&mut self, bytes: u64) {
        self.traced.accumulation_limit = self.traced.accumulation_limit.min(bytes);
    }

    /// Samples per pixel in the path tracer's running mean; 0 in any other mode.
    pub fn accumulated_samples(&self) -> u64 {
        self.traced.accumulation.samples()
    }

    /// A shader reload's kernels, resolve and sky; the mean starts over, since it was traced by the old kernel.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn replace_traced_pipelines(
        &mut self,
        passes: TracedPasses,
        sky: wgpu::RenderPipeline,
    ) {
        self.traced.passes = Some(passes);
        self.traced.sky = Some(sky);
        self.traced.accumulation.reset();
    }

    /// Whether the traced kernel for `mode` has been built in its small and its full form, for the tests.
    #[doc(hidden)]
    pub fn traced_kernel_compiled(&self, mode: RenderMode) -> [bool; 2] {
        let kernel = match mode {
            RenderMode::PathTraced => Kernel::Path,
            _ => Kernel::Ray,
        };
        self.traced
            .passes
            .as_ref()
            .map_or([false; 2], |passes| passes.is_compiled(kernel))
    }

    /// On a switch of mode or raster path, the profiler drops the passes the new frames do not record, at once.
    pub(super) fn forget_timings_of_another_frame(&mut self) {
        let mode = self.drawn_mode();
        let kind = FrameKind {
            mode,
            path: if mode.is_traced() {
                RasterPath::Forward
            } else {
                self.raster_path
            },
            temporal: self.temporal_runs(),
            particles: self.shows_particles(),
            reflections: self.frame_reflections().is_some(),
            fxaa: self.fxaa_filters(mode.is_traced()),
            fog: self.fog_is_shadowed(),
            lit: !self.debug_view.is_on(),
            traced_shares: self.traced_shares().any(),
        };
        if self.traced.timed_as.replace(kind) == Some(kind) {
            return;
        }
        self.gpu_timing.forget(|pass| records(pass, kind));
    }

    /// Starts the path tracer's mean over: the hook for anything that changes what it traces in place.
    pub fn reset_accumulation(&mut self) {
        self.traced.accumulation.reset();
    }

    /// Sets the path tracer's mean aside for `mean`; the next frame goes on from that one.
    pub(super) fn exchange_traced_mean(
        &mut self,
        device: &wgpu::Device,
        mean: TracedMean,
    ) -> TracedMean {
        let traced = &mut self.traced;
        TracedMean {
            accumulation: std::mem::replace(&mut traced.accumulation, mean.accumulation),
            buffer: traced
                .passes
                .as_mut()
                .and_then(|passes| passes.exchange_accumulation(device, mean.buffer)),
        }
    }

    /// Before the frame's graph records: a frame other than a path-traced one drops the mean, a refused one says why.
    pub(super) fn prepare_traced(&mut self) {
        let mode = self.drawn_mode();
        if mode != RenderMode::PathTraced {
            // The ray tracer writes the same buffer, and a raster frame may outlive the scene it held.
            self.traced.accumulation.reset();
        }
        if !mode.is_traced() {
            self.log_traced_fallback();
        }
    }

    /// Traces this frame into the HDR target; the frame graph records it only once a traced mode is ready.
    pub(super) fn encode_traced(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        view: &FrameView,
    ) {
        let mode = self.drawn_mode();
        self.sync_animated_instances(gpu);
        let settings = TraceSettings {
            denoise: mode == RenderMode::PathTraced && self.denoises(),
            ..self.trace_settings.clamped()
        };
        let (kernel, timed, dispatches, added) = self.plan_traced_frame(mode, settings, view);
        self.follow_sky(gpu, mode, settings);
        let uniforms = self.trace_uniforms(view, settings);
        let denoise = settings.denoise.then(|| DenoiseFrame {
            view: self.traced.accumulation.view(),
            samples: self.traced.accumulation.samples() + u64::from(added),
        });
        let work = (dispatches.as_slice(), denoise);
        let encoded = self.encode_traced_kernel(gpu, encoder, (kernel, timed), uniforms, work);
        self.traced.resolve_pending = encoded.then_some(kernel);
        if !encoded {
            return;
        }
        if kernel == Kernel::Path {
            self.traced.accumulation.add(u64::from(added));
        }
        // No raster pass ran, so none reports what it drew, as in the C++ engine's traced frames.
        self.forget_raster_culling();
    }

    /// The kernel, its timed pass, its dispatches and the samples they add; a path-traced frame adds to the samples its
    /// history kept, and none once it holds the target: its resolve shows the finished mean.
    fn plan_traced_frame(
        &mut self,
        mode: RenderMode,
        settings: TraceSettings,
        view: &FrameView,
    ) -> (Kernel, TimedPass, Vec<TraceDispatch>, u32) {
        let size = (view.width, view.height);
        if mode == RenderMode::RayTraced {
            return (Kernel::Ray, TimedPass::RayTrace, plan(size, 1, 1, 0), 1);
        }
        let key = AccumulationKey {
            view_proj: view.view_proj,
            eye: view.eye,
            size,
            light_dir: self.light_dir_ambient.truncate(),
            light_color_intensity: self.sun_light(),
            sun_tan_radius: self.sun_tan_radius(),
            sky_light: self.sky_light(),
            settings: settings.traced(),
            scene: self.tracer.generation(),
            lights: self.lights.fingerprint(),
            environment: self.ibl.generation,
            sky: (self.sky.generation(), self.sky_mode() as u32),
            clouds: cloud_shadow_shape(&self.clouds),
            fog: view.fog,
        };
        let accumulated = self.traced.accumulation.begin(key);
        let samples = frame_samples(
            settings.samples_per_pixel,
            accumulated,
            settings.target_samples,
        );
        let mut dispatches = Vec::new();
        if samples > 0 {
            dispatches = plan(size, samples, settings.max_bounces, accumulated);
        }
        for dispatch in &mut dispatches {
            dispatch.clamp_sample = settings.clamp_sample;
        }
        (Kernel::Path, TimedPass::PathTrace, dispatches, samples)
    }

    /// The camera, the sun, the punctual lights, the environment and the furnace as both kernels read them.
    fn trace_uniforms(&self, view: &FrameView, settings: TraceSettings) -> TraceFrameUniforms {
        let light = self.light_dir_ambient.truncate().normalize_or(Vec3::Y);
        let colour = self.sun_light();
        TraceFrameUniforms {
            size: [
                view.width,
                view.height,
                settings.max_bounces,
                if settings.denoise {
                    self.traced.accumulation.view().stream()
                } else {
                    0
                },
            ],
            inv_view_proj: view.view_proj.inverse().to_cols_array_2d(),
            light_dir: [light.x, light.y, light.z, self.light_color_intensity.w],
            light_radiance: (colour.truncate() * colour.w)
                .extend(self.sky_light())
                .to_array(),
            furnace: settings.furnace.map_or([0.0; 4], |furnace| {
                [furnace.radiance, furnace.metallic, furnace.roughness, 1.0]
            }),
            view_proj: view.view_proj.to_cols_array_2d(),
            lights: [
                self.lights.punctual_count,
                u32::from(self.environment_enabled()),
                self.environment()
                    .map_or(0, |e| e.max_prefiltered_mip() as u32),
                self.sky_mode() as u32,
            ],
            sky_turn: [
                self.sky_yaw(),
                self.sun_tan_radius(),
                self.traced.sky_table.edge() as f32,
                f32::from(u8::from(self.draws_emitters(settings))),
            ],
            sky_ground: self.sky_ground().extend(0.0).to_array(),
            cloud_shadow_gate: [
                f32::from(u8::from(self.cloud_shadow_gate())),
                settings.lens_radius,
                settings.focus_distance,
                self.mip_bias().exp2(),
            ],
            cloud_params: self.clouds.params_at(self.cloud_time_seconds),
            fog: view.fog,
            seen: self.sky_visibility_uniforms(),
        }
    }

    /// Whether this frame's paths draw the scene's glowing triangles; a furnace's surfaces do not glow.
    fn draws_emitters(&self, settings: TraceSettings) -> bool {
        settings.sample_emitters
            && settings.furnace.is_none()
            && self.tracer.cpu_scene().is_some_and(TraceScene::glows)
    }

    /// The raster's ambient scale for the sky's light, so a path is lit as the raster's ambient term is.
    pub(super) fn sky_light(&self) -> f32 {
        let environment = if self.environment_enabled() {
            self.ibl_intensity
        } else {
            1.0
        };
        self.light_dir_ambient.w * environment
    }

    /// Records the kernel; false when this output's accumulation does not fit the device.
    fn encode_traced_kernel(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        (kernel, timed): (Kernel, TimedPass),
        uniforms: TraceFrameUniforms,
        work: (&[TraceDispatch], Option<DenoiseFrame>),
    ) -> bool {
        // Taken out while it records, as it borrows the rest of the renderer.
        let mut passes = self
            .traced
            .passes
            .take()
            .unwrap_or_else(|| TracedPasses::new(&gpu.device));
        let recorded =
            self.record_traced_kernel(gpu, encoder, &mut passes, (kernel, timed), uniforms, work);
        self.traced.passes = Some(passes);
        recorded
    }

    fn record_traced_kernel(
        &self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        passes: &mut TracedPasses,
        (kernel, timed): (Kernel, TimedPass),
        uniforms: TraceFrameUniforms,
        work: (&[TraceDispatch], Option<DenoiseFrame>),
    ) -> bool {
        let Some(scene) = self.tracer.gpu_scene() else {
            return false;
        };
        let ibl = &self.ibl;
        let (irradiance, prefiltered) = self
            .environment()
            .map_or((&ibl.fallback.irradiance, &ibl.fallback.prefiltered), |e| {
                (e.irradiance_view(), e.prefiltered_view())
            });
        let lights = TraceLights {
            punctual: &self.lights.storage_buffer,
            skybox: self.sky.cube_view(),
            irradiance,
            prefiltered,
            brdf_lut: ibl
                .brdf_lut
                .as_ref()
                .map_or(&ibl.fallback.brdf_lut, |lut| lut.view()),
            ibl_sampler: &ibl.fallback.sampler,
            cloud_shadow: self.cloud_pass.shadow_view(),
            sky_view: self.sky.sky_view(),
            fog_volume: self.fog_pass.view(),
            sky_visibility: &self.sky_visibility_grid.view,
            sky_table: self
                .traced
                .sky_table
                .view()
                .unwrap_or(&self.sky.no_sky_view),
        };
        let frame = TracedFrame {
            kernel,
            scene,
            lights,
            uniforms,
            dispatches: work.0,
            denoise: work.1,
        };
        if let Err(why) = passes.encode(gpu, encoder, &frame, self.gpu_timing.scope(timed)) {
            log::error!("tracer: {why}, although the drawn mode said it fits");
            return false;
        }
        true
    }

    /// The accumulation this frame's kernel wrote into the HDR target and the primary hit's depth, closing its scope.
    pub(super) fn encode_trace_resolve(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
    ) {
        let traced = &mut self.traced;
        let (Some(kernel), Some(passes)) = (traced.resolve_pending.take(), traced.passes.as_ref())
        else {
            return;
        };
        let (sky_res, lines) = (&self.sky, &self.aids.lines);
        // The C++ ray-traced mode shows the sky pass where its rays miss; the path tracer keeps its own sky, as in C++.
        let sky_pipeline = (kernel == Kernel::Ray).then(|| {
            &*traced.sky.get_or_insert_with(|| {
                sky::sky_pipeline(&gpu.device, &sky_res.shader, &sky_res.pipeline_layout, 1)
            })
        });
        let draw_sky_and_lines = |pass: &mut wgpu::RenderPass<'_>| {
            if let Some(pipeline) = sky_pipeline {
                sky_res.draw_with(pass, pipeline);
            }
            lines.draw(pass, 1);
        };
        let resolve = TraceResolve {
            hdr_view: self.targets.view(Resource::HdrColor),
            depth_view: self.targets.view(Resource::Depth),
            after_resolve: &draw_sky_and_lines,
        };
        let timed = match kernel {
            Kernel::Ray => TimedPass::RayTrace,
            Kernel::Path => TimedPass::PathTrace,
        };
        passes.encode_resolve(encoder, &resolve, self.gpu_timing.scope(timed));
    }

    /// Logs once per output size that a traced pick rasters because its accumulation does not fit.
    fn log_traced_fallback(&mut self) {
        // A debug view is the user's own pick, which the editor explains.
        if self.debug_view.is_on() {
            return;
        }
        let Some(why) = self.traced_fallback() else {
            return;
        };
        let size = self.targets.size;
        if self.traced.refused.replace(size) != Some(size) {
            log::warn!("tracer: {why}; the frame rasters");
        }
    }

    /// Moves the traced scene's animated instances to the poses the raster draws and re-poses its skins and morphs.
    pub(super) fn sync_animated_instances(&mut self, gpu: &GpuContext) {
        if !self.has_animations() {
            return;
        }
        let transforms: Vec<Mat4> = self.primitives.iter().map(|p| p.model).collect();
        let (generation, synced) = &self.traced.synced;
        if *generation != self.tracer.generation() || *synced != transforms {
            self.tracer.set_primitive_transforms(gpu, &transforms);
        }
        let weights: Vec<&[f32]> = self
            .primitives
            .iter()
            .map(|p| p.morph_weights.as_slice())
            .collect();
        self.tracer
            .pose_deformed(gpu, self.animation.animator.world(), &weights);
        self.traced.synced = (self.tracer.generation(), transforms);
    }
}
