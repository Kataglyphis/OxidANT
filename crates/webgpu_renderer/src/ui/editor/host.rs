//! What the host hands the editor each frame, all plain data, so the editor runs and tests without a GPU.

use glam::Vec4;
use kataglyphis_assets::edits::{EditableScene, SceneEdits};
use kataglyphis_render_core::atmosphere::AtmosphereSettings;
use kataglyphis_render_core::debug_lines::LineSets;
use kataglyphis_render_core::debug_view::DebugView;
use kataglyphis_render_core::fog::FogSettings;
use kataglyphis_render_core::hdr_display::HdrSettings;
use kataglyphis_render_core::particles::ParticleSettings;
use kataglyphis_render_core::picture_settings::PictureSettings;
use kataglyphis_render_core::preferences::{DrawSettings, SkySettings};
use kataglyphis_render_core::scene_tools::PickedPart;
use kataglyphis_render_core::sun::SunSettings;
use kataglyphis_render_core::traced_occlusion::TracedOcclusionSettings;
use kataglyphis_render_core::views::View;

use crate::adapter::{self, AdapterClass, AdapterHint, AdapterIdentity};
use crate::context::GpuContext;

use crate::app::library::ModelLibrary;
use crate::app::loader::LoadProgress;
use crate::app::Notice;
use crate::render::clouds::CloudSettings;
use crate::render::forward::{ForwardRenderer, RasterPath};
use crate::render::fxaa::FxaaMode;
use crate::render::gpu_memory::GpuMemory;
use crate::render::gpu_timing::TimedPass;
use crate::render::model_transform::ModelTransform;
use crate::render::playback::Playback;
use crate::render::quality::{QualityKnobs, QualityPreset};
use crate::render::reflections::ReflectionSettings;
use crate::render::render_scale::RenderScale;
use crate::render::shadow_settings::ShadowSettings;
use crate::render::tonemap::Tonemapper;
use crate::render::tracer::{RenderMode, TraceSettings, TraceStatus};

/// The renderer's editable settings, and its context's VSync: read before the egui pass, written back after it.
#[derive(Clone, Debug, PartialEq)]
pub struct RendererSettings {
    /// Towards the light (xyz), and the ambient strength (w).
    pub light_dir_ambient: Vec4,
    /// Light colour (rgb) and intensity (w).
    pub light_color_intensity: Vec4,
    /// Degrees across.
    pub sun_angular_size: f32,
    pub ibl_intensity: f32,
    pub sky_visibility: bool,
    pub bloom_strength: f32,
    pub tonemapper: Tonemapper,
    pub dither: bool,
    pub color_table_strength: f32,
    pub ssao_strength: f32,
    pub ssao_radius: f32,
    pub bent_normals: bool,
    pub reflections: ReflectionSettings,
    pub exposure_ev: f32,
    pub auto_exposure: bool,
    pub auto_exposure_speed: f32,
    pub occlusion_queries_enabled: bool,
    pub gpu_culling_enabled: bool,
    pub lod_enabled: bool,
    pub shadows: ShadowSettings,
    pub traced_occlusion: TracedOcclusionSettings,
    pub frustum_culling: bool,
    pub skybox_enabled: bool,
    pub atmosphere: AtmosphereSettings,
    pub fog: FogSettings,
    pub model_transform: ModelTransform,
    /// The values in place of the file's, for [`SceneStatus::editable`]'s materials and lights.
    pub scene_edits: SceneEdits,
    pub playback: Playback,
    pub particles: ParticleSettings,
    pub raster_path: RasterPath,
    pub debug_view: DebugView,
    pub debug_lines: LineSets,
    pub temporal: bool,
    pub fxaa: FxaaMode,
    pub render_scale: RenderScale,
    pub clouds: CloudSettings,
    /// The user's pick; [`SceneStats::drawn_mode`] is what the frame draws.
    pub render_mode: RenderMode,
    pub trace: TraceSettings,
    /// Set by the Renderer tab's Reset; `apply` starts the path tracer's mean over.
    pub reset_accumulation: bool,
    /// The surface's present mode, which [`GpuContext`] owns: [`crate::context::present_mode`].
    pub vsync: bool,
    /// The surface's HDR, which [`GpuContext`] owns too and ignores where it has none.
    pub hdr: HdrSettings,
}

