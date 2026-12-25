//! Split-sum IBL precompute: one equirect HDR panorama to the cubes `forward.wgsl` samples.
//! The BRDF LUT has no environment term, so [`BrdfLut`] is baked once and shared by every environment.

use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::pipeline_desc::{self, FullscreenPipeline};
use crate::render::texture::{create_2d_texture, create_2d_view};

/// Environment cube face resolution; small because a bake blocks the frame that requests it.
pub const ENV_SIZE: u32 = 128;
/// Environment cube mips; only the prefilter reads them, to match each GGX sample's footprint.
pub const ENV_MIPS: u32 = 5;
/// Irradiance cube face resolution; cosine convolution is low-pass, so 32 holds all the signal.
pub const IRRADIANCE_SIZE: u32 = 32;
/// Prefiltered specular cube face resolution (mip 0).
pub const PREFILTER_SIZE: u32 = 128;
/// Roughness levels in the prefiltered cube: roughness = mip / (MIPS - 1).
pub const PREFILTER_MIPS: u32 = 5;
/// GGX samples per prefiltered texel.
pub const PREFILTER_SAMPLES: u32 = 256;
/// Split-sum BRDF lookup table edge length.
pub const BRDF_LUT_SIZE: u32 = 256;

/// Analytic sky gradient, pinned against `sky.wgsl`'s copy by `tests/sky_constants.rs`.
pub const SKY_ZENITH: [f32; 3] = [0.09, 0.16, 0.35];
pub const SKY_HORIZON: [f32; 3] = [0.55, 0.62, 0.72];
pub const SKY_GROUND: [f32; 3] = [0.18, 0.16, 0.15];

// A mip chain deeper than its base size would render into a zero-texel level.
const _: () = assert!(PREFILTER_SIZE >> (PREFILTER_MIPS - 1) >= 1);
const _: () = assert!(ENV_SIZE >> (ENV_MIPS - 1) >= 1);

/// Roughness baked into mip `mip`; `forward.wgsl` must invert it exactly as `roughness * max_mip`.
pub fn prefilter_roughness(mip: u32) -> f32 {
    mip as f32 / (PREFILTER_MIPS - 1) as f32
}

const CUBE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const LUT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;
/// Uploaded as f32; `Float32Filterable` is not requested, so `ibl.wgsl` filters it by hand.
const EQUIRECT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;
/// `fs_find_sun`'s 2x1 result: the sun's direction, then the radiance of the ring that replaces it.
const SUN_MASK_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The WebGPU cube face (+X, -X, +Y, -Y, +Z, -Z) `dir` hits and its texture coordinates, row 0 at the top.
fn cube_face_st(dir: [f32; 3]) -> (usize, f32, f32) {
    let [x, y, z] = dir;
    let (ax, ay, az) = (x.abs(), y.abs(), z.abs());
    let (face, sc, tc, ma) = if ax >= ay && ax >= az {
        if x > 0.0 {
            (0, -z, -y, ax)
        } else {
            (1, z, -y, ax)
        }
    } else if ay >= az {
        if y > 0.0 {
            (2, x, z, ay)
        } else {
            (3, x, -z, ay)
        }
    } else if z > 0.0 {
        (4, x, -y, az)
    } else {
        (5, -x, -y, az)
    };
    (face, 0.5 * (sc / ma + 1.0), 0.5 * (tc / ma + 1.0))
}

/// The analytic sky of `sky.wgsl` towards a unit direction of height `dir_y`.
pub fn sky_gradient(dir_y: f32) -> [f32; 3] {
    if dir_y >= 0.0 {
        lerp3(SKY_HORIZON, SKY_ZENITH, dir_y.clamp(0.0, 1.0).powf(0.7))
    } else {
        lerp3(SKY_HORIZON, SKY_GROUND, (-dir_y * 3.0).clamp(0.0, 1.0))
    }
}

/// The most columns a panorama keeps on the CPU: four faces of [`ENV_SIZE`] around.
const PANORAMA_SIDE: u32 = 4 * ENV_SIZE;

/// A decoded equirectangular panorama: linear radiance, RGBA, row-major.
#[derive(Clone, Debug)]
pub struct EquirectImage {
    pub width: u32,
    pub height: u32,
    /// `width * height * 4` floats. Alpha is ignored.
    pub rgba32f: Vec<f32>,
}

impl EquirectImage {
    /// Wraps decoded pixels, checking the buffer actually matches the extent.
    pub fn new(width: u32, height: u32, rgba32f: Vec<f32>) -> anyhow::Result<Self> {
        let expected = (width as usize) * (height as usize) * 4;
        anyhow::ensure!(width > 0 && height > 0, "equirect image must be non-empty");
        anyhow::ensure!(
            rgba32f.len() == expected,
            "equirect image is {}x{} ({expected} floats) but got {}",
            width,
            height,
            rgba32f.len()
        );
        Ok(Self {
            width,
            height,
            rgba32f,
        })
    }

