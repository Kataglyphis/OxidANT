//! The traced modes on the GPU: both kernels, the accumulation they write, and the resolve into the HDR target.

use kataglyphis_render_core::denoise::PICTURES as DENOISE_PICTURES;

use super::denoise::{DenoiseFrame, DenoiseTargets, Denoiser};
use super::dispatch::TraceDispatch;
use crate::context::GpuContext;
use crate::render::clouds::CloudParams;
use crate::render::forward::{SkyVisibilityGrid, DEPTH_FORMAT, HDR_FORMAT};
use crate::render::gpu_timing::PassScope;
use crate::render::pipeline_desc;
use crate::render::tracer::gpu::{KernelNeeds, TraceGpuScene, TRACE_SCENE_GROUP};
use crate::render::{bind_layout, buffer_desc};
use kataglyphis_render_core::fog::FogParams;
use kataglyphis_render_core::lens::FAR_DEPTH;

/// `trace_shading.slang`'s `TRACE_GROUP_SIZE`: a kernel's workgroup is this square of pixels.
pub const KERNEL_GROUP_SIZE: u32 = 8;
/// `trace_shading.slang`'s group of the raster's punctual lights and IBL environment, after the kernel's and the scene's.
pub const TRACE_LIGHTS_GROUP: u32 = 2;
/// Dispatch slots the tile buffer starts with; it doubles when a frame needs more.
const INITIAL_TILE_SLOTS: usize = 64;

/// `TraceFrame` in `trace_shading.slang`, whose first field `trace_resolve.slang` reads too.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TraceFrameUniforms {
    /// Width, height, the path tracer's bounce cap, `DenoiseView::stream` when the denoiser wants its means, else 0.
    pub size: [u32; 4],
    pub inv_view_proj: [[f32; 4]; 4],
    /// Towards the sun, unit length; w is the sky's sun-disk intensity.
    pub light_dir: [f32; 4],
    /// Colour times intensity; w is the sky's light, the raster's ambient strength times its environment's.
    pub light_radiance: [f32; 4],
    /// The white furnace's sky radiance, metallic and roughness; w is 1 when it is on.
    pub furnace: [f32; 4],
    /// The raster's world to clip, for the primary hit's depth.
    pub view_proj: [[f32; 4]; 4],
    /// The punctual light count, 1 when an environment is bound, the prefiltered map's top mip, `sky.slang`'s mode.
    pub lights: [u32; 4],
    /// x: the photo sky's yaw about up, which turns its cube and its baked light, as in the raster passes; y: the tangent
    /// of the sun's angular radius, 0 for a hard sun; z: [`TraceLights::sky_table`]'s cells a side, 0 for none; w: 1 while
    /// the path tracer draws the glowing triangles.
    pub sky_turn: [f32; 4],
    /// rgb: the sunlit ground's radiance under a photo sky, 0 where the bake holds a ground.
    pub sky_ground: [f32; 4],
    /// x: 1 while the clouds shadow the sun, so [`TraceLights::cloud_shadow`] holds this frame's bake; y, z: the path
    /// tracer's lens radius, 0 for a pinhole, and its focus distance; w: the share of a pixel the ray tracer reads its
    /// textures over, less than 1 where temporal anti-aliasing fills a larger picture.
    pub cloud_shadow_gate: [f32; 4],
    /// The clouds as the cloud march packs them, which `cloud_unpack` reads in the shader.
    pub cloud_params: CloudParams,
    pub fog: FogParams,
    /// Where the raster's sky visibility lies; the path tracer finds what hides the sky itself.
    pub seen: SkyVisibilityGrid,
}

/// `TraceTile` in `trace_shading.slang`: one dispatch's tile and samples.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TraceTileUniforms {
    pub rect: [u32; 4],
    pub samples: [u32; 4],
}

impl From<&TraceDispatch> for TraceTileUniforms {
    fn from(d: &TraceDispatch) -> Self {
        Self {
            rect: [d.x, d.y, d.width, d.height],
            samples: [
                d.first_sample,
                d.samples,
                d.accumulated,
                d.clamp_sample.to_bits(),
            ],
        }
    }
}

/// Which kernel a traced frame runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kernel {
    Ray,
    Path,
}

impl Kernel {
    /// Whether the scene has something that the kernel's small form leaves out.
    fn needs_full(self, needs: KernelNeeds) -> bool {
        needs.glass || (self == Self::Path && needs.dressed)
    }
}

