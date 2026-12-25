//! The motion picture temporal anti-aliasing reads: how far each surface that moved by itself since the last resolved
//! frame moved over the picture. Only those are drawn; everywhere else the picture holds `TEMPORAL_UNMOVED`.

use std::mem::offset_of;

use glam::{Mat4, Vec2};
use kataglyphis_render_core::lens::FAR_DEPTH;

use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::forward::{DEPTH_FORMAT, NEARER_OR_LEVEL};
use crate::render::gpu_timing::PassScope;
use crate::render::pipeline_desc;
use crate::scene::{BaseVertex, Vertex};

/// NDC offsets: a half keeps a thousandth of a pixel for a motion of a pixel.
pub const MOTION_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;
/// `temporal.slang`'s `TEMPORAL_UNMOVED`.
const UNMOVED: f64 = 64.0;
/// WebGPU's greatest offset alignment, so every device takes it.
const DRAW_STRIDE: usize = 256;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct MotionFrame {
    view_proj: [[f32; 4]; 4],
    last_view_proj: [[f32; 4]; 4],
    /// xy: this frame's jitter in NDC.
    jitter: [f32; 4],
}

/// Where one primitive's matrices start in the frame's array of them.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct MotionDraw {
    pose: u32,
    last_pose: u32,
    instances: u32,
    last_instances: u32,
}

/// A buffer rewritten each frame, which grows and never shrinks.
struct Grown {
    label: &'static str,
    usage: wgpu::BufferUsages,
    buffer: Option<wgpu::Buffer>,
}

impl Grown {
    fn new(label: &'static str, usage: wgpu::BufferUsages) -> Self {
        Self {
            label,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            buffer: None,
        }
    }

    fn write(&mut self, gpu: &GpuContext, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let size = bytes.len() as wgpu::BufferAddress;
        let kept = self.buffer.take().filter(|kept| kept.size() >= size);
        let buffer = kept.unwrap_or_else(|| {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(self.label),
                size: size.next_power_of_two(),
                usage: self.usage,
                mapped_at_creation: false,
            })
        });
        gpu.queue.write_buffer(&buffer, 0, bytes);
        self.buffer = Some(buffer);
    }
}

/// How one primitive was drawn in one frame, as far as it can move.
pub struct Placement<'a> {
    pub model: Mat4,
    pub joints: &'a [Mat4],
    /// At least one.
    pub instances: &'a [Mat4],
}

/// One frame's moved primitives, collected before any pass records.
#[derive(Default)]
pub struct Moves {
    matrices: Vec<Mat4>,
    draws: Vec<Move>,
    /// The last frame's vertices of every morphed primitive, end to end.
    vertices: Vec<BaseVertex>,
}

struct Move {
    primitive: usize,
    instances: u32,
    offsets: MotionDraw,
    /// Where its last vertices start in [`Moves::vertices`]; `None` when its vertices held still.
    morphed: Option<usize>,
}

impl Moves {
    pub fn is_empty(&self) -> bool {
        self.draws.is_empty()
    }

    /// Adds `primitive`, drawn `now` where it was `last`; `morphed` are its last vertices where the morph moved them.
    pub fn add(
        &mut self,
        primitive: usize,
        now: &Placement<'_>,
        last: &Placement<'_>,
        morphed: Option<Vec<Vertex>>,
    ) {
        debug_assert_eq!(now.instances.len(), last.instances.len());
        let (pose, instances) = self.place(now);
        let (last_pose, last_instances) = self.place(last);
        self.draws.push(Move {
            primitive,
            instances: now.instances.len() as u32,
            offsets: MotionDraw {
                pose,
                last_pose,
                instances,
                last_instances,
            },
            morphed: morphed.map(|vertices| {
                let start = self.vertices.len();
                self.vertices.extend(vertices.iter().map(BaseVertex::from));
                start
            }),
        });
    }

    /// The placement's matrices behind the others: where its pose and its instances start.
    fn place(&mut self, placement: &Placement<'_>) -> (u32, u32) {
        let pose = self.matrices.len() as u32;
        self.matrices.push(placement.model);
        self.matrices.extend_from_slice(placement.joints);
        let instances = self.matrices.len() as u32;
        self.matrices.extend_from_slice(placement.instances);
        (pose, instances)
    }
}

/// One moved primitive's geometry as the frame draws it.
pub struct Geometry<'a> {
    /// [`BaseVertex`]es.
    pub vertices: &'a wgpu::Buffer,
    pub indices: &'a wgpu::Buffer,
    pub index_count: u32,
    /// [`MotionPass::skin_group`] over its joints.
    pub skin: &'a wgpu::BindGroup,
}

