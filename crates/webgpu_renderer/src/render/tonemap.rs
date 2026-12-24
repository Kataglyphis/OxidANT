//! Fullscreen tonemap pass: HDR (Rgba16Float) input -> display target, through the picked tonemapper.

use std::sync::Arc;

use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::fxaa::FxaaPass;
use crate::render::gpu_timing::PassScope;
use crate::render::pipeline_desc::{self, FullscreenPipeline};

// The ACES pair lives in render_core, which the C++ engine's bridge links; these paths keep their names.
pub use kataglyphis_render_core::color::{aces_tonemap, aces_tonemap_inverse, ACES_COEFFICIENTS};

/// The display transform the tonemap applies, `tonemappers.slang`'s `TONEMAPPER_*` in this order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tonemapper {
    /// Narkowicz's ACES fit; the photo skybox enters as its inverse whatever the pick.
    #[default]
    Aces,
    /// Khronos PBR Neutral: a base colour under unit white light shows unchanged below its compression.
    PbrNeutral,
    /// Troy Sobotka's AgX with its default look: highlights desaturate towards white.
    Agx,
}

impl Tonemapper {
    /// The editor's order.
    pub const ALL: [Self; 3] = [Self::Aces, Self::PbrNeutral, Self::Agx];

    pub fn label(self) -> &'static str {
        match self {
            Self::Aces => "ACES",
            Self::PbrNeutral => "PBR Neutral",
            Self::Agx => "AgX",
        }
    }

    /// The value `TonemapUniforms.display.x` carries.
    pub fn shader_index(self) -> u32 {
        match self {
            Self::Aces => 0,
            Self::PbrNeutral => 1,
            Self::Agx => 2,
        }
    }
}

/// What the tonemap shows and how it encodes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplaySettings {
    pub tonemapper: Tonemapper,
    /// An 8x8 Bayer dither in the encoded domain, so an 8-bit target shows no bands in a gradient.
    pub dither: bool,
    /// Colours along an edge of the bound colour table, 0 without one, and how much of its grade shows.
    pub table: (u32, f32),
    /// Encodes the picture as it is, a debug view's: no exposure, bloom, tonemapper or dither.
    pub plain: bool,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            tonemapper: Tonemapper::Aces,
            dither: true,
            table: (0, 0.0),
            plain: false,
        }
    }
}

/// `tonemap.slang`'s `DISPLAY_PLAIN`.
const DISPLAY_PLAIN: u32 = 2;

/// `tonemap.slang`'s `TonemapUniforms`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct TonemapUniforms {
    params: [f32; 4],
    display: [u32; 4],
}

/// The tonemap and FXAA WGSL a pass builds from; a reload in the renderer hands every pass new ones.
#[derive(Clone, Debug)]
pub struct TonemapShaders {
    pub tonemap: Arc<str>,
    pub fxaa: Arc<str>,
    /// 0 for the shipped pair, a fresh number for each accepted reload.
    pub id: u64,
}

impl TonemapShaders {
    /// The WGSL this crate was built with.
    pub fn shipped() -> Self {
        Self {
            tonemap: include_str!("../shaders/tonemap.wgsl").into(),
            fxaa: include_str!("../shaders/fxaa.wgsl").into(),
            id: 0,
        }
    }
}

