//! Occlusion detection: each primitive's AABB drawn in a hardware occlusion query over forward depth.
//! Queries, not Hi-Z, because WebGPU core has them; the next frame's draw cull reads the resolved counts,
//! and a non-blocking ring reads them back for stats and tests.

use glam::{Mat4, Vec3};

use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::forward::{DEPTH_FORMAT, NEARER_OR_LEVEL};
use crate::render::pipeline_desc;
use crate::render::readback_ring::NewestReadback;

/// Bytes per occlusion query result (a `u64` sample count).
const QUERY_BYTES: u64 = 8;

/// Relative half-extent margin, matching `occlusion_bbox.wgsl`'s `0.5 * 0.02` term.
pub(crate) const CONTAINMENT_MARGIN: f32 = 0.02;

/// `p` inside `[min, max]` grown by `margin` plus 1 cm, the same box `occlusion_bbox.wgsl` rasterises.
pub(crate) fn aabb_contains(min: Vec3, max: Vec3, p: Vec3, margin: f32) -> bool {
    let expand = (max - min) * 0.5 * margin + Vec3::splat(0.01);
    p.cmpge(min - expand).all() && p.cmple(max + expand).all()
}

/// One primitive's world AABB, an instance-step vertex; primitive `i` draws instances `i..i+1`.
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct BboxInstance {
    aabb_min: [f32; 3],
    aabb_max: [f32; 3],
}

impl BboxInstance {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<BboxInstance>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
    };
}

/// Per-primitive occlusion detection over the forward depth buffer.
pub struct OcclusionQueries {
    pipeline: wgpu::RenderPipeline,
    view_proj_buffer: wgpu::Buffer,
    view_proj_bind_group: wgpu::BindGroup,
    /// One AABB per primitive, grown with the scene. Rewritten every frame.
    instance_buffer: wgpu::Buffer,
    query_set: wgpu::QuerySet,
    /// The newest frame's resolved sample counts, which the draw cull reads.
    resolved: wgpu::Buffer,
    /// Query-set count and the element capacity of every buffer above.
    capacity: u32,
    /// Each frame's counts with its own "eye inside this AABB" flags, since they land when the eye has moved on.
    readback: NewestReadback<Vec<bool>>,
    /// Latest sample count per primitive, index-aligned to `ForwardRenderer::primitives`.
    samples: Vec<u64>,
    /// `samples[i] > 0`, cached so callers get a `&[bool]` without recomputing.
    visibility: Vec<bool>,
}

