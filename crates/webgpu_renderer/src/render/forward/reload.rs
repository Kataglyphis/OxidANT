//! F5: every pass rebuilt from new WGSL inside one validation scope; a refused reload keeps the old pipelines.

use std::sync::atomic::{AtomicU64, Ordering};

use super::cloud_pass::CloudPipelines;
use super::debug_lines::LinePipelines;
use super::deferred::DeferredResources;
use super::fog::FogPipeline;
use super::main_pass::{self, ForwardPipelineSet};
use super::outline::OutlinePipelines;
use super::scene_behind::BehindPipelines;
use super::wireframe::WirePipelines;
use super::{shadow, sky, ForwardRenderer};
use crate::context::GpuContext;
use crate::render::bloom::BloomPipelines;
use crate::render::fxaa::FxaaPass;
use crate::render::histogram::HistogramPipelines;
use crate::render::particles::{ParticlePipelines, ParticleSources};
use crate::render::reflections::ReflectionPipelines;
use crate::render::ssao::SsaoPipelines;
use crate::render::temporal::TemporalPipelines;
use crate::render::tonemap::{TonemapPass, TonemapShaders};
use crate::render::traced_occlusion::{OcclusionPasses, OcclusionSources};
use crate::render::tracer::modes::{TracedPasses, TracedSources};

/// The WGSL a shader reload rebuilds every pass of the frame from.
#[derive(Clone, Copy, Debug)]
pub struct ShaderSources<'a> {
    pub forward: &'a str,
    pub sky: &'a str,
    pub cloud_march: &'a str,
    pub cloud_noise: &'a str,
    pub fog_volume: &'a str,
    /// Both traced modes' kernels.
    pub traced: &'a str,
    pub trace_resolve: &'a str,
    /// The path tracer's denoiser.
    pub denoise_passes: &'a str,
    /// The deferred path's traced shadows and ambient occlusion.
    pub occlusion_rays: &'a str,
    pub occlusion_passes: &'a str,
    /// The tonemap with the cloud composite.
    pub tonemap: &'a str,
    pub fxaa: &'a str,
    pub bloom: &'a str,
    pub ssao: &'a str,
    /// The pyramids under the deferred path's reflections, which `forward` holds.
    pub reflection_levels: &'a str,
    pub taa: &'a str,
    pub motion: &'a str,
    /// The particles' step and sort, and their sprites.
    pub particles_simulate: &'a str,
    pub particles_sprites: &'a str,
    pub histogram: &'a str,
    pub depth_resolve: &'a str,
    /// The picture transmissive surfaces show.
    pub scene_behind: &'a str,
    pub debug_lines: &'a str,
    pub outline: &'a str,
}

impl ShaderSources<'static> {
    /// The files under `src/shaders/`, in field order, as a hot reload watches them.
    pub const FILES: [&'static str; 24] = [
        "forward.wgsl",
        "sky.wgsl",
        "cloud_march.wgsl",
        "cloud_noise.wgsl",
        "fog_volume.wgsl",
        "traced.wgsl",
        "trace_resolve.wgsl",
        "denoise_passes.wgsl",
        "occlusion_rays.wgsl",
        "occlusion_passes.wgsl",
        "tonemap.wgsl",
        "fxaa.wgsl",
        "bloom.wgsl",
        "ssao.wgsl",
        "reflection_levels.wgsl",
        "taa.wgsl",
        "motion.wgsl",
        "particles_simulate.wgsl",
        "particles_sprites.wgsl",
        "histogram.wgsl",
        "depth_resolve.wgsl",
        "scene_behind.wgsl",
        "debug_lines.wgsl",
        "outline.wgsl",
    ];

    /// The WGSL this crate was built with.
    pub fn shipped() -> Self {
        let traced = TracedSources::shipped();
        let occlusion = OcclusionSources::shipped();
        let particles = ParticleSources::shipped();
        Self {
            forward: include_str!("../../shaders/forward.wgsl"),
            sky: include_str!("../../shaders/sky.wgsl"),
            cloud_march: include_str!("../../shaders/cloud_march.wgsl"),
            cloud_noise: include_str!("../../shaders/cloud_noise.wgsl"),
            fog_volume: include_str!("../../shaders/fog_volume.wgsl"),
            traced: traced.traced,
            trace_resolve: traced.resolve,
            denoise_passes: traced.denoise,
            occlusion_rays: occlusion.rays,
            occlusion_passes: occlusion.passes,
            tonemap: include_str!("../../shaders/tonemap.wgsl"),
            fxaa: include_str!("../../shaders/fxaa.wgsl"),
            bloom: include_str!("../../shaders/bloom.wgsl"),
            ssao: include_str!("../../shaders/ssao.wgsl"),
            reflection_levels: include_str!("../../shaders/reflection_levels.wgsl"),
            taa: include_str!("../../shaders/taa.wgsl"),
            motion: include_str!("../../shaders/motion.wgsl"),
            particles_simulate: particles.simulate,
            particles_sprites: particles.sprites,
            histogram: include_str!("../../shaders/histogram.wgsl"),
            depth_resolve: include_str!("../../shaders/depth_resolve.wgsl"),
            scene_behind: include_str!("../../shaders/scene_behind.wgsl"),
            debug_lines: include_str!("../../shaders/debug_lines.wgsl"),
            outline: include_str!("../../shaders/outline.wgsl"),
        }
    }
}