    /// The cube map as the sky pass draws it (sRGB-decoded, then untonemapped), resampled to `width` x `height`.
    /// Nearest texel: the bake's convolution smooths far more than one texel.
    pub fn from_cubemap(
        faces: &crate::asset::skybox::CubemapFaces,
        width: u32,
        height: u32,
    ) -> Self {
        use crate::render::texture::srgb_to_linear;
        use crate::render::tonemap::aces_tonemap_inverse;
        let size = faces.size.max(1) as usize;
        let mut rgba32f = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            // The inverse of `equirect_uv` in ibl.slang: v = 0 is +Y, u = 0.5 looks along +X.
            let latitude = (0.5 - (y as f32 + 0.5) / height as f32) * std::f32::consts::PI;
            for x in 0..width {
                let longitude = ((x as f32 + 0.5) / width as f32 - 0.5) * std::f32::consts::TAU;
                let dir = [
                    latitude.cos() * longitude.cos(),
                    latitude.sin(),
                    latitude.cos() * longitude.sin(),
                ];
                let (face, s, t) = cube_face_st(dir);
                let column = ((s * size as f32) as usize).min(size - 1);
                let row = ((t * size as f32) as usize).min(size - 1);
                let texel = (face * size * size + row * size + column) * 4;
                for channel in 0..3 {
                    rgba32f.push(aces_tonemap_inverse(srgb_to_linear(
                        faces.rgba8[texel + channel],
                    )));
                }
                rgba32f.push(1.0);
            }
        }
        Self {
            width,
            height,
            rgba32f,
        }
    }

    /// A constant-radiance panorama, the one environment whose convolution has a closed form.
    pub fn constant(width: u32, height: u32, radiance: [f32; 3]) -> Self {
        let mut rgba32f = Vec::with_capacity((width * height * 4) as usize);
        for _ in 0..width * height {
            rgba32f.extend_from_slice(&[radiance[0], radiance[1], radiance[2], 1.0]);
        }
        Self {
            width,
            height,
            rgba32f,
        }
    }

    /// The analytic sky of `sky.wgsl`, panoramised: an environment that needs no asset or decoder.
    pub fn sky(width: u32, height: u32) -> Self {
        let mut rgba32f = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            // v = 0 is +Y, matching `equirect_uv` in ibl.wgsl.
            let v = (y as f32 + 0.5) / height as f32;
            let color = sky_gradient(((0.5 - v) * std::f32::consts::PI).sin());
            for _ in 0..width {
                rgba32f.extend_from_slice(&[color[0], color[1], color[2], 1.0]);
            }
        }
        Self {
            width,
            height,
            rgba32f,
        }
    }

    /// `sample_equirect`: the radiance towards the unit direction `dir`, blended from four texels.
    pub fn radiance(&self, dir: glam::Vec3) -> glam::Vec3 {
        use std::f32::consts::{PI, TAU};
        let u = dir.z.atan2(dir.x) / TAU + 0.5;
        let v = 0.5 - dir.y.clamp(-1.0, 1.0).asin() / PI;
        let (x, y) = (u * self.width as f32 - 0.5, v * self.height as f32 - 0.5);
        let texel = |column: f32, row: f32| {
            let column = column.rem_euclid(self.width as f32) as usize;
            let row = row.clamp(0.0, self.height as f32 - 1.0) as usize;
            let i = (row * self.width as usize + column) * 4;
            glam::Vec3::from_slice(&self.rgba32f[i..i + 3])
        };
        let (left, above) = (x.floor(), y.floor());
        let across = |row: f32| texel(left, row).lerp(texel(left + 1.0, row), x - left);
        across(above).lerp(across(above + 1.0), y - above)
    }

    /// Largest radiance in any colour channel; bounds the irradiance map's energy (`tests/ibl.rs`).
    pub fn max_radiance(&self) -> f32 {
        self.rgba32f
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|texel| texel[..3].iter().copied())
            .fold(0.0f32, f32::max)
    }
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// IEEE-754 binary16 to f32; hand-rolled because only test and diagnostic readbacks need it.
pub fn half_to_f32(bits: u16) -> f32 {
    let sign = ((bits >> 15) & 1) as u32;
    let exponent = ((bits >> 10) & 0x1f) as u32;
    let mantissa = (bits & 0x3ff) as u32;
    let out = match exponent {
        0 if mantissa == 0 => sign << 31,
        0 => {
            // Subnormal: normalise; the value is 1.xxx * 2^(-14-k), so the f32 exponent is 113 - k.
            let mut m = mantissa;
            let mut k = 0u32;
            while m & 0x400 == 0 {
                m <<= 1;
                k += 1;
            }
            (sign << 31) | ((113 - k) << 23) | ((m & 0x3ff) << 13)
        }
        0x1f => (sign << 31) | 0x7f80_0000 | (mantissa << 13),
        _ => (sign << 31) | ((exponent + 127 - 15) << 23) | (mantissa << 13),
    };
    f32::from_bits(out)
}

/// Pipelines for every precompute pass; one layout, with a pass's unread texture a 1x1 dummy.
struct Precompute {
    bind_group_layout: wgpu::BindGroupLayout,
    equirect_to_cube: wgpu::RenderPipeline,
    sky_view_to_cube: wgpu::RenderPipeline,
    find_sun: wgpu::RenderPipeline,
    downsample_cube: wgpu::RenderPipeline,
    irradiance: wgpu::RenderPipeline,
    prefilter: wgpu::RenderPipeline,
    brdf_lut: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    dummy_equirect: wgpu::TextureView,
    dummy_cube: wgpu::TextureView,
    dummy_sun: wgpu::TextureView,
}

