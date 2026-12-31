//! The volumetric clouds: a noise volume generated once, then per frame a full-screen march to the scene depth.
//! The tonemap composites the march's premultiplied output, in linear HDR, over sky and geometry alike;
//! bloom's bright pass does the same first, so only what shows through the clouds glows.

use glam::Vec3;

use super::frame::FrameView;
use super::readback::{read_texture, TextureRegion};
use super::targets::DEPTH_SPREAD_FORMAT;
use super::{ForwardRenderer, RasterPath};
use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::clouds::{
    cloud_shadow_inputs, CloudParams, CLOUD_SHADOW_EXTENT, CLOUD_SHADOW_FORMAT,
    CLOUD_SHADOW_WORKGROUP, NOISE_VOLUME_EXTENT, NOISE_VOLUME_FORMAT, NOISE_WORKGROUP_SIZE,
};
use crate::render::gpu_timing::TimedPass;
use crate::render::graph::Resource;
use crate::render::pipeline_desc::{self, FullscreenPipeline};
use crate::render::texture::create_2d_texture;

/// Premultiplied cloud colour and 1 - transmittance; the C++ engine's `cloudOutputTexture` format.
pub(super) const CLOUD_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct CloudFrameUniforms {
    inv_view_proj: [[f32; 4]; 4],
    eye: [f32; 4],
    to_sun: [f32; 4],
    sun_radiance: [f32; 4],
    params: CloudParams,
    /// x: 1 while binding 4 holds this frame's MSAA depth spread; y: 1 for a half-resolution march.
    depth_spread: [f32; 4],
    /// The drawn sky's mean radiance over its upper and its lower hemisphere.
    ambient_top: [f32; 4],
    ambient_bottom: [f32; 4],
}

/// The march, upsample, shadow-bake and noise pipelines with their layouts, from one pair of WGSL modules.
pub(super) struct CloudPipelines {
    march: wgpu::RenderPipeline,
    march_layout: wgpu::BindGroupLayout,
    upsample: wgpu::RenderPipeline,
    upsample_layout: wgpu::BindGroupLayout,
    shadow: wgpu::ComputePipeline,
    shadow_layout: wgpu::BindGroupLayout,
    noise: wgpu::ComputePipeline,
    noise_layout: wgpu::BindGroupLayout,
}

/// What the cloud-shadow map was baked from: the clouds as the bake reads them, the wind's offset included, and the sun.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CloudShadowKey {
    params: CloudParams,
    to_sun: [f32; 3],
}

/// The clouds' sun-space optical depth, made with the march and kept; every pass that lights the scene reads it.
struct ShadowMap {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// The bake's group: the march's uniforms, the noise volume and its sampler, and the map's write-only view.
    bind_group: wgpu::BindGroup,
    /// The key of the last recorded bake; `None` until one, and again after a shader reload.
    baked: Option<CloudShadowKey>,
}

/// The noise volume, made the first frame clouds are on and kept, as the C++ engine keeps it.
struct NoiseVolume {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// The write-only storage binding the noise pipeline fills the volume through.
    bind_group: wgpu::BindGroup,
    /// Until a frame has recorded the fill; a shader reload sets it again.
    pending: bool,
}

/// The march's bind group over this frame's depths; the frame graph's pool backs the targets it writes.
struct CloudTarget {
    /// Compared by identity: the pool can back the depth with another texture at the same size.
    depths: SceneDepths,
    bind_group: wgpu::BindGroup,
    /// Where the march writes instead when it runs at half resolution.
    half: Option<HalfTarget>,
}

/// The half-resolution march, and the upsample's bind group that reads it into the full-size target.
struct HalfTarget {
    /// The pool's half-resolution target, compared by identity.
    view: wgpu::TextureView,
    upsample: wgpu::BindGroup,
}

pub(super) struct CloudPass {
    /// Made the first frame clouds are on, so a renderer that never shows them compiles neither shader.
    march: Option<March>,
    target: Option<CloudTarget>,
    /// What the tonemap and bloom bind on a frame without clouds: one transparent texel.
    placeholder: wgpu::TextureView,
    /// What the march binds for the spread on a frame without one, which it then never reads.
    spread_placeholder: wgpu::TextureView,
    /// What the lit passes bind before the map exists; the gate is off then, so they never read it.
    shadow_placeholder: wgpu::TextureView,
    /// A shader reload's pipelines from before clouds first ran, which that first frame then builds on.
    reloaded: Option<CloudPipelines>,
    /// Bakes recorded since the renderer was made, for the tests of when the map rebakes.
    shadow_bakes: u64,
}

