//! The line round the part an editor picked, over the finished picture and before the editor's own.

use glam::{Mat4, Vec3};
use kataglyphis_render_core::lod::LodView;

use super::shadow::{ShadowViewRaw, PUNCTUAL_FACE_VIEW};
use super::{ForwardRenderer, MSAA_SAMPLE_COUNT};
use crate::context::GpuContext;
use crate::render::pipeline_desc::{self, FullscreenPipeline};
use crate::render::texture::create_2d_texture;
use crate::render::{bind_layout, buffer_desc};
use crate::scene::camera::OrbitCamera;
use crate::scene::{BaseVertex, InstanceRaw, VertexLayout as _};

/// How much of each pixel the picked part covers.
const SILHOUETTE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
/// The widest line, in pixels: the shader looks this far round every pixel.
const MAX_WIDTH: f32 = 8.0;

/// A part to draw a line round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutlinedPart {
    pub part: usize,
    /// Which of its instances, as [`ForwardRenderer::pick_pose`] counts them.
    pub instance: usize,
    /// In pixels of the picture.
    pub width: f32,
    /// As the picture stores it: linear for an sRGB view, sRGB codes for any other.
    pub color: [f32; 4],
}

/// `outline.slang`'s uniforms.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct OutlineUniforms {
    color: [f32; 4],
    /// x: the line's width in pixels.
    params: [f32; 4],
}

pub(super) struct OutlinePipelines {
    /// The part whole, and one that is cut out by its texture's alpha.
    whole: wgpu::RenderPipeline,
    cut_out: wgpu::RenderPipeline,
    shader: wgpu::ShaderModule,
    layout: wgpu::BindGroupLayout,
    /// The line, for the format it was last drawn into.
    line: (wgpu::TextureFormat, wgpu::RenderPipeline),
}

/// The silhouette at the picture's size, and what the line reads it through.
struct Silhouette {
    size: (u32, u32),
    samples: wgpu::TextureView,
    resolved: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
}

/// The view matrix the silhouette is drawn with and the line's uniforms.
struct OutlineBuffers {
    view: wgpu::Buffer,
    view_group: wgpu::BindGroup,
    line: wgpu::Buffer,
}

/// What the outline adds, all of it made by the first frame that draws one.
#[derive(Default)]
pub(super) struct Outline {
    pipelines: Option<OutlinePipelines>,
    buffers: Option<OutlineBuffers>,
    /// Gone while nothing is picked.
    silhouette: Option<Silhouette>,
}

impl Outline {
    /// A shader reload's pipelines.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn replace_pipelines(&mut self, pipelines: OutlinePipelines) {
        self.pipelines = Some(pipelines);
        // Its bind group is of the old layout.
        self.silhouette = None;
    }
}

impl OutlinePipelines {
    /// From the forward module's silhouette entries and `outline.wgsl`; a shader reload builds them inside its error scope.
    pub(super) fn new(
        device: &wgpu::Device,
        forward: &wgpu::ShaderModule,
        [whole, cut_out]: [&wgpu::PipelineLayout; 2],
        source: &str,
        format: wgpu::TextureFormat,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("outline_shader"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("outline_bind_group_layout"),
            entries: &[
                bind_layout::uniform(0, wgpu::ShaderStages::FRAGMENT),
                bind_layout::texture_2d(1, wgpu::ShaderStages::FRAGMENT, false),
            ],
        });
        let line = (format, line_pipeline(device, &shader, &layout, format));
        Self {
            whole: silhouette_pipeline(device, forward, whole, ["vs_shadow", "fs_silhouette"]),
            cut_out: silhouette_pipeline(
                device,
                forward,
                cut_out,
                ["vs_shadow_masked", "fs_silhouette_masked"],
            ),
            shader,
            layout,
            line,
        }
    }

    /// The line's pipeline for a picture of `format`, which an HDR surface and an SDR one have apart.
    fn follow_format(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat) {
        if self.line.0 != format {
            let pipeline = line_pipeline(device, &self.shader, &self.layout, format);
            self.line = (format, pipeline);
        }
    }
}

fn line_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    bind_group_layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let layout = pipeline_desc::single_layout(device, "outline_pipeline_layout", bind_group_layout);
    let line = FullscreenPipeline {
        label: "outline_pipeline",
        layout: &layout,
        module: shader,
        vs_entry: "vs_main",
        fs_entry: "fs_main",
        format,
        // As egui blends: an HDR surface's editor picture starts empty and keeps the coverage.
        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
    };
    pipeline_desc::create_fullscreen_pipeline(device, line)
}

