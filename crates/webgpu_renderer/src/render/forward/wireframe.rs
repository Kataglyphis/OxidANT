//! The wireframe view: the drawn triangles' edges over their faces, from line lists made the first time it is chosen.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use kataglyphis_assets::wireframe::edge_indices;
use kataglyphis_render_core::debug_view::DebugView;

use super::deferred::{create_deferred_pipeline_set, RasterPath};
use super::frame::FrameView;
use super::main_pass::{
    create_forward_pipeline_set, hdr_target, ForwardPipelineSet, PipelineSource, WindingSets,
};
use super::primitive::GpuPrimitive;
use super::upload::init_buffer;
use super::{ForwardRenderer, DEPTH_FORMAT, MSAA_SAMPLE_COUNT, NEARER_OR_LEVEL};
use crate::context::GpuContext;
use crate::render::buffer_desc;
use crate::scene::{InstanceRaw, Vertex, VertexLayout as _};

/// One mesh's edges as a line list over its own vertex buffer.
struct EdgeList {
    buffer: wgpu::Buffer,
    index_count: u32,
}

/// One entry a primitive: its full mesh's, then each simplified level's; `None` for a mesh without a triangle.
type PerLevel<T> = Vec<Vec<Option<T>>>;

/// The scene's index buffers on their way back from the GPU, the one place that holds them.
struct IndexCopies {
    readbacks: PerLevel<wgpu::Buffer>,
    expected: usize,
    landed: Arc<AtomicUsize>,
}

impl IndexCopies {
    /// Copies every index buffer out and starts to map the copies.
    fn start(gpu: &GpuContext, primitives: &[GpuPrimitive]) -> Self {
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("wire_index_encoder"),
            });
        let mut copy = |(indices, count): (&wgpu::Buffer, u32)| {
            let bytes = u64::from(count) * std::mem::size_of::<u32>() as u64;
            (count >= 3).then(|| {
                let readback = buffer_desc::readback(&gpu.device, "wire_index_readback", bytes);
                encoder.copy_buffer_to_buffer(indices, 0, &readback, 0, bytes);
                readback
            })
        };
        let readbacks: PerLevel<wgpu::Buffer> = primitives
            .iter()
            .map(|prim| {
                let levels = prim.lod_levels.iter();
                let levels = levels.map(|level| (&level.index_buffer, level.index_count));
                std::iter::once((&prim.index_buffer, prim.index_count))
                    .chain(levels)
                    .map(&mut copy)
                    .collect()
            })
            .collect();
        gpu.queue.submit(Some(encoder.finish()));
        let landed = Arc::new(AtomicUsize::new(0));
        let mut expected = 0;
        for readback in readbacks.iter().flatten().flatten() {
            expected += 1;
            let landed = Arc::clone(&landed);
            // A failed one counts too: `edges` then finds nothing mapped and says so.
            readback.slice(..).map_async(wgpu::MapMode::Read, move |_| {
                landed.fetch_add(1, Ordering::Release);
            });
        }
        Self {
            readbacks,
            expected,
            landed,
        }
    }

    fn have_landed(&self) -> bool {
        self.landed.load(Ordering::Acquire) == self.expected
    }

    /// The line lists of every copy that landed.
    fn edges(&self, device: &wgpu::Device) -> PerLevel<EdgeList> {
        let list = |readback: &Option<wgpu::Buffer>| {
            let readback = readback.as_ref()?;
            let Ok(mapped) = readback.slice(..).get_mapped_range() else {
                log::warn!(
                    "wireframe: a mesh's indices could not be read back; its edges are missing"
                );
                return None;
            };
            let edges = edge_indices(&bytemuck::pod_collect_to_vec::<u8, u32>(&mapped));
            drop(mapped);
            readback.unmap();
            (!edges.is_empty()).then(|| EdgeList {
                buffer: init_buffer(
                    device,
                    "wire_edges",
                    bytemuck::cast_slice(&edges),
                    wgpu::BufferUsages::INDEX,
                ),
                index_count: edges.len() as u32,
            })
        };
        self.readbacks
            .iter()
            .map(|levels| levels.iter().map(list).collect())
            .collect()
    }
}

/// How far the uploaded scene's line lists are.
#[derive(Default)]
enum Edges {
    /// Nobody chose the wireframe since the upload.
    #[default]
    Unmade,
    Copying(IndexCopies),
    Made(PerLevel<EdgeList>),
}

/// The edges' pipelines, one for each raster path's sample count.
pub(super) struct WirePipelines {
    forward: wgpu::RenderPipeline,
    deferred: wgpu::RenderPipeline,
}

impl WirePipelines {
    /// `vs_wire` and `fs_wire` of the forward module; a shader reload builds them inside its error scope.
    pub(super) fn new(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
    ) -> Self {
        Self {
            forward: wire_pipeline(device, shader, layout, MSAA_SAMPLE_COUNT),
            deferred: wire_pipeline(device, shader, layout, 1),
        }
    }
}

fn wire_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    samples: u32,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("wire_pipeline"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_wire"),
            buffers: &[Some(Vertex::LAYOUT), Some(InstanceRaw::LAYOUT)],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_wire"),
            targets: &[Some(hdr_target(false))],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::LineList,
            ..Default::default()
        },
        // Unwritten: the deferred lighting pass attaches the depth read-only.
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(NEARER_OR_LEVEL),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: samples,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    })
}