/// The single-sample depth and the forward path's MSAA spread beside it, which the march reads.
#[derive(Clone, PartialEq)]
struct SceneDepths {
    depth: wgpu::TextureView,
    spread: wgpu::TextureView,
}

/// The pipelines, the march's inputs, the noise volume it samples and the shadow map baked from it.
struct March {
    pipelines: CloudPipelines,
    uniform_buffer: wgpu::Buffer,
    sampler: wgpu::Sampler,
    noise: NoiseVolume,
    shadow: ShadowMap,
}

impl CloudPass {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        Self {
            march: None,
            target: None,
            placeholder: placeholder(device, "cloud_placeholder", CLOUD_FORMAT),
            spread_placeholder: placeholder(
                device,
                "cloud_spread_placeholder",
                DEPTH_SPREAD_FORMAT,
            ),
            shadow_placeholder: placeholder(
                device,
                "cloud_shadow_placeholder",
                CLOUD_SHADOW_FORMAT,
            ),
            reloaded: None,
            shadow_bakes: 0,
        }
    }

    /// The map the lit passes read: the march's once clouds have run, else the placeholder.
    pub(super) fn shadow_view(&self) -> &wgpu::TextureView {
        self.march
            .as_ref()
            .map_or(&self.shadow_placeholder, |march| &march.shadow.view)
    }

    /// Whether the map still has to be baked for `key`, so the frame graph adds its row.
    pub(super) fn shadow_pending(&self, key: Option<CloudShadowKey>) -> bool {
        key.is_some()
            && self
                .march
                .as_ref()
                .is_some_and(|march| march.shadow.baked != key)
    }

    /// `march`, the frame's cloud target, or the placeholder on a frame without one.
    pub(super) fn composite<'a>(
        &'a self,
        march: Option<&'a wgpu::TextureView>,
    ) -> &'a wgpu::TextureView {
        march.unwrap_or(&self.placeholder)
    }

    /// Whether the noise volume still has to be filled, so the frame graph adds its row.
    pub(super) fn noise_pending(&self) -> bool {
        self.march.as_ref().is_some_and(|march| march.noise.pending)
    }

    /// Lets the bind groups go, and the pool textures they hold, on a frame without clouds.
    pub(super) fn drop_target(&mut self) {
        self.target = None;
    }

    /// A reload's pipelines: the target rebinds and the volume refills from them on the next cloud frame.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn replace_pipelines(&mut self, device: &wgpu::Device, pipelines: CloudPipelines) {
        let Some(march) = self.march.as_mut() else {
            self.reloaded = Some(pipelines);
            return;
        };
        march.noise.bind_group =
            noise_bind_group(device, &pipelines.noise_layout, &march.noise.view);
        march.noise.pending = true;
        march.shadow.bind_group = shadow_bind_group(device, &pipelines.shadow_layout, march);
        march.shadow.baked = None;
        march.pipelines = pipelines;
        if let Some(target) = self.target.as_mut() {
            target.bind_group = march_bind_group(device, march, &target.depths);
            if let Some(half) = target.half.as_mut() {
                half.upsample = upsample_bind_group(device, march, &target.depths, &half.view);
            }
        }
    }
}

/// One texel nothing writes, bound where a frame has no target to bind.
pub(super) fn placeholder(
    device: &wgpu::Device,
    label: &str,
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
    create_2d_texture(
        device,
        Some(label),
        1,
        1,
        format,
        wgpu::TextureUsages::TEXTURE_BINDING,
        1,
        1,
    )
    .create_view(&wgpu::TextureViewDescriptor::default())
}