impl<'a> ShaderSources<'a> {
    /// The sources of [`ShaderSources::FILES`], read in that order.
    pub fn from_files(files: &'a [String; 24]) -> Self {
        let [forward, sky, cloud_march, cloud_noise, fog_volume, traced, trace_resolve, denoise_passes, occlusion_rays, occlusion_passes, tonemap, fxaa, bloom, ssao, reflection_levels, taa, motion, particles_simulate, particles_sprites, histogram, depth_resolve, scene_behind, debug_lines, outline] =
            files.each_ref().map(String::as_str);
        Self {
            forward,
            sky,
            cloud_march,
            cloud_noise,
            fog_volume,
            traced,
            trace_resolve,
            denoise_passes,
            occlusion_rays,
            occlusion_passes,
            tonemap,
            fxaa,
            bloom,
            ssao,
            reflection_levels,
            taa,
            motion,
            particles_simulate,
            particles_sprites,
            histogram,
            depth_resolve,
            scene_behind,
            debug_lines,
            outline,
        }
    }
}

/// A fresh id per accepted tonemap reload; 0 is the shipped pair.
fn next_tonemap_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The scene, shadow, sky, deferred, cloud, fog and traced pipelines of a reload, compiled but not yet in use.
struct SceneReload {
    shader: wgpu::ShaderModule,
    sky_shader: wgpu::ShaderModule,
    upright: ForwardPipelineSet,
    prepass: ForwardPipelineSet,
    wires: WirePipelines,
    lines: LinePipelines,
    outline: OutlinePipelines,
    shadow: shadow::ShadowPipelines,
    sky: wgpu::RenderPipeline,
    deferred: DeferredResources,
    clouds: CloudPipelines,
    fog: FogPipeline,
    traced: TracedPasses,
    occlusion: OcclusionPasses,
    traced_sky: wgpu::RenderPipeline,
}

/// The post chain's pipelines of a reload: the tonemap pair as WGSL every tonemap pass rebuilds from.
struct PostReload {
    tonemap: TonemapShaders,
    bloom: BloomPipelines,
    ssao: SsaoPipelines,
    reflections: ReflectionPipelines,
    temporal: TemporalPipelines,
    motion: wgpu::RenderPipeline,
    particles: ParticlePipelines,
    histogram: HistogramPipelines,
    depth_resolve: wgpu::RenderPipeline,
    scene_behind: BehindPipelines,
}

impl ForwardRenderer {
    /// Rebuilds every pass from new WGSL; invalid shaders keep the old pipelines, the tonemap's included.
    pub fn reload_shaders(
        &mut self,
        gpu: &GpuContext,
        sources: &ShaderSources<'_>,
    ) -> anyhow::Result<()> {
        let error_scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let scene = self.compile_scene(&gpu.device, sources);
        let post = self.compile_post(gpu, sources);
        if let Some(err) = pollster::block_on(error_scope.pop()) {
            anyhow::bail!("shader reload rejected: {err}");
        }
        self.install_scene(&gpu.device, scene);
        self.install_post(post);
        Ok(())
    }

