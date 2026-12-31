//! The user's own defaults: every setting of how a picture is made and shown, and the editor's layout, as one JSON file
//! for both renderers. What each setting starts at is its type's `Default` and nowhere else.

use serde::{Deserialize, Serialize};

use crate::atmosphere::AtmosphereSettings;
use crate::clouds::CloudSettings;
use crate::fog::FogSettings;
use crate::fxaa_mode::FxaaMode;
use crate::hdr_display::HdrSettings;
use crate::layout_settings::LayoutSettings;
use crate::lenient::known;
use crate::picture_settings::PictureSettings;
use crate::raster_path::RasterPath;
use crate::render_scale::RenderScale;
use crate::shadow_settings::ShadowSettings;
use crate::sun::SunSettings;
use crate::trace_settings::TraceSettings;
use crate::traced_occlusion::TracedOcclusionSettings;

/// The version this build writes. It reads any: what it does not know it leaves out, what is missing is at its default.
pub const VERSION: u32 = 1;
/// Whether both editors' "Occluded" starts on.
pub const SKY_VISIBILITY: bool = true;

/// The Sky tab's switches beside the air.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkySettings {
    /// The skybox; without it the background is one navy.
    pub skybox: bool,
    /// "Occluded": the scene hides the sky's light from what lies inside it.
    pub visibility: bool,
}

impl Default for SkySettings {
    fn default() -> Self {
        Self {
            skybox: true,
            visibility: SKY_VISIBILITY,
        }
    }
}

/// How a frame is drawn, whatever it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DrawSettings {
    #[serde(deserialize_with = "known")]
    pub raster_path: RasterPath,
    /// Temporal anti-aliasing, which runs in place of FXAA.
    pub temporal: bool,
    #[serde(deserialize_with = "known")]
    pub fxaa: FxaaMode,
    pub frustum_culling: bool,
    /// Draws only what no nearer surface hides.
    pub occlusion_queries: bool,
    /// How the WebGPU renderer finds that out; the C++ engine has one way and hands this on as it read it.
    pub gpu_culling: bool,
    /// Far meshes with fewer triangles ([`crate::lod`]).
    pub levels_of_detail: bool,
    /// Four samples on the C++ engine's forward path; the WebGPU renderer always takes them and hands this on.
    pub msaa: bool,
    pub vsync: bool,
}

impl Default for DrawSettings {
    fn default() -> Self {
        Self {
            raster_path: RasterPath::default(),
            temporal: false,
            fxaa: FxaaMode::default(),
            frustum_culling: true,
            occlusion_queries: false,
            gpu_culling: false,
            levels_of_detail: false,
            msaa: false,
            vsync: true,
        }
    }
}

/// Everything a user may keep. A scene's and a moment's settings are no part of it: where a model stands, its clip, the
/// render mode, the debug view, the camera.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub version: u32,
    pub sun: SunSettings,
    pub sky: SkySettings,
    pub atmosphere: AtmosphereSettings,
    pub fog: FogSettings,
    pub clouds: CloudSettings,
    pub shadows: ShadowSettings,
    pub picture: PictureSettings,
    pub hdr: HdrSettings,
    pub drawing: DrawSettings,
    pub render_scale: RenderScale,
    pub trace: TraceSettings,
    pub traced_occlusion: TracedOcclusionSettings,
    pub layout: LayoutSettings,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            version: VERSION,
            sun: SunSettings::default(),
            sky: SkySettings::default(),
            atmosphere: AtmosphereSettings::default(),
            fog: FogSettings::default(),
            clouds: CloudSettings::default(),
            shadows: ShadowSettings::default(),
            picture: PictureSettings::default(),
            hdr: HdrSettings::default(),
            drawing: DrawSettings::default(),
            render_scale: RenderScale::default(),
            trace: TraceSettings::default(),
            traced_occlusion: TracedOcclusionSettings::default(),
            layout: LayoutSettings::default(),
        }
    }
}