impl CloudPipelines {
    /// Every pipeline from `march_wgsl` and `noise_wgsl`; a shader reload builds them inside its error scope.
    pub(super) fn new(device: &wgpu::Device, march_wgsl: &str, noise_wgsl: &str) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cloud_march_shader"),
            source: wgpu::ShaderSource::Wgsl(march_wgsl.into()),
        });
        let (march, march_layout) = march_pipeline(device, &module);
        let (upsample, upsample_layout) = upsample_pipeline(device, &module);
        let (shadow, shadow_layout) = shadow_pipeline(device, &module);
        let (noise, noise_layout) = noise_pipeline(device, noise_wgsl);
        Self {
            march,
            march_layout,
            upsample,
            upsample_layout,
            shadow,
            shadow_layout,
            noise,
            noise_layout,
        }
    }

    /// From the WGSL this crate was built with.
    fn shipped(device: &wgpu::Device) -> Self {
        Self::new(
            device,
            include_str!("../../shaders/cloud_march.wgsl"),
            include_str!("../../shaders/cloud_noise.wgsl"),
        )
    }
}

impl March {
    fn new(device: &wgpu::Device, pipelines: CloudPipelines) -> Self {
        let noise = NoiseVolume::new(device, &pipelines.noise_layout);
        let uniform_buffer = buffer_desc::uniform(
            device,
            "cloud_frame_uniforms",
            std::mem::size_of::<CloudFrameUniforms>() as wgpu::BufferAddress,
        );
        let sampler = noise_sampler(device);
        let texture = create_2d_texture(
            device,
            Some("cloud_shadow_map"),
            CLOUD_SHADOW_EXTENT,
            CLOUD_SHADOW_EXTENT,
            CLOUD_SHADOW_FORMAT,
            wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            1,
            1,
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cloud_shadow_bind_group"),
            layout: &pipelines.shadow_layout,
            entries: &shadow_entries(&uniform_buffer, &noise.view, &sampler, &view),
        });
        Self {
            pipelines,
            uniform_buffer,
            sampler,
            noise,
            shadow: ShadowMap {
                texture,
                view,
                bind_group,
                baked: None,
            },
        }
    }
}

/// The bake's group 0, the march's bindings 0 to 2 and the map at 6, as `cs_cloud_shadow` declares them.
fn shadow_entries<'a>(
    uniforms: &'a wgpu::Buffer,
    noise: &'a wgpu::TextureView,
    sampler: &'a wgpu::Sampler,
    map: &'a wgpu::TextureView,
) -> [wgpu::BindGroupEntry<'a>; 4] {
    [
        wgpu::BindGroupEntry {
            binding: 0,
            resource: uniforms.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 1,
            resource: wgpu::BindingResource::TextureView(noise),
        },
        wgpu::BindGroupEntry {
            binding: 2,
            resource: wgpu::BindingResource::Sampler(sampler),
        },
        wgpu::BindGroupEntry {
            binding: 6,
            resource: wgpu::BindingResource::TextureView(map),
        },
    ]
}

/// The bake's group over `march`'s buffers and map, for a reload's layout.
#[cfg(not(target_arch = "wasm32"))]
fn shadow_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    march: &March,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("cloud_shadow_bind_group"),
        layout,
        entries: &shadow_entries(
            &march.uniform_buffer,
            &march.noise.view,
            &march.sampler,
            &march.shadow.view,
        ),
    })
}

/// `cs_cloud_shadow` over the march's uniforms, the noise volume and its sampler, and a write-only view of the map.
fn shadow_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
) -> (wgpu::ComputePipeline, wgpu::BindGroupLayout) {
    let compute = wgpu::ShaderStages::COMPUTE;
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cloud_shadow_bind_group_layout"),
        entries: &[
            bind_layout::uniform(0, compute),
            bind_layout::texture(
                1,
                compute,
                wgpu::TextureSampleType::Float { filterable: true },
                wgpu::TextureViewDimension::D3,
                false,
            ),
            bind_layout::sampler(2, compute, wgpu::SamplerBindingType::Filtering),
            bind_layout::storage_texture(
                6,
                compute,
                wgpu::StorageTextureAccess::WriteOnly,
                CLOUD_SHADOW_FORMAT,
                wgpu::TextureViewDimension::D2,
            ),
        ],
    });
    let pipeline_layout =
        pipeline_desc::single_layout(device, "cloud_shadow_pipeline_layout", &layout);
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("cloud_shadow_pipeline"),
        layout: Some(&pipeline_layout),
        module: shader,
        entry_point: Some("cs_cloud_shadow"),
        compilation_options: Default::default(),
        cache: None,
    });
    (pipeline, layout)
}

