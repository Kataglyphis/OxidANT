//! The settings' way over the bridge and back. Each struct is built whole on both sides, so a field that only one of them
//! has does not compile.

use kataglyphis_render_core::atmosphere::AtmosphereSettings;
use kataglyphis_render_core::clouds::CloudSettings;
use kataglyphis_render_core::fog::FogSettings;
use kataglyphis_render_core::fxaa_mode::FxaaMode;
use kataglyphis_render_core::hdr_display::HdrSettings;
use kataglyphis_render_core::layout_settings::LayoutSettings;
use kataglyphis_render_core::picture_settings::{PictureSettings, ReflectionSettings, Tonemapper};
use kataglyphis_render_core::preferences::{DrawSettings, Preferences, SkySettings, VERSION};
use kataglyphis_render_core::raster_path::RasterPath;
use kataglyphis_render_core::render_scale::RenderScale;
use kataglyphis_render_core::shadow_settings::ShadowSettings;
use kataglyphis_render_core::sun::SunSettings;
use kataglyphis_render_core::trace_settings::TraceSettings;
use kataglyphis_render_core::traced_occlusion::TracedOcclusionSettings;

use super::ffi;
use crate::edits::SceneEdits;

/// `kept` for C++, without its version, which is the file's.
pub(super) fn bridged(kept: &Preferences) -> ffi::SceneSettings {
    ffi::SceneSettings {
        clouds: bridged_clouds(kept.clouds),
        shadows: bridged_shadows(kept.shadows),
        sun: bridged_sun(kept.sun),
        atmosphere: bridged_atmosphere(kept.atmosphere),
        fog: bridged_fog(kept.fog),
        skybox: kept.sky.skybox,
        sky_visibility: kept.sky.visibility,
        picture: bridged_picture(kept.picture),
        hdr: bridged_hdr(kept.hdr),
        drawing: bridged_drawing(kept.drawing),
        render_scale: bridged_render_scale(kept.render_scale),
        trace: bridged_trace(kept.trace),
        traced_occlusion: bridged_traced_occlusion(kept.traced_occlusion),
        layout: bridged_layout(kept.layout),
    }
}

/// `settings` from C++, where a choice outside its enum becomes the default's.
pub(super) fn preferences(settings: ffi::SceneSettings) -> Preferences {
    Preferences {
        version: VERSION,
        sky: SkySettings {
            skybox: settings.skybox,
            visibility: settings.sky_visibility,
        },
        clouds: core_clouds(settings.clouds),
        shadows: core_shadows(settings.shadows),
        sun: core_sun(settings.sun),
        atmosphere: core_atmosphere(settings.atmosphere),
        fog: core_fog(settings.fog),
        picture: core_picture(settings.picture),
        hdr: core_hdr(settings.hdr),
        drawing: core_drawing(settings.drawing),
        render_scale: core_render_scale(settings.render_scale),
        trace: core_trace(settings.trace),
        traced_occlusion: core_traced_occlusion(settings.traced_occlusion),
        layout: core_layout(settings.layout),
    }
}

fn bridged_clouds(clouds: CloudSettings) -> ffi::CloudSettings {
    ffi::CloudSettings {
        enabled: clouds.enabled,
        march_steps: clouds.march_steps,
        light_steps: clouds.light_steps,
        density: clouds.density,
        coverage: clouds.coverage,
        pillowness: clouds.pillowness,
        cirrus: clouds.cirrus,
        powder: clouds.powder,
        scale: clouds.scale.into(),
        offset: clouds.offset.into(),
        wind: clouds.wind.into(),
        half_resolution: clouds.half_resolution,
        shadows: clouds.shadows,
    }
}

fn core_clouds(clouds: ffi::CloudSettings) -> CloudSettings {
    CloudSettings {
        enabled: clouds.enabled,
        march_steps: clouds.march_steps,
        light_steps: clouds.light_steps,
        density: clouds.density,
        coverage: clouds.coverage,
        pillowness: clouds.pillowness,
        cirrus: clouds.cirrus,
        powder: clouds.powder,
        scale: clouds.scale.into(),
        offset: clouds.offset.into(),
        wind: clouds.wind.into(),
        half_resolution: clouds.half_resolution,
        shadows: clouds.shadows,
    }
}