impl Precompute {
    fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ibl_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/ibl.wgsl").into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ibl_bind_group_layout"),
            entries: &[
                bind_layout::uniform(0, wgpu::ShaderStages::FRAGMENT),
                // Unfilterable, read by textureLoad: filterable f32 needs a browser-gated feature.
                bind_layout::texture_2d(1, wgpu::ShaderStages::FRAGMENT, false),
                bind_layout::texture(
                    2,
                    wgpu::ShaderStages::FRAGMENT,
                    wgpu::TextureSampleType::Float { filterable: true },
                    wgpu::TextureViewDimension::Cube,
                    false,
                ),
                bind_layout::sampler(
                    3,
                    wgpu::ShaderStages::FRAGMENT,
                    wgpu::SamplerBindingType::Filtering,
                ),
                bind_layout::texture_2d(4, wgpu::ShaderStages::FRAGMENT, false),
            ],
        });

        let pipeline_layout =
            pipeline_desc::single_layout(device, "ibl_pipeline_layout", &bind_group_layout);

        let make = |entry_point: &str, format: wgpu::TextureFormat, label: &str| {
            pipeline_desc::create_fullscreen_pipeline(
                device,
                FullscreenPipeline {
                    label,
                    layout: &pipeline_layout,
                    module: &shader,
                    vs_entry: "vs_fullscreen",
                    fs_entry: entry_point,
                    format,
                    // Same as `None` here: an opaque target under a full-cover triangle never blends.
                    blend: Some(wgpu::BlendState::REPLACE),
                },
            )
        };

        Self {
            equirect_to_cube: make("fs_equirect_to_cube", CUBE_FORMAT, "ibl_equirect_to_cube"),
            sky_view_to_cube: make("fs_sky_view_to_cube", CUBE_FORMAT, "ibl_sky_view_to_cube"),
            find_sun: make("fs_find_sun", SUN_MASK_FORMAT, "ibl_find_sun"),
            downsample_cube: make("fs_downsample_cube", CUBE_FORMAT, "ibl_downsample_cube"),
            irradiance: make("fs_irradiance", CUBE_FORMAT, "ibl_irradiance"),
            prefilter: make("fs_prefilter", CUBE_FORMAT, "ibl_prefilter"),
            brdf_lut: make("fs_brdf_lut", LUT_FORMAT, "ibl_brdf_lut"),
            bind_group_layout,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("ibl_sampler"),
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                address_mode_w: wgpu::AddressMode::ClampToEdge,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            }),
            dummy_equirect: dummy_2d(device, EQUIRECT_FORMAT),
            dummy_cube: dummy_cube(device),
            dummy_sun: dummy_2d(device, SUN_MASK_FORMAT),
        }
    }
}

/// Per-draw uniforms, mirroring `Params` in ibl.wgsl.
#[repr(C)]
#[derive(Copy, Clone, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct IblParams {
    face_roughness_samples_mip: [f32; 4],
    source_resolution: [f32; 4],
}

fn dummy_2d(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::TextureView {
    create_2d_view(
        device,
        Some("ibl_dummy_2d"),
        1,
        1,
        format,
        wgpu::TextureUsages::TEXTURE_BINDING,
        1,
        1,
    )
}

fn dummy_cube(device: &wgpu::Device) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            // TEXTURE_2D_SHAPE_OK: cube texture, not single-layer 2D
            label: Some("ibl_dummy_cube"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 6,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: CUBE_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor {
            label: Some("ibl_dummy_cube_view"),
            dimension: Some(wgpu::TextureViewDimension::Cube),
            ..Default::default()
        })
}

/// 1x1 stand-ins for when no environment is set; `forward.wgsl` samples all three maps regardless.
pub struct IblFallback {
    pub irradiance: wgpu::TextureView,
    pub prefiltered: wgpu::TextureView,
    pub brdf_lut: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
}

impl IblFallback {
    pub fn new(device: &wgpu::Device) -> Self {
        let lut = create_2d_view(
            device,
            Some("ibl_fallback_lut"),
            1,
            1,
            LUT_FORMAT,
            wgpu::TextureUsages::TEXTURE_BINDING,
            1,
            1,
        );
        Self {
            irradiance: dummy_cube(device),
            prefiltered: dummy_cube(device),
            brdf_lut: lut,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("ibl_fallback_sampler"),
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                address_mode_w: wgpu::AddressMode::ClampToEdge,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            }),
        }
    }
}