/// `fs_main` over the uniforms, the noise volume and its sampler, and the scene depth.
fn march_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
) -> (wgpu::RenderPipeline, wgpu::BindGroupLayout) {
    let fragment = wgpu::ShaderStages::FRAGMENT;
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cloud_march_bind_group_layout"),
        entries: &[
            bind_layout::uniform(0, fragment),
            bind_layout::texture(
                1,
                fragment,
                wgpu::TextureSampleType::Float { filterable: true },
                wgpu::TextureViewDimension::D3,
                false,
            ),
            bind_layout::sampler(2, fragment, wgpu::SamplerBindingType::Filtering),
            // Unfilterable float: a depth texture binds so without a depth-texture patch of the WGSL.
            bind_layout::texture_2d(3, fragment, false),
            bind_layout::texture_2d(4, fragment, false),
        ],
    });
    let pipeline_layout =
        pipeline_desc::single_layout(device, "cloud_march_pipeline_layout", &layout);
    let pipeline = pipeline_desc::create_fullscreen_pipeline(
        device,
        FullscreenPipeline {
            label: "cloud_march_pipeline",
            layout: &pipeline_layout,
            module: shader,
            vs_entry: "vs_main",
            fs_entry: "fs_main",
            format: CLOUD_FORMAT,
            blend: None,
        },
    );
    (pipeline, layout)
}

/// `fs_upsample` over the uniforms, the scene depth and the half-resolution march.
fn upsample_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
) -> (wgpu::RenderPipeline, wgpu::BindGroupLayout) {
    let fragment = wgpu::ShaderStages::FRAGMENT;
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cloud_upsample_bind_group_layout"),
        entries: &[
            bind_layout::uniform(0, fragment),
            bind_layout::texture_2d(3, fragment, false),
            bind_layout::texture_2d(5, fragment, false),
        ],
    });
    let pipeline_layout =
        pipeline_desc::single_layout(device, "cloud_upsample_pipeline_layout", &layout);
    let pipeline = pipeline_desc::create_fullscreen_pipeline(
        device,
        FullscreenPipeline {
            label: "cloud_upsample_pipeline",
            layout: &pipeline_layout,
            module: shader,
            vs_entry: "vs_main",
            fs_entry: "fs_upsample",
            format: CLOUD_FORMAT,
            blend: None,
        },
    );
    (pipeline, layout)
}

/// Trilinear and wrapping, as the C++ engine samples its volume: the march wraps positions with `frac`.
fn noise_sampler(device: &wgpu::Device) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("cloud_noise_sampler"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        address_mode_w: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    })
}

impl NoiseVolume {
    fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> Self {
        let extent = NOISE_VOLUME_EXTENT;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            // TEXTURE_2D_SHAPE_OK: the 3D noise volume the march samples.
            label: Some("cloud_noise_volume"),
            size: wgpu::Extent3d {
                width: extent,
                height: extent,
                depth_or_array_layers: extent,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: NOISE_VOLUME_FORMAT,
            usage: wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = noise_bind_group(device, layout, &view);
        Self {
            texture,
            view,
            bind_group,
            pending: true,
        }
    }

    /// Records the dispatch that fills the volume, once after it is made and once after each reload.
    fn generate(&mut self, encoder: &mut wgpu::CommandEncoder, pipeline: &wgpu::ComputePipeline) {
        if !std::mem::take(&mut self.pending) {
            return;
        }
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("cloud_noise_pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        let [x, y, z] = NOISE_WORKGROUP_SIZE.map(|size| NOISE_VOLUME_EXTENT / size);
        pass.dispatch_workgroups(x, y, z);
    }
}

/// `cs_noise` over a write-only storage view of the volume.
fn noise_pipeline(
    device: &wgpu::Device,
    wgsl: &str,
) -> (wgpu::ComputePipeline, wgpu::BindGroupLayout) {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("cloud_noise_shader"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cloud_noise_bind_group_layout"),
        entries: &[bind_layout::storage_texture(
            0,
            wgpu::ShaderStages::COMPUTE,
            wgpu::StorageTextureAccess::WriteOnly,
            NOISE_VOLUME_FORMAT,
            wgpu::TextureViewDimension::D3,
        )],
    });
    let pipeline_layout =
        pipeline_desc::single_layout(device, "cloud_noise_pipeline_layout", &layout);
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("cloud_noise_pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("cs_noise"),
        compilation_options: Default::default(),
        cache: None,
    });
    (pipeline, layout)
}