fn bridged_shadows(shadows: ShadowSettings) -> ffi::ShadowSettings {
    ffi::ShadowSettings {
        enabled: shadows.enabled,
        resolution: shadows.resolution,
        cascade_count: shadows.cascade_count,
        pcf_radius: shadows.pcf_radius,
        soft_edges: shadows.soft_edges,
        strength: shadows.strength,
        distance: shadows.distance,
        split_lambda: shadows.split_lambda,
        contact: shadows.contact,
        punctual: shadows.punctual,
    }
}

fn core_shadows(shadows: ffi::ShadowSettings) -> ShadowSettings {
    ShadowSettings {
        enabled: shadows.enabled,
        resolution: shadows.resolution,
        cascade_count: shadows.cascade_count,
        pcf_radius: shadows.pcf_radius,
        soft_edges: shadows.soft_edges,
        strength: shadows.strength,
        distance: shadows.distance,
        split_lambda: shadows.split_lambda,
        contact: shadows.contact,
        punctual: shadows.punctual,
    }
}

fn bridged_sun(sun: SunSettings) -> ffi::SunSettings {
    ffi::SunSettings {
        direction: sun.direction.into(),
        color: sun.color.into(),
        radiance: sun.radiance,
        angular_size: sun.angular_size,
        ambient: sun.ambient,
    }
}

fn core_sun(sun: ffi::SunSettings) -> SunSettings {
    SunSettings {
        direction: sun.direction.into(),
        color: sun.color.into(),
        radiance: sun.radiance,
        angular_size: sun.angular_size,
        ambient: sun.ambient,
    }
}

fn bridged_atmosphere(atmosphere: AtmosphereSettings) -> ffi::AtmosphereSettings {
    ffi::AtmosphereSettings {
        enabled: atmosphere.enabled,
        haze: atmosphere.haze,
        distance: atmosphere.distance,
    }
}

fn core_atmosphere(atmosphere: ffi::AtmosphereSettings) -> AtmosphereSettings {
    AtmosphereSettings {
        enabled: atmosphere.enabled,
        haze: atmosphere.haze,
        distance: atmosphere.distance,
    }
}

fn bridged_fog(fog: FogSettings) -> ffi::FogSettings {
    ffi::FogSettings {
        enabled: fog.enabled,
        density: fog.density,
        height: fog.height,
        glow: fog.glow,
    }
}

fn core_fog(fog: ffi::FogSettings) -> FogSettings {
    FogSettings {
        enabled: fog.enabled,
        density: fog.density,
        height: fog.height,
        glow: fog.glow,
    }
}

fn bridged_picture(picture: PictureSettings) -> ffi::PictureSettings {
    ffi::PictureSettings {
        exposure_ev: picture.exposure_ev,
        auto_exposure: picture.auto_exposure,
        auto_exposure_speed: picture.auto_exposure_speed,
        bloom_strength: picture.bloom_strength,
        tonemapper: match picture.tonemapper {
            Tonemapper::Aces => ffi::Tonemapper::Aces,
            Tonemapper::PbrNeutral => ffi::Tonemapper::PbrNeutral,
            Tonemapper::Agx => ffi::Tonemapper::Agx,
        },
        dither: picture.dither,
        color_table_strength: picture.color_table_strength,
        ssao_strength: picture.ssao_strength,
        ssao_radius: picture.ssao_radius,
        bent_normals: picture.bent_normals,
        reflections: ffi::ReflectionSettings {
            enabled: picture.reflections.enabled,
            roughness: picture.reflections.roughness,
        },
    }
}