/// The environment-independent split-sum BRDF table, baked once.
pub struct BrdfLut {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

impl BrdfLut {
    /// Bakes the table, once per renderer, the first time an environment is set.
    pub fn new(gpu: &GpuContext) -> Self {
        let precompute = Precompute::new(&gpu.device);
        let texture = create_2d_texture(
            &gpu.device,
            Some("ibl_brdf_lut"),
            BRDF_LUT_SIZE,
            BRDF_LUT_SIZE,
            LUT_FORMAT,
            wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            1,
            1,
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("ibl_brdf_lut_encoder"),
            });
        draw_fullscreen(
            &gpu.device,
            &mut encoder,
            &precompute,
            &precompute.brdf_lut,
            &view,
            IblParams::default(),
            &precompute.dummy_equirect,
            &precompute.dummy_cube,
            &precompute.dummy_sun,
            "ibl_brdf_lut_pass",
        );
        gpu.queue.submit(Some(encoder.finish()));

        Self { texture, view }
    }

    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// (scale, bias) per texel, row-major; column is N.V, row is roughness, at texel centres.
    pub fn read_back(&self, gpu: &GpuContext) -> Vec<[f32; 2]> {
        let halves = read_texture_halves(gpu, &self.texture, 0, 0, BRDF_LUT_SIZE, BRDF_LUT_SIZE, 2);
        halves.as_chunks::<2>().0.to_vec()
    }
}

/// What the bake left out of an environment: no sun when `direction` is zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunMaskReadback {
    pub direction: [f32; 3],
    pub ring: [f32; 3],
}

/// A baked environment's maps; the environment-independent BRDF LUT lives beside the renderer.
pub struct IblEnvironment {
    environment: wgpu::Texture,
    sun_mask: wgpu::Texture,
    irradiance: wgpu::Texture,
    prefiltered: wgpu::Texture,
    /// What the maps were baked from, small; `None` for the computed sky's.
    panorama: Option<EquirectImage>,
    irradiance_view: wgpu::TextureView,
    prefiltered_view: wgpu::TextureView,
}

impl IblEnvironment {
    /// The maps before any bake has drawn into them.
    fn blank(device: &wgpu::Device) -> Self {
        let environment = create_cube(device, "ibl_environment", ENV_SIZE, ENV_MIPS);
        let sun_mask = create_2d_texture(
            device,
            Some("ibl_sun_mask"),
            2,
            1,
            SUN_MASK_FORMAT,
            wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            1,
            1,
        );
        let irradiance = create_cube(device, "ibl_irradiance", IRRADIANCE_SIZE, 1);
        let prefiltered = create_cube(device, "ibl_prefiltered", PREFILTER_SIZE, PREFILTER_MIPS);
        Self {
            environment,
            sun_mask,
            irradiance_view: cube_view_all_mips(&irradiance),
            prefiltered_view: cube_view_all_mips(&prefiltered),
            irradiance,
            prefiltered,
            panorama: None,
        }
    }

    /// Bakes every environment-dependent map from `equirect`, in one submit, without the sun `fs_find_sun` finds.
    /// The directional Sun lights with the sun alone: a baked sun disk would light the scene a second time.
    pub fn bake(gpu: &GpuContext, equirect: &EquirectImage) -> Self {
        let mut maps = Self::blank(&gpu.device);
        maps.panorama =
            Some(fit_equirect(equirect, PANORAMA_SIDE).unwrap_or_else(|| equirect.clone()));
        let source = upload_equirect(gpu, equirect);
        let sun = maps
            .sun_mask
            .create_view(&wgpu::TextureViewDescriptor::default());
        maps.encode(gpu, &Precompute::new(&gpu.device), |bake, mips| {
            // The search reads a whole environment's mips, so the masked one is drawn again over it.
            bake.environment(&maps.environment, &source, equirect.width, &sun, false);
            bake.find_sun(&sun, mips);
            bake.environment(&maps.environment, &source, equirect.width, &sun, true);
        });
        maps
    }

    /// What `fill` records into the environment cube and all its mips, then the maps convolved from it, in one submit.
    fn encode(
        &self,
        gpu: &GpuContext,
        precompute: &Precompute,
        fill: impl FnOnce(&mut BakeEncoder<'_>, &wgpu::TextureView),
    ) {
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("ibl_bake_encoder"),
            });
        let mut bake = BakeEncoder {
            device: &gpu.device,
            encoder: &mut encoder,
            precompute,
        };
        let environment = cube_view_all_mips(&self.environment);
        fill(&mut bake, &environment);
        bake.irradiance(&self.irradiance, &environment);
        bake.prefilter(&self.prefiltered, &environment);
        gpu.queue.submit(Some(encoder.finish()));
    }

    /// Radiance `.hdr` bytes straight to a baked environment; only the decode can fail.
    pub fn bake_hdr(
        gpu: &GpuContext,
        hdr_bytes: &[u8],
    ) -> Result<Self, crate::asset::hdr::HdrError> {
        Ok(Self::bake(gpu, &crate::asset::hdr::decode_hdr(hdr_bytes)?))
    }

    /// The panorama the maps were baked from, its sun still in it.
    pub(crate) fn panorama(&self) -> Option<&EquirectImage> {
        self.panorama.as_ref()
    }

    pub fn irradiance_view(&self) -> &wgpu::TextureView {
        &self.irradiance_view
    }

    pub fn prefiltered_view(&self) -> &wgpu::TextureView {
        &self.prefiltered_view
    }

    /// Highest prefiltered mip (roughness 1.0); the forward shader scales roughness by it.
    pub fn max_prefiltered_mip(&self) -> f32 {
        (PREFILTER_MIPS - 1) as f32
    }

    /// RGB of one irradiance cube face, row-major.
    pub fn read_irradiance_face(&self, gpu: &GpuContext, face: u32) -> Vec<[f32; 3]> {
        read_cube_face_rgb(gpu, &self.irradiance, face, 0, IRRADIANCE_SIZE)
    }

    /// RGB of one prefiltered cube face at `mip`, row-major.
    pub fn read_prefiltered_face(&self, gpu: &GpuContext, face: u32, mip: u32) -> Vec<[f32; 3]> {
        read_cube_face_rgb(gpu, &self.prefiltered, face, mip, PREFILTER_SIZE >> mip)
    }

    /// RGB of one environment cube face at `mip`, row-major.
    pub fn read_environment_face(&self, gpu: &GpuContext, face: u32, mip: u32) -> Vec<[f32; 3]> {
        read_cube_face_rgb(gpu, &self.environment, face, mip, ENV_SIZE >> mip)
    }

    /// The sun the bake left out and the ring radiance it put in its place.
    pub fn read_sun_mask(&self, gpu: &GpuContext) -> SunMaskReadback {
        let texels = read_texture_halves(gpu, &self.sun_mask, 0, 0, 2, 1, 4);
        SunMaskReadback {
            direction: [texels[0], texels[1], texels[2]],
            ring: [texels[4], texels[5], texels[6]],
        }
    }
}

