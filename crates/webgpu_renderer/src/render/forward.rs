//! Forward PBR pass into an HDR target, ACES-tonemapped to the output, plus headless readback.
//! The frame's passes and the resources each one owns live in the submodules, one per pass.

mod animate;
mod cloud_pass;
mod computed_sky;
mod culling;
mod debug_lines;
mod deferred;
mod edits;
mod environment;
mod fog;
mod frame;
mod frame_graph;
mod light_grid;
mod main_pass;
mod motion;
mod outline;
mod particles;
mod pick;
mod placement;
mod post;
mod primitive;
mod punctual_shadow;
pub(crate) mod readback;
mod record;
#[cfg(not(target_arch = "wasm32"))]
mod reload;
mod scene_behind;
mod shadow;
mod shadow_casters;
mod shot;
mod sky;
mod sky_table;
mod sky_visibility;
mod streamed_texture;
mod streaming;
mod streams;
mod targets;
mod temporal;
mod traced;
mod traced_occlusion;
mod upload;
mod wireframe;

use glam::{Mat4, Vec3, Vec4};
use kataglyphis_assets::edits::SceneEdits;
use kataglyphis_render_core::atmosphere::AtmosphereSettings;
use kataglyphis_render_core::debug_lines::LineSets;
use kataglyphis_render_core::debug_view::DebugView;
use kataglyphis_render_core::fog::FogSettings;
use kataglyphis_render_core::lod::LodView;
use kataglyphis_render_core::particles::ParticleSettings;
use kataglyphis_render_core::picture_settings::PictureSettings;
use kataglyphis_render_core::preferences::{DrawSettings, SkySettings};
use kataglyphis_render_core::sun::SunSettings;
use kataglyphis_render_core::traced_occlusion::TracedOcclusionSettings;

use crate::context::GpuContext;
use crate::render::clouds::CloudSettings;
use crate::render::fxaa::FxaaMode;
use crate::render::gpu_occlusion::GpuCulling;
use crate::render::gpu_timing::GpuTiming;
use crate::render::ibl::{BrdfLut, EquirectImage, IblEnvironment};
pub use crate::render::lights::MAX_PUNCTUAL_LIGHTS;
use crate::render::model_transform::ModelTransform;
use crate::render::playback::Playback;
use crate::render::reflections::ReflectionSettings;
use crate::render::render_scale::RenderScale;
use crate::render::shadow_settings::ShadowSettings;
use crate::render::texture::create_2d_texture;
pub use crate::render::texture_stream::{TextureResidency, TextureStreaming};
use crate::render::tonemap::{TonemapPass, TonemapShaders, Tonemapper};
use crate::render::tracer::{RenderMode, TraceSettings, Tracer};
use crate::scene::camera::OrbitCamera;
use crate::scene::CpuScene;

use animate::SceneAnimation;
use cloud_pass::CloudPass;
use culling::Culling;
use debug_lines::DebugLines;
use deferred::DeferredResources;
pub use deferred::RasterPath;
use edits::EditedScene;
use environment::IblBinding;
use fog::FogPass;
use frame::FrameBinding;
use light_grid::LightResources;
use main_pass::MainPipelines;
use outline::Outline;
pub use outline::OutlinedPart;
use particles::ParticlePass;
use post::PostChain;
use primitive::GpuPrimitive;
use punctual_shadow::PunctualShadowResources;
use record::FrameRecord;
#[cfg(not(target_arch = "wasm32"))]
pub use reload::ShaderSources;
use shadow::ShadowResources;
pub use sky::SkyMode;
use sky::SkyResources;
use sky_visibility::SkyVisibilityBinding;
pub use sky_visibility::SkyVisibilityGrid;
use streaming::MaterialTextures;
use streams::Skinning;
use targets::{DepthResolve, RenderTargets};
use temporal::TemporalState;
use traced::TracedState;
pub use traced_occlusion::TracedShares;
use upload::MaterialDefaults;
use wireframe::Wireframe;

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// The camera's depth is reversed (`render_core::lens`): the nearer surface has the larger one, and a tie goes to the
/// later draw.
pub(crate) const NEARER_OR_LEVEL: wgpu::CompareFunction = wgpu::CompareFunction::GreaterEqual;
/// Strictly in front of what is there.
pub(crate) const NEARER: wgpu::CompareFunction = wgpu::CompareFunction::Greater;
pub const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// MSAA sample count of the forward HDR and depth targets. Never 1: the forward pass always
/// resolves colour, and the depth-resolve shader and layout read a multisampled depth texture.
const MSAA_SAMPLE_COUNT: u32 = 4;
const _: () = assert!(
    MSAA_SAMPLE_COUNT > 1,
    "the forward pass resolves MSAA colour and depth, so it needs more than one sample"
);
/// The default texels per side of each cascade's map; [`ShadowSettings::resolution`] picks another.
pub const SHADOW_MAP_SIZE: u32 = 2048;
pub use kataglyphis_render_core::shadow_settings::CASCADE_COUNT;