fn core_picture(picture: ffi::PictureSettings) -> PictureSettings {
    PictureSettings {
        exposure_ev: picture.exposure_ev,
        auto_exposure: picture.auto_exposure,
        auto_exposure_speed: picture.auto_exposure_speed,
        bloom_strength: picture.bloom_strength,
        tonemapper: match picture.tonemapper {
            ffi::Tonemapper::Aces => Tonemapper::Aces,
            ffi::Tonemapper::PbrNeutral => Tonemapper::PbrNeutral,
            ffi::Tonemapper::Agx => Tonemapper::Agx,
            _ => Tonemapper::default(),
        },
        dither: picture.dither,
        color_table_strength: picture.color_table_strength,
        ssao_strength: picture.ssao_strength,
        ssao_radius: picture.ssao_radius,
        bent_normals: picture.bent_normals,
        reflections: ReflectionSettings {
            enabled: picture.reflections.enabled,
            roughness: picture.reflections.roughness,
        },
    }
}

fn bridged_hdr(hdr: HdrSettings) -> ffi::HdrSettings {
    ffi::HdrSettings {
        enabled: hdr.enabled,
        paper_white: hdr.paper_white,
        peak: hdr.peak,
    }
}

fn core_hdr(hdr: ffi::HdrSettings) -> HdrSettings {
    HdrSettings {
        enabled: hdr.enabled,
        paper_white: hdr.paper_white,
        peak: hdr.peak,
    }
}

fn bridged_drawing(drawing: DrawSettings) -> ffi::DrawSettings {
    ffi::DrawSettings {
        raster_path: match drawing.raster_path {
            RasterPath::Forward => ffi::RasterPath::Forward,
            RasterPath::Deferred => ffi::RasterPath::Deferred,
        },
        temporal: drawing.temporal,
        fxaa: match drawing.fxaa {
            FxaaMode::Off => ffi::FxaaMode::Off,
            FxaaMode::Deferred => ffi::FxaaMode::Deferred,
            FxaaMode::Always => ffi::FxaaMode::Always,
        },
        frustum_culling: drawing.frustum_culling,
        occlusion_queries: drawing.occlusion_queries,
        gpu_culling: drawing.gpu_culling,
        levels_of_detail: drawing.levels_of_detail,
        msaa: drawing.msaa,
        vsync: drawing.vsync,
    }
}

fn core_drawing(drawing: ffi::DrawSettings) -> DrawSettings {
    DrawSettings {
        raster_path: match drawing.raster_path {
            ffi::RasterPath::Forward => RasterPath::Forward,
            ffi::RasterPath::Deferred => RasterPath::Deferred,
            _ => RasterPath::default(),
        },
        temporal: drawing.temporal,
        fxaa: match drawing.fxaa {
            ffi::FxaaMode::Off => FxaaMode::Off,
            ffi::FxaaMode::Deferred => FxaaMode::Deferred,
            ffi::FxaaMode::Always => FxaaMode::Always,
            _ => FxaaMode::default(),
        },
        frustum_culling: drawing.frustum_culling,
        occlusion_queries: drawing.occlusion_queries,
        gpu_culling: drawing.gpu_culling,
        levels_of_detail: drawing.levels_of_detail,
        msaa: drawing.msaa,
        vsync: drawing.vsync,
    }
}

fn bridged_render_scale(render_scale: RenderScale) -> ffi::ScaleSettings {
    ffi::ScaleSettings {
        scale: render_scale.scale,
        auto_scale: render_scale.auto,
        target_fps: render_scale.target_fps,
    }
}

fn core_render_scale(render_scale: ffi::ScaleSettings) -> RenderScale {
    RenderScale {
        scale: render_scale.scale,
        auto: render_scale.auto_scale,
        target_fps: render_scale.target_fps,
    }
}

/// `state` without what moves by itself, so a frame that only goes on is no change to undo.
pub(super) fn lasting(state: ffi::EditorState) -> ffi::EditorState {
    steered_as(state, RenderScale::default())
}

/// What the caller puts on screen after `now`.
pub(super) fn step(
    found: Option<(ffi::EditorState, SceneEdits)>,
    now: &ffi::EditorState,
) -> ffi::HistoryStep {
    let scale = core_render_scale(now.settings.render_scale);
    found.map_or_else(ffi::HistoryStep::default, |(state, edits)| {
        ffi::HistoryStep {
            found: true,
            state: steered_as(state, scale),
            edits: Box::new(edits),
        }
    })
}