impl OcclusionQueries {
    /// Initial per-buffer capacity; grown on the first frame that needs more.
    const INITIAL_CAPACITY: u32 = 32;

    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("occlusion_bbox_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/occlusion_bbox.wgsl").into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("occlusion_bind_group_layout"),
            entries: &[bind_layout::uniform(0, wgpu::ShaderStages::VERTEX)],
        });

        let pipeline_layout =
            pipeline_desc::single_layout(device, "occlusion_pipeline_layout", &bind_group_layout);

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("occlusion_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(BboxInstance::LAYOUT)],
                compilation_options: Default::default(),
            },
            // No color targets, but WebGPU still wants a fragment stage for the pipeline.
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[],
                compilation_options: Default::default(),
            }),
            // Cull nothing: box winding is arbitrary and the camera may sit inside a box.
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            // Test the forward depth but never write it: SSAO reads it next.
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(NEARER_OR_LEVEL),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let view_proj_buffer = buffer_desc::uniform(
            device,
            "occlusion_view_proj",
            std::mem::size_of::<[[f32; 4]; 4]>() as wgpu::BufferAddress,
        );
        let view_proj_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("occlusion_bind_group"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: view_proj_buffer.as_entire_binding(),
            }],
        });
        let capacity = Self::INITIAL_CAPACITY;
        Self {
            pipeline,
            view_proj_buffer,
            view_proj_bind_group,
            instance_buffer: create_instance_buffer(device, capacity),
            query_set: create_query_set(device, capacity),
            resolved: create_resolved(device, capacity),
            capacity,
            readback: create_readback(device, capacity),
            samples: Vec::new(),
            visibility: Vec::new(),
        }
    }

    /// Records and resolves the pass in the forward encoder and returns the boxes queried; call [`Self::end_frame`] after submit.
    /// A box containing `eye` reads 0 samples, so it is forced visible, with the mask kept per frame.
    /// Only the first `QUERY_SET_MAX_QUERIES` boxes are queried; the rest stay visible.
    // Eight distinct inputs; a wrapper struct would be artificial.
    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        depth_view: &wgpu::TextureView,
        view_proj: Mat4,
        aabbs: &[(Vec3, Vec3)],
        eye: Vec3,
        timing: crate::render::gpu_timing::PassScope<'_>,
    ) -> u32 {
        // One query set holds at most QUERY_SET_MAX_QUERIES; a larger one is a validation error.
        let aabbs = &aabbs[..aabbs.len().min(wgpu::QUERY_SET_MAX_QUERIES as usize)];
        let count = aabbs.len() as u32;
        if count == 0 {
            return 0;
        }
        self.ensure_capacity(device, count);

        let forced_visible: Vec<bool> = aabbs
            .iter()
            .map(|(min, max)| aabb_contains(*min, *max, eye, CONTAINMENT_MARGIN))
            .collect();

        queue.write_buffer(
            &self.view_proj_buffer,
            0,
            bytemuck::bytes_of(&view_proj.to_cols_array_2d()),
        );
        let instances: Vec<BboxInstance> = aabbs
            .iter()
            .map(|(min, max)| BboxInstance {
                aabb_min: min.to_array(),
                aabb_max: max.to_array(),
            })
            .collect();
        queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(&instances));
        self.encode_queries(encoder, depth_view, count, timing);
        encoder.resolve_query_set(&self.query_set, 0..count, &self.resolved, 0);
        let bytes = u64::from(count) * QUERY_BYTES;
        self.readback
            .record(encoder, &self.resolved, bytes, forced_visible);
        count
    }

    /// The newest frame's sample counts, one u64 per queried box.
    pub fn samples_buffer(&self) -> &wgpu::Buffer {
        &self.resolved
    }

    /// One box draw per query, indices dense in `0..count`, all in one pass over `depth_view`.
    fn encode_queries(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        depth_view: &wgpu::TextureView,
        count: u32,
        timing: crate::render::gpu_timing::PassScope<'_>,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("occlusion_pass"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth_view,
                // Store only preserves the untouched forward depth for SSAO.
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: timing.render_writes(0, 1),
            occlusion_query_set: Some(&self.query_set),
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.view_proj_bind_group, &[]);
        pass.set_vertex_buffer(0, self.instance_buffer.slice(..));
        for i in 0..count {
            pass.begin_occlusion_query(i);
            pass.draw(0..36, i..i + 1);
            pass.end_occlusion_query();
        }
    }

    /// Starts this frame's readback and consumes completed slots; never blocks, call after submit.
    pub fn end_frame(&mut self, device: &wgpu::Device) {
        self.readback.end_frame(device, |forced_visible, bytes| {
            self.samples = bytemuck::pod_collect_to_vec(bytes);
            let counted = self.samples.iter().zip(forced_visible);
            self.visibility = counted.map(|(&s, forced)| s > 0 || forced).collect();
        });
    }

    /// Latest per-primitive visibility (samples > 0 or eye inside); empty until a readback lands.
    pub fn visibility(&self) -> &[bool] {
        &self.visibility
    }

    /// Raw sample counts behind [`Self::visibility`], for tests and diagnostics.
    pub fn samples(&self) -> &[u64] {
        &self.samples
    }

    /// Forgets all readback state on a scene change, since visibility is per index of the old list.
    pub fn reset(&mut self) {
        self.readback.forget();
        self.visibility.clear();
        self.samples.clear();
    }

    /// Recreates the query set and buffers for `count` queries, dropping in-flight readbacks.
    fn ensure_capacity(&mut self, device: &wgpu::Device, count: u32) {
        if count <= self.capacity {
            return;
        }
        let capacity = next_capacity(self.capacity, count);
        self.instance_buffer = create_instance_buffer(device, capacity);
        self.query_set = create_query_set(device, capacity);
        self.resolved = create_resolved(device, capacity);
        self.readback = create_readback(device, capacity);
        self.capacity = capacity;
    }
}