/// What an editor adds to a scene; the first frame that draws one of the first three makes its pipelines.
#[derive(Default)]
struct EditorAids {
    wireframe: Wireframe,
    lines: DebugLines,
    /// Round the picked part.
    outline: Outline,
    /// What of the uploaded scene can be edited, and the edits it shows.
    edited: EditedScene,
}

pub struct ForwardRenderer {
    /// The forward pass's four pipelines and its group 0 layout.
    main: MainPipelines,
    sky: SkyResources,
    shadow: ShadowResources,
    /// The punctual lights' cube faces, drawn after the cascades with their caster pipelines.
    punctual_shadow: PunctualShadowResources,
    /// Group 2: per-frame uniforms shared by the forward and shadow pipelines.
    frame: FrameBinding,
    /// Group 3: punctual lights and the tile light grid.
    lights: LightResources,
    /// Group 1: the IBL maps, baked or fallback.
    ibl: IblBinding,
    sky_visibility_grid: SkyVisibilityBinding,
    materials: MaterialDefaults,
    /// What poses a primitive without a skin.
    unskinned: Skinning,
    targets: RenderTargets,
    depth_resolve: DepthResolve,
    /// The picture behind glass, and bloom, SSAO, the temporal mean and exposure, which the tonemap composes.
    post: PostChain,
    temporal_state: TemporalState,
    /// The cloud noise, march and target, which the tonemap composites.
    cloud_pass: CloudPass,
    /// The fog's volume, which every pass that draws into the picture reads.
    fog_pass: FogPass,
    /// The particles' pipelines, buffers and clock.
    particle_pass: ParticlePass,
    /// The tonemap and FXAA WGSL every tonemap pass this renderer draws with is built from: shipped, or the last reload's.
    tonemap_shaders: TonemapShaders,
    culling: Culling,
    /// The deferred path's G-buffer and pipelines, built by its first frame.
    deferred: Option<DeferredResources>,
    aids: EditorAids,
    primitives: Vec<GpuPrimitive>,
    scene_bounds: Option<(Vec3, Vec3)>,
    /// The material textures of the last `upload_scene`, and how far each has streamed.
    textures: MaterialTextures,
    /// Whether material textures upload whole or as a tail that sharpens with the camera.
    pub texture_streaming: TextureStreaming,
    animation: SceneAnimation,
    /// Bloom contribution mixed in by the tonemap pass.
    pub bloom_strength: f32,
    /// The display transform the tonemap pass applies.
    pub tonemapper: Tonemapper,
    /// Whether the tonemap pass dithers its encoded output, so an 8-bit target shows no bands.
    pub dither: bool,
    /// How much of the loaded colour table's grade shows, 0 to 1 ([`Self::set_color_table`]).
    pub color_table_strength: f32,
    /// How far SSAO darkens the ambient light (0 = off).
    pub ssao_strength: f32,
    /// How far away an occluder still darkens a surface, in scene units.
    pub ssao_radius: f32,
    /// Light comes from where SSAO finds the sky open, by its mean way and a cone about it, in place of the normal.
    pub bent_normals: bool,
    /// The deferred path's surfaces mirror what the picture shows in place of the sky.
    pub reflections: ReflectionSettings,
    /// Exposure in EV stops (0 = neutral).
    pub exposure_ev: f32,
    /// Drive exposure from the scene histogram instead of `exposure_ev`.
    pub auto_exposure: bool,
    /// Adaptation rate; higher settles faster.
    pub auto_exposure_speed: f32,
    /// Seconds since the previous frame, for exposure adaptation (defaults to 60 Hz).
    pub frame_delta_seconds: f32,
    /// Direction towards the light (world space) + ambient strength.
    pub light_dir_ambient: Vec4,
    /// Light color (rgb) + intensity (w); HDR, so values above 1 are expected.
    pub light_color_intensity: Vec4,
    /// How wide the sun looks, in degrees: its shadows' edges spread with it, and at 0 they are hard.
    pub sun_angular_size: f32,
    /// Draw a mesh at the coarsest level that changes less than a pixel ([`kataglyphis_render_core::lod`]); off by default.
    /// `upload_scene` builds the levels only while it is on, so it does nothing for a scene uploaded before.
    pub lod_enabled: bool,
    /// Multiplier on the environment's radiance, read every frame; `light_dir_ambient.w` is the ambient.
    pub ibl_intensity: f32,
    /// Whether the scene hides the sky's light, once the bake of [`Self::set_sky_visibility_source`] is in.
    pub sky_visibility: bool,
    /// Per-pass GPU timestamps. Inert until [`Self::enable_gpu_timing`].
    gpu_timing: GpuTiming,
    /// Record occlusion detection after the forward pass; off by default since it adds a pass.
    /// Results land in [`Self::occlusion_visibility`].
    pub occlusion_queries_enabled: bool,
    /// Use compute-shader culling ([`GpuCulling`]) instead of hardware occlusion queries.
    pub gpu_culling_enabled: bool,
    /// The Sun's shadows and the punctual lights' switch; read every frame, a new resolution or cascade count reallocates the maps.
    pub shadows: ShadowSettings,
    /// The deferred path's sun shadows and ambient occlusion by rays, read every frame; the first one that asks for them
    /// builds the traced scene, and until it is ready the maps and SSAO stay ([`Self::traced_shares`]).
    pub traced_occlusion: TracedOcclusionSettings,
    /// Skip what lies outside the camera frustum, and casters outside every cascade.
    pub frustum_culling: bool,
    /// The skybox, or with it off the C++ navy; without a cube map the procedural sky stands in.
    pub skybox_enabled: bool,
    /// The sky computed from the Sun and the air in place of the cube map; it then lights the scene too.
    pub atmosphere: AtmosphereSettings,
    /// Height fog over the scene's bottom, off by default; its volume is made the first frame it is on.
    pub fog: FogSettings,
    /// Where the Model tab places the uploaded scene; an upload resets it.
    pub model_transform: ModelTransform,
    /// The clip [`Self::advance_animation`] plays, how fast and from where; an upload starts the first one over.
    pub playback: Playback,
    /// Forward or deferred shading, read every frame.
    pub raster_path: RasterPath,
    /// Shows one value of the surfaces, or their edges, in place of the lit picture; read every frame. The frame then
    /// rasters without the sky, clouds, fog, bloom, exposure, tonemapper and anti-aliasing after the tonemap.
    pub debug_view: DebugView,
    /// Draws lines in the scene over its picture, read every frame; a traced frame has none.
    pub debug_lines: LineSets,
    /// The editor's values for the uploaded scene's materials and lights; an upload drops them.
    pub scene_edits: SceneEdits,
    /// Which frames FXAA smooths after the tonemap, read every frame.
    pub fxaa: FxaaMode,
    /// Averages the last frames, each sampled at another place in its pixels, in place of FXAA; see [`Self::temporal_runs`].
    pub temporal: bool,
    /// The scene targets' share of the output; the tonemap upsamples. Read every frame.
    pub render_scale: RenderScale,
    /// The volumetric clouds, off by default as in the C++ engine; the noise is made the first frame they are on.
    pub clouds: CloudSettings,
    /// The scene's particle emitters, none by default; an upload drops them. [`Self::advance_particles`] is their clock.
    pub particles: ParticleSettings,
    /// Seconds the clouds' wind has blown; the app advances it, and at 0, a test's, the wind has moved nothing.
    pub cloud_time_seconds: f64,
    /// The root matrix the instances and lights carry now.
    placed_root: Mat4,
    /// A traced mode builds the traced scene on first use; until it is ready the frame rasters.
    pub render_mode: RenderMode,
    tracer: Tracer,
    /// The path-traced mode's samples, bounces and white furnace.
    pub trace_settings: TraceSettings,
    traced: TracedState,
}