impl Default for RendererSettings {
    /// `ForwardRenderer::new`'s values and a new context's VSync; a GPU test keeps them equal.
    fn default() -> Self {
        let picture = PictureSettings::default();
        let (sky, drawing) = (SkySettings::default(), DrawSettings::default());
        Self {
            light_dir_ambient: SunSettings::default().light_dir_ambient(),
            light_color_intensity: SunSettings::default().light_color_intensity(),
            sun_angular_size: SunSettings::default().angular_size,
            ibl_intensity: 1.0,
            sky_visibility: sky.visibility,
            bloom_strength: picture.bloom_strength,
            tonemapper: picture.tonemapper,
            dither: picture.dither,
            color_table_strength: picture.color_table_strength,
            ssao_strength: picture.ssao_strength,
            ssao_radius: picture.ssao_radius,
            bent_normals: picture.bent_normals,
            reflections: picture.reflections,
            exposure_ev: picture.exposure_ev,
            auto_exposure: picture.auto_exposure,
            auto_exposure_speed: picture.auto_exposure_speed,
            occlusion_queries_enabled: drawing.occlusion_queries,
            gpu_culling_enabled: drawing.gpu_culling,
            lod_enabled: drawing.levels_of_detail,
            shadows: ShadowSettings::default(),
            traced_occlusion: TracedOcclusionSettings::default(),
            frustum_culling: drawing.frustum_culling,
            skybox_enabled: sky.skybox,
            atmosphere: AtmosphereSettings::default(),
            fog: FogSettings::default(),
            model_transform: ModelTransform::default(),
            scene_edits: SceneEdits::default(),
            playback: Playback::default(),
            particles: ParticleSettings::default(),
            raster_path: drawing.raster_path,
            debug_view: DebugView::Off,
            debug_lines: LineSets::NONE,
            temporal: drawing.temporal,
            fxaa: drawing.fxaa,
            render_scale: RenderScale::default(),
            clouds: CloudSettings::default(),
            render_mode: RenderMode::Raster,
            trace: TraceSettings::default(),
            reset_accumulation: false,
            vsync: drawing.vsync,
            hdr: HdrSettings::default(),
        }
    }
}

impl RendererSettings {
    pub fn of(renderer: &ForwardRenderer, gpu: &GpuContext) -> Self {
        Self {
            light_dir_ambient: renderer.light_dir_ambient,
            light_color_intensity: renderer.light_color_intensity,
            sun_angular_size: renderer.sun_angular_size,
            ibl_intensity: renderer.ibl_intensity,
            sky_visibility: renderer.sky_visibility,
            bloom_strength: renderer.bloom_strength,
            tonemapper: renderer.tonemapper,
            dither: renderer.dither,
            color_table_strength: renderer.color_table_strength,
            ssao_strength: renderer.ssao_strength,
            ssao_radius: renderer.ssao_radius,
            bent_normals: renderer.bent_normals,
            reflections: renderer.reflections,
            exposure_ev: renderer.exposure_ev,
            auto_exposure: renderer.auto_exposure,
            auto_exposure_speed: renderer.auto_exposure_speed,
            occlusion_queries_enabled: renderer.occlusion_queries_enabled,
            gpu_culling_enabled: renderer.gpu_culling_enabled,
            lod_enabled: renderer.lod_enabled,
            shadows: renderer.shadows,
            traced_occlusion: renderer.traced_occlusion,
            frustum_culling: renderer.frustum_culling,
            skybox_enabled: renderer.skybox_enabled,
            atmosphere: renderer.atmosphere,
            fog: renderer.fog,
            model_transform: renderer.model_transform,
            scene_edits: renderer.scene_edits.clone(),
            playback: renderer.playback,
            particles: renderer.particles.clone(),
            raster_path: renderer.raster_path,
            debug_view: renderer.debug_view,
            debug_lines: renderer.debug_lines,
            temporal: renderer.temporal,
            fxaa: renderer.fxaa,
            render_scale: renderer.render_scale,
            clouds: renderer.clouds,
            render_mode: renderer.render_mode,
            trace: renderer.trace_settings,
            reset_accumulation: false,
            vsync: gpu.vsync(),
            hdr: gpu.hdr(),
        }
    }

