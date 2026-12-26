//! The settings both renderers share, in the C++ namespace `kataglyphis::oxidant::settings`: their defaults, the
//! editor's ranges, the clamps the renderers apply and the file of the user's own defaults, all
//! `kataglyphis_render_core`'s. `SceneSettings` is its `Preferences` field for field, the one schema.

use std::path::PathBuf;

use kataglyphis_render_core::history::History;
use kataglyphis_render_core::preferences::Preferences;
use kataglyphis_render_core::{
    atmosphere, clouds, fog, layout_settings, picture_settings, preference_book, shadow_settings,
    sun, trace_settings, traced_occlusion,
};

use crate::edits::SceneEdits;
use crate::{guarded, nothing};

mod convert;

use convert::{bridged, lasting, preferences, step};

#[cxx::bridge(namespace = "kataglyphis::oxidant::settings")]
pub mod ffi {
    /// The CLOUDS section, `kataglyphis_render_core::clouds::CloudSettings` field for field.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct CloudSettings {
        enabled: bool,
        march_steps: i32,
        light_steps: i32,
        density: f32,
        coverage: f32,
        pillowness: f32,
        cirrus: f32,
        powder: bool,
        /// The box's half extent per axis, in tens of world units.
        scale: [f32; 3],
        offset: [f32; 3],
        /// World units per second.
        wind: [f32; 3],
        half_resolution: bool,
        shadows: bool,
    }

    /// The SHADOWS and LIGHT SHADOWS sections; `resolution` counts texels, not the C++ combo's index.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ShadowSettings {
        enabled: bool,
        resolution: u32,
        cascade_count: u32,
        pcf_radius: u32,
        soft_edges: bool,
        strength: f32,
        /// Every load fits it to its scene, so the user's defaults leave it out.
        distance: f32,
        split_lambda: f32,
        contact: f32,
        punctual: bool,
    }

    /// The Sun, `kataglyphis_render_core::sun::SunSettings` field for field.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct SunSettings {
        /// Towards the Sun, as the C++ engine's `directional_light_direction`; both editors show the way the light travels.
        direction: [f32; 3],
        color: [f32; 3],
        radiance: f32,
        /// Degrees across, 0 for a hard Sun; `frame_math`'s `sun_tan_radius` turns it into what the shaders read.
        angular_size: f32,
        ambient: f32,
    }

    /// The computed sky, `kataglyphis_render_core::atmosphere::AtmosphereSettings` field for field.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct AtmosphereSettings {
        enabled: bool,
        haze: f32,
        distance: f32,
    }

    /// The FOG section, `kataglyphis_render_core::fog::FogSettings` field for field.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct FogSettings {
        enabled: bool,
        density: f32,
        height: f32,
        glow: f32,
    }

    /// `kataglyphis_render_core::picture_settings::Tonemapper`, in the editor's order.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    enum Tonemapper {
        #[default]
        Aces,
        PbrNeutral,
        Agx,
    }

    /// How smooth surfaces mirror the picture, `kataglyphis_render_core::picture_settings::ReflectionSettings`.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ReflectionSettings {
        enabled: bool,
        roughness: f32,
    }

    /// The POST section, `kataglyphis_render_core::picture_settings::PictureSettings` field for field.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct PictureSettings {
        exposure_ev: f32,
        auto_exposure: bool,
        auto_exposure_speed: f32,
        bloom_strength: f32,
        tonemapper: Tonemapper,
        dither: bool,
        color_table_strength: f32,
        ssao_strength: f32,
        ssao_radius: f32,
        bent_normals: bool,
        reflections: ReflectionSettings,
    }

    /// The HDR rows, in nits; `hdr_display` has their ranges and what a display shows of them.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct HdrSettings {
        enabled: bool,
        paper_white: f32,
        peak: f32,
    }

    /// The raster paths, as `quality`'s.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    enum RasterPath {
        #[default]
        Forward,
        Deferred,
    }

    /// FXAA's modes, as `quality`'s.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    enum FxaaMode {
        Off,
        Deferred,
        #[default]
        Always,
    }

    /// How a frame is drawn, `kataglyphis_render_core::preferences::DrawSettings` field for field.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct DrawSettings {
        raster_path: RasterPath,
        temporal: bool,
        fxaa: FxaaMode,
        frustum_culling: bool,
        occlusion_queries: bool,
        /// The WebGPU renderer's alone; C++ saves it as it read it.
        gpu_culling: bool,
        levels_of_detail: bool,
        /// The C++ engine's alone.
        msaa: bool,
        vsync: bool,
    }

    /// The render scale, whose ranges `render_scale` has; `auto` is a C++ keyword, there as here.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ScaleSettings {
        scale: f32,
        auto_scale: bool,
        target_fps: f32,
    }

    /// The PATH TRACING section without its white furnace, which is a test and no setting to keep.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct TraceSettings {
        samples_per_pixel: u32,
        max_bounces: u32,
        target_samples: u32,
        clamp_sample: f32,
        lens_radius: f32,
        focus_distance: f32,
        sample_sky: bool,
        sample_emitters: bool,
        denoise: bool,
    }

    /// The deferred path's shadows and AO by rays.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    struct TracedOcclusionSettings {
        shadows: bool,
        ambient: bool,
        rays_per_pixel: u32,
    }

    /// The editor's docks in points at a UI scale of 1, `LayoutSettings` field for field.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct LayoutSettings {
        scene_width: f32,
        inspector_width: f32,
        profiler_height: f32,
        show_scene: bool,
        show_inspector: bool,
        show_profiler: bool,
        ui_scale: f32,
    }

    /// Every shared setting, all a user may keep. A C++ value starts zeroed, not at the defaults: begin from
    /// `default_scene_settings()`, or from `PreferenceBook`'s `kept_defaults`, so that no field C++ has no use for is lost.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct SceneSettings {
        clouds: CloudSettings,
        shadows: ShadowSettings,
        sun: SunSettings,
        atmosphere: AtmosphereSettings,
        fog: FogSettings,
        skybox: bool,
        /// The Sky tab's "Occluded".
        sky_visibility: bool,
        picture: PictureSettings,
        hdr: HdrSettings,
        drawing: DrawSettings,
        render_scale: ScaleSettings,
        trace: TraceSettings,
        traced_occlusion: TracedOcclusionSettings,
        layout: LayoutSettings,
    }

    /// What the user's file holds: `settings` are the defaults unless `saved`, and `problem` says why it does not read.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct KeptSettings {
        saved: bool,
        settings: SceneSettings,
        problem: String,
    }

    /// What the status bar says to a request, `done` or not.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct BookAnswer {
        done: bool,
        text: String,
    }

    /// What the editor can take back: the shared settings, and beside them the scene's and the moment's. The numbers of the
    /// clip, the mode and the debug picture are the caller's own.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct EditorState {
        settings: SceneSettings,
        model_position: [f32; 3],
        model_rotation: [f32; 3],
        clip: u32,
        playing: bool,
        speed: f32,
        render_mode: u32,
        debug_view: u32,
        debug_lines: u32,
        furnace: bool,
    }

    /// The state to put on screen, unless there is no step that way.
    #[derive(Debug, Default, PartialEq)]
    struct HistoryStep {
        found: bool,
        state: EditorState,
        edits: Box<SceneEdits>,
    }

    /// Both ends included.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct FloatRange {
        min: f32,
        max: f32,
    }

    /// Both ends included.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct IntRange {
        min: i32,
        max: i32,
    }

    /// Both ends included.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct UintRange {
        min: u32,
        max: u32,
    }

    /// The CLOUDS controls' ranges; a three-axis control's range holds for each axis.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct CloudRanges {
        march_steps: IntRange,
        light_steps: IntRange,
        density: FloatRange,
        coverage: FloatRange,
        pillowness: FloatRange,
        cirrus: FloatRange,
        scale: FloatRange,
        offset: FloatRange,
        wind: FloatRange,
    }

    /// The SHADOWS controls' ranges.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ShadowRanges {
        /// What the resolution combo lists, smallest first.
        resolutions: [u32; 4],
        cascade_count: UintRange,
        pcf_radius: UintRange,
        strength: FloatRange,
        distance: FloatRange,
        split_lambda: FloatRange,
        contact: FloatRange,
    }

    /// The Sun's controls' ranges; the direction's holds for each axis of the way the light travels.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct SunRanges {
        direction: FloatRange,
        color: FloatRange,
        radiance: FloatRange,
        angular_size: FloatRange,
        ambient: FloatRange,
    }

    /// The computed sky's controls' ranges.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct AtmosphereRanges {
        haze: FloatRange,
        distance: FloatRange,
    }

    /// The FOG controls' ranges.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct FogRanges {
        density: FloatRange,
        height: FloatRange,
        glow: FloatRange,
    }

    /// The POST controls' ranges.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct PictureRanges {
        exposure_ev: FloatRange,
        auto_exposure_speed: FloatRange,
        bloom_strength: FloatRange,
        color_table_strength: FloatRange,
        ssao_strength: FloatRange,
        ssao_radius: FloatRange,
        reflection_roughness: FloatRange,
    }

    /// The PATH TRACING controls' ranges.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct TraceRanges {
        samples_per_pixel: UintRange,
        max_bounces: UintRange,
        target_samples: UintRange,
        clamp_sample: FloatRange,
        lens_radius: FloatRange,
        focus_distance: FloatRange,
    }

    /// The docks' smallest sizes and the UI scales the View menu offers.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct LayoutRanges {
        min_scene_width: f32,
        min_inspector_width: f32,
        min_profiler_height: f32,
        ui_scale: FloatRange,
    }

    /// The editor's range for every shared setting but the render scale and HDR, whose own bridges report theirs.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct SettingRanges {
        clouds: CloudRanges,
        shadows: ShadowRanges,
        sun: SunRanges,
        atmosphere: AtmosphereRanges,
        fog: FogRanges,
        picture: PictureRanges,
        trace: TraceRanges,
        /// The rays a pixel casts for each traced share of a frame's light.
        traced_rays: UintRange,
        layout: LayoutRanges,
    }

    extern "C++" {
        include!("oxidant_bridge/edits.h");
        #[namespace = "kataglyphis::oxidant::edits"]
        type SceneEdits = crate::edits::SceneEdits;
    }

    extern "Rust" {
        /// The defaults both renderers start from.
        fn default_scene_settings() -> SceneSettings;
        /// The editor's range for each setting.
        fn setting_ranges() -> SettingRanges;
        /// `settings` in the editor's ranges: each field clamped, a NaN or inf at its default.
        fn sanitize(settings: SceneSettings) -> SceneSettings;

        type PreferenceBook;

        /// This user's folder for the settings of both renderers, as UTF-8; empty where the environment names none.
        fn user_folder() -> String;
        /// The user's own defaults, one file in this UTF-8 folder; an empty one keeps nothing.
        fn new_preference_book(folder: &[u8]) -> Box<PreferenceBook>;
        /// Reads the file, which another program may have written since.
        fn read_defaults(self: &mut PreferenceBook) -> KeptSettings;
        /// What the file held when it was last read or written, else the defaults: what C++ saves its own settings over.
        fn kept_defaults(self: &PreferenceBook) -> SceneSettings;
        /// Keeps `settings` as the user's defaults. Over a file that did not read it goes only when asked twice.
        fn save_defaults(self: &mut PreferenceBook, settings: SceneSettings) -> BookAnswer;
        /// Removes the user's defaults, under the same rule.
        fn forget_defaults(self: &mut PreferenceBook) -> BookAnswer;

        type SettingsHistory;

        /// The editor's steps back and forth, none at first.
        fn new_settings_history() -> Box<SettingsHistory>;
        /// Takes note of what a frame shows, the scene's edits among it, before its editor changes anything. A step waits
        /// while a drag or a text field has the change `held`, and Auto's render scale is none.
        fn observe_settings(
            self: &mut SettingsHistory,
            now: EditorState,
            edits: &SceneEdits,
            held: bool,
        );
        /// The state a step back; Auto's render scale stays as `now` has it.
        fn undo_settings(self: &mut SettingsHistory, now: EditorState) -> HistoryStep;
        /// The state `undo_settings` left, until something else changes.
        fn redo_settings(self: &mut SettingsHistory, now: EditorState) -> HistoryStep;
        fn can_undo_settings(self: &SettingsHistory) -> bool;
        fn can_redo_settings(self: &SettingsHistory) -> bool;
        /// Forgets every step, as another scene is on screen.
        fn forget_steps(self: &mut SettingsHistory);
    }
}