/// Both sides of the part and no depth: what stands before it hides none of it.
fn silhouette_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    [vertex, fragment]: [&str; 2],
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("silhouette_pipeline"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some(vertex),
            buffers: &[Some(BaseVertex::LAYOUT), Some(InstanceRaw::LAYOUT)],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment),
            targets: &[Some(SILHOUETTE_FORMAT.into())],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: MSAA_SAMPLE_COUNT,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    })
}

impl OutlineBuffers {
    fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout) -> Self {
        let size = std::mem::size_of::<ShadowViewRaw>() as wgpu::BufferAddress;
        let view = buffer_desc::uniform(device, "silhouette_view", size);
        let view_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("silhouette_view_bind_group"),
            layout: view_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: view.as_entire_binding(),
            }],
        });
        let size = std::mem::size_of::<OutlineUniforms>() as wgpu::BufferAddress;
        Self {
            view,
            view_group,
            line: buffer_desc::uniform(device, "outline_uniforms", size),
        }
    }
}

impl Silhouette {
    fn new(
        device: &wgpu::Device,
        size: (u32, u32),
        layout: &wgpu::BindGroupLayout,
        uniforms: &wgpu::Buffer,
    ) -> Self {
        let drawn = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let (width, height) = size;
        let picture = |label, samples, usage| {
            let format = SILHOUETTE_FORMAT;
            let label = Some(label);
            create_2d_texture(device, label, width, height, format, usage, 1, samples)
                .create_view(&wgpu::TextureViewDescriptor::default())
        };
        let samples = picture("silhouette_samples", MSAA_SAMPLE_COUNT, drawn);
        let read = drawn | wgpu::TextureUsages::TEXTURE_BINDING;
        let resolved = picture("silhouette", 1, read);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("outline_bind_group"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&resolved),
                },
            ],
        });
        Self {
            size,
            samples,
            resolved,
            bind_group,
        }
    }
}

/// The pixels a line of `width` round the box may touch as x, y, width and height; `None` for a box out of sight.
fn pixels_of(
    (low, high): (Vec3, Vec3),
    view_proj: &Mat4,
    size: (u32, u32),
    width: f32,
) -> Option<[u32; 4]> {
    let whole = Some([0, 0, size.0, size.1]);
    if !low.cmple(high).all() {
        return whole;
    }
    let (mut least, mut most) = (glam::Vec2::INFINITY, glam::Vec2::NEG_INFINITY);
    for corner in 0..8 {
        let side = |bit: usize| (corner >> bit & 1) as f32;
        let at = low + (high - low) * Vec3::new(side(0), side(1), side(2));
        let clip = *view_proj * at.extend(1.0);
        // A box that reaches past the eye has no such rectangle.
        if clip.w <= 1e-6 {
            return whole;
        }
        let shown = glam::Vec2::new(clip.x, -clip.y) / clip.w * 0.5 + 0.5;
        (least, most) = (least.min(shown), most.max(shown));
    }
    let full = glam::Vec2::new(size.0 as f32, size.1 as f32);
    let from = (least * full - width - 1.0).clamp(glam::Vec2::ZERO, full);
    let to = (most * full + width + 1.0).clamp(glam::Vec2::ZERO, full);
    let (from, to) = (from.floor().as_uvec2(), to.ceil().as_uvec2());
    (to.x > from.x && to.y > from.y).then(|| [from.x, from.y, to.x - from.x, to.y - from.y])
}