/// Doubled so a slowly growing scene does not reallocate every frame, but never past the query limit.
fn next_capacity(current: u32, needed: u32) -> u32 {
    needed
        .max(current.saturating_mul(2))
        .min(wgpu::QUERY_SET_MAX_QUERIES)
}

fn create_instance_buffer(device: &wgpu::Device, capacity: u32) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("occlusion_instances"),
        size: u64::from(capacity) * std::mem::size_of::<BboxInstance>() as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn create_query_set(device: &wgpu::Device, capacity: u32) -> wgpu::QuerySet {
    device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("occlusion_queries"),
        ty: wgpu::QueryType::Occlusion,
        count: capacity,
    })
}

fn create_resolved(device: &wgpu::Device, capacity: u32) -> wgpu::Buffer {
    let bytes = u64::from(capacity) * QUERY_BYTES;
    buffer_desc::query_resolve_storage(device, "occlusion_resolved", bytes)
}

fn create_readback(device: &wgpu::Device, capacity: u32) -> NewestReadback<Vec<bool>> {
    let bytes = u64::from(capacity) * QUERY_BYTES;
    NewestReadback::new(device, "occlusion_readback", bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_capacity_never_grows_past_the_query_set_limit() {
        let limit = wgpu::QUERY_SET_MAX_QUERIES;
        for (current, needed) in [(2100, 2200), (3900, 4000), (32, limit), (limit, limit)] {
            let capacity = next_capacity(current, needed);
            assert!(
                capacity >= needed && capacity <= limit,
                "{current} -> {needed} grew to {capacity}, outside [{needed}, {limit}]"
            );
        }
        assert_eq!(
            next_capacity(32, 40),
            64,
            "growth still doubles below the limit"
        );
    }

    #[test]
    fn aabb_contains_point_strictly_inside() {
        assert!(aabb_contains(
            Vec3::splat(-1.0),
            Vec3::splat(1.0),
            Vec3::ZERO,
            CONTAINMENT_MARGIN
        ));
    }

    #[test]
    fn aabb_contains_point_strictly_outside() {
        assert!(!aabb_contains(
            Vec3::splat(-1.0),
            Vec3::splat(1.0),
            Vec3::new(5.0, 0.0, 0.0),
            CONTAINMENT_MARGIN
        ));
    }

    #[test]
    fn aabb_contains_point_exactly_on_a_face() {
        assert!(aabb_contains(
            Vec3::splat(-1.0),
            Vec3::splat(1.0),
            Vec3::new(1.0, 0.0, 0.0),
            CONTAINMENT_MARGIN
        ));
    }

    #[test]
    fn aabb_contains_point_just_outside_but_within_the_margin() {
        // Half-extent 1.0, so margin = 1.0 * 0.02 + 0.01 = 0.03 on every axis.
        let (min, max) = (Vec3::splat(-1.0), Vec3::splat(1.0));
        assert!(
            aabb_contains(min, max, Vec3::new(1.02, 0.0, 0.0), CONTAINMENT_MARGIN),
            "0.02 past the face is still inside the 0.03 margin"
        );
        assert!(
            !aabb_contains(min, max, Vec3::new(1.04, 0.0, 0.0), CONTAINMENT_MARGIN),
            "0.04 past the face is outside the 0.03 margin"
        );
    }

    #[test]
    fn aabb_contains_point_degenerate_zero_extent_box() {
        // A relative-only margin vanishes here; the fixed 1 cm floor keeps the point inside.
        let p = Vec3::new(3.0, -2.0, 0.5);
        assert!(
            aabb_contains(p, p, p, CONTAINMENT_MARGIN),
            "the box's own point must be inside itself"
        );
        assert!(
            aabb_contains(p, p, p + Vec3::new(0.005, 0.0, 0.0), CONTAINMENT_MARGIN),
            "within the fixed 1cm floor"
        );
        assert!(
            !aabb_contains(p, p, p + Vec3::new(0.02, 0.0, 0.0), CONTAINMENT_MARGIN),
            "outside the fixed 1cm floor"
        );
    }
}
