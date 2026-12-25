//! The deferred path's sun shadows and ambient occlusion by rays (`shaders/common/traced_occlusion.slang`): a frame's rays
//! through the tracer's scene, then `occlusion_passes.slang`, which leaves two steady shares a pixel for the lighting.

mod history;

use glam::{Mat4, Vec3};
use kataglyphis_render_core::denoise::{DenoiseUniforms, PASSES};

pub use history::OcclusionQuery;

use crate::context::GpuContext;
use crate::render::gpu_timing::PassScope;
use crate::render::tracer::modes::{plan, KERNEL_GROUP_SIZE};
use crate::render::tracer::{TraceGpuScene, TRACE_SCENE_GROUP};
use crate::render::{bind_layout, buffer_desc, pipeline_desc};
use history::History;

/// The largest buffer's bytes a pixel: a view's two shares, its normal with the samples, and its depth.
pub const VIEW_BYTES: u64 = 16;
/// The bytes a pixel of what the rays found, and of two shares.
const SHARES_BYTES: u64 = 8;

/// `OcclusionFrame` in `traced_occlusion.slang`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct OcclusionUniforms {
    view: DenoiseUniforms,
    /// Towards the sun; w is the tangent of its angular radius, below 0 without traced shadows.
    sun: [f32; 4],
    /// x: how far an occluder still hides the sky, 0 without traced occlusion; y: the depth infinitely far away.
    sky: [f32; 4],
    /// The number of the frame's first ray, the frames since something changed, and a tile's first pixel.
    drawn: [u32; 4],
}

/// `OcclusionCamera` in `occlusion_rays.slang`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct CameraUniforms {
    clip_to_world: [[f32; 4]; 4],
    eye: [f32; 4],
}

/// One frame's rays: what they ask, and the view its depth was drawn in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OcclusionFrame {
    pub query: OcclusionQuery,
    /// Without temporal anti-aliasing's jitter, or a still view would find itself beside its last one.
    pub steady_view_proj: Mat4,
    /// What the depth was drawn with.
    pub view_proj: Mat4,
    pub eye: Vec3,
    pub depth_at_infinity: f32,
    pub rays: u32,
}

/// The generated WGSL, or a shader reload's.
#[derive(Clone, Copy, Debug)]
pub struct OcclusionSources<'a> {
    pub rays: &'a str,
    pub passes: &'a str,
}

impl OcclusionSources<'static> {
    pub fn shipped() -> Self {
        Self {
            rays: include_str!("../shaders/occlusion_rays.wgsl"),
            passes: include_str!("../shaders/occlusion_passes.wgsl"),
        }
    }
}

/// The pipelines and the uniforms, a slot for each dispatch at the device's offset alignment.
pub struct OcclusionPasses {
    rays_layout: wgpu::BindGroupLayout,
    passes_layout: wgpu::BindGroupLayout,
    rays: wgpu::ComputePipeline,
    join: wgpu::ComputePipeline,
    filter: wgpu::ComputePipeline,
    camera: wgpu::Buffer,
    slots: wgpu::Buffer,
    stride: u64,
}

/// What the passes keep from frame to frame for one size of picture.
pub struct OcclusionPictures {
    size: (u32, u32),
    /// What the frame's rays found, and the normal its depth shows.
    found: wgpu::Buffer,
    /// What the last frame knew and what this one does, in turns.
    views: [wgpu::Buffer; 2],
    /// The filter's two; the lighting reads the first.
    shares: [wgpu::Buffer; 2],
    history: History,
    groups: Option<Groups>,
}

/// The pictures bound with one depth and one uniform buffer, both compared by identity.
struct Groups {
    depth: wgpu::TextureView,
    slots: wgpu::Buffer,
    rays: wgpu::BindGroup,
    /// By the picture of a view that is written, then by the shares that are.
    passes: [[wgpu::BindGroup; 2]; 2],
}

