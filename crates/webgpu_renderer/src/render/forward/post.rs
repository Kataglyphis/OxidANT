//! The post chain: SSAO before the pass that lights the scene, then the temporal mean, histogram exposure, bloom and the
//! tonemap.

use std::sync::atomic::{AtomicU64, Ordering};

use kataglyphis_assets::color_lut::ColorLut;

use super::cloud_pass::placeholder;
use super::frame::FrameView;
use super::scene_behind::SceneBehind;
use super::{ForwardRenderer, RasterPath, HDR_FORMAT};
use crate::context::GpuContext;
use crate::render::bloom::{BloomInputs, BloomPass, BloomTargets};
use crate::render::gpu_timing::TimedPass;
use crate::render::graph::Resource;
use crate::render::histogram::{ExposureSettings, HistogramPass};
use crate::render::motion::MotionPass;
use crate::render::reflections::{
    drawable, ReflectionLevels, ReflectionSettings, ReflectionTargets,
};
use crate::render::ssao::{SsaoPass, SsaoTargets};
use crate::render::temporal::{TemporalPass, TemporalTargets};
use crate::render::tonemap::{color_table, DisplaySettings, TonemapPass};

pub(super) struct PostChain {
    /// The lit picture that glass is drawn over.
    pub(super) scene_behind: SceneBehind,
    pub(super) bloom: BloomPass,
    pub(super) ssao: SsaoPass,
    /// The pyramids the deferred path's reflections read.
    pub(super) reflections: ReflectionLevels,
    pub(super) temporal: TemporalPass,
    /// What moved by itself, for the temporal mean.
    pub(super) motion: MotionPass,
    pub(super) histogram: HistogramPass,
    /// What the tonemap samples for bloom on a frame without it, whose bloom strength is zero, and the temporal mean for the
    /// motion of one where nothing moved.
    no_bloom: wgpu::TextureView,
    /// The loaded colour table and its size, 0 for the single texel no frame reads.
    table: (wgpu::TextureView, u32),
    /// The passes must rebind to the current targets before the next frame.
    pub(super) rebuild_needed: bool,
    /// Names the current HDR, bloom, AO and exposure set; unique across renderers.
    inputs_id: u64,
}

/// A fresh id per rebuilt input set, so no tonemap mistakes another renderer's set for its own.
fn next_inputs_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

fn table_view(table: &wgpu::Texture) -> wgpu::TextureView {
    table.create_view(&wgpu::TextureViewDescriptor::default())
}

impl PostChain {
    /// The histogram binds the HDR target the first frame's graph allocates.
    pub(super) fn new(gpu: &GpuContext) -> Self {
        Self {
            scene_behind: SceneBehind::new(&gpu.device),
            bloom: BloomPass::new(gpu),
            ssao: SsaoPass::new(gpu),
            reflections: ReflectionLevels::new(gpu),
            temporal: TemporalPass::new(gpu),
            motion: MotionPass::new(gpu),
            histogram: HistogramPass::new(gpu),
            no_bloom: placeholder(&gpu.device, "bloom_placeholder", HDR_FORMAT),
            table: (table_view(&color_table(&gpu.device, 1)), 0),
            rebuild_needed: true,
            inputs_id: 0,
        }
    }
}

impl ForwardRenderer {
    /// Rebinds bloom, SSAO and the temporal mean to this frame's targets after the pool moved any of them, or lets them go
    /// without their rows.
    pub(super) fn rebuild_post_inputs(&mut self, gpu: &GpuContext) {
        if !self.post.rebuild_needed {
            return;
        }
        let (post, targets) = (&mut self.post, &self.targets);
        let clouds = self.cloud_pass.composite(targets.get(Resource::CloudColor));
        let resolved = targets
            .texture(Resource::Smoothed)
            .ok()
            .zip(targets.get(Resource::Smoothed));
        let temporal = resolved.map(|resolved| TemporalTargets {
            scene: targets.view(Resource::HdrColor),
            samples: targets
                .get(Resource::HdrMsaa)
                .filter(|_| targets.keeps_samples),
            depth: targets.view(Resource::Depth),
            clouds,
            motion: targets.get(Resource::Motion).unwrap_or(&post.no_bloom),
            exposure: post.histogram.exposure_buffer(),
            resolved,
        });
        post.temporal.bind(&gpu.device, temporal);
        let inputs = BloomInputs {
            hdr: targets.picture(),
            exposure: post.histogram.exposure_buffer(),
            cloud: clouds,
        };
        let bloom = targets
            .get(Resource::Bloom)
            .zip(targets.get(Resource::BloomScratch))
            .map(|(output, scratch)| BloomTargets { output, scratch });
        post.bloom.bind(&gpu.device, inputs, bloom);
        // The forward path's prepass depth, else the G-buffer pass's: either way the depth before any lighting.
        let depth = targets
            .get(Resource::PrepassDepth)
            .unwrap_or_else(|| targets.view(Resource::Depth));
        let ssao = targets
            .get(Resource::AmbientRaw)
            .zip(targets.get(Resource::Ambient))
            .map(|(raw, blurred)| SsaoTargets {
                depth,
                raw,
                blurred,
                way: targets
                    .get(Resource::HiddenWayRaw)
                    .zip(targets.get(Resource::HiddenWay)),
            });
        post.ssao.bind(&gpu.device, ssao);
        let pyramids = targets
            .texture(Resource::NearestDepths)
            .ok()
            .zip(targets.texture(Resource::LitLevels).ok())
            .map(|(nearest_depths, lit_levels)| ReflectionTargets {
                depth: targets.view(Resource::Depth),
                lit: targets.view(Resource::HdrColor),
                nearest_depths,
                lit_levels,
            });
        post.reflections.bind(&gpu.device, pyramids);
        let inputs = [
            Resource::Ambient,
            Resource::HiddenWay,
            Resource::SceneBehind,
        ];
        self.frame.bind_inputs(
            &gpu.device,
            inputs.map(|input| targets.get(input)),
            self.traced.occlusion.shares(),
            self.cloud_pass.shadow_view(),
            self.fog_pass.view(),
        );
        // The cascades' bundles bind group 2, which now names another texture.
        self.shadow.caster_bundles = None;
        post.inputs_id = next_inputs_id();
        post.rebuild_needed = false;
    }