/// The light of the computed sky: baked over and over into the same maps, so a frame's bindings and the pipelines last.
pub(crate) struct SkyViewLight {
    precompute: Precompute,
    maps: IblEnvironment,
}

impl SkyViewLight {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        Self {
            precompute: Precompute::new(device),
            maps: IblEnvironment::blank(device),
        }
    }

    /// Bakes the sky whose table is `sky_view`, its Sun towards +X. The table leaves out the disk, so there is no sun to
    /// find in it.
    pub(crate) fn bake(&self, gpu: &GpuContext, sky_view: &wgpu::TextureView) {
        self.maps.encode(gpu, &self.precompute, |bake, _| {
            bake.sky_view(&self.maps.environment, sky_view);
        });
    }

    pub(crate) fn maps(&self) -> &IblEnvironment {
        &self.maps
    }
}

fn create_cube(device: &wgpu::Device, label: &str, size: u32, mips: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        // TEXTURE_2D_SHAPE_OK: cube texture, not single-layer 2D
        label: Some(label),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        mip_level_count: mips,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: CUBE_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

/// The bake's passes, recorded into one encoder.
struct BakeEncoder<'a> {
    device: &'a wgpu::Device,
    encoder: &'a mut wgpu::CommandEncoder,
    precompute: &'a Precompute,
}

impl BakeEncoder<'_> {
    /// Panorama -> cube at mip 0, then its mip chain; `masked` leaves out the sun in `sun_mask`.
    fn environment(
        &mut self,
        environment: &wgpu::Texture,
        source: &wgpu::TextureView,
        width: u32,
        sun_mask: &wgpu::TextureView,
        masked: bool,
    ) {
        let precompute = self.precompute;
        for face in 0..6u32 {
            draw_fullscreen(
                self.device,
                self.encoder,
                precompute,
                &precompute.equirect_to_cube,
                &face_view(environment, face, 0),
                IblParams {
                    face_roughness_samples_mip: [face as f32, 0.0, 0.0, 0.0],
                    source_resolution: [width as f32, f32::from(u8::from(masked)), 0.0, 0.0],
                },
                source,
                &precompute.dummy_cube,
                sun_mask,
                "ibl_equirect_to_cube_pass",
            );
        }
        self.mips(environment);
    }

    /// The computed sky's table -> cube at mip 0, then its mip chain.
    fn sky_view(&mut self, environment: &wgpu::Texture, sky_view: &wgpu::TextureView) {
        let precompute = self.precompute;
        for face in 0..6u32 {
            draw_fullscreen(
                self.device,
                self.encoder,
                precompute,
                &precompute.sky_view_to_cube,
                &face_view(environment, face, 0),
                IblParams {
                    face_roughness_samples_mip: [face as f32, 0.0, 0.0, 0.0],
                    source_resolution: [0.0; 4],
                },
                sky_view,
                &precompute.dummy_cube,
                &precompute.dummy_sun,
                "ibl_sky_view_to_cube_pass",
            );
        }
        self.mips(environment);
    }

    /// The environment cube's mip chain from its mip 0.
    fn mips(&mut self, environment: &wgpu::Texture) {
        let precompute = self.precompute;
        // Bind only the source mip; the whole chain would be a usage conflict.
        for mip in 1..ENV_MIPS {
            let source_mip = cube_view_of_mip(environment, mip - 1);
            for face in 0..6u32 {
                draw_fullscreen(
                    self.device,
                    self.encoder,
                    precompute,
                    &precompute.downsample_cube,
                    &face_view(environment, face, mip),
                    IblParams {
                        face_roughness_samples_mip: [face as f32, 0.0, 0.0, 0.0],
                        source_resolution: [(ENV_SIZE >> (mip - 1)) as f32, 0.0, 0.0, 0.0],
                    },
                    &precompute.dummy_equirect,
                    &source_mip,
                    &precompute.dummy_sun,
                    "ibl_downsample_pass",
                );
            }
        }
    }

    /// The sun in the unmasked `environment`'s mips, into the 2x1 `sun_mask`.
    fn find_sun(&mut self, sun_mask: &wgpu::TextureView, environment: &wgpu::TextureView) {
        let precompute = self.precompute;
        draw_fullscreen(
            self.device,
            self.encoder,
            precompute,
            &precompute.find_sun,
            sun_mask,
            IblParams::default(),
            &precompute.dummy_equirect,
            environment,
            &precompute.dummy_sun,
            "ibl_find_sun_pass",
        );
    }

    /// Diffuse irradiance, from mip 0 of the environment.
    fn irradiance(&mut self, irradiance: &wgpu::Texture, environment: &wgpu::TextureView) {
        let precompute = self.precompute;
        for face in 0..6u32 {
            draw_fullscreen(
                self.device,
                self.encoder,
                precompute,
                &precompute.irradiance,
                &face_view(irradiance, face, 0),
                IblParams {
                    face_roughness_samples_mip: [face as f32, 0.0, 0.0, 0.0],
                    source_resolution: [ENV_SIZE as f32, 0.0, 0.0, 0.0],
                },
                &precompute.dummy_equirect,
                environment,
                &precompute.dummy_sun,
                "ibl_irradiance_pass",
            );
        }
    }

    /// Prefiltered specular, one mip per roughness level.
    fn prefilter(&mut self, prefiltered: &wgpu::Texture, environment: &wgpu::TextureView) {
        let precompute = self.precompute;
        for mip in 0..PREFILTER_MIPS {
            let roughness = prefilter_roughness(mip);
            for face in 0..6u32 {
                draw_fullscreen(
                    self.device,
                    self.encoder,
                    precompute,
                    &precompute.prefilter,
                    &face_view(prefiltered, face, mip),
                    IblParams {
                        face_roughness_samples_mip: [
                            face as f32,
                            roughness,
                            PREFILTER_SAMPLES as f32,
                            0.0,
                        ],
                        source_resolution: [ENV_SIZE as f32, 0.0, 0.0, 0.0],
                    },
                    &precompute.dummy_equirect,
                    environment,
                    &precompute.dummy_sun,
                    "ibl_prefilter_pass",
                );
            }
        }
    }
}

