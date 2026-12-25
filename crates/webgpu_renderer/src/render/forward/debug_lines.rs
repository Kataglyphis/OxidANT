//! The debug lines over the raster picture: `kataglyphis_render_core::debug_lines` lays them, this draws them.

use glam::{Mat4, Vec3};
use kataglyphis_render_core::debug_lines::{CullingView, LineScene, LineSet, LineVertex};

use super::frame::FrameView;
use super::main_pass::hdr_target;
use super::{ForwardRenderer, DEPTH_FORMAT, MSAA_SAMPLE_COUNT, NEARER_OR_LEVEL};
use crate::context::GpuContext;
use crate::render::buffer_desc;

/// What the lines add, all of it made by the first frame that has one.
#[derive(Default)]
pub(super) struct DebugLines {
    pipelines: Option<LinePipelines>,
    /// Grown to the most ends a frame had.
    vertices: Option<wgpu::Buffer>,
    /// This frame's ends; 0 draws nothing.
    count: u32,
    culling: CullingView,
}

impl DebugLines {
    /// The next scene culls with the camera as it stands then.
    pub(super) fn forget_scene(&mut self) {
        self.culling.let_go();
    }

    /// A shader reload's pipelines.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn replace_pipelines(&mut self, pipelines: LinePipelines) {
        self.pipelines = Some(pipelines);
    }
}

/// Lines in front of the scene and lines behind it, for one sample count.
struct LinePair {
    before: wgpu::RenderPipeline,
    behind: wgpu::RenderPipeline,
}

pub(super) struct LinePipelines {
    forward: LinePair,
    deferred: LinePair,
}

impl LinePipelines {
    /// From `debug_lines.wgsl`, which binds nothing; a shader reload builds them inside its error scope.
    pub(super) fn new(device: &wgpu::Device, source: &str) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("debug_line_shader"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("debug_line_pipeline_layout"),
            bind_group_layouts: &[],
            immediate_size: 0,
        });
        let pair = |samples| LinePair {
            before: line_pipeline(device, (&shader, &layout), samples, false),
            behind: line_pipeline(device, (&shader, &layout), samples, true),
        };
        Self {
            forward: pair(MSAA_SAMPLE_COUNT),
            deferred: pair(1),
        }
    }
}

fn line_pipeline(
    device: &wgpu::Device,
    (shader, layout): (&wgpu::ShaderModule, &wgpu::PipelineLayout),
    samples: u32,
    behind: bool,
) -> wgpu::RenderPipeline {
    // Every sample is before the scene or behind it, never both.
    let (fragment, depth_compare) = if behind {
        ("fs_behind", wgpu::CompareFunction::Less)
    } else {
        ("fs_main", NEARER_OR_LEVEL)
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("debug_line_pipeline"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<LineVertex>() as wgpu::BufferAddress,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4],
            })],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment),
            targets: &[Some(hdr_target(behind))],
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
            depth_compare: Some(depth_compare),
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

impl ForwardRenderer {
    /// The view this frame culls with: `camera`, unless the lines hold an earlier one.
    pub(super) fn culling_view(&mut self, camera: Mat4) -> Mat4 {
        self.aids.lines.culling.of_frame(self.debug_lines, camera)
    }

    /// Lays the lines a raster frame draws; after the cascades are fitted and the lights placed.
    pub(super) fn prepare_debug_lines(&mut self, gpu: &GpuContext, view: &FrameView) {
        self.aids.lines.count = 0;
        if !self.debug_lines.any() || self.drawn_mode().is_traced() {
            return;
        }
        let mesh_boxes: Vec<[Vec3; 2]> = if self.debug_lines.has(LineSet::Boxes) {
            let boxes = self.primitives.iter();
            boxes.map(|prim| [prim.aabb_min, prim.aabb_max]).collect()
        } else {
            Vec::new()
        };
        let lights = 4 * self.lights.punctual_count as usize;
        let cascades = self.shadows.active_cascades();
        let scene = LineScene {
            sets: self.debug_lines,
            scene_box: self.scene_bounds.map(|(min, max)| [min, max]),
            mesh_boxes: &mesh_boxes,
            lights: &self.lights.punctual[..lights],
            cascades: &self.shadow.cascade_matrices[..cascades],
            culling: view.culling,
        };
        let vertices = scene.vertices(&view.view_proj, self.applied_ev());
        if vertices.is_empty() {
            return;
        }
        let bytes: &[u8] = bytemuck::cast_slice(&vertices);
        let size = bytes.len() as u64;
        let lines = &mut self.aids.lines;
        let buffer = lines.vertices.take().filter(|buffer| buffer.size() >= size);
        let buffer =
            buffer.unwrap_or_else(|| buffer_desc::vertex_dst(&gpu.device, "debug_lines", size));
        gpu.queue.write_buffer(&buffer, 0, bytes);
        lines.vertices = Some(buffer);
        lines.count = vertices.len() as u32;
        lines.pipelines.get_or_insert_with(|| {
            LinePipelines::new(&gpu.device, include_str!("../../shaders/debug_lines.wgsl"))
        });
    }

    /// The exposure the picture gets, as far as the CPU knows it; a debug view has none.
    fn applied_ev(&self) -> f32 {
        if self.debug_view.is_on() {
            return 0.0;
        }
        self.adapted_ev().unwrap_or(self.exposure_ev)
    }

    /// The lines the last frame drew, for the tests of when there are none.
    #[doc(hidden)]
    pub fn debug_line_count(&self) -> u32 {
        self.aids.lines.count / 2
    }

    /// This frame's lines, last in the scene's pass: before the scene whole, behind it faint.
    pub(super) fn draw_debug_lines(&self, pass: &mut wgpu::RenderPass<'_>, samples: u32) {
        let lines = &self.aids.lines;
        let (Some(pipelines), Some(vertices)) = (&lines.pipelines, &lines.vertices) else {
            return;
        };
        if lines.count == 0 {
            return;
        }
        let pair = if samples == 1 {
            &pipelines.deferred
        } else {
            &pipelines.forward
        };
        pass.set_vertex_buffer(0, vertices.slice(..));
        for pipeline in [&pair.behind, &pair.before] {
            pass.set_pipeline(pipeline);
            pass.draw(0..lines.count, 0..1);
        }
    }
}