    pub fn apply(&self, renderer: &mut ForwardRenderer, gpu: &mut GpuContext) {
        renderer.light_dir_ambient = self.light_dir_ambient;
        renderer.light_color_intensity = self.light_color_intensity;
        renderer.sun_angular_size = self.sun_angular_size;
        renderer.ibl_intensity = self.ibl_intensity;
        renderer.sky_visibility = self.sky_visibility;
        renderer.bloom_strength = self.bloom_strength;
        renderer.tonemapper = self.tonemapper;
        renderer.dither = self.dither;
        renderer.color_table_strength = self.color_table_strength;
        renderer.ssao_strength = self.ssao_strength;
        renderer.ssao_radius = self.ssao_radius;
        renderer.bent_normals = self.bent_normals;
        renderer.reflections = self.reflections;
        renderer.exposure_ev = self.exposure_ev;
        renderer.auto_exposure = self.auto_exposure;
        renderer.auto_exposure_speed = self.auto_exposure_speed;
        renderer.occlusion_queries_enabled = self.occlusion_queries_enabled;
        renderer.gpu_culling_enabled = self.gpu_culling_enabled;
        renderer.lod_enabled = self.lod_enabled;
        renderer.shadows = self.shadows;
        renderer.traced_occlusion = self.traced_occlusion.sanitized();
        renderer.frustum_culling = self.frustum_culling;
        renderer.skybox_enabled = self.skybox_enabled;
        renderer.atmosphere = self.atmosphere;
        renderer.fog = self.fog;
        renderer.model_transform = self.model_transform;
        renderer.scene_edits.clone_from(&self.scene_edits);
        renderer.playback = self.playback;
        renderer.particles.clone_from(&self.particles);
        renderer.raster_path = self.raster_path;
        renderer.debug_view = self.debug_view;
        renderer.debug_lines = self.debug_lines;
        renderer.temporal = self.temporal;
        renderer.fxaa = self.fxaa;
        renderer.render_scale = self.render_scale;
        renderer.clouds = self.clouds;
        renderer.render_mode = self.render_mode;
        renderer.trace_settings = self.trace.clamped();
        if self.reset_accumulation {
            renderer.reset_accumulation();
        }
        gpu.set_vsync(self.vsync);
        gpu.set_hdr(self.hdr.sanitized());
    }
}

impl RendererSettings {
    /// The settings without what moves by itself, so a frame that only goes on is no change to undo.
    pub fn lasting(&self) -> Self {
        let mut lasting = self.at_the_moment_of(&Self::default());
        lasting.playback.time_s = 0.0;
        lasting
    }

    /// The settings with the clip's clock and Auto's render scale as `now` has them.
    pub fn at_the_moment_of(&self, now: &Self) -> Self {
        let mut settings = self.clone();
        settings.playback.time_s = now.playback.time_s;
        settings.reset_accumulation = false;
        settings.render_scale = self.render_scale.steered_as(&now.render_scale);
        settings
    }

    /// The knobs the quality presets set.
    pub fn quality_knobs(&self) -> QualityKnobs {
        QualityKnobs::of(
            (self.raster_path, self.temporal, self.fxaa),
            (self.ssao_strength, self.bloom_strength),
            &self.shadows,
            self.render_scale,
        )
    }

    /// The preset the settings are at, or `None` (Custom).
    pub fn quality_preset(&self) -> Option<QualityPreset> {
        QualityPreset::matching(&self.quality_knobs())
    }

    /// Sets what `preset` owns; Auto's target frame rate stays the user's.
    pub fn apply_preset(&mut self, preset: QualityPreset) {
        let knobs = preset.knobs();
        self.raster_path = knobs.raster_path;
        self.temporal = knobs.temporal;
        self.fxaa = knobs.fxaa;
        self.ssao_strength = knobs.ssao_strength;
        self.bloom_strength = knobs.bloom_strength;
        knobs.apply_shadows(&mut self.shadows);
        self.render_scale = RenderScale {
            target_fps: self.render_scale.target_fps,
            ..knobs.render_scale
        };
    }
}