fn noise_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    view: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("cloud_noise_bind_group"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(view),
        }],
    })
}

impl CloudTarget {
    /// The march's group over `depths`, and the upsample's over the half-resolution target when there is one.
    fn new(
        device: &wgpu::Device,
        march: &March,
        depths: &SceneDepths,
        half: Option<&wgpu::TextureView>,
    ) -> Self {
        let half = half.map(|view| HalfTarget {
            upsample: upsample_bind_group(device, march, depths, view),
            view: view.clone(),
        });
        Self {
            depths: depths.clone(),
            bind_group: march_bind_group(device, march, depths),
            half,
        }
    }
}

/// The upsample's group 0: the march's uniforms, the scene depth and the half-resolution march.
fn upsample_bind_group(
    device: &wgpu::Device,
    march: &March,
    depths: &SceneDepths,
    half: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("cloud_upsample_bind_group"),
        layout: &march.pipelines.upsample_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: march.uniform_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(&depths.depth),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::TextureView(half),
            },
        ],
    })
}

/// The march's group 0: its uniforms, the noise volume and its sampler, the scene depth and its spread.
fn march_bind_group(device: &wgpu::Device, march: &March, depths: &SceneDepths) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("cloud_march_bind_group"),
        layout: &march.pipelines.march_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: march.uniform_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&march.noise.view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&march.sampler),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(&depths.depth),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(&depths.spread),
            },
        ],
    })
}

impl ForwardRenderer {
    /// Whether this frame has clouds; a debug view shows none.
    pub(super) fn clouds_show(&self) -> bool {
        self.clouds.enabled && !self.debug_view.is_on()
    }

    /// Builds the march and its noise volume the first frame clouds are on.
    pub(super) fn ensure_cloud_march(&mut self, gpu: &GpuContext) {
        if !self.clouds_show() {
            return;
        }
        let pass = &mut self.cloud_pass;
        if pass.march.is_some() {
            return;
        }
        let shipped = || CloudPipelines::shipped(&gpu.device);
        let pipelines = pass.reloaded.take().unwrap_or_else(shipped);
        pass.march = Some(March::new(&gpu.device, pipelines));
        // The lit passes' group 2 named the placeholder map until now.
        self.post.rebuild_needed = true;
    }

    /// What this frame's cloud-shadow map must hold; `None` while the clouds cast no shadow.
    pub(super) fn cloud_shadow_key(&self) -> Option<CloudShadowKey> {
        let clouds = &self.clouds;
        (self.clouds_show() && clouds.shadows).then(|| CloudShadowKey {
            params: cloud_shadow_inputs(clouds.params_at(self.cloud_time_seconds)),
            to_sun: self.to_sun().to_array(),
        })
    }

    /// Whether the lit passes read the map this frame: a frame with shadowing clouds bakes it before they run.
    pub(super) fn cloud_shadow_gate(&self) -> bool {
        self.cloud_shadow_key().is_some() && self.cloud_pass.march.is_some()
    }