/// Cannot panic; `guarded` keeps the bridge's contract all the same, as for every call.
pub fn default_scene_settings() -> ffi::SceneSettings {
    guarded(|| bridged(&Preferences::default()), nothing)
}

pub fn setting_ranges() -> ffi::SettingRanges {
    guarded(ranges, nothing)
}

pub fn sanitize(settings: ffi::SceneSettings) -> ffi::SceneSettings {
    guarded(
        || {
            let wanted = preferences(settings);
            let mut sane = bridged(&wanted.sanitized());
            // The file leaves the scene's distance out; a renderer still has its own held to the range.
            sane.shadows.distance = wanted.shadows.sanitized().distance;
            sane
        },
        nothing,
    )
}

/// `render_core`'s book, held by the C++ app.
#[derive(Default)]
pub struct PreferenceBook(preference_book::PreferenceBook);

pub fn user_folder() -> String {
    guarded(
        || {
            let folder = preference_book::user_folder().unwrap_or_default();
            // A path that is no UTF-8 cannot cross; the C++ app then keeps nothing.
            folder.to_str().unwrap_or_default().to_owned()
        },
        nothing,
    )
}

pub fn new_preference_book(folder: &[u8]) -> Box<PreferenceBook> {
    guarded(
        || {
            let mut book = preference_book::PreferenceBook::default();
            let folder = std::str::from_utf8(folder).unwrap_or_default();
            if !folder.is_empty() {
                book.keep_in(Box::new(PathBuf::from(folder)));
            }
            Box::new(PreferenceBook(book))
        },
        nothing,
    )
}