/// `size` texels along each axis of a 3D texture that [`TonemapPass`] reads its colours from.
pub(crate) fn color_table(device: &wgpu::Device, size: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        // TEXTURE_2D_SHAPE_OK: a cube of colours.
        label: Some("color_table"),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: size,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        // Its texels as the file has them; the shader blends them itself.
        format: wgpu::TextureFormat::Rgba32Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

pub struct TonemapPass {
    pipeline: wgpu::RenderPipeline,
    /// What `pipeline` and the FXAA pass are built from.
    shaders: TonemapShaders,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform_buffer: wgpu::Buffer,
    bind_group: Option<wgpu::BindGroup>,
    /// The `ForwardRenderer` input set `bind_group` samples, so a rebuild there rebinds this pass.
    pub(crate) bound_inputs: Option<u64>,
    /// Whether the shader must gamma-encode itself: WebGPU canvases have no sRGB surface format.
    encode_srgb: bool,
    output_format: wgpu::TextureFormat,
    /// The brightest an HDR surface shows in paper whites; 0 draws the SDR picture.
    hdr_peak: f32,
    /// Built the first frame FXAA filters, and kept.
    fxaa: Option<FxaaPass>,
}

impl TonemapPass {
    /// `output_format` is the format of the view later passed to [`Self::render`].
    pub fn new(gpu: &GpuContext, output_format: wgpu::TextureFormat) -> Self {
        Self::with_shaders(gpu, output_format, TonemapShaders::shipped())
    }

    /// As [`Self::new`], built from `shaders`.
    pub fn with_shaders(
        gpu: &GpuContext,
        output_format: wgpu::TextureFormat,
        shaders: TonemapShaders,
    ) -> Self {
        let device = &gpu.device;
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tonemap_bind_group_layout"),
            entries: &[
                bind_layout::texture_2d(0, wgpu::ShaderStages::FRAGMENT, true),
                bind_layout::sampler(
                    1,
                    wgpu::ShaderStages::FRAGMENT,
                    wgpu::SamplerBindingType::Filtering,
                ),
                bind_layout::texture_2d(2, wgpu::ShaderStages::FRAGMENT, true),
                bind_layout::uniform(3, wgpu::ShaderStages::FRAGMENT),
                // Exposure stays on the GPU, so no frame waits on a readback.
                bind_layout::storage_buffer(5, wgpu::ShaderStages::FRAGMENT, true),
                bind_layout::texture_2d(6, wgpu::ShaderStages::FRAGMENT, true),
                bind_layout::texture(
                    7,
                    wgpu::ShaderStages::FRAGMENT,
                    wgpu::TextureSampleType::Float { filterable: false },
                    wgpu::TextureViewDimension::D3,
                    false,
                ),
            ],
        });

        let pipeline =
            tonemap_pipeline(device, &bind_group_layout, output_format, &shaders.tonemap);

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("tonemap_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let uniform_buffer = buffer_desc::uniform(
            device,
            "tonemap_uniforms",
            std::mem::size_of::<TonemapUniforms>() as u64,
        );

        Self {
            pipeline,
            shaders,
            bind_group_layout,
            sampler,
            uniform_buffer,
            bind_group: None,
            bound_inputs: None,
            encode_srgb: !output_format.is_srgb(),
            output_format,
            hdr_peak: 0.0,
            fxaa: None,
        }
    }

    /// Lets the highlights run up to `peak` paper whites from the next frame on; 0 is SDR.
    pub fn set_hdr_peak(&mut self, peak: f32) {
        self.hdr_peak = peak;
    }

    /// Rebuilds from `shaders` unless built from them already; the bind group and its inputs stay.
    pub fn use_shaders(&mut self, gpu: &GpuContext, shaders: &TonemapShaders) {
        if self.shaders.id == shaders.id {
            return;
        }
        let device = &gpu.device;
        let format = self.output_format;
        self.pipeline = tonemap_pipeline(device, &self.bind_group_layout, format, &shaders.tonemap);
        // Rebuilt from the new WGSL the next frame FXAA filters.
        self.fxaa = None;
        self.shaders = shaders.clone();
    }

    /// The id of the shaders this pass is built from, [`TonemapShaders::id`].
    pub fn shaders_id(&self) -> u64 {
        self.shaders.id
    }

    /// The format of the view [`Self::render`] draws into, which FXAA's intermediate shares.
    pub fn output_format(&self) -> wgpu::TextureFormat {
        self.output_format
    }

    /// Readies FXAA to filter `input`, the intermediate of a `width` x `height` output, building it on first use.
    pub fn prepare_fxaa(
        &mut self,
        gpu: &GpuContext,
        input: &wgpu::TextureView,
        width: u32,
        height: u32,
    ) {
        let format = self.output_format;
        self.fxaa
            .get_or_insert_with(|| FxaaPass::new(gpu, format, &self.shaders.fxaa))
            .prepare(gpu, input, width, height);
    }

    /// Lets the last frame's targets go, while another pass tonemaps.
    pub fn release_inputs(&mut self) {
        (self.bind_group, self.bound_inputs) = (None, None);
        self.release_fxaa();
    }

    /// Lets FXAA's intermediate go, on a frame that does not filter.
    pub fn release_fxaa(&mut self) {
        if let Some(fxaa) = self.fxaa.as_mut() {
            fxaa.release();
        }
    }

    /// Filters FXAA's intermediate into `output_view`; nothing before [`Self::prepare_fxaa`].
    pub fn render_fxaa(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        output_view: &wgpu::TextureView,
        scope: PassScope<'_>,
    ) {
        match self.fxaa.as_ref() {
            Some(fxaa) => fxaa.render(encoder, output_view, scope),
            None => log::error!("FXAA ran before prepare_fxaa"),
        }
    }

    /// Per-frame parameters; `clouds` composites the cloud input over the scene.
    pub fn set_params(
        &self,
        queue: &wgpu::Queue,
        bloom_strength: f32,
        clouds: bool,
        display: DisplaySettings,
    ) {
        let uniforms = TonemapUniforms {
            params: [
                bloom_strength,
                display.table.1.clamp(0.0, 1.0),
                if clouds { 1.0 } else { 0.0 },
                // params.w: `encode_srgb`, fixed at creation but carried in the spare slot.
                if self.encode_srgb { 1.0 } else { 0.0 },
            ],
            display: [
                display.tonemapper.shader_index(),
                match (display.plain, display.dither) {
                    (true, _) => DISPLAY_PLAIN,
                    (false, dither) => u32::from(dither),
                },
                display.table.0,
                self.hdr_peak.to_bits(),
            ],
        };
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
    }

    /// (Re)binds the HDR, bloom, exposure and cloud inputs and the colour table; call whenever they are recreated.
    pub fn set_input(
        &mut self,
        gpu: &GpuContext,
        hdr_view: &wgpu::TextureView,
        bloom_view: &wgpu::TextureView,
        exposure_buffer: &wgpu::Buffer,
        cloud_view: &wgpu::TextureView,
        table_view: &wgpu::TextureView,
    ) {
        self.bound_inputs = None;
        self.bind_group = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("tonemap_bind_group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(hdr_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(bloom_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: exposure_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::TextureView(cloud_view),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: wgpu::BindingResource::TextureView(table_view),
                },
            ],
        }));
    }

    pub fn render(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        output_view: &wgpu::TextureView,
        scope: PassScope<'_>,
    ) {
        let Some(bind_group) = self.bind_group.as_ref() else {
            log::error!("TonemapPass::render called before set_input");
            return;
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("tonemap_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: None,
            timestamp_writes: scope.render_writes(0, 1),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// `fs_main` of `wgsl` over the tonemap's bind group into `format`.
fn tonemap_pipeline(
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    wgsl: &str,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("tonemap_shader"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let layout = pipeline_desc::single_layout(device, "tonemap_pipeline_layout", bind_group_layout);
    pipeline_desc::create_fullscreen_pipeline(
        device,
        FullscreenPipeline {
            label: "tonemap_pipeline",
            layout: &layout,
            module: &shader,
            vs_entry: "vs_main",
            fs_entry: "fs_main",
            format,
            blend: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn tonemap_uniforms_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(TonemapUniforms { params, display }),
            &wgsl("tonemap.wgsl"),
            "TonemapUniforms_std140_0",
        );
    }

    const ACES_SLANG: &str = include_str!("../../../../shaders/common/aces.slang");
    const TONEMAPPERS_SLANG: &str = include_str!("../../../../shaders/common/tonemappers.slang");

    #[test]
    fn each_tonemapper_carries_its_tonemappers_slang_index() {
        let names = [
            (Tonemapper::Aces, "ACES"),
            (Tonemapper::PbrNeutral, "PBR_NEUTRAL"),
            (Tonemapper::Agx, "AGX"),
        ];
        for (tonemapper, name) in names {
            let needle = format!("static const uint TONEMAPPER_{name} = ");
            let value: u32 = TONEMAPPERS_SLANG
                .split(&needle)
                .nth(1)
                .and_then(|rest| rest.split("u;").next())
                .unwrap_or_else(|| panic!("tonemappers.slang no longer declares TONEMAPPER_{name}"))
                .trim()
                .parse()
                .expect("an unsigned literal");
            assert_eq!(tonemapper.shader_index(), value, "{name}");
        }
        assert_eq!(Tonemapper::ALL.map(Tonemapper::shader_index), [0, 1, 2]);
    }

    #[test]
    fn the_cpu_aces_pair_carries_aces_slangs_coefficients() {
        let shader: Vec<f32> = ["A", "B", "C", "D", "E"]
            .iter()
            .map(|name| {
                let needle = format!("static const float ACES_{name} = ");
                let value = ACES_SLANG
                    .split(&needle)
                    .nth(1)
                    .and_then(|rest| rest.split(';').next())
                    .unwrap_or_else(|| panic!("aces.slang no longer declares ACES_{name}"));
                value.trim().parse().expect("a float literal")
            })
            .collect();
        assert_eq!(shader, ACES_COEFFICIENTS);
    }

    #[test]
    fn the_inverse_undoes_the_tonemap() {
        for display in [0.0, 0.01, 0.2, 0.5, 0.8, 0.99] {
            let radiance = aces_tonemap_inverse(display);
            assert!((aces_tonemap(radiance) - display).abs() < 1e-5, "{display}");
        }
    }
}