impl OcclusionPictures {
    pub fn new(device: &wgpu::Device, size: (u32, u32)) -> Self {
        let pixels = u64::from(size.0.max(1)) * u64::from(size.1.max(1));
        let storage = |label, bytes| buffer_desc::storage_src(device, label, pixels * bytes);
        Self {
            size,
            found: storage("occlusion_found", SHARES_BYTES),
            views: [0, 1].map(|_| storage("occlusion_view", VIEW_BYTES)),
            shares: [0, 1].map(|_| storage("occlusion_shares", SHARES_BYTES)),
            history: History::default(),
            groups: None,
        }
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Two shares a pixel, row by row, once a frame's passes ran.
    pub fn shares(&self) -> &wgpu::Buffer {
        // The passes write the two in turns from the first on, and end where they began.
        const _: () = assert!(PASSES % 2 == 1);
        &self.shares[0]
    }

    /// What `step` of the passes reads, or the rays of the tile that starts at `tile`.
    fn uniforms(&self, frame: &OcclusionFrame, step: usize, tile: [u32; 2]) -> OcclusionUniforms {
        let (towards_sun, tangent) = frame.query.sun.unwrap_or((Vec3::Y, -1.0));
        OcclusionUniforms {
            view: self.history.uniforms(self.size, frame.rays, step),
            sun: towards_sun.extend(tangent).to_array(),
            sky: [
                frame.query.sky.unwrap_or(0.0),
                frame.depth_at_infinity,
                0.0,
                0.0,
            ],
            drawn: [
                self.history.first_ray(),
                self.history.frames_since_change(),
                tile[0],
                tile[1],
            ],
        }
    }
}

fn entry(binding: u32, resource: wgpu::BindingResource<'_>) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource }
}

fn create_rays_layout(device: &wgpu::Device, slot: u64) -> wgpu::BindGroupLayout {
    let compute = wgpu::ShaderStages::COMPUTE;
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("occlusion_rays_layout"),
        entries: &[
            bind_layout::dynamic_uniform(0, compute, slot),
            depth_layout(1),
            bind_layout::storage_buffer(2, compute, false),
            bind_layout::uniform(3, compute),
        ],
    })
}

fn create_passes_layout(device: &wgpu::Device, slot: u64) -> wgpu::BindGroupLayout {
    let compute = wgpu::ShaderStages::COMPUTE;
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("occlusion_passes_layout"),
        entries: &[
            bind_layout::dynamic_uniform(0, compute, slot),
            depth_layout(1),
            bind_layout::storage_buffer(2, compute, true),
            bind_layout::storage_buffer(3, compute, true),
            bind_layout::storage_buffer(4, compute, false),
            bind_layout::storage_buffer(5, compute, true),
            bind_layout::storage_buffer(6, compute, false),
        ],
    })
}

fn depth_layout(binding: u32) -> wgpu::BindGroupLayoutEntry {
    bind_layout::texture(
        binding,
        wgpu::ShaderStages::COMPUTE,
        wgpu::TextureSampleType::Depth,
        wgpu::TextureViewDimension::D2,
        false,
    )
}

fn pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    module: &wgpu::ShaderModule,
    entry_point: &str,
) -> wgpu::ComputePipeline {
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry_point),
        layout: Some(layout),
        module,
        entry_point: Some(entry_point),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    })
}