    /// Binds `tonemap` to the current HDR and bloom outputs unless it samples them already, and to the reloaded WGSL.
    /// Per pass, not per rebuild: every pass a host renders with must follow a rebuild.
    pub(super) fn bind_tonemap_inputs(&self, gpu: &GpuContext, tonemap: &mut TonemapPass) {
        tonemap.use_shaders(gpu, &self.tonemap_shaders);
        let post = &self.post;
        if tonemap.bound_inputs == Some(post.inputs_id) {
            return;
        }
        tonemap.set_input(
            gpu,
            self.targets.picture(),
            self.targets.get(Resource::Bloom).unwrap_or(&post.no_bloom),
            post.histogram.exposure_buffer(),
            self.cloud_view(),
            &post.table.0,
        );
        tonemap.bound_inputs = Some(post.inputs_id);
    }

    /// The SSAO strength this frame's lit passes apply: zero on a traced frame, which runs no SSAO.
    pub(super) fn frame_ssao_strength(&self) -> f32 {
        if self.drawn_mode().is_traced() {
            0.0
        } else {
            self.ssao_strength.max(0.0)
        }
    }

    /// Whether this frame's sky light comes by SSAO's bent normals; rays that find the occlusion tell no way.
    pub(super) fn frame_bent_normals(&self) -> bool {
        self.bent_normals && self.frame_ssao_strength() > 0.0 && !self.traced_shares().sky
    }

    /// How this frame's surfaces mirror the picture; `None` on a frame that is not the deferred path's lit picture.
    pub(super) fn frame_reflections(&self) -> Option<ReflectionSettings> {
        let lit = !self.debug_view.is_on() && !self.drawn_mode().is_traced();
        let deferred = lit && self.raster_path == RasterPath::Deferred;
        let settings = drawable(self.reflections);
        (deferred && settings.enabled).then_some(settings)
    }

    /// How far off a contact shadow's caster may stand this frame, in scene units; 0 without them, and where rays find them.
    pub(super) fn contact_reach(&self) -> f32 {
        let shadows = self.shadows.sanitized();
        let by_rays = self.drawn_mode().is_traced() || self.traced_shares().sun;
        if shadows.enabled && !by_rays {
            shadows.contact
        } else {
            0.0
        }
    }

    /// This frame's bloom mix, display transform and the exposure mode the reduce pass applies.
    pub(super) fn write_post_settings(&self, gpu: &GpuContext, tonemap: &TonemapPass) {
        let display = DisplaySettings {
            tonemapper: self.tonemapper,
            dither: self.dither,
            table: (self.post.table.1, self.color_table_strength),
            plain: self.debug_view.is_on(),
        };
        // A temporal mean holds the clouds already.
        let clouds = self.clouds_show() && !self.temporal_runs();
        tonemap.set_params(&gpu.queue, self.bloom_strength, clouds, display);
        self.post.bloom.set_clouds(&gpu.queue, clouds);
        self.post.histogram.set_exposure_settings(
            &gpu.queue,
            ExposureSettings {
                delta_time_seconds: self.frame_delta_seconds.max(0.0),
                speed: self.auto_exposure_speed,
                auto_enabled: self.auto_exposure,
                manual_ev: self.exposure_ev,
            },
        );
    }