    /// Bakes the map when its key changed: once for still clouds, every frame the wind blows.
    pub(super) fn encode_cloud_shadow(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        view: &FrameView,
    ) {
        let key = self.cloud_shadow_key();
        let uniforms = self.cloud_uniforms(view);
        let scope = self.gpu_timing.scope(TimedPass::CloudShadow);
        let Some(march) = self.cloud_pass.march.as_mut() else {
            return;
        };
        gpu.queue
            .write_buffer(&march.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("cloud_shadow_pass"),
            timestamp_writes: scope.compute_writes(0, 1),
        });
        pass.set_pipeline(&march.pipelines.shadow);
        pass.set_bind_group(0, &march.shadow.bind_group, &[]);
        let groups = CLOUD_SHADOW_EXTENT / CLOUD_SHADOW_WORKGROUP;
        pass.dispatch_workgroups(groups, groups, 1);
        march.shadow.baked = key;
        self.cloud_pass.shadow_bakes += 1;
    }

    /// How many times the cloud-shadow map was baked, for the tests of when it rebakes.
    #[doc(hidden)]
    pub fn cloud_shadow_bakes(&self) -> u64 {
        self.cloud_pass.shadow_bakes
    }

    /// The cloud-shadow map's optical depths, row-major; `None` before clouds first ran.
    /// Stalls on a readback of 1 MiB, so tests and diagnostics only.
    #[doc(hidden)]
    pub fn read_cloud_shadow(&self, gpu: &GpuContext) -> anyhow::Result<Option<Vec<f32>>> {
        let Some(march) = self.cloud_pass.march.as_ref() else {
            return Ok(None);
        };
        let region = TextureRegion {
            aspect: wgpu::TextureAspect::All,
            width: CLOUD_SHADOW_EXTENT,
            height: CLOUD_SHADOW_EXTENT,
            layers: 1,
            texel_bytes: 4,
        };
        let bytes = read_texture(gpu, &march.shadow.texture, &region)?;
        Ok(Some(bytemuck::pod_collect_to_vec(&bytes)))
    }

    /// Towards the sun, unit; straight up when the light has no direction.
    fn to_sun(&self) -> Vec3 {
        self.light_dir_ambient
            .truncate()
            .try_normalize()
            .unwrap_or(Vec3::Y)
    }

    /// The march's groups over this frame's depths and half-resolution target, unless they are bound already.
    pub(super) fn prepare_clouds(&mut self, gpu: &GpuContext) {
        let Some(march) = self.cloud_pass.march.as_ref() else {
            return;
        };
        if !self.clouds_show() {
            return;
        }
        let spread = self.targets.get(Resource::DepthSpread);
        let depths = SceneDepths {
            depth: self.targets.view(Resource::Depth).clone(),
            spread: spread
                .unwrap_or(&self.cloud_pass.spread_placeholder)
                .clone(),
        };
        let half = self.targets.get(Resource::CloudHalf);
        let current = self.cloud_pass.target.as_ref().is_some_and(|target| {
            target.depths == depths && target.half.as_ref().map(|h| &h.view) == half
        });
        if !current {
            let target = CloudTarget::new(&gpu.device, march, &depths, half);
            self.cloud_pass.target = Some(target);
        }
    }

    /// What the tonemap and bloom composite: this frame's march, or one transparent texel on a frame without clouds.
    pub(super) fn cloud_view(&self) -> &wgpu::TextureView {
        self.cloud_pass
            .composite(self.targets.get(Resource::CloudColor))
    }

    /// Fills the noise volume, on the first cloud frame and after a reload.
    pub(super) fn encode_cloud_noise(&mut self, encoder: &mut wgpu::CommandEncoder) {
        if let Some(march) = self.cloud_pass.march.as_mut() {
            march.noise.generate(encoder, &march.pipelines.noise);
        }
    }

    /// The march of every pixel to its scene depth.
    /// A half-resolution march marches a quarter of them, and the upsample fills the full-size target from it.
    pub(super) fn encode_clouds(
        &self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        view: &FrameView,
    ) {
        let uniforms = self.cloud_uniforms(view);
        let pass = &self.cloud_pass;
        let (Some(march), Some(target)) = (pass.march.as_ref(), pass.target.as_ref()) else {
            return;
        };
        gpu.queue
            .write_buffer(&march.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
        let output = self.targets.view(Resource::CloudColor);
        let scope = self.gpu_timing.scope(TimedPass::Clouds);
        let passes = 1 + usize::from(target.half.is_some());
        let march_view = target.half.as_ref().map_or(output, |half| &half.view);
        fullscreen_pass(
            encoder,
            ("cloud_march_pass", march_view),
            (&march.pipelines.march, &target.bind_group),
            scope.render_writes(0, passes),
        );
        if let Some(half) = target.half.as_ref() {
            fullscreen_pass(
                encoder,
                ("cloud_upsample_pass", output),
                (&march.pipelines.upsample, &half.upsample),
                scope.render_writes(1, passes),
            );
        }
    }

    /// The camera, the sun and the cloud settings as `cloud_march.slang` reads them; the bake writes the same.
    fn cloud_uniforms(&self, view: &FrameView) -> CloudFrameUniforms {
        // Only the forward path resolves MSAA, so only its full-resolution frames have a spread to march to.
        let spread = !self.drawn_mode().is_traced()
            && self.raster_path == RasterPath::Forward
            && !self.clouds.half_resolution;
        let to_sun = self.to_sun();
        let colour = self.sun_light();
        let ambient = self.cloud_ambient();
        CloudFrameUniforms {
            inv_view_proj: view.view_proj.inverse().to_cols_array_2d(),
            eye: view.eye.extend(1.0).to_array(),
            to_sun: to_sun.extend(0.0).to_array(),
            sun_radiance: (colour.truncate() * colour.w).extend(0.0).to_array(),
            params: self.clouds.params_at(self.cloud_time_seconds),
            depth_spread: [
                f32::from(u8::from(spread)),
                f32::from(u8::from(self.clouds.half_resolution)),
                0.0,
                0.0,
            ],
            ambient_top: ambient.top.extend(0.0).to_array(),
            ambient_bottom: ambient.bottom.extend(0.0).to_array(),
        }
    }

    /// The last frame's march as raw half-float bits, RGBA and row-major; `None` when that frame had no clouds.
    /// Stalls on a readback, so tests and diagnostics only.
    #[doc(hidden)]
    pub fn read_cloud_target(&self, gpu: &GpuContext) -> anyhow::Result<Option<Vec<u16>>> {
        let Ok(texture) = self.targets.texture(Resource::CloudColor) else {
            return Ok(None);
        };
        let (width, height) = self.targets.size;
        let region = half_float_region(width, height, 1);
        let bytes = read_texture(gpu, texture, &region)?;
        Ok(Some(bytemuck::pod_collect_to_vec(&bytes)))
    }

    /// The noise volume as raw half-float bits, RGBA, x fastest, then y, then z; `None` before clouds first ran.
    /// Stalls on a readback of 16 MiB, so tests and diagnostics only.
    #[doc(hidden)]
    pub fn read_noise_volume(&self, gpu: &GpuContext) -> anyhow::Result<Option<Vec<u16>>> {
        let Some(march) = self.cloud_pass.march.as_ref() else {
            return Ok(None);
        };
        let extent = NOISE_VOLUME_EXTENT;
        let bytes = read_texture(
            gpu,
            &march.noise.texture,
            &half_float_region(extent, extent, extent),
        )?;
        Ok(Some(bytemuck::pod_collect_to_vec(&bytes)))
    }
}