impl OcclusionPasses {
    /// Compiles every kernel at once: a frame that traces needs all three.
    pub fn new(device: &wgpu::Device, sources: OcclusionSources<'_>) -> Self {
        let slot = std::mem::size_of::<OcclusionUniforms>() as u64;
        let stride = slot.next_multiple_of(u64::from(
            device.limits().min_uniform_buffer_offset_alignment,
        ));
        let rays_layout = create_rays_layout(device, slot);
        let passes_layout = create_passes_layout(device, slot);
        let module = |label, wgsl: &str| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            })
        };
        let (rays, passes) = (
            module("occlusion_rays", sources.rays),
            module("occlusion_passes", sources.passes),
        );
        debug_assert_eq!(TRACE_SCENE_GROUP, 1, "the layout lists the scene second");
        let scene_layout = TraceGpuScene::bind_group_layout(device);
        let traced = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("occlusion_rays_pipeline_layout"),
            bind_group_layouts: &[Some(&rays_layout), Some(&scene_layout)],
            immediate_size: 0,
        });
        let filtered = pipeline_desc::single_layout(
            device,
            "occlusion_passes_pipeline_layout",
            &passes_layout,
        );
        Self {
            rays: pipeline(device, &traced, &rays, "cs_occlusion_rays"),
            join: pipeline(device, &filtered, &passes, "cs_join"),
            filter: pipeline(device, &filtered, &passes, "cs_filter"),
            rays_layout,
            passes_layout,
            camera: buffer_desc::uniform(
                device,
                "occlusion_camera",
                std::mem::size_of::<CameraUniforms>() as u64,
            ),
            slots: slot_buffer(device, stride, 1 + PASSES),
            stride,
        }
    }

    /// Records the frame's rays through `scene` from `depth`, then the passes over what they found, in one compute pass.
    pub fn encode(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        pictures: &mut OcclusionPictures,
        (depth, scene): (&wgpu::TextureView, &TraceGpuScene),
        frame: &OcclusionFrame,
        scope: PassScope<'_>,
    ) {
        let (width, height) = pictures.size;
        pictures.history.start(frame);
        // A ray to the sun and one into the sky are what the budget calls a segment.
        let tiles: Vec<_> = plan(pictures.size, frame.rays, 1, 0)
            .into_iter()
            .map(|tile| [tile.x, tile.y, tile.width, tile.height])
            .collect();
        self.write_uniforms(gpu, pictures, &tiles, frame);
        self.bind(&gpu.device, pictures, depth);
        let Some(groups) = pictures.groups.as_ref() else {
            return;
        };
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("traced_occlusion"),
            timestamp_writes: scope.compute_writes(0, 1),
        });
        let mut offsets = (0u64..).map(|slot| (slot * self.stride) as u32);
        let mut next_offset = || offsets.next().unwrap_or_default();
        let groups_over = |pixels: u32| pixels.div_ceil(KERNEL_GROUP_SIZE);
        pass.set_pipeline(&self.rays);
        pass.set_bind_group(TRACE_SCENE_GROUP, scene.bind_group(), &[]);
        for [_, _, width, height] in tiles {
            pass.set_bind_group(0, &groups.rays, &[next_offset()]);
            pass.dispatch_workgroups(groups_over(width), groups_over(height), 1);
        }
        let turns = &groups.passes[pictures.history.written()];
        for step in 0..PASSES {
            pass.set_pipeline(if step == 0 { &self.join } else { &self.filter });
            pass.set_bind_group(0, &turns[step % 2], &[next_offset()]);
            pass.dispatch_workgroups(groups_over(width), groups_over(height), 1);
        }
    }

    /// A slot for each tile of the rays, then one for each pass.
    fn write_uniforms(
        &mut self,
        gpu: &GpuContext,
        pictures: &OcclusionPictures,
        tiles: &[[u32; 4]],
        frame: &OcclusionFrame,
    ) {
        let camera = CameraUniforms {
            clip_to_world: frame.view_proj.inverse().to_cols_array_2d(),
            eye: frame.eye.extend(1.0).to_array(),
        };
        gpu.queue
            .write_buffer(&self.camera, 0, bytemuck::bytes_of(&camera));
        let rays = tiles.iter().map(|&[x, y, ..]| (0, [x, y]));
        let slots: Vec<_> = rays
            .chain((0..PASSES).map(|step| (step, [0, 0])))
            .map(|(step, tile)| pictures.uniforms(frame, step, tile))
            .collect();
        if self.slots.size() < slots.len() as u64 * self.stride {
            self.slots = slot_buffer(&gpu.device, self.stride, slots.len());
        }
        for (offset, slot) in (0u64..).step_by(self.stride as usize).zip(&slots) {
            gpu.queue
                .write_buffer(&self.slots, offset, bytemuck::bytes_of(slot));
        }
    }

    /// Binds the pictures anew when the depth or the uniforms are others than the last frame's.
    fn bind(
        &self,
        device: &wgpu::Device,
        pictures: &mut OcclusionPictures,
        depth: &wgpu::TextureView,
    ) {
        let current = |groups: &Groups| groups.depth == *depth && groups.slots == self.slots;
        if pictures.groups.as_ref().is_some_and(current) {
            return;
        }
        let slot = || {
            wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &self.slots,
                offset: 0,
                size: wgpu::BufferSize::new(std::mem::size_of::<OcclusionUniforms>() as u64),
            })
        };
        let rays = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("occlusion_rays_group"),
            layout: &self.rays_layout,
            entries: &[
                entry(0, slot()),
                entry(1, wgpu::BindingResource::TextureView(depth)),
                entry(2, pictures.found.as_entire_binding()),
                entry(3, self.camera.as_entire_binding()),
            ],
        });
        let (views, shares) = (&pictures.views, &pictures.shares);
        let passes = |written: usize, to: usize| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("occlusion_passes_group"),
                layout: &self.passes_layout,
                entries: &[
                    entry(0, slot()),
                    entry(1, wgpu::BindingResource::TextureView(depth)),
                    entry(2, pictures.found.as_entire_binding()),
                    entry(3, views[1 - written].as_entire_binding()),
                    entry(4, views[written].as_entire_binding()),
                    entry(5, shares[1 - to].as_entire_binding()),
                    entry(6, shares[to].as_entire_binding()),
                ],
            })
        };
        let passes = [0, 1].map(|written| [0, 1].map(|to| passes(written, to)));
        pictures.groups = Some(Groups {
            depth: depth.clone(),
            slots: self.slots.clone(),
            rays,
            passes,
        });
    }
}