impl PreferenceBook {
    pub fn read_defaults(&mut self) -> ffi::KeptSettings {
        guarded(|| kept(self.0.open()), |reason| kept(Err(reason)))
    }

    pub fn kept_defaults(&self) -> ffi::SceneSettings {
        guarded(|| bridged(self.0.kept()), nothing)
    }

    pub fn save_defaults(&mut self, settings: ffi::SceneSettings) -> ffi::BookAnswer {
        guarded(|| answer(self.0.save(&preferences(settings))), refused)
    }

    pub fn forget_defaults(&mut self) -> ffi::BookAnswer {
        guarded(|| answer(self.0.forget()), refused)
    }
}

/// `render_core`'s steps over the C++ editor's state.
#[derive(Default)]
pub struct SettingsHistory(History<(ffi::EditorState, SceneEdits)>);

pub fn new_settings_history() -> Box<SettingsHistory> {
    guarded(Box::default, nothing)
}

impl SettingsHistory {
    pub fn observe_settings(&mut self, now: ffi::EditorState, edits: &SceneEdits, held: bool) {
        guarded(
            || self.0.observe(&(lasting(now), edits.clone()), held),
            nothing,
        );
    }

    pub fn undo_settings(&mut self, now: ffi::EditorState) -> ffi::HistoryStep {
        guarded(|| step(self.0.undo(), &now), nothing)
    }