/// A traced frame's timed scope: the kernel's compute pass, then the resolve's render pass.
const SCOPE_PASSES: usize = 2;

/// Draws into the resolve's pass after it, against the depth it wrote: the ray-traced mode's sky, and the debug lines.
pub type AfterResolve<'a> = &'a dyn Fn(&mut wgpu::RenderPass<'_>);

/// What a hit lights with besides the sun: the raster's punctual lights, the cube its sky pass draws and its IBL maps (stand-ins without one).
#[derive(Clone, Copy)]
pub struct TraceLights<'a> {
    pub punctual: &'a wgpu::Buffer,
    /// What a path-traced camera miss sees, `sky.slang`'s cube map.
    pub skybox: &'a wgpu::TextureView,
    pub irradiance: &'a wgpu::TextureView,
    pub prefiltered: &'a wgpu::TextureView,
    pub brdf_lut: &'a wgpu::TextureView,
    /// Clamps, as the forward pass's IBL sampler does: the LUT's edges must not wrap.
    pub ibl_sampler: &'a wgpu::Sampler,
    /// The clouds' optical depth towards the sun, or a 1x1 stand-in the gate keeps unread.
    pub cloud_shadow: &'a wgpu::TextureView,
    /// The computed sky's table, or a 1x1 stand-in every other sky keeps unread.
    pub sky_view: &'a wgpu::TextureView,
    /// The share of the sun's light that reaches the fog, or a stand-in while its reach is 0.
    pub fog_volume: &'a wgpu::TextureView,
    /// How much sky each place sees, or a texel the uniforms' empty grid keeps unread.
    pub sky_visibility: &'a wgpu::TextureView,
    /// The cells the path tracer draws the sky by, or a 1x1 stand-in while there are none.
    pub sky_table: &'a wgpu::TextureView,
}

/// One traced frame's kernel: what it traces and how.
pub struct TracedFrame<'a> {
    pub kernel: Kernel,
    pub scene: &'a TraceGpuScene,
    pub lights: TraceLights<'a>,
    pub uniforms: TraceFrameUniforms,
    pub dispatches: &'a [TraceDispatch],
    /// Filters the path tracer's mean before the resolve shows it.
    pub denoise: Option<DenoiseFrame>,
}

/// The HDR and single-sample depth targets the resolve writes, and what draws against that depth after it.
pub struct TraceResolve<'a> {
    pub hdr_view: &'a wgpu::TextureView,
    pub depth_view: &'a wgpu::TextureView,
    pub after_resolve: AfterResolve<'a>,
}

/// The WGSL of the traced kernels and their resolve: the generated files, or a shader reload's.
#[derive(Clone, Copy, Debug)]
pub struct TracedSources<'a> {
    pub traced: &'a str,
    pub resolve: &'a str,
    pub denoise: &'a str,
}

impl TracedSources<'static> {
    pub fn shipped() -> Self {
        Self {
            traced: include_str!("../../../shaders/traced.wgsl"),
            resolve: include_str!("../../../shaders/trace_resolve.wgsl"),
            denoise: include_str!("../../../shaders/denoise_passes.wgsl"),
        }
    }
}

/// One running mean per pixel of an output, and what the denoiser keeps beside it.
pub struct AccumulationBuffer {
    size: (u32, u32),
    buffer: wgpu::Buffer,
    denoise: Option<DenoiseTargets>,
}

/// The accumulation the frames add to and the groups that bind it.
struct Target {
    accumulation: AccumulationBuffer,
    kernel_group: wgpu::BindGroup,
    resolve_group: wgpu::BindGroup,
    denoised_group: Option<wgpu::BindGroup>,
}

/// The per-dispatch uniforms, one slot per dispatch at the device's offset alignment.
struct TileSlots {
    buffer: wgpu::Buffer,
    stride: u64,
    capacity: usize,
}

/// The kernels' module and layout; a kernel compiles the first time its mode draws, since one costs minutes on a software adapter.
struct Kernels {
    module: wgpu::ShaderModule,
    layout: wgpu::PipelineLayout,
    /// As [`ENTRY_POINTS`].
    pipelines: [[Option<wgpu::ComputePipeline>; 2]; 2],
}

/// Per [`Kernel`], the one for the scenes it can leave something out for and the full one, which SwiftShader compiles for minutes or never.
const ENTRY_POINTS: [[&str; 2]; 2] = [
    ["cs_ray_trace_solid", "cs_ray_trace"],
    ["cs_path_trace_plain", "cs_path_trace"],
];