/// Last frame's renderer readings, for the profiler and the culling rows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneStats {
    /// Opaque primitives drawn and considered.
    pub occlusion: (u32, u32),
    /// Shadow casters drawn and considered, over every cascade.
    pub shadow_casters: (u32, u32),
    /// Smoothed GPU milliseconds per timed pass, by its label; a pass without a sample is absent, not zero.
    pub gpu_passes: Vec<(&'static str, f32)>,
    pub gpu_timing: bool,
    /// Primitives the camera pass drew, and primitives uploaded.
    pub primitives: (u32, u32),
    /// A cube map is loaded, so the skybox is the C++ one rather than the procedural sky.
    pub cubemap: bool,
    /// Whether a colour table is loaded.
    pub color_table: bool,
    /// Where the traced modes' scene is.
    pub trace: TraceStatus,
    /// What the frame draws: raster while a traced pick waits for its scene or cannot draw.
    pub drawn_mode: RenderMode,
    /// Why a traced pick with its scene ready rasters, see [`ForwardRenderer::traced_fallback`].
    pub trace_fallback: Option<String>,
    /// What the deferred path's traced shadows and AO wait for, see [`ForwardRenderer::traced_shares_wait`].
    pub traced_shares_wait: Option<String>,
    /// Samples per pixel in the path tracer's running mean.
    pub accumulated_samples: u64,
    /// The EV auto exposure settled on, a few frames late.
    pub adapted_ev: Option<f32>,
    /// Each of the scene's clips by name, with its length in seconds.
    pub clips: Vec<(String, f32)>,
    /// The host's while the profiler's Memory tab is open; `None` also where wgpu reports nothing.
    pub memory: Option<GpuMemory>,
    /// Bytes of the textures that the frame's passes draw into and share.
    pub pass_targets: u64,
}

impl SceneStats {
    pub fn of(renderer: &ForwardRenderer) -> Self {
        Self {
            occlusion: renderer.occlusion_cull_stats(),
            shadow_casters: renderer.shadow_caster_stats(),
            gpu_passes: labelled(renderer.gpu_timings_ms()),
            gpu_timing: renderer.gpu_timing_available(),
            primitives: renderer.primitive_stats(),
            cubemap: renderer.skybox_loaded(),
            color_table: renderer.color_table_loaded(),
            trace: renderer.trace_status(),
            drawn_mode: renderer.drawn_mode(),
            trace_fallback: renderer.traced_fallback(),
            traced_shares_wait: renderer.traced_shares_wait(),
            accumulated_samples: renderer.accumulated_samples(),
            adapted_ev: renderer.adapted_ev(),
            clips: renderer
                .animation_clips()
                .map(|(name, duration)| (name.to_owned(), duration))
                .collect(),
            memory: None,
            pass_targets: renderer.transient_texture_bytes(),
        }
    }
}

/// The profiler's readable pass names for the renderer's identifiers.
fn labelled(passes: Vec<(&'static str, f32)>) -> Vec<(&'static str, f32)> {
    passes
        .into_iter()
        .map(|(name, ms)| {
            let pass = TimedPass::ALL.into_iter().find(|pass| pass.name() == name);
            (pass.map_or(name, TimedPass::label), ms)
        })
        .collect()
}

/// The scenes as the scene dock, the status bar, the viewport chip and About show them.
#[derive(Clone, Copy, Debug)]
pub struct SceneStatus<'a> {
    pub library: &'a ModelLibrary,
    /// The row the host actually loaded, which the library marks.
    pub loaded: Option<usize>,
    pub loading: Option<&'a LoadProgress>,
    pub notice: Option<&'a Notice>,
    /// The loaded scene's credit, `asset.copyright` else its `ATTRIBUTION.txt`, which CC BY asks to show.
    pub credit: Option<&'a str>,
    /// The scene's saved views, in the order a flight visits them.
    pub views: &'a [View],
    /// The camera flies through them.
    pub flying: bool,
    pub picked: Option<PickedPart>,
    /// The materials and lights the inspector edits, as the file has them.
    pub editable: &'a EditableScene,
    /// There is a step of the settings to take back, and one to take again.
    pub can_undo: bool,
    pub can_redo: bool,
}