    pub fn redo_settings(&mut self, now: ffi::EditorState) -> ffi::HistoryStep {
        guarded(|| step(self.0.redo(), &now), nothing)
    }

    pub fn can_undo_settings(&self) -> bool {
        guarded(|| self.0.can_undo(), nothing)
    }

    pub fn can_redo_settings(&self) -> bool {
        guarded(|| self.0.can_redo(), nothing)
    }

    pub fn forget_steps(&mut self) {
        guarded(|| self.0 = History::default(), nothing);
    }
}

fn kept(read: Result<Option<Preferences>, String>) -> ffi::KeptSettings {
    let (found, problem) = match read {
        Ok(found) => (found, String::new()),
        Err(problem) => (None, problem),
    };
    ffi::KeptSettings {
        saved: found.is_some(),
        settings: bridged(&found.unwrap_or_default()),
        problem,
    }
}

fn answer(outcome: Result<String, String>) -> ffi::BookAnswer {
    match outcome {
        Ok(text) => ffi::BookAnswer { done: true, text },
        Err(problem) => refused(problem),
    }
}

fn refused(text: String) -> ffi::BookAnswer {
    ffi::BookAnswer { done: false, text }
}

fn floats(range: std::ops::RangeInclusive<f32>) -> ffi::FloatRange {
    ffi::FloatRange {
        min: *range.start(),
        max: *range.end(),
    }
}

fn ints(range: std::ops::RangeInclusive<i32>) -> ffi::IntRange {
    ffi::IntRange {
        min: *range.start(),
        max: *range.end(),
    }
}

fn uints(range: std::ops::RangeInclusive<u32>) -> ffi::UintRange {
    ffi::UintRange {
        min: *range.start(),
        max: *range.end(),
    }
}

fn picture_ranges() -> ffi::PictureRanges {
    ffi::PictureRanges {
        exposure_ev: floats(picture_settings::EXPOSURE_RANGE),
        auto_exposure_speed: floats(picture_settings::ADAPTATION_RANGE),
        bloom_strength: floats(picture_settings::BLOOM_RANGE),
        color_table_strength: floats(picture_settings::COLOR_TABLE_RANGE),
        ssao_strength: floats(picture_settings::SSAO_STRENGTH_RANGE),
        ssao_radius: floats(picture_settings::SSAO_RADIUS_RANGE),
        reflection_roughness: floats(picture_settings::REFLECTION_ROUGHNESS_RANGE),
    }
}