/// The sky's light, whose group holds the grid of how much of it each place sees.
fn sky_light(device: &wgpu::Device) -> (SkyVisibilityBinding, IblBinding) {
    let grid = SkyVisibilityBinding::new(device);
    let ibl = IblBinding::new(device, &grid.view);
    (grid, ibl)
}

/// The fog's pass, and the frame's group that binds its volume.
fn fog_and_frame(device: &wgpu::Device) -> (FogPass, FrameBinding) {
    let fog = FogPass::new(device);
    let frame = FrameBinding::new(device, fog.view());
    (fog, frame)
}

fn shadows_and_lights(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    frame: &wgpu::BindGroupLayout,
) -> (ShadowResources, PunctualShadowResources, LightResources) {
    let shadow = ShadowResources::new(device, shader, frame);
    let punctual_shadow = PunctualShadowResources::new(device, &shadow.view_layout);
    let lights = LightResources::new(device, &punctual_shadow.view);
    (shadow, punctual_shadow, lights)
}

impl ForwardRenderer {
    pub fn new(gpu: &GpuContext, width: u32, height: u32) -> Self {
        let device = &gpu.device;
        let shader = main_pass::create_forward_shader(device);
        let (fog_pass, frame) = fog_and_frame(device);
        let (sky_visibility_grid, ibl) = sky_light(device);
        let (shadow, punctual_shadow, lights) = shadows_and_lights(device, &shader, &frame.layout);
        let post = PostChain::new(gpu);
        Self {
            main: MainPipelines::new(device, shader, &ibl.layout, &frame.layout, &lights.layout),
            sky: SkyResources::new(gpu, fog_pass.view()),
            shadow,
            punctual_shadow,
            frame,
            lights,
            ibl,
            sky_visibility_grid,
            materials: MaterialDefaults::new(gpu),
            unskinned: Skinning::none(device, &post.motion),
            targets: RenderTargets::new(width, height),
            depth_resolve: DepthResolve::new(device),
            post,
            temporal_state: TemporalState::default(),
            cloud_pass: CloudPass::new(device),
            fog_pass,
            particle_pass: ParticlePass::default(),
            tonemap_shaders: TonemapShaders::shipped(),
            culling: Culling::new(device),
            deferred: None,
            aids: EditorAids::default(),
            primitives: Vec::new(),
            scene_bounds: None,
            textures: MaterialTextures::default(),
            texture_streaming: TextureStreaming::default(),
            animation: SceneAnimation::default(),
            bloom_strength: PictureSettings::default().bloom_strength,
            tonemapper: PictureSettings::default().tonemapper,
            dither: PictureSettings::default().dither,
            color_table_strength: PictureSettings::default().color_table_strength,
            ssao_strength: PictureSettings::default().ssao_strength,
            ssao_radius: PictureSettings::default().ssao_radius,
            bent_normals: PictureSettings::default().bent_normals,
            reflections: PictureSettings::default().reflections,
            exposure_ev: PictureSettings::default().exposure_ev,
            auto_exposure: PictureSettings::default().auto_exposure,
            auto_exposure_speed: PictureSettings::default().auto_exposure_speed,
            frame_delta_seconds: 1.0 / 60.0,
            light_dir_ambient: SunSettings::default().light_dir_ambient(),
            light_color_intensity: SunSettings::default().light_color_intensity(),
            sun_angular_size: SunSettings::default().angular_size,
            lod_enabled: DrawSettings::default().levels_of_detail,
            ibl_intensity: 1.0,
            sky_visibility: SkySettings::default().visibility,
            gpu_timing: GpuTiming::unavailable(),
            occlusion_queries_enabled: DrawSettings::default().occlusion_queries,
            gpu_culling_enabled: DrawSettings::default().gpu_culling,
            shadows: ShadowSettings::default(),
            traced_occlusion: TracedOcclusionSettings::default(),
            frustum_culling: DrawSettings::default().frustum_culling,
            skybox_enabled: SkySettings::default().skybox,
            atmosphere: AtmosphereSettings::default(),
            fog: FogSettings::default(),
            model_transform: ModelTransform::default(),
            playback: Playback::default(),
            raster_path: DrawSettings::default().raster_path,
            debug_view: DebugView::Off,
            debug_lines: LineSets::NONE,
            scene_edits: SceneEdits::default(),
            fxaa: DrawSettings::default().fxaa,
            temporal: DrawSettings::default().temporal,
            render_scale: RenderScale::default(),
            clouds: CloudSettings::default(),
            particles: ParticleSettings::default(),
            cloud_time_seconds: 0.0,
            placed_root: Mat4::IDENTITY,
            render_mode: RenderMode::Raster,
            tracer: Tracer::default(),
            trace_settings: TraceSettings::default(),
            traced: TracedState::new(&gpu.device.limits()),
        }
    }