/// Render-target view of one face at one mip (a 2D view of one array layer).
fn face_view(texture: &wgpu::Texture, face: u32, mip: u32) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        label: Some("ibl_face_target"),
        dimension: Some(wgpu::TextureViewDimension::D2),
        base_mip_level: mip,
        mip_level_count: Some(1),
        base_array_layer: face,
        array_layer_count: Some(1),
        ..Default::default()
    })
}

fn cube_view_all_mips(texture: &wgpu::Texture) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        label: Some("ibl_cube_view"),
        dimension: Some(wgpu::TextureViewDimension::Cube),
        ..Default::default()
    })
}

fn cube_view_of_mip(texture: &wgpu::Texture, mip: u32) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        label: Some("ibl_cube_view_single_mip"),
        dimension: Some(wgpu::TextureViewDimension::Cube),
        base_mip_level: mip,
        mip_level_count: Some(1),
        ..Default::default()
    })
}

#[allow(clippy::too_many_arguments)]
fn draw_fullscreen(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    precompute: &Precompute,
    pipeline: &wgpu::RenderPipeline,
    target: &wgpu::TextureView,
    params: IblParams,
    equirect: &wgpu::TextureView,
    cube: &wgpu::TextureView,
    sun_mask: &wgpu::TextureView,
    label: &str,
) {
    // Per-draw buffers: few one-shot draws, and no dynamic-offset alignment arithmetic to get wrong.
    let uniforms = wgpu::util::DeviceExt::create_buffer_init(
        device,
        &wgpu::util::BufferInitDescriptor {
            label: Some("ibl_params"),
            contents: bytemuck::bytes_of(&params),
            usage: wgpu::BufferUsages::UNIFORM,
        },
    );
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ibl_bind_group"),
        layout: &precompute.bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(equirect),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(cube),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(&precompute.sampler),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(sun_mask),
            },
        ],
    });

    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
            depth_slice: None,
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &bind_group, &[]);
    pass.draw(0..3, 0..1);
}

fn upload_equirect(gpu: &GpuContext, image: &EquirectImage) -> wgpu::TextureView {
    // A side over the device's limit fails texture creation; the bake only fills small cube faces.
    let fitted = fit_equirect(image, gpu.device.limits().max_texture_dimension_2d);
    let image = fitted.as_ref().unwrap_or(image);
    let texture = create_2d_texture(
        &gpu.device,
        Some("ibl_equirect_source"),
        image.width,
        image.height,
        EQUIRECT_FORMAT,
        wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        1,
        1,
    );
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytemuck::cast_slice(&image.rgba32f),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(image.width * 16),
            rows_per_image: Some(image.height),
        },
        wgpu::Extent3d {
            width: image.width,
            height: image.height,
            depth_or_array_layers: 1,
        },
    );
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