/// Builds the pipeline of `motion.wgsl`; a shader reload builds it inside its error scope.
fn motion_pipeline(
    device: &wgpu::Device,
    [frame, skin]: [&wgpu::BindGroupLayout; 2],
    wgsl: &str,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("motion_shader"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let layout = pipeline_desc::layout_of(device, "motion_pipeline_layout", [frame, skin]);
    let position = |shader_location| {
        [wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x3,
            offset: offset_of!(BaseVertex, position) as wgpu::BufferAddress,
            shader_location,
        }]
    };
    let [now, last] = [0, 1].map(position);
    let buffer = |attributes| {
        Some(wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<BaseVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes,
        })
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("motion_pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[buffer(&now[..]), buffer(&last[..])],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(MOTION_FORMAT.into())],
            compilation_options: Default::default(),
        }),
        // Neither winding is culled: what the frame culled lies at another depth than it drew.
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(NEARER_OR_LEVEL),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

pub struct MotionPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    /// Group 1, a primitive's joints by vertex index.
    skin_layout: wgpu::BindGroupLayout,
    frame: wgpu::Buffer,
    matrices: Grown,
    draws: Grown,
    vertices: Grown,
    moves: Moves,
    /// Over this frame's depth and buffers; `None` while nothing moves.
    bind_group: Option<wgpu::BindGroup>,
}