    /// Replaces one primitive's instance transforms; an empty slice restores the identity instance.
    /// The traced scene instances them too, see [`Tracer::set_instances`] for what it moves in place.
    pub fn set_instances(&mut self, gpu: &GpuContext, primitive_index: usize, transforms: &[Mat4]) {
        let Some(primitive) = self.primitives.get_mut(primitive_index) else {
            return;
        };
        // The bundles bake each draw's instance buffer, range and winding.
        if primitive.write_instances(gpu, transforms) {
            self.shadow.caster_bundles = None;
        }
        self.scene_changed();
        self.recompute_scene_bounds();
        self.tracer.set_instances(gpu, primitive_index, transforms);
    }

    /// Instance count of a primitive, for tests and diagnostics.
    pub fn instance_count(&self, primitive_index: usize) -> u32 {
        self.primitives
            .get(primitive_index)
            .map(|p| p.instance_count)
            .unwrap_or(0)
    }

    /// GPU textures created by the last [`Self::upload_scene`]; shared images count once.
    pub fn uploaded_texture_count(&self) -> usize {
        self.textures.len()
    }

    /// Whole-scene world bounds as cascade fitting reads them; `None` before any upload.
    pub fn scene_bounds(&self) -> Option<(Vec3, Vec3)> {
        self.scene_bounds
    }