impl SceneStatus<'static> {
    /// No library, nothing loaded or loading.
    pub fn empty() -> Self {
        static EMPTY: ModelLibrary = ModelLibrary::empty();
        static NOTHING: EditableScene = EditableScene::empty();
        Self {
            library: &EMPTY,
            loaded: None,
            loading: None,
            notice: None,
            credit: None,
            views: &[],
            flying: false,
            picked: None,
            editable: &NOTHING,
            can_undo: false,
            can_redo: false,
        }
    }
}

/// The C++ profiler's frame-time history.
pub const FRAME_HISTORY: usize = 120;
/// The C++ `io.Framerate` averages this many frames.
pub const FRAME_RATE_WINDOW: usize = 60;

/// Frame times in milliseconds, recorded by the host before the pass so the UI stays a pure function of it.
#[derive(Clone, Debug)]
pub struct FrameHistory {
    samples_ms: [f32; FRAME_HISTORY],
    next: usize,
    len: usize,
    last_s: Option<f64>,
}

impl Default for FrameHistory {
    fn default() -> Self {
        Self {
            samples_ms: [0.0; FRAME_HISTORY],
            next: 0,
            len: 0,
            last_s: None,
        }
    }
}

impl FrameHistory {
    /// Records the time since the previous tick; the first tick, or a clock that did not advance, records nothing.
    pub fn tick(&mut self, now_s: f64) {
        if let Some(last) = self.last_s.replace(now_s).filter(|last| now_s > *last) {
            self.record_ms(((now_s - last) * 1000.0) as f32);
        }
    }

    pub fn record_ms(&mut self, milliseconds: f32) {
        self.samples_ms[self.next] = milliseconds;
        self.next = (self.next + 1) % FRAME_HISTORY;
        self.len = (self.len + 1).min(FRAME_HISTORY);
    }

    /// The C++ double-click window: one and a half of the last two frames, 0.3 to 2 seconds.
    pub fn double_click_delay_s(&self) -> f64 {
        let last_two: f32 = self.samples_ms().skip(self.len.saturating_sub(2)).sum();
        (1.5 * f64::from(last_two) / 1000.0).clamp(0.3, 2.0)
    }

    /// Oldest first.
    pub fn samples_ms(&self) -> impl Iterator<Item = f32> + '_ {
        let start = if self.len == FRAME_HISTORY {
            self.next
        } else {
            0
        };
        (0..self.len).map(move |i| self.samples_ms[(start + i) % FRAME_HISTORY])
    }

    /// The mean of the newest `count` samples, or `None` before the first.
    pub fn mean_ms(&self, count: usize) -> Option<f32> {
        let count = count.min(self.len);
        if count == 0 {
            return None;
        }
        let newest = self.samples_ms().skip(self.len - count);
        Some(newest.sum::<f32>() / count as f32)
    }

    /// The median of the newest `count` samples, which one hitch does not move; `None` before the first.
    pub fn median_ms(&self, count: usize) -> Option<f32> {
        let count = count.min(self.len);
        let mut newest: Vec<f32> = self.samples_ms().skip(self.len - count).collect();
        newest.sort_by(f32::total_cmp);
        newest.get(count / 2).copied()
    }
}

/// What the status bar, About and the Renderer tab say about the adapter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceInfo {
    /// Vulkan, Metal, Direct3D 12, OpenGL or WebGPU.
    pub api: String,
    pub name: String,
    pub driver: String,
    /// A software rasterizer, whose frame rates say nothing about the renderer.
    pub cpu: bool,
    pub class: AdapterClass,
    /// The status bar's word on an integrated adapter, with its tooltip.
    pub hint: Option<AdapterHint>,
    /// Natively, the entries of the adapters a relaunch can pick ([`crate::adapter::adapter_rows`]); empty in a browser.
    pub adapters: Vec<String>,
    /// Which of `adapters` the renderer runs on.
    pub current: Option<usize>,
    /// The surface takes colours above white.
    pub hdr: bool,
}

impl DeviceInfo {
    /// From the adapter alone, as a native context without a list describes it.
    pub fn of(info: &wgpu::AdapterInfo) -> Self {
        Self::describe(info, &AdapterIdentity::of(info, None))
    }