impl MotionPass {
    pub fn new(gpu: &GpuContext) -> Self {
        let device = &gpu.device;
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("motion_bind_group_layout"),
            entries: &[
                bind_layout::uniform(0, both),
                bind_layout::dynamic_uniform(
                    1,
                    wgpu::ShaderStages::VERTEX,
                    std::mem::size_of::<MotionDraw>() as u64,
                ),
                bind_layout::storage_buffer(2, wgpu::ShaderStages::VERTEX, true),
                bind_layout::texture(
                    3,
                    wgpu::ShaderStages::FRAGMENT,
                    wgpu::TextureSampleType::Depth,
                    wgpu::TextureViewDimension::D2,
                    false,
                ),
            ],
        });
        let skin_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("motion_skin_layout"),
            entries: &[bind_layout::storage_buffer(
                0,
                wgpu::ShaderStages::VERTEX,
                true,
            )],
        });
        let size = std::mem::size_of::<MotionFrame>() as wgpu::BufferAddress;
        let wgsl = include_str!("../shaders/motion.wgsl");
        Self {
            pipeline: motion_pipeline(device, [&layout, &skin_layout], wgsl),
            layout,
            skin_layout,
            frame: buffer_desc::uniform(device, "motion_frame", size),
            matrices: Grown::new("motion_matrices", wgpu::BufferUsages::STORAGE),
            draws: Grown::new("motion_draws", wgpu::BufferUsages::UNIFORM),
            vertices: Grown::new("motion_last_vertices", wgpu::BufferUsages::VERTEX),
            moves: Moves::default(),
            bind_group: None,
        }
    }

    /// Group 1 over a primitive's `SkinVertex`es, bound for each draw.
    pub fn skin_group(&self, device: &wgpu::Device, vertices: &wgpu::Buffer) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("motion_skin_group"),
            layout: &self.skin_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: vertices.as_entire_binding(),
            }],
        })
    }

    /// The pipeline `wgsl` builds against this pass's layouts, for [`Self::replace_pipeline`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn compile(&self, device: &wgpu::Device, wgsl: &str) -> wgpu::RenderPipeline {
        motion_pipeline(device, [&self.layout, &self.skin_layout], wgsl)
    }

    /// Swaps in a reload's pipeline.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn replace_pipeline(&mut self, pipeline: wgpu::RenderPipeline) {
        self.pipeline = pipeline;
    }

    /// Takes over what moves this frame.
    pub fn set_moves(&mut self, moves: Moves) {
        self.moves = moves;
    }

    /// Whether this frame has a motion picture.
    pub fn runs(&self) -> bool {
        !self.moves.is_empty()
    }

    /// Uploads the frame's moves, drawn by `view_proj` with its `jitter` and by `last_view_proj` without one, and binds the
    /// `depth` the frame draws.
    pub fn prepare(
        &mut self,
        gpu: &GpuContext,
        (view_proj, jitter): (Mat4, Vec2),
        last_view_proj: Mat4,
        depth: &wgpu::TextureView,
    ) {
        let frame = MotionFrame {
            view_proj: view_proj.to_cols_array_2d(),
            last_view_proj: last_view_proj.to_cols_array_2d(),
            jitter: [jitter.x, jitter.y, 0.0, 0.0],
        };
        gpu.queue
            .write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));
        let moves = &self.moves;
        let matrices: Vec<[[f32; 4]; 4]> =
            moves.matrices.iter().map(Mat4::to_cols_array_2d).collect();
        self.matrices.write(gpu, bytemuck::cast_slice(&matrices));
        let mut draws = vec![0; moves.draws.len() * DRAW_STRIDE];
        for (slot, moved) in draws
            .as_chunks_mut::<DRAW_STRIDE>()
            .0
            .iter_mut()
            .zip(&moves.draws)
        {
            let offsets = bytemuck::bytes_of(&moved.offsets);
            slot[..offsets.len()].copy_from_slice(offsets);
        }
        self.draws.write(gpu, &draws);
        self.vertices
            .write(gpu, bytemuck::cast_slice(&moves.vertices));
        let buffers = self
            .matrices
            .buffer
            .as_ref()
            .zip(self.draws.buffer.as_ref());
        self.bind_group = buffers.map(|(matrices, draws)| {
            let entries = [
                self.frame.as_entire_binding(),
                wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: draws,
                    offset: 0,
                    size: wgpu::BufferSize::new(std::mem::size_of::<MotionDraw>() as u64),
                }),
                matrices.as_entire_binding(),
                wgpu::BindingResource::TextureView(depth),
            ];
            let entries: Vec<wgpu::BindGroupEntry<'_>> = (0..)
                .zip(entries)
                .map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource })
                .collect();
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("motion_bind_group"),
                layout: &self.layout,
                entries: &entries,
            })
        });
    }

    /// Draws the moves into `motion` with a `depth` buffer of their own, as sub-pass 0 of `subs` in `scope`; `geometry` is a
    /// primitive's, or `None` for one the view does not show.
    pub fn encode<'a>(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        [motion, depth]: [&wgpu::TextureView; 2],
        (scope, subs): (PassScope<'_>, usize),
        geometry: impl Fn(usize) -> Option<Geometry<'a>>,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("motion_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: motion,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: UNMOVED,
                        g: UNMOVED,
                        b: 0.0,
                        a: 0.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(FAR_DEPTH),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: scope.render_writes(0, subs),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let Some(bind_group) = self.bind_group.as_ref() else {
            log::error!("the motion pass ran on a frame it was not prepared for");
            return;
        };
        pass.set_pipeline(&self.pipeline);
        for (index, moved) in self.moves.draws.iter().enumerate() {
            let Some(drawn) = geometry(moved.primitive) else {
                continue;
            };
            pass.set_bind_group(0, bind_group, &[(index * DRAW_STRIDE) as u32]);
            pass.set_bind_group(1, drawn.skin, &[]);
            pass.set_vertex_buffer(0, drawn.vertices.slice(..));
            let last = moved.morphed.zip(self.vertices.buffer.as_ref());
            pass.set_vertex_buffer(
                1,
                last.map_or(drawn.vertices.slice(..), |(start, buffer)| {
                    let start = start * std::mem::size_of::<BaseVertex>();
                    buffer.slice(start as wgpu::BufferAddress..)
                }),
            );
            pass.set_index_buffer(drawn.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..drawn.index_count, 0, 0..moved.instances);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn the_uniforms_match_their_wgsl() {
        let motion = wgsl("motion.wgsl");
        assert_matches_wgsl(
            &pod_layout!(MotionFrame {
                view_proj,
                last_view_proj,
                jitter
            }),
            &motion,
            "MotionFrame_std140_0",
        );
        assert_matches_wgsl(
            &pod_layout!(MotionDraw {
                pose,
                last_pose,
                instances,
                last_instances
            }),
            &motion,
            "MotionDraw_std140_0",
        );
    }

    #[test]
    fn the_cleared_picture_is_the_shaders_unmoved() {
        let slang = include_str!("../../../../shaders/common/temporal.slang");
        let line = format!("static const float TEMPORAL_UNMOVED = {UNMOVED:.1};");
        assert!(slang.contains(&line), "temporal.slang has no {line}");
    }

    /// Every matrix an offset names is the one it was given for, also behind another primitive's.
    #[test]
    fn a_moves_offsets_name_its_matrices() {
        let at = |x: f32| Mat4::from_translation(glam::Vec3::X * x);
        let mut moves = Moves::default();
        for base in [0.0, 100.0] {
            let [joints, last_joints] = [1.0, 11.0].map(|x| [at(base + x), at(base + x + 1.0)]);
            let [instances, last_instances] = [3.0, 13.0].map(|x| [at(base + x)]);
            let now = Placement {
                model: at(base),
                joints: &joints,
                instances: &instances,
            };
            let last = Placement {
                model: at(base + 10.0),
                joints: &last_joints,
                instances: &last_instances,
            };
            moves.add(7, &now, &last, None);
            let offsets = moves.draws.last().expect("just added").offsets;
            let x = |index: u32| moves.matrices[index as usize].w_axis.x - base;
            assert_eq!([x(offsets.pose), x(offsets.pose + 2)], [0.0, 2.0]);
            assert_eq!(
                [x(offsets.last_pose), x(offsets.last_pose + 1)],
                [10.0, 11.0]
            );
            assert_eq!(
                [x(offsets.instances), x(offsets.last_instances)],
                [3.0, 13.0]
            );
        }
    }
}