    /// A primitive's world culling bounds, exactly as the frustum test reads them.
    pub fn primitive_world_aabb(&self, primitive_index: usize) -> Option<(Vec3, Vec3)> {
        self.primitives
            .get(primitive_index)
            .map(|p| (p.aabb_min, p.aabb_max))
    }

    /// Number of pre-uploaded LOD levels for a primitive (0 when LOD is off).
    pub fn lod_level_count(&self, primitive_index: usize) -> usize {
        self.primitives
            .get(primitive_index)
            .map(|p| p.lod_levels.len())
            .unwrap_or(0)
    }

    /// Index count of one pre-uploaded level, `None` if it does not exist.
    pub fn lod_level_index_count(&self, primitive_index: usize, level: usize) -> Option<u32> {
        self.primitives
            .get(primitive_index)?
            .lod_levels
            .get(level)
            .map(|l| l.index_count)
    }

    /// How far one pre-uploaded level strays from the full mesh, in the mesh's own units; `None` if it does not exist.
    pub fn lod_level_error(&self, primitive_index: usize, level: usize) -> Option<f32> {
        let prim = self.primitives.get(primitive_index)?;
        prim.lod_errors.get(level).copied()
    }

    /// Index count the draw path issues for a primitive in `view` (the pass's own `indices_for`).
    pub fn selected_index_count(&self, primitive_index: usize, view: &LodView) -> Option<u32> {
        let prim = self.primitives.get(primitive_index)?;
        Some(prim.indices_for(self.lod_enabled.then_some(view)).1)
    }

    /// Starts collecting per-pass GPU timings (off by default: it is not free).
    /// Returns `false` when the adapter lacks `TIMESTAMP_QUERY`; the frame then renders unchanged.
    pub fn enable_gpu_timing(&mut self, gpu: &GpuContext) -> bool {
        self.gpu_timing = GpuTiming::new(&gpu.device, &gpu.queue);
        self.gpu_timing.is_available()
    }

    /// Shadow caster draws submitted / considered last frame, summed over cascades.
    pub fn shadow_caster_stats(&self) -> (u32, u32) {
        (self.shadow.casters_drawn, self.shadow.casters_considered)
    }

    /// Whether the per-cascade shadow-caster bundles are cached, for the cache-contract tests.
    pub fn shadow_caster_bundle_is_cached(&self) -> bool {
        self.shadow.caster_bundles.is_some()
    }

    /// Opaque primitives drawn / considered by the camera pass (equal with occlusion culling off), as the GPU counted.
    /// Occlusion comes from `gpu_culling_enabled` (takes priority) or `occlusion_queries_enabled`.
    /// Current after [`Self::render_to_pixels`]; a windowed frame's land a frame or two later.
    pub fn occlusion_cull_stats(&self) -> (u32, u32) {
        (self.culling.drawn, self.culling.considered)
    }

    /// Averaged per-pass GPU durations in ms, in record order; empty until the first readback.
    /// A pass absent from the list has not reported yet, which is not zero.
    pub fn gpu_timings_ms(&self) -> Vec<(&'static str, f32)> {
        self.gpu_timing.timings_ms()
    }