/// `image` box-halved until both sides fit `max_side`, or `None` when it already fits.
fn fit_equirect(image: &EquirectImage, max_side: u32) -> Option<EquirectImage> {
    if image.width <= max_side && image.height <= max_side {
        return None;
    }
    let mut fitted = halve_equirect(image);
    while fitted.width > max_side || fitted.height > max_side {
        fitted = halve_equirect(&fitted);
    }
    Some(fitted)
}

/// One 2x2 box-filter step; an odd trailing row or column is dropped, a side of one repeats.
fn halve_equirect(image: &EquirectImage) -> EquirectImage {
    let (width, height) = ((image.width / 2).max(1), (image.height / 2).max(1));
    let texel = |x: u32, y: u32| {
        let i = ((y.min(image.height - 1) * image.width + x.min(image.width - 1)) * 4) as usize;
        glam::Vec4::from_slice(&image.rgba32f[i..i + 4])
    };
    let mut rgba32f = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let sum = texel(2 * x, 2 * y)
                + texel(2 * x + 1, 2 * y)
                + texel(2 * x, 2 * y + 1)
                + texel(2 * x + 1, 2 * y + 1);
            rgba32f.extend_from_slice(&(sum * 0.25).to_array());
        }
    }
    EquirectImage {
        width,
        height,
        rgba32f,
    }
}

fn read_cube_face_rgb(
    gpu: &GpuContext,
    texture: &wgpu::Texture,
    face: u32,
    mip: u32,
    size: u32,
) -> Vec<[f32; 3]> {
    let halves = read_texture_halves(gpu, texture, face, mip, size, size, 4);
    halves
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| [c[0], c[1], c[2]])
        .collect()
}