/// Behind their own edges, which lie up to half a pixel beside them: one pixel's depth at any slant a face has, and
/// 16 steps of the format for rounding. Lines take no bias in WebGPU.
const FACES_BACK: wgpu::DepthBiasState = wgpu::DepthBiasState {
    constant: -16,
    slope_scale: -1.0,
    clamp: 0.0,
};

/// One raster path's faces under a wireframe, both windings.
struct FacePipelines {
    path: RasterPath,
    upright: ForwardPipelineSet,
    /// Built the first frame a mirrored primitive is drawn.
    mirrored: Option<ForwardPipelineSet>,
}

/// What the wireframe view adds, all of it made by its first frame.
#[derive(Default)]
pub(super) struct Wireframe {
    pipelines: Option<WirePipelines>,
    /// The raster path's that was drawn last.
    faces: Option<FacePipelines>,
    edges: Edges,
}

impl Wireframe {
    /// The next wireframe of another scene copies that one's indices.
    pub(super) fn forget_scene(&mut self) {
        self.edges = Edges::Unmade;
    }

    /// A shader reload's pipelines; the faces' are the plain sets the reload checked, but for the bias.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn replace_pipelines(&mut self, pipelines: WirePipelines) {
        self.pipelines = Some(pipelines);
        self.faces = None;
    }
}

impl ForwardRenderer {
    /// The pipelines and the line lists of a wireframe's first frame. A browser cannot wait for the indices: there the
    /// faces show alone until they land.
    pub(super) fn prepare_wireframe(&mut self, gpu: &GpuContext) {
        if self.debug_view != DebugView::Wireframe {
            return;
        }
        let device = &gpu.device;
        self.ensure_wire_faces(device);
        let wireframe = &mut self.aids.wireframe;
        if wireframe.pipelines.is_none() {
            let pipelines = WirePipelines::new(device, &self.main.shader, &self.main.layout);
            wireframe.pipelines = Some(pipelines);
        }
        if matches!(wireframe.edges, Edges::Unmade) {
            wireframe.edges = Edges::Copying(IndexCopies::start(gpu, &self.primitives));
            if let Err(error) = device.poll(wgpu::PollType::wait_indefinitely()) {
                log::warn!("wireframe: the wait for the indices failed: {error}");
            }
        }
        let made = match &wireframe.edges {
            Edges::Copying(copies) if copies.have_landed() => copies.edges(device),
            _ => return,
        };
        wireframe.edges = Edges::Made(made);
    }

    /// The faces' pipelines of this frame's raster path.
    fn ensure_wire_faces(&mut self, device: &wgpu::Device) {
        let path = self.raster_path;
        let build = |front_face| match path {
            RasterPath::Forward => create_forward_pipeline_set(
                device,
                &self.main.shader,
                &self.main.layout,
                front_face,
                FACES_BACK,
            ),
            RasterPath::Deferred => {
                let source = PipelineSource {
                    shader: &self.main.shader,
                    layout: &self.main.layout,
                };
                create_deferred_pipeline_set(device, &source, front_face, FACES_BACK)
            }
        };
        let faces = self.aids.wireframe.faces.take();
        let mut faces = faces
            .filter(|faces| faces.path == path)
            .unwrap_or_else(|| FacePipelines {
                path,
                upright: build(wgpu::FrontFace::Ccw),
                mirrored: None,
            });
        if faces.mirrored.is_none() && self.primitives.iter().any(GpuPrimitive::needs_clockwise) {
            faces.mirrored = Some(build(wgpu::FrontFace::Cw));
        }
        self.aids.wireframe.faces = Some(faces);
    }

    /// What the opaque faces draw with: `sets`, and under a wireframe the ones that stand back.
    pub(super) fn wire_faces<'a>(&'a self, sets: WindingSets<'a>) -> WindingSets<'a> {
        match &self.aids.wireframe.faces {
            Some(faces) if self.debug_view == DebugView::Wireframe => WindingSets {
                upright: &faces.upright,
                mirrored: faces.mirrored.as_ref(),
            },
            _ => sets,
        }
    }

    /// Every primitive's edges in front of its faces, last in the scene's pass; nothing in any other view. A blended
    /// surface has edges alone, on purpose: its faces write no depth, so they would cover faces behind them, not edges.
    pub(super) fn draw_wireframe(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: &FrameView,
        samples: u32,
    ) {
        if self.debug_view != DebugView::Wireframe {
            return;
        }
        let (Some(pipelines), Edges::Made(edges)) =
            (&self.aids.wireframe.pipelines, &self.aids.wireframe.edges)
        else {
            return;
        };
        pass.set_pipeline(if samples == 1 {
            &pipelines.deferred
        } else {
            &pipelines.forward
        });
        self.bind_frame_groups(pass);
        for (prim, levels) in self.primitives.iter().zip(edges) {
            let level = prim.level_for(view.eye).map_or(0, |level| level + 1);
            let Some(list) = levels.get(level).and_then(Option::as_ref) else {
                continue;
            };
            if self.frustum_culls(prim, view) {
                continue;
            }
            pass.set_bind_group(0, &prim.bind_group, &[]);
            pass.set_vertex_buffer(0, prim.geometry_for(view.eye).0.slice(..));
            pass.set_vertex_buffer(1, prim.instance_buffer.slice(..));
            pass.set_index_buffer(list.buffer.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..list.index_count, 0, 0..prim.instance_count);
        }
    }

    /// Whether the uploaded scene's line lists exist, for the tests of when they are made.
    #[doc(hidden)]
    pub fn wireframe_is_made(&self) -> bool {
        matches!(self.aids.wireframe.edges, Edges::Made(_))
    }
}