    /// The frame's averaged GPU time over its top-level passes, `Main`'s nested scopes counted once; 0 untimed.
    pub fn gpu_frame_ms(&self) -> f32 {
        self.gpu_timing.frame_ms()
    }

    /// Per-primitive occlusion visibility from the latest readback, index-aligned to primitives.
    /// Empty until the first async readback lands; a missing entry is unmeasured, not occluded.
    pub fn occlusion_visibility(&self) -> &[bool] {
        self.culling.occlusion.visibility()
    }

    /// Like [`Self::occlusion_visibility`], but fed by the compute-shader culling path.
    pub fn gpu_culling_visibility(&self) -> &[bool] {
        self.culling
            .gpu_culling
            .as_ref()
            .map(GpuCulling::visibility)
            .unwrap_or(&[])
    }

    /// Raw fragment counts behind [`Self::occlusion_visibility`].
    pub fn occlusion_samples(&self) -> &[u64] {
        self.culling.occlusion.samples()
    }

    /// True while per-pass GPU timings are being collected.
    pub fn gpu_timing_available(&self) -> bool {
        self.gpu_timing.is_available()
    }

    /// Bakes `equirect` into IBL maps that light the scene from the next frame on. It holds the sky as the skybox's faces
    /// do: [`Self::sky_yaw`] turns what is read from either under the Sun.
    /// Blocks for the bake (one submit): a load-time call, not a per-frame one.
    pub fn set_environment(&mut self, gpu: &GpuContext, equirect: &EquirectImage) {
        self.ibl.environment = Some(IblEnvironment::bake(gpu, equirect));
        self.bind_environment(gpu);
        self.write_ibl_uniforms(gpu);
    }

    /// Drops the environment and returns to the analytic hemisphere path.
    pub fn clear_environment(&mut self, gpu: &GpuContext) {
        self.ibl.environment = None;
        self.bind_environment(gpu);
        self.write_ibl_uniforms(gpu);
    }

    /// True when a baked environment is lighting the scene.
    pub fn environment_enabled(&self) -> bool {
        self.environment().is_some()
    }

    /// The shared split-sum BRDF table, once an environment has been set.
    pub fn brdf_lut(&self) -> Option<&BrdfLut> {
        self.ibl.brdf_lut.as_ref()
    }

    /// Uploads a CPU scene, replacing any previously uploaded one.
    pub fn upload_scene(&mut self, gpu: &GpuContext, scene: &CpuScene) {
        self.reset_scene_state(scene);
        // The traced scene is of the old scene until `set_trace_source` hands over this one.
        self.tracer.reset();
        self.reset_sky_visibility();
        // A new scene must not inherit the last one's adapted exposure.
        self.reset_exposure(gpu);
        // Dropping the old textures before the new ones upload keeps the peak to one scene's.
        self.textures = MaterialTextures::default();
        let mut textures = MaterialTextures::default();
        let levels = self.simplified_levels(&scene.primitives);
        for (i, (prim, levels)) in scene.primitives.iter().zip(&levels).enumerate() {
            let primitive = self.upload_primitive(gpu, i, (prim, levels), &mut textures);
            self.primitives.push(primitive);
        }
        self.textures = textures;
        self.recompute_scene_bounds();
        self.fog_pass.rest_bounds = self.scene_bounds;
    }