    /// The context's adapter, its browser-side name, the hint and the adapters it was chosen from.
    pub fn of_context(gpu: &GpuContext) -> Self {
        let mut device = Self::describe(&gpu.adapter_info, &gpu.identity);
        let browser = gpu.adapter_info.backend == wgpu::Backend::BrowserWebGpu;
        let discrete = gpu
            .adapters
            .iter()
            .any(|info| info.device_type == wgpu::DeviceType::DiscreteGpu);
        device.hint = adapter::hint(device.class, browser, discrete);
        let entries = gpu.adapter_rows.iter().map(|row| row.entry.clone());
        device.adapters = entries.collect();
        device.current = gpu.adapter_index;
        device.hdr = gpu.hdr_surface().is_some();
        device
    }

    fn describe(info: &wgpu::AdapterInfo, identity: &AdapterIdentity) -> Self {
        let driver = format!("{} {}", info.driver, info.driver_info);
        Self {
            api: adapter::api_name(info.backend).to_owned(),
            name: identity.label.clone(),
            driver: driver.trim().to_owned(),
            cpu: identity.class == AdapterClass::Cpu,
            class: identity.class,
            hint: None,
            adapters: Vec::new(),
            current: None,
            hdr: false,
        }
    }
}

/// The loaded model as the outliner and the inspector name it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelSource {
    /// Short, such as `Dinosaurs/dinosaurs`.
    pub name: String,
    /// Where it came from: a path natively, a scene name in the browser.
    pub path: String,
}