fn steered_as(mut state: ffi::EditorState, now: RenderScale) -> ffi::EditorState {
    let kept = core_render_scale(state.settings.render_scale);
    state.settings.render_scale = bridged_render_scale(kept.steered_as(&now));
    state
}

fn bridged_trace(trace: TraceSettings) -> ffi::TraceSettings {
    ffi::TraceSettings {
        samples_per_pixel: trace.samples_per_pixel,
        max_bounces: trace.max_bounces,
        target_samples: trace.target_samples,
        clamp_sample: trace.clamp_sample,
        lens_radius: trace.lens_radius,
        focus_distance: trace.focus_distance,
        sample_sky: trace.sample_sky,
        sample_emitters: trace.sample_emitters,
        denoise: trace.denoise,
    }
}

fn core_trace(trace: ffi::TraceSettings) -> TraceSettings {
    TraceSettings {
        samples_per_pixel: trace.samples_per_pixel,
        max_bounces: trace.max_bounces,
        target_samples: trace.target_samples,
        clamp_sample: trace.clamp_sample,
        lens_radius: trace.lens_radius,
        focus_distance: trace.focus_distance,
        sample_sky: trace.sample_sky,
        sample_emitters: trace.sample_emitters,
        denoise: trace.denoise,
        furnace: None,
    }
}

fn bridged_traced_occlusion(traced: TracedOcclusionSettings) -> ffi::TracedOcclusionSettings {
    ffi::TracedOcclusionSettings {
        shadows: traced.shadows,
        ambient: traced.ambient,
        rays_per_pixel: traced.rays_per_pixel,
    }
}

fn core_traced_occlusion(traced: ffi::TracedOcclusionSettings) -> TracedOcclusionSettings {
    TracedOcclusionSettings {
        shadows: traced.shadows,
        ambient: traced.ambient,
        rays_per_pixel: traced.rays_per_pixel,
    }
}

fn bridged_layout(layout: LayoutSettings) -> ffi::LayoutSettings {
    ffi::LayoutSettings {
        scene_width: layout.scene_width,
        inspector_width: layout.inspector_width,
        profiler_height: layout.profiler_height,
        show_scene: layout.show_scene,
        show_inspector: layout.show_inspector,
        show_profiler: layout.show_profiler,
        ui_scale: layout.ui_scale,
    }
}

fn core_layout(layout: ffi::LayoutSettings) -> LayoutSettings {
    LayoutSettings {
        scene_width: layout.scene_width,
        inspector_width: layout.inspector_width,
        profiler_height: layout.profiler_height,
        show_scene: layout.show_scene,
        show_inspector: layout.show_inspector,
        show_profiler: layout.show_profiler,
        ui_scale: layout.ui_scale,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_crosses_and_comes_back_and_a_stray_one_is_the_default() {
        for tonemapper in Tonemapper::ALL {
            let picture = PictureSettings {
                tonemapper,
                ..PictureSettings::default()
            };
            assert_eq!(core_picture(bridged_picture(picture)), picture);
        }
        for (raster_path, fxaa) in [
            (RasterPath::Forward, FxaaMode::Off),
            (RasterPath::Deferred, FxaaMode::Deferred),
            (RasterPath::Forward, FxaaMode::Always),
        ] {
            let drawing = DrawSettings {
                raster_path,
                fxaa,
                ..DrawSettings::default()
            };
            assert_eq!(core_drawing(bridged_drawing(drawing)), drawing);
        }
        let mut stray = bridged(&Preferences::default());
        stray.picture.tonemapper = ffi::Tonemapper { repr: 99 };
        stray.drawing.raster_path = ffi::RasterPath { repr: 99 };
        stray.drawing.fxaa = ffi::FxaaMode { repr: 99 };
        assert_eq!(preferences(stray), Preferences::default());
    }
}