    /// Renders the scene HDR->tonemap into `output_view`, which must be `width` x `height`; the scene at [`Self::render_scale`].
    pub fn render_tonemapped(
        &mut self,
        gpu: &GpuContext,
        tonemap: &mut TonemapPass,
        output_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        camera: &OrbitCamera,
    ) {
        let traces = self.render_mode.is_traced() || self.wanted_shares().any();
        self.tracer.advance(gpu, traces);
        let scene = self.render_scale.extent((width, height));
        let (view, plan) = self.prepare_frame(gpu, tonemap, (scene, (width, height)), camera);
        self.forget_timings_of_another_frame();

        // Before any scope: begin_frame picks the ring slot every scope below writes into.
        self.gpu_timing.begin_frame();

        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("forward_encoder"),
            });
        // The graph ordered the passes by what they read; its tests prove that order is the hand-written one.
        let mut frame = FrameRecord {
            gpu,
            encoder: &mut encoder,
            tonemap,
            output: output_view,
            view: &view,
        };
        for &pass in &plan.passes {
            self.record_pass(pass, &mut frame);
        }
        self.finish_frame(gpu, encoder);
    }

    /// Renders one tonemapped frame headless and returns tightly packed row-major RGBA8 bytes.
    pub fn render_to_pixels(
        &mut self,
        gpu: &GpuContext,
        width: u32,
        height: u32,
        camera: &OrbitCamera,
    ) -> anyhow::Result<Vec<u8>> {
        self.render_to_pixels_with_format(
            gpu,
            width,
            height,
            camera,
            wgpu::TextureFormat::Rgba8UnormSrgb,
        )
    }

    /// As [`Self::render_to_pixels`] with an explicit format, for the non-sRGB path browsers use.
    /// Only `Rgba8Unorm` and `Rgba8UnormSrgb` match the RGBA8 bytes it returns; others are an error.
    pub fn render_to_pixels_with_format(
        &mut self,
        gpu: &GpuContext,
        width: u32,
        height: u32,
        camera: &OrbitCamera,
        format: wgpu::TextureFormat,
    ) -> anyhow::Result<Vec<u8>> {
        // BGRA would come back channel-swapped, and wider texels overrun the 4-byte row pitch.
        anyhow::ensure!(
            matches!(
                format,
                wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb
            ),
            "render_to_pixels returns RGBA8 bytes, so it renders only to Rgba8Unorm or \
             Rgba8UnormSrgb, not {format:?}"
        );
        self.render_frames_to_pixels(gpu, (width, height), camera, format, 1)
    }

    /// `frames` frames into one RGBA8 target, and the bytes of the last.
    fn render_frames_to_pixels(
        &mut self,
        gpu: &GpuContext,
        (width, height): (u32, u32),
        camera: &OrbitCamera,
        format: wgpu::TextureFormat,
        frames: u32,
    ) -> anyhow::Result<Vec<u8>> {
        let mut tonemap = TonemapPass::with_shaders(gpu, format, self.tonemap_shaders.clone());

        let texture = create_2d_texture(
            &gpu.device,
            Some("offscreen_color"),
            width,
            height,
            format,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            1,
            1,
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        // The fresh pass binds the live bloom and AO outputs, built from the WGSL the window's pass draws with.
        for _ in 0..frames {
            self.render_tonemapped(gpu, &mut tonemap, &view, width, height, camera);
        }

        let pixels = readback::read_rgba8(gpu, &texture, width, height);
        // The readback waited for the frames, so their draw stats have landed; take them now.
        self.culling.draw_cull.end_frame(&gpu.device);
        self.apply_draw_stats();
        pixels
    }

    /// Re-derives `scene_bounds`, the sole cascade-fitting input; every box mutator must call it.
    /// See `../../docs/renderer-bounds-invariant.md` § Maintainers — everything that must update bounds
    fn recompute_scene_bounds(&mut self) {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for prim in &self.primitives {
            min = min.min(prim.aabb_min);
            max = max.max(prim.aabb_max);
        }
        if min.x <= max.x {
            self.scene_bounds = Some((min, max));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::bounds::normal_matrix_of;

    #[test]
    fn set_animation_time_recomputes_and_dirties_the_cached_normal_matrix() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets/cube_animated.gltf");
        let scene = crate::load_gltf(&path).expect("cube_animated.gltf must load");
        let mut renderer = ForwardRenderer::new(&gpu, 4, 4);
        renderer.upload_scene(&gpu, &scene);
        assert!(
            renderer.primitives.iter().any(|p| p.node_index.is_some()),
            "cube_animated.gltf must have at least one node-driven primitive"
        );

        // As if uploaded this frame, so only set_animation_time can re-dirty the flag.
        for prim in &mut renderer.primitives {
            prim.uniforms_dirty = false;
        }

        renderer.set_animation_time(1.0);

        for prim in &renderer.primitives {
            if prim.node_index.is_none() {
                continue;
            }
            assert!(
                prim.uniforms_dirty,
                "an animated primitive's model changed, so its uniforms must be re-marked dirty"
            );
            let expected = normal_matrix_of(prim.model);
            assert!(
                prim.normal_matrix.is_finite(),
                "cached normal matrix must stay finite"
            );
            assert!(
                (prim.normal_matrix - expected).abs_diff_eq(Mat4::ZERO, 1e-6),
                "cached normal matrix must match a fresh computation from the current model"
            );
        }
    }
}