impl ForwardRenderer {
    /// The line round `outlined`, or none, into `target` as the last frame posed the part; `target` is a picture of
    /// `format` and `size` that shows that frame.
    pub fn encode_outline(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        (target, format, size): (&wgpu::TextureView, wgpu::TextureFormat, (u32, u32)),
        camera: &OrbitCamera,
        outlined: Option<&OutlinedPart>,
    ) {
        let found = outlined.and_then(|part| {
            let slot = self.primitives.get(part.part)?.instance_slot(part.instance);
            Some((part, slot?))
        });
        let Some((outlined, slot)) = found else {
            self.aids.outline.silhouette = None;
            return;
        };
        let width = outlined.width.clamp(1.0, MAX_WIDTH);
        // The scene's own shape, which a render scale rounds, and never a jittered lens.
        let (scene_width, scene_height) = self.targets.size;
        let lens = camera.projection(scene_width as f32 / scene_height.max(1) as f32);
        let view_proj = lens * camera.view();
        let prim = &self.primitives[outlined.part];
        let bounds = (prim.aabb_min, prim.aabb_max);
        let Some(pixels) = pixels_of(bounds, &view_proj, size, width) else {
            return;
        };
        self.prepare_outline(gpu, format, size);
        let uniforms = OutlineUniforms {
            color: outlined.color,
            params: [width, 0.0, 0.0, 0.0],
        };
        let outline = &self.aids.outline;
        let (Some(pipelines), Some(buffers), Some(silhouette)) =
            (&outline.pipelines, &outline.buffers, &outline.silhouette)
        else {
            return;
        };
        let view = ShadowViewRaw {
            index: [PUNCTUAL_FACE_VIEW, 0, 0, 0],
            face: view_proj.to_cols_array_2d(),
        };
        gpu.queue
            .write_buffer(&buffers.view, 0, bytemuck::bytes_of(&view));
        gpu.queue
            .write_buffer(&buffers.line, 0, bytemuck::bytes_of(&uniforms));
        // The tracer holds no simplified level.
        let lod = (self.lod_enabled && !self.drawn_mode().is_traced())
            .then(|| LodView::new(camera.eye(), lens.y_axis.y, scene_height));
        self.draw_silhouette(encoder, (outlined.part, slot), lod.as_ref(), pixels);
        let mut pass = begin(encoder, "outline_pass", (target, None), wgpu::LoadOp::Load);
        let [x, y, w, h] = pixels;
        pass.set_scissor_rect(x, y, w, h);
        pass.set_pipeline(&pipelines.line.1);
        pass.set_bind_group(0, &silhouette.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    /// The pipelines, the buffers and a silhouette of the picture's size.
    fn prepare_outline(&mut self, gpu: &GpuContext, format: wgpu::TextureFormat, size: (u32, u32)) {
        let device = &gpu.device;
        let outline = &mut self.aids.outline;
        let pipelines = outline.pipelines.get_or_insert_with(|| {
            OutlinePipelines::new(
                device,
                &self.main.shader,
                self.shadow.caster_layouts(),
                include_str!("../../shaders/outline.wgsl"),
                format,
            )
        });
        pipelines.follow_format(device, format);
        let buffers = outline
            .buffers
            .get_or_insert_with(|| OutlineBuffers::new(device, &self.shadow.view_layout));
        let kept = outline.silhouette.take().filter(|kept| kept.size == size);
        outline.silhouette =
            Some(kept.unwrap_or_else(|| {
                Silhouette::new(device, size, &pipelines.layout, &buffers.line)
            }));
    }

    /// One instance of a part, white where it is, in the mesh the last frame drew.
    fn draw_silhouette(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        (part, slot): (usize, u32),
        lod: Option<&LodView>,
        [x, y, w, h]: [u32; 4],
    ) {
        let outline = &self.aids.outline;
        let (Some(pipelines), Some(buffers), Some(silhouette)) =
            (&outline.pipelines, &outline.buffers, &outline.silhouette)
        else {
            return;
        };
        let prim = &self.primitives[part];
        let (indices, count) = prim.indices_for(lod);
        let views = (&silhouette.samples, Some(&silhouette.resolved));
        let clear = wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT);
        let mut pass = begin(encoder, "silhouette_pass", views, clear);
        pass.set_scissor_rect(x, y, w, h);
        let cut_out = prim.cut_out_group();
        pass.set_pipeline(match cut_out {
            Some(_) => &pipelines.cut_out,
            None => &pipelines.whole,
        });
        pass.set_bind_group(0, cut_out.unwrap_or(&prim.shadow_bind_group), &[]);
        pass.set_bind_group(1, &buffers.view_group, &[]);
        pass.set_bind_group(2, &self.frame.bind_group, &[]);
        let stride = std::mem::size_of::<InstanceRaw>() as wgpu::BufferAddress;
        // The casters' positions end with the full mesh; a simplified level lies in the base stream alone.
        pass.set_vertex_buffer(0, prim.streams.base.slice(..));
        pass.set_vertex_buffer(1, prim.instance_buffer.slice(u64::from(slot) * stride..));
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..count, 0, 0..1);
    }
}

/// A pass over one colour target and what it resolves into.
fn begin<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    label: &str,
    (view, resolve_target): (&wgpu::TextureView, Option<&wgpu::TextureView>),
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'a> {
    let store = if resolve_target.is_some() {
        wgpu::StoreOp::Discard
    } else {
        wgpu::StoreOp::Store
    };
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target,
            ops: wgpu::Operations { load, store },
            depth_slice: None,
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

#[cfg(test)]
mod tests;