impl ModelSource {
    /// Named by its folder and file stem, as in the C++ editor.
    pub fn from_path(path: &std::path::Path) -> Self {
        let path = path.display().to_string();
        Self {
            name: kataglyphis_render_core::views::scene_name(&path),
            path,
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use kataglyphis_render_core::particles::Emitter;

    use super::*;
    use crate::render::tracer::FurnaceSettings;

    #[test]
    fn the_history_keeps_the_newest_120_frames_oldest_first() {
        let mut history = FrameHistory::default();
        assert_eq!(history.mean_ms(FRAME_RATE_WINDOW), None);
        history.tick(10.0);
        assert_eq!(
            history.samples_ms().count(),
            0,
            "the first tick only starts the clock"
        );
        for frame in 1..=130 {
            history.tick(10.0 + f64::from(frame) * 0.02);
        }
        let samples: Vec<f32> = history.samples_ms().collect();
        assert_eq!(samples.len(), FRAME_HISTORY);
        assert!(
            samples.iter().all(|ms| (ms - 20.0).abs() < 1e-3),
            "{samples:?}"
        );
        history.record_ms(80.0);
        assert_eq!(history.samples_ms().last(), Some(80.0));
        let mean = history.mean_ms(2).unwrap();
        assert!((mean - 50.0).abs() < 1e-3, "{mean}");
        // 100 ms of two frames would give 0.15 s, under the 0.3 s floor.
        assert_eq!(history.double_click_delay_s(), 0.3);
        history.record_ms(900.0);
        assert_eq!(history.double_click_delay_s(), 1.47);
        assert_eq!(history.median_ms(3), Some(80.0), "20, 80 and 900");
        history.tick(9.0);
        assert_eq!(
            history.samples_ms().last(),
            Some(900.0),
            "a clock that steps back records nothing"
        );
    }

    #[test]
    fn the_profiler_shows_labels_and_keeps_a_name_it_does_not_know() {
        let passes = labelled(vec![
            ("ShadowCascades", 0.5),
            ("Main", 1.0),
            ("Forward", 1.0),
            ("Gui", 0.1),
        ]);
        assert_eq!(
            passes,
            [
                ("Shadow cascades", 0.5),
                ("Main (raster/traced)", 1.0),
                ("  Forward + sky", 1.0),
                ("Gui", 0.1)
            ]
        );
        let labels: std::collections::HashSet<&str> =
            TimedPass::ALL.into_iter().map(TimedPass::label).collect();
        assert_eq!(labels.len(), TimedPass::ALL.len());
        // BeschleunigerBallett's timing script reads the arms of the first `fn name(self)`.
        let source = include_str!("../../render/gpu_timing.rs");
        let name = source.find("fn name(self)").expect("name() exists");
        assert!(name < source.find("fn label(self)").expect("label() exists"));
    }

    #[test]
    fn a_model_is_named_by_its_folder_and_stem() {
        let source = ModelSource::from_path(std::path::Path::new("Models/Dinosaurs/dinosaurs.glb"));
        assert_eq!(source.name, "Dinosaurs/dinosaurs");
        assert_eq!(source.path, "Models/Dinosaurs/dinosaurs.glb");
        assert_eq!(
            ModelSource::from_path(std::path::Path::new("cube.gltf")).name,
            "cube"
        );
    }

    fn changed_shadows() -> ShadowSettings {
        ShadowSettings {
            enabled: false,
            resolution: 512,
            cascade_count: 1,
            pcf_radius: 5,
            soft_edges: false,
            strength: 0.2,
            distance: 100.0,
            split_lambda: 0.5,
            contact: 0.3,
            punctual: false,
        }
    }

    fn changed_trace() -> TraceSettings {
        TraceSettings {
            samples_per_pixel: 2,
            max_bounces: 3,
            target_samples: 64,
            clamp_sample: 10.0,
            lens_radius: 0.1,
            focus_distance: 3.0,
            sample_sky: false,
            sample_emitters: false,
            denoise: true,
            furnace: Some(FurnaceSettings::default()),
        }
    }

    /// A scene of one material, made rough.
    fn changed_scene() -> SceneEdits {
        let scene = EditableScene::of(&crate::scene::CpuScene {
            primitives: vec![crate::ui::editor::tests::part_of(Default::default())],
            ..Default::default()
        });
        let mut edits = SceneEdits::default();
        let mut values = scene.materials[0].file;
        values.roughness = 0.25;
        edits.set_material(&scene, 0, &values);
        edits
    }

    fn changed_fog() -> FogSettings {
        FogSettings {
            enabled: true,
            density: 0.7,
            height: 0.5,
            glow: 0.1,
        }
    }

    fn changed_particles() -> ParticleSettings {
        ParticleSettings {
            emitters: vec![Emitter::smoke(glam::Vec3::X, 1.0)],
            playing: false,
            speed: 0.5,
        }
    }

    /// Every field away from its default, written as a literal so a new field must join it.
    pub(in crate::ui::editor) fn changed_settings() -> RendererSettings {
        let defaults = RendererSettings::default();
        RendererSettings {
            light_dir_ambient: Vec4::new(0.0, 1.0, 0.0, 0.5),
            light_color_intensity: Vec4::new(0.5, 0.25, 1.0, 2.0),
            sun_angular_size: 3.0,
            ibl_intensity: 0.25,
            sky_visibility: !defaults.sky_visibility,
            bloom_strength: 0.1,
            tonemapper: Tonemapper::Agx,
            dither: !defaults.dither,
            color_table_strength: 0.25,
            ssao_strength: 0.1,
            ssao_radius: 2.5,
            bent_normals: !defaults.bent_normals,
            reflections: ReflectionSettings {
                enabled: true,
                roughness: 0.9,
            },
            exposure_ev: 1.5,
            auto_exposure: !defaults.auto_exposure,
            auto_exposure_speed: 1.0,
            occlusion_queries_enabled: !defaults.occlusion_queries_enabled,
            gpu_culling_enabled: !defaults.gpu_culling_enabled,
            lod_enabled: !defaults.lod_enabled,
            shadows: changed_shadows(),
            traced_occlusion: TracedOcclusionSettings {
                shadows: true,
                ambient: true,
                rays_per_pixel: 4,
            },
            frustum_culling: !defaults.frustum_culling,
            skybox_enabled: !defaults.skybox_enabled,
            atmosphere: AtmosphereSettings {
                enabled: true,
                haze: 3.0,
                distance: 20.0,
            },
            fog: changed_fog(),
            model_transform: ModelTransform {
                position: glam::Vec3::X,
                rotation_deg: glam::Vec3::new(0.0, 90.0, 0.0),
            },
            scene_edits: changed_scene(),
            playback: Playback {
                clip: 1,
                playing: false,
                speed: 0.5,
                time_s: 1.0,
            },
            particles: changed_particles(),
            raster_path: RasterPath::Deferred,
            debug_view: DebugView::Normal,
            debug_lines: LineSets(5),
            temporal: !defaults.temporal,
            fxaa: FxaaMode::Deferred,
            render_scale: RenderScale {
                scale: 0.5,
                auto: true,
                target_fps: 30.0,
            },
            clouds: CloudSettings {
                enabled: true,
                march_steps: 16,
                ..defaults.clouds
            },
            render_mode: RenderMode::PathTraced,
            trace: changed_trace(),
            reset_accumulation: true,
            vsync: !defaults.vsync,
            hdr: HdrSettings {
                enabled: true,
                paper_white: 250.0,
                peak: 1500.0,
            },
        }
    }

    #[test]
    fn the_changed_settings_differ_from_the_defaults_in_every_field() {
        let (changed, defaults) = (changed_settings(), RendererSettings::default());
        macro_rules! same {
            ($($field:ident),*) => { [$((stringify!($field), changed.$field == defaults.$field)),*] };
        }
        let same = same!(
            light_dir_ambient,
            light_color_intensity,
            sun_angular_size,
            ibl_intensity,
            sky_visibility,
            bloom_strength,
            tonemapper,
            dither,
            color_table_strength,
            ssao_strength,
            ssao_radius,
            bent_normals,
            reflections,
            exposure_ev,
            auto_exposure,
            auto_exposure_speed,
            occlusion_queries_enabled,
            gpu_culling_enabled,
            lod_enabled,
            shadows,
            traced_occlusion,
            frustum_culling,
            skybox_enabled,
            atmosphere,
            fog,
            model_transform,
            scene_edits,
            playback,
            particles,
            raster_path,
            debug_view,
            debug_lines,
            temporal,
            fxaa,
            render_scale,
            clouds,
            render_mode,
            trace,
            reset_accumulation,
            vsync,
            hdr
        );
        let unchanged: Vec<&str> = same
            .iter()
            .filter(|(_, same)| *same)
            .map(|(name, _)| *name)
            .collect();
        assert!(unchanged.is_empty(), "still at the default: {unchanged:?}");
    }

    #[test]
    fn the_default_sun_is_render_cores() {
        let (defaults, sun) = (RendererSettings::default(), SunSettings::default());
        assert_eq!(defaults.light_dir_ambient, sun.light_dir_ambient());
        assert_eq!(defaults.light_color_intensity, sun.light_color_intensity());
        assert_eq!(defaults.sun_angular_size, sun.angular_size);
    }

    #[test]
    fn the_settings_start_from_the_renderer_and_write_back_what_they_show() {
        let Some(mut gpu) = crate::GpuContext::headless_or_skip() else {
            return;
        };
        let mut renderer = ForwardRenderer::new(&gpu, 8, 8);
        assert_eq!(
            RendererSettings::of(&renderer, &gpu),
            RendererSettings::default()
        );
        let settings = changed_settings();
        settings.apply(&mut renderer, &mut gpu);
        assert_eq!(renderer.shadows, settings.shadows);
        assert_eq!(renderer.traced_occlusion, settings.traced_occlusion);
        assert_eq!(renderer.model_transform, settings.model_transform);
        assert_eq!(renderer.scene_edits, settings.scene_edits);
        assert_eq!(renderer.playback, settings.playback);
        assert_eq!(renderer.particles, settings.particles);
        assert_eq!(renderer.clouds, settings.clouds);
        assert_eq!(renderer.render_mode, settings.render_mode);
        assert_eq!(renderer.debug_view, settings.debug_view);
        assert_eq!(renderer.debug_lines, settings.debug_lines);
        assert_eq!(renderer.trace_settings, settings.trace);
        assert_eq!(gpu.vsync(), settings.vsync);
        assert_eq!(gpu.hdr(), settings.hdr);
        // A Reset is a one-frame request the renderer does not keep.
        let kept = RendererSettings {
            reset_accumulation: false,
            ..settings
        };
        assert_eq!(RendererSettings::of(&renderer, &gpu), kept);
    }
}
