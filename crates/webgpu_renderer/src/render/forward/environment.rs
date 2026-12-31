//! Group 1 of the forward pipeline: the IBL maps, a loaded environment's, the computed sky's or the 1x1 fallbacks.

use glam::Vec3;
use wgpu::util::DeviceExt as _;

use super::computed_sky::ComputedSky;
use super::sky_visibility::SkyVisibilityGrid;
use super::ForwardRenderer;
use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::ibl::{BrdfLut, IblEnvironment, IblFallback};

/// Group 1 uniforms, mirroring `IblParams` in forward.wgsl.
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct IblUniforms {
    // x: enabled flag, y: highest prefiltered mip, z: intensity, w: the baked sky's yaw about up
    enabled_maxmip_intensity: [f32; 4],
    // rgb: `ForwardRenderer::sky_ground` times the intensity
    ground: [f32; 4],
    seen: SkyVisibilityGrid,
}

impl IblUniforms {
    pub(super) fn disabled() -> Self {
        Self {
            enabled_maxmip_intensity: [0.0, 0.0, 1.0, 0.0],
            ground: [0.0; 4],
            seen: SkyVisibilityGrid::default(),
        }
    }

    pub(super) fn enabled(max_mip: f32, intensity: f32, sky_yaw: f32, ground: Vec3) -> Self {
        Self {
            enabled_maxmip_intensity: [1.0, max_mip, intensity, sky_yaw],
            ground: (ground * intensity).extend(0.0).to_array(),
            seen: SkyVisibilityGrid::default(),
        }
    }
}

pub(super) struct IblBinding {
    /// Group 1 of the forward pipeline: the IBL maps, bound once per pass.
    pub(super) layout: wgpu::BindGroupLayout,
    pub(super) uniform_buffer: wgpu::Buffer,
    pub(super) bind_group: wgpu::BindGroup,
    /// 1x1 stand-ins so group 1 is always bindable, environment or not.
    pub(super) fallback: IblFallback,
    /// `None` until `ForwardRenderer::set_environment`; the analytic fallback runs until then.
    pub(super) environment: Option<IblEnvironment>,
    /// Whether `bind_group` holds the computed sky's maps instead.
    pub(super) of_computed_sky: bool,
    /// Environment-independent, baked lazily once so a renderer without an environment never pays.
    pub(super) brdf_lut: Option<BrdfLut>,
    /// Bumped by every set or clear, so the path tracer's mean starts over.
    pub(super) generation: u64,
}

impl IblBinding {
    pub(super) fn new(device: &wgpu::Device, sky_visibility: &wgpu::TextureView) -> Self {
        let layout = create_ibl_bind_group_layout(device);
        let fallback = IblFallback::new(device);
        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ibl_params"),
            contents: bytemuck::bytes_of(&IblUniforms::disabled()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bind_group = create_ibl_bind_group(
            device,
            &layout,
            &uniform_buffer,
            (
                &fallback.irradiance,
                &fallback.prefiltered,
                &fallback.brdf_lut,
                sky_visibility,
            ),
            &fallback.sampler,
        );
        Self {
            layout,
            uniform_buffer,
            bind_group,
            fallback,
            environment: None,
            of_computed_sky: false,
            brdf_lut: None,
            generation: 0,
        }
    }
}

impl ForwardRenderer {
    /// The baked environment the frame is sampling, the computed sky's while that shows; for tests and diagnostics too.
    pub fn environment(&self) -> Option<&IblEnvironment> {
        self.computed_sky()
            .map(ComputedSky::environment)
            .or(self.ibl.environment.as_ref())
    }

    /// Group 1 over the maps [`Self::environment`] lights with, or the 1x1 fallbacks for the analytic path.
    pub(super) fn bind_environment(&mut self, gpu: &GpuContext) {
        if self.environment().is_some() {
            // The BRDF table never touches the environment, so it is baked once and reused.
            self.ibl.brdf_lut.get_or_insert_with(|| BrdfLut::new(gpu));
        }
        let ibl = &self.ibl;
        let (irradiance, prefiltered, brdf_lut) = match (self.environment(), &ibl.brdf_lut) {
            (Some(maps), Some(lut)) => {
                (maps.irradiance_view(), maps.prefiltered_view(), lut.view())
            }
            _ => (
                &ibl.fallback.irradiance,
                &ibl.fallback.prefiltered,
                &ibl.fallback.brdf_lut,
            ),
        };
        let bind_group = create_ibl_bind_group(
            &gpu.device,
            &ibl.layout,
            &ibl.uniform_buffer,
            (
                irradiance,
                prefiltered,
                brdf_lut,
                &self.sky_visibility_grid.view,
            ),
            &ibl.fallback.sampler,
        );
        self.ibl.bind_group = bind_group;
        self.ibl.of_computed_sky = self.computed_sky().is_some();
        self.ibl.generation += 1;
    }

    /// The IBL uniforms for the bound environment; per frame, since `ibl_intensity` and the Sun's azimuth are live knobs.
    pub(super) fn write_ibl_uniforms(&self, gpu: &GpuContext) {
        let mut uniforms = match self.environment() {
            Some(environment) => IblUniforms::enabled(
                environment.max_prefiltered_mip(),
                self.ibl_intensity,
                self.sky_yaw(),
                self.sky_ground(),
            ),
            None => IblUniforms::disabled(),
        };
        uniforms.seen = self.sky_visibility_uniforms();
        gpu.queue
            .write_buffer(&self.ibl.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
    }
}

fn create_ibl_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let texture = |binding: u32, dimension: wgpu::TextureViewDimension| {
        bind_layout::texture(
            binding,
            wgpu::ShaderStages::FRAGMENT,
            wgpu::TextureSampleType::Float { filterable: true },
            dimension,
            false,
        )
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("ibl_forward_bind_group_layout"),
        entries: &[
            bind_layout::uniform(0, wgpu::ShaderStages::FRAGMENT),
            texture(1, wgpu::TextureViewDimension::Cube),
            texture(2, wgpu::TextureViewDimension::Cube),
            texture(3, wgpu::TextureViewDimension::D2),
            bind_layout::sampler(
                4,
                wgpu::ShaderStages::FRAGMENT,
                wgpu::SamplerBindingType::Filtering,
            ),
            texture(5, wgpu::TextureViewDimension::D3),
        ],
    })
}

fn create_ibl_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniforms: &wgpu::Buffer,
    (irradiance, prefiltered, brdf_lut, sky_visibility): (
        &wgpu::TextureView,
        &wgpu::TextureView,
        &wgpu::TextureView,
        &wgpu::TextureView,
    ),
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ibl_forward_bind_group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(irradiance),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(prefiltered),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(brdf_lut),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::TextureView(sky_visibility),
            },
        ],
    })
}

#[cfg(test)]
mod wgsl_layout {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn ibl_uniforms_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(IblUniforms {
                enabled_maxmip_intensity,
                ground,
                seen
            }),
            &wgsl("forward.wgsl"),
            "IblParams_std140_0",
        );
    }
}