impl Kernels {
    /// The scene's group comes second, as `bvh_traverse.slang` declares it, and the lights' third.
    fn new(
        device: &wgpu::Device,
        (kernel_layout, lights_layout): (&wgpu::BindGroupLayout, &wgpu::BindGroupLayout),
        wgsl: &str,
    ) -> Self {
        let scene_layout = TraceGpuScene::bind_group_layout(device);
        debug_assert_eq!(TRACE_SCENE_GROUP, 1, "the layout lists the scene second");
        debug_assert_eq!(TRACE_LIGHTS_GROUP, 2, "the layout lists the lights third");
        Self {
            module: device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("traced"),
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            }),
            layout: device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("traced_kernel_pipeline_layout"),
                bind_group_layouts: &[
                    Some(kernel_layout),
                    Some(&scene_layout),
                    Some(lights_layout),
                ],
                immediate_size: 0,
            }),
            pipelines: Default::default(),
        }
    }

    fn compile(&mut self, device: &wgpu::Device, kernel: Kernel, full: bool) {
        let entry_point = ENTRY_POINTS[kernel as usize][usize::from(full)];
        self.pipelines[kernel as usize][usize::from(full)].get_or_insert_with(|| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry_point),
                layout: Some(&self.layout),
                module: &self.module,
                entry_point: Some(entry_point),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            })
        });
    }

    fn compiled(&self, kernel: Kernel, full: bool) -> &wgpu::ComputePipeline {
        self.pipelines[kernel as usize][usize::from(full)]
            .as_ref()
            .expect("compiled before its first dispatch")
    }
}

/// Both kernels, the resolve and the buffers they share; built the first time a traced mode draws.
pub struct TracedPasses {
    kernels: Kernels,
    resolve: wgpu::RenderPipeline,
    denoised_resolve: wgpu::RenderPipeline,
    denoiser: Denoiser,
    /// Whether the last frame's mean went through the denoiser.
    denoised: bool,
    kernel_layout: wgpu::BindGroupLayout,
    resolve_layout: wgpu::BindGroupLayout,
    denoised_layout: wgpu::BindGroupLayout,
    lights_layout: wgpu::BindGroupLayout,
    /// The last frame's lights group, kept with the pass that binds it.
    lights_group: Option<wgpu::BindGroup>,
    frame: wgpu::Buffer,
    tiles: TileSlots,
    target: Option<Target>,
}

impl TracedPasses {
    pub fn new(device: &wgpu::Device) -> Self {
        Self::with_sources(device, TracedSources::shipped())
    }

    /// Every kernel compiled now rather than on first use, so a shader reload's error scope sees every entry point.
    pub fn compiled(device: &wgpu::Device, sources: TracedSources<'_>) -> Self {
        let mut passes = Self::with_sources(device, sources);
        for kernel in [Kernel::Ray, Kernel::Path] {
            for full in [false, true] {
                passes.kernels.compile(device, kernel, full);
            }
        }
        passes
    }

    /// Whether `kernel` has been built in its small (`[0]`) and its full form (`[1]`).
    pub fn is_compiled(&self, kernel: Kernel) -> [bool; 2] {
        (self.kernels.pipelines[kernel as usize].each_ref()).map(Option::is_some)
    }