impl Preferences {
    /// Every value in its editor's range, and the two the file leaves out at their defaults: a load sets the shadows'
    /// distance, and the furnace is a test.
    pub fn sanitized(&self) -> Self {
        Self {
            version: VERSION,
            sun: self.sun.sanitized(),
            sky: self.sky,
            atmosphere: self.atmosphere.sanitized(),
            fog: self.fog.sanitized(),
            clouds: self.clouds.sanitized(),
            shadows: ShadowSettings {
                distance: ShadowSettings::default().distance,
                ..self.shadows.sanitized()
            },
            picture: self.picture.sanitized(),
            hdr: self.hdr.sanitized(),
            drawing: self.drawing,
            render_scale: self.render_scale.sanitized(),
            trace: TraceSettings {
                furnace: None,
                ..self.trace.clamped()
            },
            traced_occlusion: self.traced_occlusion.sanitized(),
            layout: self.layout.sanitized(),
        }
    }

    /// Reads what any build wrote; an error says why `text` is no settings file.
    pub fn parse(text: &str) -> Result<Self, String> {
        let read: Self = serde_json::from_str(text).map_err(|err| err.to_string())?;
        Ok(read.sanitized())
    }

    pub fn to_json(&self) -> Result<String, String> {
        let text =
            serde_json::to_string_pretty(&self.sanitized()).map_err(|err| err.to_string())?;
        Ok(text + "\n")
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use glam::Vec3;
    use serde_json::Value;

    use super::*;
    use crate::picture_settings::{ReflectionSettings, Tonemapper};
    use crate::trace_settings::FurnaceSettings;

    /// Every kept value away from its default and in its range, as literals, so that a new field must join.
    pub(crate) fn changed() -> Preferences {
        Preferences {
            version: VERSION,
            sun: SunSettings {
                direction: Vec3::new(-0.5, 0.25, 1.0),
                color: Vec3::new(0.5, 0.25, 0.75),
                radiance: 12.5,
                angular_size: 2.0,
                ambient: 0.75,
            },
            sky: SkySettings {
                skybox: false,
                visibility: false,
            },
            atmosphere: AtmosphereSettings {
                enabled: true,
                haze: 3.0,
                distance: 20.0,
            },
            fog: FogSettings {
                enabled: true,
                density: 0.7,
                height: 0.5,
                glow: 0.1,
            },
            clouds: changed_clouds(),
            shadows: ShadowSettings {
                enabled: false,
                resolution: 1024,
                cascade_count: 2,
                pcf_radius: 4,
                soft_edges: false,
                strength: 0.2,
                distance: ShadowSettings::default().distance,
                split_lambda: 0.5,
                contact: 0.3,
                punctual: false,
            },
            picture: changed_picture(),
            hdr: HdrSettings {
                enabled: true,
                paper_white: 250.0,
                peak: 1500.0,
            },
            drawing: DrawSettings {
                raster_path: RasterPath::Deferred,
                temporal: true,
                fxaa: FxaaMode::Deferred,
                frustum_culling: false,
                occlusion_queries: true,
                gpu_culling: true,
                levels_of_detail: true,
                msaa: true,
                vsync: false,
            },
            render_scale: RenderScale {
                scale: 0.5,
                auto: true,
                target_fps: 30.0,
            },
            trace: changed_trace(),
            traced_occlusion: TracedOcclusionSettings {
                shadows: true,
                ambient: true,
                rays_per_pixel: 4,
            },
            layout: LayoutSettings {
                scene_width: 200.0,
                inspector_width: 400.0,
                profiler_height: 150.0,
                show_scene: false,
                show_inspector: false,
                show_profiler: false,
                ui_scale: 1.25,
            },
        }
    }

    fn changed_picture() -> PictureSettings {
        PictureSettings {
            exposure_ev: 1.5,
            auto_exposure: true,
            auto_exposure_speed: 1.0,
            bloom_strength: 0.1,
            tonemapper: Tonemapper::PbrNeutral,
            dither: false,
            color_table_strength: 0.25,
            ssao_strength: 0.1,
            ssao_radius: 2.5,
            bent_normals: true,
            reflections: ReflectionSettings {
                enabled: true,
                roughness: 0.9,
            },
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
            furnace: None,
        }
    }

    fn changed_clouds() -> CloudSettings {
        CloudSettings {
            enabled: true,
            march_steps: 16,
            light_steps: 6,
            density: 0.5,
            coverage: 0.25,
            pillowness: 0.5,
            cirrus: 0.5,
            powder: false,
            scale: Vec3::new(1.0, 2.0, 3.0),
            offset: Vec3::new(4.0, 5.0, 6.0),
            wind: Vec3::new(7.0, 8.0, 9.0),
            half_resolution: false,
            shadows: false,
        }
    }

    /// The paths of every value in `one` that `other` holds too.
    fn same(one: &Value, other: &Value, path: &str, found: &mut Vec<String>) {
        match one {
            Value::Object(fields) => fields.iter().for_each(|(name, value)| {
                same(value, &other[name], &format!("{path}/{name}"), found);
            }),
            _ if one == other => found.push(path.to_owned()),
            _ => {}
        }
    }

    fn json(preferences: &Preferences) -> Value {
        serde_json::from_str(&preferences.to_json().unwrap()).unwrap()
    }

    #[test]
    fn every_setting_comes_back_from_the_file() {
        let changed = changed();
        assert_eq!(Preferences::parse(&changed.to_json().unwrap()), Ok(changed));
        let mut unchanged = Vec::new();
        same(
            &json(&changed),
            &json(&Preferences::default()),
            "",
            &mut unchanged,
        );
        assert_eq!(unchanged, ["/version"], "the test must change every value");
    }

    #[test]
    fn a_scenes_shadow_distance_and_the_furnace_stay_out_of_the_file() {
        let mut moment = changed();
        moment.shadows.distance = 400.0;
        moment.trace.furnace = Some(FurnaceSettings::default());
        let file = json(&moment);
        assert!(
            file["shadows"].get("distance").is_none() && file["trace"].get("furnace").is_none()
        );
        assert_eq!(moment.sanitized(), changed());
    }

    #[test]
    fn a_newer_or_an_older_builds_file_reads_as_far_as_it_is_known() {
        let newer = r#"{
            "version": 7,
            "rays": {"count": 3},
            "picture": {"tonemapper": "of_the_future", "bloom_strength": 0.25, "grain": 1},
            "drawing": {"raster_path": "visibility_buffer", "fxaa": "off"}
        }"#;
        let read = Preferences::parse(newer).unwrap();
        let mut expected = Preferences::default();
        expected.picture.bloom_strength = 0.25;
        expected.drawing.fxaa = FxaaMode::Off;
        assert_eq!(read, expected);
        assert_eq!(Preferences::parse("{}"), Ok(Preferences::default()));
    }

