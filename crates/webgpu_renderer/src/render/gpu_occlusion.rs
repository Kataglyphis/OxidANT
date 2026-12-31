//! GPU occlusion culling: a compute pass tests every primitive against depth, which the next frame's draw cull reads.
//! The readback ring, for stats and tests only, never waits, as in [`crate::render::occlusion`].

use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::pipeline_desc;
use crate::render::readback_ring::NewestReadback;
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct CullParams {
    view_proj: [[f32; 4]; 4],
    inv_view_proj: [[f32; 4]; 4],
    width: f32,
    height: f32,
    primitive_count: u32,
    // Ends the struct at the shader's 144 B span.
    _pad: [u32; 1],
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct AabbGpu {
    min: [f32; 4],
    max: [f32; 4],
}

/// Must match `cs_main`'s `@workgroup_size(64, 1, 1)` in `gpu_cull.wgsl`.
pub const CULL_WORKGROUP: u32 = 64;

pub struct GpuCulling {
    pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    params_buffer: wgpu::Buffer,
    aabb_buffer: wgpu::Buffer,
    visibility_buffer: wgpu::Buffer,
    max_primitives: usize,
    readback: NewestReadback<()>,
    /// Latest completed readback, `true` where the primitive's centre passed the depth test.
    visibility: Vec<bool>,
}

impl GpuCulling {
    pub fn new(gpu: &GpuContext, max_primitives: usize) -> Self {
        let device = &gpu.device;

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("gpu_cull_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/gpu_cull.wgsl").into()),
        });

        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gpu_cull_bgl"),
            entries: &[
                bind_layout::texture(
                    0,
                    wgpu::ShaderStages::COMPUTE,
                    wgpu::TextureSampleType::Depth,
                    wgpu::TextureViewDimension::D2,
                    false,
                ),
                bind_layout::uniform(1, wgpu::ShaderStages::COMPUTE),
                bind_layout::storage_buffer(2, wgpu::ShaderStages::COMPUTE, true),
                bind_layout::storage_buffer(3, wgpu::ShaderStages::COMPUTE, false),
            ],
        });

        let layout = pipeline_desc::single_layout(device, "gpu_cull_pipeline_layout", &bgl);

        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("gpu_cull_pipeline"),
            layout: Some(&layout),
            module: &shader,
            entry_point: Some("cs_main"),
            compilation_options: Default::default(),
            cache: None,
        });

        let buf_size = (max_primitives as u64) * 32; // AabbGpu = 32 bytes
        let vis_size = (max_primitives as u64) * 4;

        let aabb_buf = buffer_desc::storage_dst(device, "gpu_cull_aabbs", buf_size);

        let vis_buf = buffer_desc::storage_src(device, "gpu_cull_visibility", vis_size);

        let params = CullParams {
            view_proj: [[0.0; 4]; 4],
            inv_view_proj: [[0.0; 4]; 4],
            width: 0.0,
            height: 0.0,
            primitive_count: 0,
            _pad: [0; 1],
        };
        let params_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("gpu_cull_params"),
            contents: bytemuck::bytes_of(&params),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        Self {
            pipeline,
            bind_group_layout: bgl,
            params_buffer: params_buf,
            aabb_buffer: aabb_buf,
            visibility_buffer: vis_buf,
            max_primitives,
            readback: NewestReadback::new(device, "gpu_cull_readback", vis_size),
            visibility: Vec::new(),
        }
    }

    /// Uploads AABBs, dispatches the cull pass and copies into a free readback slot; returns the primitives tested.
    /// Skips only the copy rather than stall if every slot is mapping; call [`Self::end_frame`] after.
    #[allow(clippy::too_many_arguments)]
    pub fn cull(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        depth_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        view_proj: &[[f32; 4]; 4],
        inv_view_proj: &[[f32; 4]; 4],
        aabbs: &[(glam::Vec3, glam::Vec3)],
    ) -> u32 {
        let count = aabbs.len().min(self.max_primitives);
        if count == 0 {
            return 0;
        }

        // Upload AABBs
        let mut gpu_aabbs: Vec<AabbGpu> = Vec::with_capacity(count);
        for (mn, mx) in aabbs.iter().take(count) {
            gpu_aabbs.push(AabbGpu {
                min: [mn.x, mn.y, mn.z, 0.0],
                max: [mx.x, mx.y, mx.z, 0.0],
            });
        }
        gpu.queue
            .write_buffer(&self.aabb_buffer, 0, bytemuck::cast_slice(&gpu_aabbs));

        // Update params
        let params = CullParams {
            view_proj: *view_proj,
            inv_view_proj: *inv_view_proj,
            width: width as f32,
            height: height as f32,
            primitive_count: count as u32,
            _pad: [0; 1],
        };
        gpu.queue
            .write_buffer(&self.params_buffer, 0, bytemuck::bytes_of(&params));

        // Ad-hoc bind group: the depth view changes per frame.
        let bg = self.bind_group(&gpu.device, depth_view);

        // Dispatch
        {
            let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("gpu_cull"),
                timestamp_writes: None,
            });
            cpass.set_pipeline(&self.pipeline);
            cpass.set_bind_group(0, &bg, &[]);
            let wg_count = (count as u32).div_ceil(CULL_WORKGROUP);
            cpass.dispatch_workgroups(wg_count, 1, 1);
        }

        self.readback
            .record(encoder, &self.visibility_buffer, count as u64 * 4, ());
        count as u32
    }

    /// The cull pass's bindings: `depth_view`, the params, the boxes and the visibility output.
    fn bind_group(&self, device: &wgpu::Device, depth_view: &wgpu::TextureView) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("gpu_cull_bg"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(depth_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.params_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.aabb_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.visibility_buffer.as_entire_binding(),
                },
            ],
        })
    }

    /// One u32 per tested primitive, non-zero where its box passed the depth test.
    pub fn visibility_buffer(&self) -> &wgpu::Buffer {
        &self.visibility_buffer
    }

    /// Starts this frame's readback and drains completed slots without blocking; call after submit.
    pub fn end_frame(&mut self, device: &wgpu::Device) {
        self.readback.end_frame(device, |(), bytes| {
            let words = bytemuck::cast_slice::<u8, u32>(bytes);
            self.visibility = words.iter().map(|&word| word != 0).collect();
        });
    }

    /// Latest completed readback, as [`crate::render::occlusion::OcclusionQueries::visibility`].
    pub fn visibility(&self) -> &[bool] {
        &self.visibility
    }

    /// Forgets all readback state; call when the scene changes.
    /// Visibility is per index of the old primitive list; in-flight readbacks are discarded too.
    pub fn reset(&mut self) {
        self.readback.forget();
        self.visibility.clear();
    }
}

#[cfg(test)]
mod wgsl_layout {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn cull_params_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(CullParams {
                view_proj,
                inv_view_proj,
                width,
                height,
                primitive_count,
                _pad
            }),
            &wgsl("gpu_cull.wgsl"),
            "CullParams_std140_0",
        );
    }

    #[test]
    fn aabb_gpu_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(AabbGpu { min, max }),
            &wgsl("gpu_cull.wgsl"),
            "Aabb_std430_0",
        );
    }
}
