//! The computed sky: `render_core::atmosphere`'s table on the GPU and the light baked from it, in step with the Sun.

use glam::{Vec3, Vec4};
use kataglyphis_render_core::atmosphere::{
    Atmosphere, FarAir, SkyInputs, SKY_VIEW_HEIGHT, SKY_VIEW_WIDTH,
};

use super::cloud_pass::placeholder;
use super::{ForwardRenderer, SkyMode};
use crate::context::GpuContext;
use crate::render::clouds::CloudAmbient;
use crate::render::ibl::{IblEnvironment, SkyViewLight};
use crate::render::texture::create_2d_texture;

/// Core WebGPU does not filter it: `sky_view_radiance` blends its four texels itself.
const SKY_VIEW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;

/// What the shaders bind while another sky shows.
pub(super) fn no_sky_view(device: &wgpu::Device) -> wgpu::TextureView {
    placeholder(device, "sky_view_placeholder", SKY_VIEW_FORMAT)
}

/// Built the first time the sky shows, then kept.
pub(super) struct ComputedSky {
    air: Atmosphere,
    table: wgpu::Texture,
    pub(super) view: wgpu::TextureView,
    light: SkyViewLight,
}

impl ComputedSky {
    pub(super) fn new(gpu: &GpuContext, inputs: &SkyInputs) -> Self {
        let table = create_2d_texture(
            &gpu.device,
            Some("sky_view"),
            SKY_VIEW_WIDTH as u32,
            SKY_VIEW_HEIGHT as u32,
            SKY_VIEW_FORMAT,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            1,
            1,
        );
        let sky = Self {
            air: Atmosphere::new(inputs),
            view: table.create_view(&wgpu::TextureViewDescriptor::default()),
            table,
            light: SkyViewLight::new(&gpu.device),
        };
        sky.upload(gpu);
        sky
    }

    /// Follows `inputs`; whether that made it another sky.
    pub(super) fn update(&mut self, gpu: &GpuContext, inputs: &SkyInputs) -> bool {
        let changed = self.air.update(inputs);
        if changed {
            self.upload(gpu);
        }
        changed
    }

    /// The table as it is now, and the maps baked from it.
    fn upload(&self, gpu: &GpuContext) {
        gpu.queue.write_texture(
            self.table.as_image_copy(),
            bytemuck::cast_slice(self.air.texels()),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(SKY_VIEW_WIDTH as u32 * 16),
                rows_per_image: Some(SKY_VIEW_HEIGHT as u32),
            },
            self.table.size(),
        );
        self.light.bake(gpu, &self.view);
    }

    /// The maps the sky lights the scene with, baked under a Sun towards +X.
    pub(super) fn environment(&self) -> &IblEnvironment {
        self.light.maps()
    }

    /// The sky without its Sun's disk, in the frame of [`Self::environment`].
    pub(super) fn radiance(&self, dir: Vec3) -> Vec3 {
        self.air.radiance(dir, Vec3::X)
    }

    pub(super) fn cloud_ambient(&self) -> CloudAmbient {
        let [top, bottom] = self.air.means();
        CloudAmbient { top, bottom }
    }
}

impl ForwardRenderer {
    /// Follows the Sun and the haze while the computed sky shows. The frame's first step: the Sun's light on the scene,
    /// the clouds' ambient and the maps of the ambient light all come from it.
    pub(super) fn update_computed_sky(&mut self, gpu: &GpuContext) {
        if self.sky_mode() == SkyMode::Atmosphere {
            let sun = self.sun_as_set();
            let inputs = SkyInputs {
                haze: self.atmosphere.haze,
                towards_sun: self.light_dir_ambient.truncate(),
                light: sun.truncate() * sun.w,
            };
            self.sky.follow_sun(gpu, &inputs);
        }
        if self.ibl.of_computed_sky != self.computed_sky().is_some() {
            self.bind_environment(gpu);
        }
    }

    /// The computed sky while it shows; `None` too before the first frame that draws it.
    pub(super) fn computed_sky(&self) -> Option<&ComputedSky> {
        let shows = self.sky_mode() == SkyMode::Atmosphere;
        self.sky.computed.as_ref().filter(|_| shows)
    }

    /// The computed sky's air before the scene; none under another sky.
    pub(super) fn far_air(&self) -> FarAir {
        let distance = self.atmosphere.sanitized().distance;
        self.computed_sky()
            .map(|sky| sky.air.far_air(distance))
            .unwrap_or_default()
    }

    /// The Sun's light where it meets the scene, its colour and in w its intensity: as set, or through the computed
    /// sky's air, which dims and reddens a low Sun and hides a set one.
    pub(super) fn sun_light(&self) -> Vec4 {
        self.computed_sky()
            .map_or(self.sun_as_set(), |sky| sky.air.sunlight().extend(1.0))
    }

    /// The Sun's colour and in w its intensity, none while the editor has it off.
    pub(super) fn sun_as_set(&self) -> Vec4 {
        let mut sun = self.light_color_intensity;
        if !self.scene_edits.sun_on() {
            sun.w = 0.0;
        }
        sun
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clouds take the sky's means, and the Sun as the air leaves it, a set one included.
    #[test]
    fn the_clouds_are_lit_by_the_computed_sky_and_the_sun_under_it() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let mut renderer = ForwardRenderer::new(&gpu, 8, 8);
        let set = renderer.light_color_intensity;
        renderer.atmosphere.enabled = true;
        for towards_sun in [glam::Vec3::new(1.0, 0.1, 0.0), glam::Vec3::NEG_Y] {
            renderer.light_dir_ambient = towards_sun.extend(1.0);
            renderer.update_computed_sky(&gpu);
            let sky = Atmosphere::new(&SkyInputs {
                haze: renderer.atmosphere.haze,
                towards_sun,
                light: set.truncate() * set.w,
            });
            let [top, bottom] = sky.means();
            assert_eq!(renderer.cloud_ambient(), CloudAmbient { top, bottom });
            assert_eq!(renderer.sun_light(), sky.sunlight().extend(1.0));
        }
        renderer.skybox_enabled = false;
        assert_eq!(renderer.cloud_ambient(), CloudAmbient::sky_off());
        assert_eq!(renderer.sun_light(), set, "no sky, no air");
    }
}