fn trace_ranges() -> ffi::TraceRanges {
    ffi::TraceRanges {
        samples_per_pixel: uints(trace_settings::SAMPLES_PER_PIXEL),
        max_bounces: uints(trace_settings::MAX_BOUNCES),
        target_samples: uints(trace_settings::TARGET_SAMPLES),
        clamp_sample: floats(trace_settings::CLAMP_SAMPLE),
        lens_radius: floats(trace_settings::LENS_RADIUS),
        focus_distance: floats(trace_settings::FOCUS_DISTANCE),
    }
}

fn layout_ranges() -> ffi::LayoutRanges {
    ffi::LayoutRanges {
        min_scene_width: layout_settings::MIN_SCENE_WIDTH,
        min_inspector_width: layout_settings::MIN_INSPECTOR_WIDTH,
        min_profiler_height: layout_settings::MIN_PROFILER_HEIGHT,
        ui_scale: floats(layout_settings::UI_SCALE_RANGE),
    }
}

fn ranges() -> ffi::SettingRanges {
    ffi::SettingRanges {
        picture: picture_ranges(),
        trace: trace_ranges(),
        traced_rays: uints(traced_occlusion::RAYS_PER_PIXEL),
        layout: layout_ranges(),
        clouds: ffi::CloudRanges {
            march_steps: ints(clouds::MARCH_STEPS),
            light_steps: ints(clouds::LIGHT_STEPS),
            density: floats(clouds::DENSITY_RANGE),
            coverage: floats(clouds::COVERAGE_RANGE),
            pillowness: floats(clouds::PILLOWNESS_RANGE),
            cirrus: floats(clouds::CIRRUS_RANGE),
            scale: floats(clouds::SCALE_RANGE),
            offset: floats(clouds::OFFSET_RANGE),
            wind: floats(clouds::WIND_RANGE),
        },
        shadows: ffi::ShadowRanges {
            resolutions: shadow_settings::SHADOW_MAP_RESOLUTIONS,
            cascade_count: uints(1..=shadow_settings::CASCADE_COUNT as u32),
            pcf_radius: uints(0..=shadow_settings::MAX_PCF_RADIUS),
            strength: floats(shadow_settings::STRENGTH_RANGE),
            distance: floats(shadow_settings::SHADOW_DISTANCE_RANGE),
            split_lambda: floats(shadow_settings::SPLIT_LAMBDA_RANGE),
            contact: floats(shadow_settings::CONTACT_RANGE),
        },
        sun: ffi::SunRanges {
            direction: floats(sun::DIRECTION_RANGE),
            color: floats(sun::COLOR_RANGE),
            radiance: floats(sun::RADIANCE_RANGE),
            angular_size: floats(sun::ANGULAR_SIZE_RANGE),
            ambient: floats(sun::AMBIENT_RANGE),
        },
        atmosphere: ffi::AtmosphereRanges {
            haze: floats(atmosphere::HAZE_RANGE),
            distance: floats(atmosphere::DISTANCE_RANGE),
        },
        fog: ffi::FogRanges {
            density: floats(fog::DENSITY_RANGE),
            height: floats(fog::HEIGHT_RANGE),
            glow: floats(fog::GLOW_RANGE),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edits::{new_scene_edits, EditableScene};

    #[test]
    fn the_defaults_cross_the_bridge_field_for_field() {
        let settings = default_scene_settings();
        assert_eq!(preferences(settings), Preferences::default());
        assert_eq!(settings.clouds.wind, [4.0, 0.0, 1.5]);
        assert!(
            settings.clouds.shadows,
            "the owner's default: clouds shadow the sun"
        );
        assert_eq!(settings.clouds.scale, [630.0, 3.15, 630.0]);
        assert_eq!(settings.clouds.offset, [-0.364, 367.0, -18.351]);
        assert_eq!(
            (settings.shadows.resolution, settings.shadows.cascade_count),
            (2048, 3)
        );
        let sun = settings.sun;
        assert_eq!(
            (sun.direction, sun.color),
            ([0.5, 0.8, 0.3], [1.0, 0.97, 0.92])
        );
        assert_eq!((sun.radiance, sun.ambient), (5.0, 0.35), "the owner's Sun");
        assert_eq!(sun.angular_size, 0.53, "as wide as the real one");
        let atmosphere = settings.atmosphere;
        assert!(!atmosphere.enabled, "the photo sky is the default");
        assert!(!settings.fog.enabled, "a scene starts in clear air");
        assert!(settings.sky_visibility, "a courtyard does not glow");
        assert_eq!(sanitize(settings), settings, "the defaults are sane");
        let off = ffi::SceneSettings {
            sky_visibility: false,
            ..settings
        };
        assert_eq!(sanitize(off), off, "a switch stays where it is set");
    }

    #[test]
    fn every_range_is_render_cores() {
        let ranges = setting_ranges();
        let clouds = ranges.clouds;
        assert_eq!(
            (clouds.march_steps, clouds.light_steps),
            (
                ffi::IntRange { min: 4, max: 128 },
                ffi::IntRange { min: 1, max: 128 }
            )
        );
        let range = |min, max| ffi::FloatRange { min, max };
        assert_eq!(clouds.density, range(0.001, 1.0));
        let unit = range(0.0, 1.0);
        assert_eq!(
            [clouds.coverage, clouds.pillowness, clouds.cirrus],
            [unit; 3]
        );
        assert_eq!(clouds.scale, range(0.001, 1000.0));
        assert_eq!(clouds.offset, range(-200.0, 400.0));
        assert_eq!(clouds.wind, range(-100.0, 100.0), "the owner's ±100");
        let shadows = ranges.shadows;
        assert_eq!(shadows.resolutions, [512, 1024, 2048, 4096]);
        assert_eq!(shadows.cascade_count, ffi::UintRange { min: 1, max: 3 });
        assert_eq!(shadows.pcf_radius, ffi::UintRange { min: 0, max: 5 });
        assert_eq!(
            [shadows.strength, shadows.split_lambda, shadows.contact],
            [unit; 3]
        );
        assert_eq!(shadows.distance, range(5.0, 500.0));
        let sun = ranges.sun;
        assert_eq!(sun.direction, range(-1.0, 1.0));
        assert_eq!(sun.color, unit);
        assert_eq!(sun.radiance, range(0.0, 50.0));
        assert_eq!(sun.angular_size, range(0.0, 10.0));
        assert_eq!(sun.ambient, range(0.0, 2.0));
        assert_eq!(ranges.atmosphere.haze, range(0.0, 10.0));
        assert_eq!(ranges.atmosphere.distance, range(0.0, 50.0));
        let fog = ranges.fog;
        assert_eq!(fog.density, range(0.0, 0.95));
        assert_eq!(fog.height, range(0.02, 2.0));
        assert_eq!(fog.glow, range(0.0, 0.9));
    }

    #[test]
    fn the_pictures_the_tracers_and_the_layouts_ranges_are_render_cores() {
        let ranges = setting_ranges();
        let range = |min, max| ffi::FloatRange { min, max };
        let count = |min, max| ffi::UintRange { min, max };
        let picture = ffi::PictureRanges {
            exposure_ev: range(-4.0, 4.0),
            auto_exposure_speed: range(0.1, 10.0),
            bloom_strength: range(0.0, 2.0),
            color_table_strength: range(0.0, 1.0),
            ssao_strength: range(0.0, 1.0),
            ssao_radius: range(0.1, 5.0),
            reflection_roughness: range(0.05, 1.0),
        };
        assert_eq!(ranges.picture, picture);
        let trace = ffi::TraceRanges {
            samples_per_pixel: count(1, 64),
            max_bounces: count(1, 16),
            target_samples: count(0, kataglyphis_render_core::path_target::MAX_TARGET),
            clamp_sample: range(0.0, 100.0),
            lens_radius: range(0.0, 1.0),
            focus_distance: range(0.1, 100.0),
        };
        assert_eq!(ranges.trace, trace);
        assert_eq!(ranges.traced_rays, count(1, 8));
        let layout = ffi::LayoutRanges {
            min_scene_width: 180.0,
            min_inspector_width: 260.0,
            min_profiler_height: 116.0,
            ui_scale: range(0.85, 1.5),
        };
        assert_eq!(ranges.layout, layout);
    }

    #[test]
    fn sanitize_applies_render_cores_clamps_to_every_section() {
        let mut wild = default_scene_settings();
        wild.clouds.march_steps = 0;
        wild.clouds.light_steps = 1000;
        wild.clouds.density = 0.0;
        wild.clouds.scale = [0.0, -5.0, 2.0];
        wild.clouds.coverage = 4.0;
        wild.clouds.offset = [f32::NAN, 500.0, -500.0];
        wild.clouds.wind = [300.0, 0.0, 0.0];
        wild.sun.radiance = 80.0;
        wild.sun.angular_size = 90.0;
        wild.sun.ambient = f32::NAN;
        wild.sun.direction = [0.0, 3.0, -2.0];
        wild.shadows.resolution = 3000;
        wild.shadows.cascade_count = 9;
        wild.shadows.pcf_radius = 40;
        wild.shadows.soft_edges = false;
        wild.shadows.strength = f32::NAN;
        wild.shadows.distance = 0.5;
        wild.shadows.split_lambda = 7.0;
        wild.shadows.contact = 7.0;
        wild.atmosphere.haze = 40.0;
        wild.atmosphere.distance = 90.0;
        wild.fog.density = 3.0;
        wild.fog.height = f32::NAN;
        wild.fog.glow = -1.0;
        let sane = sanitize(wild);
        assert_eq!((sane.clouds.march_steps, sane.clouds.light_steps), (4, 128));
        assert_eq!(sane.clouds.density, 0.001);
        assert_eq!(sane.clouds.scale, [0.001, 0.001, 2.0]);
        assert_eq!(sane.clouds.coverage, 1.0);
        assert_eq!(
            sane.clouds.offset,
            [-0.364, 400.0, -200.0],
            "a NaN takes the default"
        );
        assert_eq!(sane.clouds.wind, [100.0, 0.0, 0.0]);
        let expected_sun = ffi::SunSettings {
            direction: [0.0, 1.0, -1.0],
            radiance: 50.0,
            angular_size: 10.0,
            ambient: 0.35,
            ..wild.sun
        };
        assert_eq!(sane.sun, expected_sun, "a NaN takes the default");
        let expected = ffi::ShadowSettings {
            resolution: 2048,
            cascade_count: 3,
            pcf_radius: 5,
            strength: 0.65,
            distance: 5.0,
            split_lambda: 1.0,
            contact: 1.0,
            ..wild.shadows
        };
        assert_eq!(sane.shadows, expected);
        assert_eq!(
            (sane.atmosphere.haze, sane.atmosphere.distance),
            (10.0, 50.0)
        );
        let fog = sane.fog;
        assert_eq!((fog.density, fog.height, fog.glow), (0.95, 0.2, 0.0));
    }

    /// The defaults with a value of every new group changed, the choices among them.
    fn changed() -> ffi::SceneSettings {
        let mut settings = default_scene_settings();
        settings.sun.radiance = 9.0;
        settings.skybox = false;
        settings.sky_visibility = false;
        settings.picture.tonemapper = ffi::Tonemapper::Agx;
        settings.picture.bent_normals = true;
        settings.picture.reflections = ffi::ReflectionSettings {
            enabled: true,
            roughness: 0.75,
        };
        settings.hdr.peak = 800.0;
        settings.drawing.raster_path = ffi::RasterPath::Deferred;
        settings.drawing.fxaa = ffi::FxaaMode::Off;
        settings.drawing.gpu_culling = true;
        settings.drawing.levels_of_detail = true;
        settings.drawing.msaa = true;
        settings.render_scale.auto_scale = true;
        settings.trace.max_bounces = 3;
        settings.trace.sample_sky = false;
        settings.trace.sample_emitters = false;
        settings.traced_occlusion.ambient = true;
        settings.traced_occlusion.rays_per_pixel = 4;
        settings.layout.show_profiler = false;
        settings
    }

    fn book_in(folder: &std::path::Path) -> Box<PreferenceBook> {
        new_preference_book(folder.to_str().unwrap().as_bytes())
    }

    #[test]
    fn what_the_user_saves_comes_back_until_they_forget_it() {
        let dir = tempfile::tempdir().unwrap();
        let mut book = book_in(dir.path());
        let nothing_saved = ffi::KeptSettings {
            saved: false,
            settings: default_scene_settings(),
            problem: String::new(),
        };
        assert_eq!(book.read_defaults(), nothing_saved);
        let answer = book.save_defaults(changed());
        assert!(answer.done, "{answer:?}");
        assert!(answer.text.contains("preferences.json"), "{answer:?}");
        let kept = book_in(dir.path()).read_defaults();
        assert!(kept.saved);
        assert_eq!(kept.settings, changed());
        assert_eq!(book.kept_defaults(), changed());
        assert!(book.forget_defaults().done);
        assert_eq!(book.kept_defaults(), default_scene_settings());
        assert_eq!(book.read_defaults(), nothing_saved);
    }

    fn shown() -> ffi::EditorState {
        ffi::EditorState {
            settings: default_scene_settings(),
            playing: true,
            speed: 1.0,
            ..Default::default()
        }
    }

    #[test]
    fn a_change_is_taken_back_and_made_again() {
        let (mut history, file) = (new_settings_history(), new_scene_edits());
        let before = shown();
        history.observe_settings(before, &file, false);
        assert!(!history.can_undo_settings() && !history.can_redo_settings());
        assert_eq!(history.undo_settings(before), ffi::HistoryStep::default());
        let mut after = before;
        after.settings.picture.bloom_strength = 1.25;
        after.model_position = [3.0, 0.0, 0.0];
        history.observe_settings(after, &file, true);
        assert!(!history.can_undo_settings(), "the drag goes on");
        history.observe_settings(after, &file, false);
        let step = history.undo_settings(after);
        assert!(step.found);
        assert_eq!(step.state, before);
        history.observe_settings(before, &file, false);
        assert!(history.can_redo_settings(), "no change by the user");
        assert_eq!(history.redo_settings(before).state, after);
        history.forget_steps();
        assert!(!history.can_undo_settings() && !history.can_redo_settings());
    }

    #[test]
    fn autos_scale_is_no_step_and_goes_on_through_one() {
        let (mut history, file) = (new_settings_history(), new_scene_edits());
        let mut now = shown();
        now.settings.render_scale.auto_scale = true;
        history.observe_settings(now, &file, false);
        now.settings.render_scale.scale = 0.5;
        history.observe_settings(now, &file, false);
        assert!(!history.can_undo_settings(), "Auto moved it");
        now.furnace = true;
        history.observe_settings(now, &file, false);
        now.settings.render_scale.scale = 0.75;
        let back = history.undo_settings(now).state;
        assert!(!back.furnace);
        assert_eq!(back.settings.render_scale.scale, 0.75);
    }

    /// Each switch and the cutoff is a step of its own, and a drag of a row is one.
    #[test]
    fn an_edit_of_the_scene_is_taken_back_and_made_again() {
        let model = crate::edits::tests::loaded();
        let scene = &*model.editable;
        let changes: [fn(&mut SceneEdits, &EditableScene); 4] = [
            |edits, scene| edits.set_material_row(scene, 0, 2, &[0.75, 0.0, 0.0]),
            |edits, scene| edits.switch_light(scene, 0, false),
            |edits, _| edits.switch_sun(false),
            |edits, scene| edits.set_light_row(scene, 0, 1, &[7.0, 0.0, 0.0]),
        ];
        let mut history = new_settings_history();
        let mut seen = vec![new_scene_edits()];
        history.observe_settings(shown(), &seen[0], false);
        for change in changes {
            let mut edits = seen[seen.len() - 1].another_edits();
            change(&mut edits, scene);
            assert!(!edits.same_edits(&seen[seen.len() - 1]), "it changes them");
            history.observe_settings(shown(), &edits, true);
            history.observe_settings(shown(), &edits, false);
            seen.push(edits);
        }
        for expected in seen.iter().rev().skip(1) {
            let step = history.undo_settings(shown());
            assert!(step.found && step.edits.same_edits(expected));
            assert_eq!(step.state, shown(), "nothing else moves");
        }
        assert!(!history.can_undo_settings());
        for expected in &seen[1..] {
            let step = history.redo_settings(shown());
            assert!(step.found && step.edits.same_edits(expected));
        }
        assert!(!history.can_redo_settings());
    }

    #[test]
    fn what_the_book_cannot_do_says_why() {
        for folder in [&b""[..], b"\xff"] {
            let mut nowhere = new_preference_book(folder);
            assert!(!nowhere.read_defaults().saved);
            let answer = nowhere.save_defaults(changed());
            assert!(!answer.done && !answer.text.is_empty());
        }
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("preferences.json"), "my notes").unwrap();
        let mut book = book_in(dir.path());
        let kept = book.read_defaults();
        assert!(!kept.saved && kept.problem.contains("preferences.json"));
        assert_eq!(kept.settings, default_scene_settings());
        assert!(!book.save_defaults(changed()).done, "said once");
        assert!(book.save_defaults(changed()).done, "asked again");
        let folder = preference_book::user_folder().unwrap_or_default();
        assert_eq!(PathBuf::from(user_folder()), folder);
    }
}