    /// Grades every picture with `table` from the next frame on, or with none.
    pub fn set_color_table(&mut self, gpu: &GpuContext, table: Option<&ColorLut>) {
        let size = table.map_or(0, |table| table.size);
        let texture = color_table(&gpu.device, size.max(1));
        if let Some(table) = table {
            gpu.queue.write_texture(
                texture.as_image_copy(),
                bytemuck::cast_slice(&table.texels),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(size * 16),
                    rows_per_image: Some(size),
                },
                texture.size(),
            );
        }
        self.post.table = (table_view(&texture), size);
        // Every tonemap pass binds the new table before its next draw.
        self.post.inputs_id = next_inputs_id();
    }

    /// Whether a colour table is loaded.
    pub fn color_table_loaded(&self) -> bool {
        self.post.table.1 > 0
    }

    /// Drops the adapted exposure back to `exposure_ev`; `upload_scene` does it on every scene change.
    pub fn reset_exposure(&self, gpu: &GpuContext) {
        self.post
            .histogram
            .reset_exposure(&gpu.queue, self.exposure_ev);
    }

    /// The EV auto exposure settled on a few frames ago, `None` while it is off or before the first readback.
    pub fn adapted_ev(&self) -> Option<f32> {
        self.post.histogram.adapted_ev()
    }

    /// The exposure state the tonemap reads, as (adapted EV, target EV); stalls, so tests only.
    #[doc(hidden)]
    pub fn read_exposure(&self, gpu: &GpuContext) -> (f32, f32) {
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("exposure_readback_encoder"),
            });
        self.post.histogram.encode_exposure_readback(&mut encoder);
        gpu.queue.submit(Some(encoder.finish()));
        self.post.histogram.read_back_exposure(gpu)
    }

    /// The frame graph adds the row only above zero strength: at zero the tonemap provably ignores the output.
    pub(super) fn encode_bloom(&self, encoder: &mut wgpu::CommandEncoder) {
        self.post
            .bloom
            .encode(encoder, self.gpu_timing.scope(TimedPass::Bloom));
    }

    /// The frame graph adds the row only on a raster frame with SSAO or contact shadows; the forward path draws its depth first.
    pub(super) fn encode_ssao(&self, encoder: &mut wgpu::CommandEncoder, view: &FrameView) {
        let scope = self.gpu_timing.scope(TimedPass::Ssao);
        if self.targets.get(Resource::PrepassDepth).is_some() {
            self.encode_depth_prepass(encoder, view, scope.render_writes(0, 3));
            self.post.ssao.encode(encoder, scope, (1, 3));
        } else {
            self.post.ssao.encode(encoder, scope, (0, 2));
        }
    }

    /// The histogram of every pixel of the picture, which only auto exposure reads.
    pub(super) fn encode_histogram(&self, encoder: &mut wgpu::CommandEncoder) {
        let picture = self.targets.picture().texture();
        self.post.histogram.encode(
            encoder,
            picture.width(),
            picture.height(),
            self.gpu_timing.scope(TimedPass::Histogram),
        );
    }

    /// Every frame: manual mode copies its EV into the one buffer the tonemap reads.
    pub(super) fn encode_exposure_reduce(&self, encoder: &mut wgpu::CommandEncoder) {
        self.post
            .histogram
            .encode_reduce(encoder, self.gpu_timing.scope(TimedPass::ExposureReduce));
    }

    /// ACES over HDR and bloom into `output_view`, or into FXAA's input when the frame's graph backs one.
    pub(super) fn encode_tonemap(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        tonemap: &TonemapPass,
        output_view: &wgpu::TextureView,
    ) {
        let target = self
            .targets
            .get(Resource::Tonemapped)
            .unwrap_or(output_view);
        tonemap.render(encoder, target, self.gpu_timing.scope(TimedPass::Tonemap));
    }

    /// Binds FXAA's input to the pool's intermediate on a frame that filters, and lets it go on one that does not.
    pub(super) fn prepare_fxaa(&self, gpu: &GpuContext, tonemap: &mut TonemapPass) {
        match self.targets.get(Resource::Tonemapped) {
            Some(input) => {
                let (width, height) = self.targets.output_size;
                tonemap.prepare_fxaa(gpu, input, width, height);
            }
            None => tonemap.release_fxaa(),
        }
    }

    /// FXAA over the tonemapped frame into `output_view`.
    pub(super) fn encode_fxaa(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        tonemap: &TonemapPass,
        output_view: &wgpu::TextureView,
    ) {
        tonemap.render_fxaa(encoder, output_view, self.gpu_timing.scope(TimedPass::Fxaa));
    }

    /// Whether the frame [`Self::drawn_mode`] draws runs FXAA.
    pub fn fxaa_runs(&self) -> bool {
        self.fxaa_filters(self.drawn_mode().is_traced())
    }

    /// Whether this frame runs FXAA; `traced` when it was traced rather than rastered. A temporal mean's edges are smooth
    /// already, and FXAA would only blur its texture; a debug view's pixels keep their codes.
    pub(super) fn fxaa_filters(&self, traced: bool) -> bool {
        let deferred = !traced && self.raster_path == RasterPath::Deferred;
        !self.debug_view.is_on() && !self.temporal_runs() && self.fxaa.filters(deferred)
    }
}
