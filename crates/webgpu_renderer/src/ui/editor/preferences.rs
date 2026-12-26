//! Which of the renderer's settings a user may keep, both ways. No field is left unnamed, so a new one has to choose.

use kataglyphis_render_core::layout_settings::LayoutSettings;
use kataglyphis_render_core::picture_settings::PictureSettings;
use kataglyphis_render_core::preferences::{DrawSettings, Preferences, SkySettings, VERSION};
use kataglyphis_render_core::sun::SunSettings;

use super::RendererSettings;
use crate::render::shadow_settings::ShadowSettings;
use crate::render::tracer::TraceSettings;

impl RendererSettings {
    /// These settings as the user's own defaults, with the editor's `layout`. What this renderer has no use for stays as
    /// `kept` has it.
    pub fn preferences(&self, kept: &Preferences, layout: LayoutSettings) -> Preferences {
        let Self {
            light_dir_ambient,
            light_color_intensity,
            sun_angular_size,
            ibl_intensity: _, // No control sets it.
            sky_visibility,
            bloom_strength: _, // `picture` keeps it and the next ten.
            tonemapper: _,
            dither: _,
            color_table_strength: _,
            ssao_strength: _,
            ssao_radius: _,
            bent_normals: _,
            reflections: _,
            exposure_ev: _,
            auto_exposure: _,
            auto_exposure_speed: _,
            // `draw_settings` keeps these and the others without a name.
            occlusion_queries_enabled: _,
            gpu_culling_enabled: _,
            lod_enabled: _,
            shadows,
            traced_occlusion,
            frustum_culling: _,
            skybox_enabled,
            atmosphere,
            fog,
            model_transform: _, // The scene's, as the next three.
            playback: _,
            particles: _,
            scene_edits: _,
            raster_path: _,
            // The moment's, as the mode and the restart below.
            debug_view: _,
            debug_lines: _,
            temporal: _,
            fxaa: _,
            render_scale,
            clouds,
            render_mode: _,
            trace,
            reset_accumulation: _,
            vsync: _,
            hdr,
        } = *self;
        Preferences {
            version: VERSION,
            sun: SunSettings::unpacked(light_dir_ambient, light_color_intensity, sun_angular_size),
            sky: SkySettings {
                skybox: skybox_enabled,
                visibility: sky_visibility,
            },
            atmosphere,
            fog,
            clouds,
            shadows,
            traced_occlusion,
            picture: self.picture(),
            hdr,
            drawing: self.draw_settings(kept.drawing.msaa),
            render_scale,
            trace,
            layout,
        }
    }

    fn draw_settings(&self, msaa: bool) -> DrawSettings {
        DrawSettings {
            raster_path: self.raster_path,
            temporal: self.temporal,
            fxaa: self.fxaa,
            frustum_culling: self.frustum_culling,
            occlusion_queries: self.occlusion_queries_enabled,
            gpu_culling: self.gpu_culling_enabled,
            levels_of_detail: self.lod_enabled,
            msaa,
            vsync: self.vsync,
        }
    }

    fn picture(&self) -> PictureSettings {
        PictureSettings {
            exposure_ev: self.exposure_ev,
            auto_exposure: self.auto_exposure,
            auto_exposure_speed: self.auto_exposure_speed,
            bloom_strength: self.bloom_strength,
            tonemapper: self.tonemapper,
            dither: self.dither,
            color_table_strength: self.color_table_strength,
            ssao_strength: self.ssao_strength,
            ssao_radius: self.ssao_radius,
            bent_normals: self.bent_normals,
            reflections: self.reflections,
        }
    }

    /// Takes over what the user keeps; the scene's and the moment's settings stay, and the layout is the editor's to take.
    pub fn take_preferences(&mut self, kept: &Preferences) {
        let Preferences {
            version: _,
            sun,
            sky,
            atmosphere,
            fog,
            clouds,
            shadows,
            traced_occlusion,
            picture,
            hdr,
            drawing,
            render_scale,
            trace,
            layout: _,
        } = *kept;
        self.light_dir_ambient = sun.light_dir_ambient();
        self.light_color_intensity = sun.light_color_intensity();
        self.sun_angular_size = sun.angular_size;
        self.atmosphere = atmosphere;
        self.fog = fog;
        self.clouds = clouds;
        self.hdr = hdr;
        self.render_scale = render_scale;
        self.traced_occlusion = traced_occlusion;
        self.shadows = ShadowSettings {
            distance: self.shadows.distance,
            ..shadows
        };
        self.trace = TraceSettings {
            furnace: self.trace.furnace,
            ..trace
        };
        self.take_sky_and_drawing(sky, drawing);
        self.take_picture(picture);
    }

    fn take_sky_and_drawing(&mut self, sky: SkySettings, drawing: DrawSettings) {
        SkySettings {
            skybox: self.skybox_enabled,
            visibility: self.sky_visibility,
        } = sky;
        DrawSettings {
            raster_path: self.raster_path,
            temporal: self.temporal,
            fxaa: self.fxaa,
            frustum_culling: self.frustum_culling,
            occlusion_queries: self.occlusion_queries_enabled,
            gpu_culling: self.gpu_culling_enabled,
            levels_of_detail: self.lod_enabled,
            // This renderer always takes four samples.
            msaa: _,
            vsync: self.vsync,
        } = drawing;
    }

    fn take_picture(&mut self, picture: PictureSettings) {
        PictureSettings {
            exposure_ev: self.exposure_ev,
            auto_exposure: self.auto_exposure,
            auto_exposure_speed: self.auto_exposure_speed,
            bloom_strength: self.bloom_strength,
            tonemapper: self.tonemapper,
            dither: self.dither,
            color_table_strength: self.color_table_strength,
            ssao_strength: self.ssao_strength,
            ssao_radius: self.ssao_radius,
            bent_normals: self.bent_normals,
            reflections: self.reflections,
        } = picture;
    }
}

#[cfg(test)]
mod tests {
    use super::super::host::tests::changed_settings;
    use super::*;

    #[test]
    fn a_renderers_defaults_are_the_preferences_defaults() {
        let layout = LayoutSettings::default();
        let mut kept = Preferences::default();
        let started = RendererSettings::default().preferences(&kept, layout);
        assert_eq!(started, kept);
        kept.drawing.msaa = true;
        let saved = RendererSettings::default().preferences(&kept, layout);
        assert_eq!(saved, kept, "the C++ engine's alone, and handed on");
    }

    #[test]
    fn every_setting_but_the_scenes_and_the_moments_comes_back() {
        let changed = changed_settings();
        let kept = changed.preferences(&Preferences::default(), LayoutSettings::default());
        let defaults = RendererSettings::default();
        let mut taken = defaults.clone();
        taken.take_preferences(&kept);
        let expected = RendererSettings {
            ibl_intensity: defaults.ibl_intensity,
            model_transform: defaults.model_transform,
            playback: defaults.playback,
            particles: defaults.particles,
            scene_edits: defaults.scene_edits,
            debug_view: defaults.debug_view,
            debug_lines: defaults.debug_lines,
            render_mode: defaults.render_mode,
            reset_accumulation: defaults.reset_accumulation,
            shadows: ShadowSettings {
                distance: defaults.shadows.distance,
                ..changed.shadows
            },
            trace: TraceSettings {
                furnace: None,
                ..changed.trace
            },
            ..changed
        };
        assert_eq!(taken, expected);
    }
}