    fn compile_scene(&self, device: &wgpu::Device, sources: &ShaderSources<'_>) -> SceneReload {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("forward_shader_reloaded"),
            source: wgpu::ShaderSource::Wgsl(sources.forward.into()),
        });
        let sky_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sky_shader_reloaded"),
            source: wgpu::ShaderSource::Wgsl(sources.sky.into()),
        });
        let upright = main_pass::create_forward_pipeline_set(
            device,
            &shader,
            &self.main.layout,
            wgpu::FrontFace::Ccw,
            Default::default(),
        );
        let prepass = main_pass::create_prepass_pipeline_set(
            device,
            &shader,
            &self.main.layout,
            wgpu::FrontFace::Ccw,
        );
        // Even before a wireframe was drawn: its pipelines are built lazily, outside any error scope.
        let wires = WirePipelines::new(device, &shader, &self.main.layout);
        let lines = LinePipelines::new(device, sources.debug_lines);
        // Its first picture may have another format, for which the line alone is built again.
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let layouts = self.shadow.caster_layouts();
        let outline = OutlinePipelines::new(device, &shader, layouts, sources.outline, format);
        let shadow = shadow::ShadowPipelines::new(
            device,
            &shader,
            &self.shadow.pipeline_layout,
            &self.shadow.masked_pipeline_layout,
        );
        let sky = sky::create_sky_pipeline(device, &sky_shader, &self.sky.pipeline_layout);
        // Even before deferred first runs: its pipelines are built lazily, outside any error scope.
        let mut deferred = self.build_deferred(device, &shader, &sky_shader);
        self.build_reflections(device, &shader, &mut deferred);
        // Even with clouds off: a cloud shader that cannot build is refused now, not on the first cloud frame.
        let clouds = CloudPipelines::new(device, sources.cloud_march, sources.cloud_noise);
        let fog = FogPipeline::new(device, sources.fog_volume);
        // Both kernels now, as for deferred: each otherwise compiles on its mode's first frame, outside any scope.
        let traced = TracedPasses::compiled(
            device,
            TracedSources {
                traced: sources.traced,
                resolve: sources.trace_resolve,
                denoise: sources.denoise_passes,
            },
        );
        let occlusion = OcclusionPasses::new(
            device,
            OcclusionSources {
                rays: sources.occlusion_rays,
                passes: sources.occlusion_passes,
            },
        );
        let traced_sky = sky::sky_pipeline(device, &sky_shader, &self.sky.pipeline_layout, 1);
        SceneReload {
            shader,
            sky_shader,
            upright,
            prepass,
            wires,
            lines,
            outline,
            shadow,
            sky,
            deferred,
            clouds,
            fog,
            traced,
            occlusion,
            traced_sky,
        }
    }

    fn compile_post(&self, gpu: &GpuContext, sources: &ShaderSources<'_>) -> PostReload {
        let device = &gpu.device;
        let tonemap = TonemapShaders {
            tonemap: sources.tonemap.into(),
            fxaa: sources.fxaa.into(),
            id: next_tonemap_id(),
        };
        // Built and dropped here, inside the scope: the host's passes rebuild from these sources outside any.
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        drop(TonemapPass::with_shaders(gpu, format, tonemap.clone()));
        drop(FxaaPass::new(gpu, format, sources.fxaa));
        PostReload {
            tonemap,
            bloom: self.post.bloom.compile(device, sources.bloom),
            ssao: self.post.ssao.compile(device, sources.ssao),
            reflections: (self.post.reflections).compile(device, sources.reflection_levels),
            temporal: self.post.temporal.compile(device, sources.taa),
            motion: self.post.motion.compile(device, sources.motion),
            // Even without an emitter: a shader that cannot build is refused now.
            particles: ParticlePipelines::new(
                device,
                ParticleSources {
                    simulate: sources.particles_simulate,
                    sprites: sources.particles_sprites,
                },
            ),
            histogram: self.post.histogram.compile(device, sources.histogram),
            depth_resolve: self.depth_resolve.compile(device, sources.depth_resolve),
            scene_behind: self.post.scene_behind.compile(device, sources.scene_behind),
        }
    }

    fn install_scene(&mut self, device: &wgpu::Device, scene: SceneReload) {
        self.main.upright = scene.upright;
        self.main.prepass = scene.prepass;
        // The mirrored sets are rebuilt from the new module the next frame one is drawn.
        self.main.mirrored = None;
        self.main.prepass_mirrored = None;
        self.aids.wireframe.replace_pipelines(scene.wires);
        self.aids.lines.replace_pipelines(scene.lines);
        self.aids.outline.replace_pipelines(scene.outline);
        self.main.shader = scene.shader;
        self.shadow.pipelines = scene.shadow;
        // The cached bundles still hold the old shadow pipelines.
        self.shadow.caster_bundles = None;
        self.sky.pipeline = scene.sky;
        self.sky.shader = scene.sky_shader;
        if self.deferred.is_some() {
            self.deferred = Some(scene.deferred);
        }
        self.cloud_pass.replace_pipelines(device, scene.clouds);
        self.fog_pass.replace_pipeline(scene.fog);
        self.replace_traced_pipelines(scene.traced, scene.traced_sky);
        self.replace_occlusion_passes(scene.occlusion);
        self.restart_temporal();
    }

    fn install_post(&mut self, post: PostReload) {
        // Every tonemap pass, the window's and a screenshot's, rebuilds from these before its next frame.
        self.tonemap_shaders = post.tonemap;
        self.post.bloom.replace_pipelines(post.bloom);
        self.post.ssao.replace_pipelines(post.ssao);
        self.post.reflections.replace_pipelines(post.reflections);
        self.post.temporal.replace_pipelines(post.temporal);
        self.post.motion.replace_pipeline(post.motion);
        self.particle_pass.replace_pipelines(post.particles);
        self.post.histogram.replace_pipelines(post.histogram);
        self.depth_resolve.replace_pipeline(post.depth_resolve);
        self.post.scene_behind.replace_pipelines(post.scene_behind);
    }
}