fn slot_buffer(device: &wgpu::Device, stride: u64, slots: usize) -> wgpu::Buffer {
    buffer_desc::uniform(device, "occlusion_uniforms", stride * slots as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn the_uniforms_match_their_wgsl() {
        let frame = pod_layout!(OcclusionUniforms {
            view,
            sun,
            sky,
            drawn
        });
        for file in ["occlusion_rays.wgsl", "occlusion_passes.wgsl"] {
            assert_matches_wgsl(&frame, &wgsl(file), "OcclusionFrame_std140_0");
        }
        assert_matches_wgsl(
            &pod_layout!(CameraUniforms { clip_to_world, eye }),
            &wgsl("occlusion_rays.wgsl"),
            "OcclusionCamera_std140_0",
        );
    }

    /// A browser's watchdog ends a dispatch that takes too long, so many rays over a large picture go tile by tile.
    #[test]
    fn eight_rays_a_pixel_go_tile_by_tile_and_each_tile_casts_them_all() {
        assert_eq!(plan((1920, 1080), 1, 1, 0).len(), 1);
        let tiles = plan((1920, 1080), 8, 1, 0);
        assert_eq!(tiles.len(), 8 * 5);
        assert!(tiles.iter().all(|tile| tile.samples == 8));
        let aligned = |tile: &crate::render::tracer::modes::TraceDispatch| {
            tile.x.is_multiple_of(KERNEL_GROUP_SIZE) && tile.y.is_multiple_of(KERNEL_GROUP_SIZE)
        };
        assert!(tiles.iter().all(aligned));
    }

    #[test]
    fn a_share_nobody_asked_for_is_off_in_the_uniforms() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let pictures = OcclusionPictures::new(&gpu.device, (8, 4));
        let frame = |sun, sky| OcclusionFrame {
            query: OcclusionQuery { sun, sky, scene: 0 },
            steady_view_proj: Mat4::IDENTITY,
            view_proj: Mat4::IDENTITY,
            eye: Vec3::ZERO,
            depth_at_infinity: 0.0,
            rays: 3,
        };
        let sun_alone = pictures.uniforms(&frame(Some((Vec3::X, 0.0)), None), 0, [256, 512]);
        assert_eq!(sun_alone.sun, [1.0, 0.0, 0.0, 0.0], "a hard sun is on");
        assert_eq!(sun_alone.sky[0], 0.0);
        assert_eq!(sun_alone.view.size, [8, 4, 3, 1]);
        assert_eq!(sun_alone.drawn[2..], [256, 512]);
        let sky_alone = pictures.uniforms(&frame(None, Some(0.5)), 0, [0, 0]);
        assert!(sky_alone.sun[3] < 0.0);
        assert_eq!(sky_alone.sky[0], 0.5);
    }
}