/// One full-screen triangle of `pipeline` into `target`, cleared to transparent first.
fn fullscreen_pass(
    encoder: &mut wgpu::CommandEncoder,
    (label, target): (&str, &wgpu::TextureView),
    (pipeline, bind_group): (&wgpu::RenderPipeline, &wgpu::BindGroup),
    timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
) {
    let mut render = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
            depth_slice: None,
        })],
        depth_stencil_attachment: None,
        timestamp_writes,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    render.set_pipeline(pipeline);
    render.set_bind_group(0, bind_group, &[]);
    render.draw(0..3, 0..1);
}

/// `layers` slices of RGBA half floats.
fn half_float_region(width: u32, height: u32, layers: u32) -> TextureRegion {
    TextureRegion {
        aspect: wgpu::TextureAspect::All,
        width,
        height,
        layers,
        texel_bytes: 8,
    }
}

#[cfg(test)]
mod wgsl_layout {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn cloud_frame_uniforms_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(CloudFrameUniforms {
                inv_view_proj,
                eye,
                to_sun,
                sun_radiance,
                params,
                depth_spread,
                ambient_top,
                ambient_bottom
            }),
            &wgsl("cloud_march.wgsl"),
            "CloudFrame_std140_0",
        );
    }

    #[test]
    fn cloud_params_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(CloudParams {
                mesh_scale,
                mesh_offset,
                parameters,
                light_march
            }),
            &wgsl("cloud_march.wgsl"),
            "CloudParams_std140_0",
        );
    }
}