    #[test]
    fn values_beyond_the_editors_ranges_are_held_to_them() {
        let wild = r#"{
            "sun": {"radiance": 900, "ambient": 1e300},
            "atmosphere": {"haze": -1},
            "fog": {"density": 3},
            "clouds": {"march_steps": 100000},
            "shadows": {"resolution": 3000},
            "picture": {"ssao_radius": 0},
            "hdr": {"peak": 1},
            "render_scale": {"scale": 9},
            "trace": {"max_bounces": 0},
            "layout": {"ui_scale": 40}
        }"#;
        let read = Preferences::parse(wild).unwrap();
        assert_eq!((read.sun.radiance, read.sun.ambient), (50.0, 0.35));
        assert_eq!((read.atmosphere.haze, read.fog.density), (0.0, 0.95));
        assert_eq!(
            (read.clouds.march_steps, read.shadows.resolution),
            (128, 2048)
        );
        assert_eq!((read.picture.ssao_radius, read.hdr.peak), (0.1, 400.0));
        assert_eq!((read.render_scale.scale, read.trace.max_bounces), (1.0, 1));
        assert_eq!(read.layout.ui_scale, 1.5);
        let mut broken = changed();
        broken.sun.ambient = f32::NAN;
        assert_eq!(
            json(&broken)["sun"]["ambient"],
            json(&Preferences::default())["sun"]["ambient"]
        );
    }

    #[test]
    fn what_is_no_settings_file_says_so() {
        for text in [
            "",
            "nonsense",
            r#"{"hdr": true}"#,
            r#"{"sun": {"radiance": "bright"}}"#,
        ] {
            assert!(Preferences::parse(text).is_err(), "{text:?}");
        }
    }
}