/// Blocking readback of a half-float subresource as f32; tests and diagnostics only.
fn read_texture_halves(
    gpu: &GpuContext,
    texture: &wgpu::Texture,
    layer: u32,
    mip: u32,
    width: u32,
    height: u32,
    channels: u32,
) -> Vec<f32> {
    let unpadded = width * channels * 2;
    let bytes_per_row = unpadded.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = buffer_desc::readback(
        &gpu.device,
        "ibl_readback",
        (bytes_per_row * height) as wgpu::BufferAddress,
    );

    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("ibl_readback_encoder"),
        });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: mip,
            origin: wgpu::Origin3d {
                x: 0,
                y: 0,
                z: layer,
            },
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit(Some(encoder.finish()));

    let slice = buffer.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
    let _ = receiver.recv();

    let values = {
        let data = slice
            .get_mapped_range()
            .expect("map completed above, so viewing it cannot fail");
        let mut values = Vec::with_capacity((width * height * channels) as usize);
        for row in 0..height {
            let start = (row * bytes_per_row) as usize;
            let end = start + unpadded as usize;
            for pair in data[start..end].as_chunks::<2>().0 {
                values.push(half_to_f32(u16::from_le_bytes(*pair)));
            }
        }
        values
    };
    buffer.unmap();
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One colour per face: each axis direction of the panorama reads its own face, as the sky pass samples the cube.
    #[test]
    fn a_cubemap_panorama_looks_along_each_axis_at_its_own_face() {
        let colors = [
            [255, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 255],
            [255, 255, 0, 255],
            [0, 255, 255, 255],
            [255, 0, 255, 255],
        ];
        let faces = crate::asset::skybox::CubemapFaces::solid(colors);
        let (width, height) = (64, 32);
        let image = EquirectImage::from_cubemap(&faces, width, height);
        let at = |u: f32, v: f32| {
            let (x, y) = (
                (u * width as f32) as usize,
                (v * height as f32).min(height as f32 - 1.0) as usize,
            );
            let i = (y * width as usize + x) * 4;
            [
                image.rgba32f[i] > 0.5,
                image.rgba32f[i + 1] > 0.5,
                image.rgba32f[i + 2] > 0.5,
            ]
        };
        // Through ibl.slang's equirect_uv: +X at u 0.5, +Z at 0.75, -X at 0, -Z at 0.25, +Y at v 0, -Y at v 1.
        assert_eq!(at(0.5, 0.5), [true, false, false], "+X");
        assert_eq!(at(0.0, 0.5), [false, true, false], "-X");
        assert_eq!(at(0.5, 0.0), [false, false, true], "+Y");
        assert_eq!(at(0.5, 0.999), [true, true, false], "-Y");
        assert_eq!(at(0.75, 0.5), [false, true, true], "+Z");
        assert_eq!(at(0.25, 0.5), [true, false, true], "-Z");
    }

    /// Read back where `from_cubemap` wrote it, and across the seam at -X, where the first column meets the last.
    #[test]
    fn a_panoramas_radiance_is_read_as_the_bake_reads_it() {
        use glam::Vec3;
        let colors = [
            [255, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 255],
            [255, 255, 0, 255],
            [0, 255, 255, 255],
            [255, 0, 255, 255],
        ];
        let faces = crate::asset::skybox::CubemapFaces::solid(colors);
        let image = EquirectImage::from_cubemap(&faces, 64, 32);
        let axes = [
            Vec3::X,
            Vec3::NEG_X,
            Vec3::Y,
            Vec3::NEG_Y,
            Vec3::Z,
            Vec3::NEG_Z,
        ];
        for (dir, color) in axes.into_iter().zip(colors) {
            let seen = image.radiance(dir).to_array().map(|c| c > 0.5);
            let want = [color[0] > 0, color[1] > 0, color[2] > 0];
            assert_eq!(seen, want, "towards {dir}");
        }
        let texels = [
            [1.0, 0.0, 0.0, 1.0],
            [0.0; 4],
            [0.0; 4],
            [3.0, 0.0, 0.0, 1.0],
        ]
        .concat();
        let seam = EquirectImage::new(4, 1, texels).expect("four texels");
        assert!((seam.radiance(Vec3::NEG_X).x - 2.0).abs() < 1e-5);
    }

    #[test]
    fn a_cube_face_coordinate_matches_webgpus_convention() {
        // +X: s runs along -Z, t along -Y; the face centre is (0.5, 0.5).
        assert_eq!(cube_face_st([1.0, 0.0, 0.0]), (0, 0.5, 0.5));
        let (face, s, t) = cube_face_st([1.0, 0.5, -0.5]);
        assert_eq!((face, s, t), (0, 0.75, 0.25));
        let (face, s, t) = cube_face_st([0.5, 1.0, 0.5]);
        assert_eq!((face, s, t), (2, 0.75, 0.75));
    }

    #[test]
    fn half_decoding_covers_normals_subnormals_and_specials() {
        assert_eq!(half_to_f32(0x0000), 0.0);
        assert_eq!(half_to_f32(0x8000), -0.0);
        assert_eq!(half_to_f32(0x3c00), 1.0);
        assert_eq!(half_to_f32(0xbc00), -1.0);
        assert_eq!(half_to_f32(0x4000), 2.0);
        // 0x3555 is the nearest half to 1/3.
        assert!((half_to_f32(0x3555) - 1.0 / 3.0).abs() < 1e-3);
        // Largest finite half.
        assert_eq!(half_to_f32(0x7bff), 65504.0);
        // Smallest positive subnormal, 2^-24: the branch near-black texels decode through.
        assert_eq!(half_to_f32(0x0001), 2.0f32.powi(-24));
        // Largest subnormal: 1023 * 2^-24.
        assert_eq!(half_to_f32(0x03ff), 1023.0 * 2.0f32.powi(-24));
        // Smallest normal: 2^-14.
        assert_eq!(half_to_f32(0x0400), 2.0f32.powi(-14));
        assert!(half_to_f32(0x7c00).is_infinite());
        assert!(half_to_f32(0x7e00).is_nan());
    }

    #[test]
    fn a_constant_panorama_reports_its_own_radiance_as_the_maximum() {
        let image = EquirectImage::constant(8, 4, [0.25, 0.5, 0.75]);
        assert_eq!(image.rgba32f.len(), 8 * 4 * 4);
        assert_eq!(image.max_radiance(), 0.75);
    }

    #[test]
    fn equirect_construction_rejects_a_mismatched_buffer() {
        assert!(EquirectImage::new(4, 2, vec![0.0; 4 * 2 * 4]).is_ok());
        assert!(EquirectImage::new(4, 2, vec![0.0; 4 * 2 * 3]).is_err());
        assert!(EquirectImage::new(0, 2, Vec::new()).is_err());
    }

    #[test]
    fn the_procedural_sky_is_brightest_at_the_horizon_and_darkest_below() {
        // Rows run +Y (v = 0) to -Y; a flipped latitude mapping swaps ground and zenith.
        let height = 64;
        let sky = EquirectImage::sky(4, height);
        let luminance = |row: usize| {
            let base = row * 4 * 4;
            sky.rgba32f[base] + sky.rgba32f[base + 1] + sky.rgba32f[base + 2]
        };
        let zenith = luminance(0);
        let horizon = luminance(height as usize / 2);
        let ground = luminance(height as usize - 1);
        assert!(horizon > zenith, "horizon {horizon} vs zenith {zenith}");
        assert!(horizon > ground, "horizon {horizon} vs ground {ground}");
        assert!(ground < zenith, "ground {ground} vs zenith {zenith}");
    }

    #[test]
    fn prefilter_roughness_round_trips_through_the_shader_mip_selection() {
        // forward.wgsl picks mip `roughness * max_prefiltered_mip`; only exact if nothing rounds.
        let max_mip = (PREFILTER_MIPS - 1) as f32;
        assert_eq!(prefilter_roughness(0), 0.0);
        assert_eq!(prefilter_roughness(PREFILTER_MIPS - 1), 1.0);
        for mip in 0..PREFILTER_MIPS {
            let selected = prefilter_roughness(mip) * max_mip;
            assert_eq!(
                selected,
                mip as f32,
                "roughness {} selects mip {selected}, not {mip}",
                prefilter_roughness(mip)
            );
        }
    }
}

#[cfg(test)]
mod wgsl_layout {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn ibl_params_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(IblParams {
                face_roughness_samples_mip,
                source_resolution
            }),
            &wgsl("ibl.wgsl"),
            "IblParams_std140_0",
        );
    }
}