    fn with_sources(device: &wgpu::Device, sources: TracedSources<'_>) -> Self {
        let compute = wgpu::ShaderStages::COMPUTE;
        let tile_size = std::mem::size_of::<TraceTileUniforms>() as u64;
        let kernel_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("traced_kernel_layout"),
            entries: &[
                bind_layout::uniform(0, compute),
                bind_layout::storage_buffer(1, compute, false),
                bind_layout::dynamic_uniform(2, compute, tile_size),
            ],
        });
        let fragment = wgpu::ShaderStages::FRAGMENT;
        let resolve_layout = |buffers: u32| {
            let mut entries = vec![bind_layout::uniform(0, fragment)];
            entries.extend((1..=buffers).map(|i| bind_layout::storage_buffer(i, fragment, true)));
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("traced_resolve_layout"),
                entries: &entries,
            })
        };
        let (resolve_layout, denoised_layout) = (resolve_layout(1), resolve_layout(2));
        let stride = tile_size.next_multiple_of(u64::from(
            device.limits().min_uniform_buffer_offset_alignment,
        ));
        let lights_layout = create_lights_layout(device);
        Self {
            kernels: Kernels::new(device, (&kernel_layout, &lights_layout), sources.traced),
            resolve: create_resolve(device, (&resolve_layout, "fs_main"), sources.resolve),
            denoised_resolve: create_resolve(
                device,
                (&denoised_layout, "fs_denoised"),
                sources.resolve,
            ),
            denoiser: Denoiser::new(device, sources.denoise),
            denoised: false,
            kernel_layout,
            resolve_layout,
            denoised_layout,
            lights_layout,
            lights_group: None,
            frame: buffer_desc::uniform(
                device,
                "traced_frame",
                std::mem::size_of::<TraceFrameUniforms>() as u64,
            ),
            tiles: TileSlots::new(device, stride, INITIAL_TILE_SLOTS),
            target: None,
        }
    }

    /// Records the frame's dispatches into the accumulation; an output this device cannot hold one for is refused.
    /// The kernel opens `scope` and [`Self::encode_resolve`] closes it, as the C++ `RayTrace` spans its sky fill.
    pub fn encode(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        frame: &TracedFrame<'_>,
        scope: PassScope<'_>,
    ) -> Result<(), String> {
        let size = (frame.uniforms.size[0], frame.uniforms.size[1]);
        self.prepare(gpu, size, frame.dispatches.len(), frame.denoise.is_some())?;
        let full = frame.kernel.needs_full(frame.scene.needs());
        self.kernels.compile(&gpu.device, frame.kernel, full);
        gpu.queue
            .write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame.uniforms));
        self.tiles.write(gpu, frame.dispatches);
        self.lights_group = Some(self.bind_lights(&gpu.device, frame.lights));
        self.encode_kernel(encoder, frame, scope);
        self.encode_denoise(gpu, encoder, frame.denoise.as_ref());
        Ok(())
    }

    /// The mean's way through the denoiser, for the resolve to show.
    fn encode_denoise(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        frame: Option<&DenoiseFrame>,
    ) {
        let accumulation = self.target.as_ref().map(|target| &target.accumulation);
        let targets = accumulation.and_then(|a| Some((a.size, a.denoise.as_ref()?)));
        self.denoised = false;
        if let (Some(frame), Some((size, targets))) = (frame, targets) {
            self.denoiser.encode(gpu, encoder, targets, size, frame);
            self.denoised = true;
        }
    }

    /// Every dispatch in one compute pass; each binds its tile slot at its own offset.
    fn encode_kernel(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        frame: &TracedFrame<'_>,
        scope: PassScope<'_>,
    ) {
        let target = self.target.as_ref().expect("prepared before the kernels");
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("traced_kernel"),
            timestamp_writes: scope.compute_writes(0, SCOPE_PASSES),
        });
        let full = frame.kernel.needs_full(frame.scene.needs());
        pass.set_pipeline(self.kernels.compiled(frame.kernel, full));
        pass.set_bind_group(TRACE_SCENE_GROUP, frame.scene.bind_group(), &[]);
        pass.set_bind_group(TRACE_LIGHTS_GROUP, self.lights_group.as_ref(), &[]);
        for (slot, dispatch) in frame.dispatches.iter().enumerate() {
            let offset = (slot as u64 * self.tiles.stride) as u32;
            pass.set_bind_group(0, &target.kernel_group, &[offset]);
            pass.dispatch_workgroups(
                dispatch.width.div_ceil(KERNEL_GROUP_SIZE),
                dispatch.height.div_ceil(KERNEL_GROUP_SIZE),
                1,
            );
        }
    }

    /// The accumulation for `size` and room for `dispatches` tile slots, with groups binding both.
    fn prepare(
        &mut self,
        gpu: &GpuContext,
        size: (u32, u32),
        dispatches: usize,
        denoises: bool,
    ) -> Result<(), String> {
        let grown = self.tiles.reserve(&gpu.device, dispatches);
        let fits = |target: &Target| {
            target.accumulation.size == size && target.accumulation.denoise.is_some() == denoises
        };
        if grown || !self.target.as_ref().is_some_and(fits) {
            let accumulation = match self.target.take().filter(fits) {
                Some(target) => target.accumulation,
                None => self.create_accumulation(&gpu.device, size, denoises)?,
            };
            self.target = Some(self.bind(&gpu.device, accumulation));
        }
        Ok(())
    }

    /// The accumulation of an output, or why this device cannot bind one that large.
    fn create_accumulation(
        &self,
        device: &wgpu::Device,
        size: (u32, u32),
        denoises: bool,
    ) -> Result<AccumulationBuffer, String> {
        let pictures = if denoises { DENOISE_PICTURES } else { 1 };
        let bytes = accumulation_bytes(size, pictures, accumulation_limit(&device.limits()))?;
        let buffer = buffer_desc::storage_src(device, "traced_accumulation", bytes.max(16));
        let pixels = u64::from(size.0) * u64::from(size.1);
        let denoise = denoises.then(|| self.denoiser.targets(device, &buffer, pixels));
        Ok(AccumulationBuffer {
            size,
            buffer,
            denoise,
        })
    }

    /// Sets the accumulation aside for `other`, one this returned earlier: the groups bind the tile slots of today.
    pub fn exchange_accumulation(
        &mut self,
        device: &wgpu::Device,
        other: Option<AccumulationBuffer>,
    ) -> Option<AccumulationBuffer> {
        let bound = other.map(|accumulation| self.bind(device, accumulation));
        std::mem::replace(&mut self.target, bound).map(|target| target.accumulation)
    }

    /// Built per frame, which costs nothing beside a traced frame, so a swapped environment needs no invalidation.
    fn bind_lights(&self, device: &wgpu::Device, lights: TraceLights<'_>) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("traced_lights_group"),
            layout: &self.lights_layout,
            entries: &[
                buffer_entry(0, lights.punctual.as_entire_binding()),
                buffer_entry(1, wgpu::BindingResource::TextureView(lights.skybox)),
                buffer_entry(2, wgpu::BindingResource::TextureView(lights.irradiance)),
                buffer_entry(3, wgpu::BindingResource::TextureView(lights.prefiltered)),
                buffer_entry(4, wgpu::BindingResource::TextureView(lights.brdf_lut)),
                buffer_entry(5, wgpu::BindingResource::Sampler(lights.ibl_sampler)),
                buffer_entry(6, wgpu::BindingResource::TextureView(lights.cloud_shadow)),
                buffer_entry(7, wgpu::BindingResource::TextureView(lights.sky_view)),
                buffer_entry(8, wgpu::BindingResource::TextureView(lights.fog_volume)),
                buffer_entry(9, wgpu::BindingResource::TextureView(lights.sky_visibility)),
                buffer_entry(10, wgpu::BindingResource::TextureView(lights.sky_table)),
            ],
        })
    }

    fn bind(&self, device: &wgpu::Device, accumulation: AccumulationBuffer) -> Target {
        let tile = wgpu::BufferBinding {
            buffer: &self.tiles.buffer,
            offset: 0,
            size: wgpu::BufferSize::new(std::mem::size_of::<TraceTileUniforms>() as u64),
        };
        let kernel_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("traced_kernel_group"),
            layout: &self.kernel_layout,
            entries: &[
                buffer_entry(0, self.frame.as_entire_binding()),
                buffer_entry(1, accumulation.buffer.as_entire_binding()),
                buffer_entry(2, wgpu::BindingResource::Buffer(tile)),
            ],
        });
        let resolve_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("traced_resolve_group"),
            layout: &self.resolve_layout,
            entries: &[
                buffer_entry(0, self.frame.as_entire_binding()),
                buffer_entry(1, accumulation.buffer.as_entire_binding()),
            ],
        });
        let denoised_group = accumulation.denoise.as_ref().map(|denoise| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("traced_denoised_group"),
                layout: &self.denoised_layout,
                entries: &[
                    buffer_entry(0, self.frame.as_entire_binding()),
                    buffer_entry(1, accumulation.buffer.as_entire_binding()),
                    buffer_entry(2, denoise.light().as_entire_binding()),
                ],
            })
        });
        Target {
            accumulation,
            kernel_group,
            resolve_group,
            denoised_group,
        }
    }

    /// The accumulation [`Self::encode`] wrote into the HDR and depth targets, every pixel, then what draws against that
    /// depth; the end of the kernel's `scope`.
    pub fn encode_resolve(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        frame: &TraceResolve<'_>,
        scope: PassScope<'_>,
    ) {
        let target = self.target.as_ref().expect("encoded before the resolve");
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("traced_resolve"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: frame.hdr_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: frame.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(FAR_DEPTH),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: scope.render_writes(1, SCOPE_PASSES),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let denoised = target.denoised_group.as_ref().filter(|_| self.denoised);
        let (pipeline, group) = denoised.map_or((&self.resolve, &target.resolve_group), |group| {
            (&self.denoised_resolve, group)
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
        (frame.after_resolve)(&mut pass);
    }
}

impl TileSlots {
    fn new(device: &wgpu::Device, stride: u64, capacity: usize) -> Self {
        Self {
            buffer: buffer_desc::uniform(device, "traced_tiles", stride * capacity as u64),
            stride,
            capacity,
        }
    }

    /// Grows to at least `count` slots; true when the buffer was replaced, so its groups must be too.
    fn reserve(&mut self, device: &wgpu::Device, count: usize) -> bool {
        if count <= self.capacity {
            return false;
        }
        *self = Self::new(device, self.stride, count.next_power_of_two());
        true
    }

    fn write(&self, gpu: &GpuContext, dispatches: &[TraceDispatch]) {
        let stride = self.stride as usize;
        let mut bytes = vec![0u8; dispatches.len() * stride];
        for (slot, dispatch) in bytes.chunks_exact_mut(stride).zip(dispatches) {
            let uniforms = TraceTileUniforms::from(dispatch);
            slot[..std::mem::size_of::<TraceTileUniforms>()]
                .copy_from_slice(bytemuck::bytes_of(&uniforms));
        }
        gpu.queue.write_buffer(&self.buffer, 0, &bytes);
    }
}

/// The largest accumulation `limits` let the kernels bind, in bytes.
pub fn accumulation_limit(limits: &wgpu::Limits) -> u64 {
    limits
        .max_storage_buffer_binding_size
        .min(limits.max_buffer_size)
}

/// The bytes `pictures` accumulations of `width` x `height` take, or why `limit` cannot hold them.
pub fn accumulation_bytes(
    (width, height): (u32, u32),
    pictures: u64,
    limit: u64,
) -> Result<u64, String> {
    let bytes = u64::from(width) * u64::from(height) * 16 * pictures;
    if bytes > limit {
        return Err(format!(
            "a {width} x {height} accumulation needs {bytes} bytes, past this device's {limit}"
        ));
    }
    Ok(bytes)
}

fn buffer_entry(binding: u32, resource: wgpu::BindingResource<'_>) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource }
}

/// The punctual lights (read-only storage), the sky pass's cube, the IBL maps with their clamping sampler, which reads that
/// cube too, and the 32-bit float tables, unfilterable: the cloud shadow, the computed sky and the sky's cells.
fn create_lights_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let compute = wgpu::ShaderStages::COMPUTE;
    let texture = |binding: u32, dimension: wgpu::TextureViewDimension| {
        bind_layout::texture(
            binding,
            compute,
            wgpu::TextureSampleType::Float { filterable: true },
            dimension,
            false,
        )
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("traced_lights_layout"),
        entries: &[
            bind_layout::storage_buffer(0, compute, true),
            texture(1, wgpu::TextureViewDimension::Cube),
            texture(2, wgpu::TextureViewDimension::Cube),
            texture(3, wgpu::TextureViewDimension::Cube),
            texture(4, wgpu::TextureViewDimension::D2),
            bind_layout::sampler(5, compute, wgpu::SamplerBindingType::Filtering),
            bind_layout::texture_2d(6, compute, false),
            bind_layout::texture_2d(7, compute, false),
            texture(8, wgpu::TextureViewDimension::D3),
            texture(9, wgpu::TextureViewDimension::D3),
            bind_layout::texture_2d(10, compute, false),
        ],
    })
}

/// A full-screen copy that writes every pixel's depth too, so it tests nothing and always writes.
fn create_resolve(
    device: &wgpu::Device,
    (layout, fragment): (&wgpu::BindGroupLayout, &str),
    wgsl: &str,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("trace_resolve"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let pipeline_layout =
        pipeline_desc::single_layout(device, "traced_resolve_pipeline_layout", layout);
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("traced_resolve"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some(fragment),
            targets: &[Some(wgpu::ColorTargetState {
                format: HDR_FORMAT,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

#[cfg(test)]
mod wgsl_layout {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn trace_frame_uniforms_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(TraceFrameUniforms {
                size,
                inv_view_proj,
                light_dir,
                light_radiance,
                furnace,
                view_proj,
                lights,
                sky_turn,
                sky_ground,
                cloud_shadow_gate,
                cloud_params,
                fog,
                seen
            }),
            &wgsl("traced.wgsl"),
            "TraceFrame_std140_0",
        );
    }

    #[test]
    fn trace_tile_uniforms_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(TraceTileUniforms { rect, samples }),
            &wgsl("traced.wgsl"),
            "TraceTile_std140_0",
        );
    }
}
