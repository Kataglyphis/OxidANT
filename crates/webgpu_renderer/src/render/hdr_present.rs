//! The frame's last pass on an HDR surface: the scene, tonemapped into sixteen bits, and the editor, drawn alone, meet
//! here and leave as the surface takes them. An SDR surface has none of it.

use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::pipeline_desc::{self, FullscreenPipeline};
use crate::render::texture::create_2d_view;
use crate::render::tonemap::TonemapPass;

/// The one format every HDR surface here has, and the picture before it.
pub const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The scene and the editor, sized to the surface.
struct Pictures {
    size: [u32; 2],
    scene: wgpu::TextureView,
    editor: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
}

pub struct HdrPresent {
    /// Draws the scene into [`Self::scene`]'s view.
    pub tonemap: TonemapPass,
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    uniform_buffer: wgpu::Buffer,
    /// What the overlay paints through, which holds sRGB codes.
    editor_format: wgpu::TextureFormat,
    pictures: Pictures,
}

impl HdrPresent {
    /// For a surface of `size`; `editor_format` is the overlay's.
    pub fn new(gpu: &GpuContext, editor_format: wgpu::TextureFormat, size: [u32; 2]) -> Self {
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("hdr_present_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/hdr_present.wgsl").into()),
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("hdr_present_bind_group_layout"),
            entries: &[
                bind_layout::texture_2d(0, wgpu::ShaderStages::FRAGMENT, false),
                bind_layout::texture_2d(1, wgpu::ShaderStages::FRAGMENT, false),
                bind_layout::uniform(2, wgpu::ShaderStages::FRAGMENT),
            ],
        });
        let layout =
            pipeline_desc::single_layout(device, "hdr_present_pipeline_layout", &bind_group_layout);
        let pipeline = pipeline_desc::create_fullscreen_pipeline(
            device,
            FullscreenPipeline {
                label: "hdr_present_pipeline",
                layout: &layout,
                module: &shader,
                vs_entry: "vs_main",
                fs_entry: "fs_main",
                format: HDR_FORMAT,
                blend: None,
            },
        );
        let uniform_buffer = buffer_desc::uniform(device, "hdr_present_uniforms", 16);
        let pictures = pictures(
            device,
            &bind_group_layout,
            &uniform_buffer,
            editor_format,
            size,
        );
        Self {
            tonemap: TonemapPass::new(gpu, HDR_FORMAT),
            pipeline,
            bind_group_layout,
            uniform_buffer,
            editor_format,
            pictures,
        }
    }

    /// Follows the surface's size.
    pub fn resize(&mut self, gpu: &GpuContext, size: [u32; 2]) {
        if self.pictures.size != size {
            self.pictures = pictures(
                &gpu.device,
                &self.bind_group_layout,
                &self.uniform_buffer,
                self.editor_format,
                size,
            );
        }
    }

    /// Where the scene's tonemap draws.
    pub fn scene(&self) -> wgpu::TextureView {
        self.pictures.scene.clone()
    }

    /// Where the editor paints, once [`Self::clear_editor`] emptied it.
    pub fn editor(&self) -> &wgpu::TextureView {
        &self.pictures.editor
    }

    /// The overlay loads what is there, so its picture starts each frame empty.
    pub fn clear_editor(&self, encoder: &mut wgpu::CommandEncoder) {
        drop(begin_pass(
            encoder,
            "hdr_editor_clear",
            &self.pictures.editor,
            wgpu::Color::TRANSPARENT,
        ));
    }

    /// Both pictures into `surface`, whose paper white is `white`: `hdr_surface`'s.
    pub fn encode(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        surface: &wgpu::TextureView,
        white: f32,
    ) {
        let params = [white, 0.0, 0.0, 0.0];
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&params));
        let mut pass = begin_pass(encoder, "hdr_present_pass", surface, wgpu::Color::BLACK);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.pictures.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn begin_pass<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    label: &str,
    view: &wgpu::TextureView,
    clear: wgpu::Color,
) -> wgpu::RenderPass<'a> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(clear),
                store: wgpu::StoreOp::Store,
            },
            depth_slice: None,
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

fn pictures(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniforms: &wgpu::Buffer,
    editor_format: wgpu::TextureFormat,
    size: [u32; 2],
) -> Pictures {
    let picture = |label, format| {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        create_2d_view(device, Some(label), size[0], size[1], format, usage, 1, 1)
    };
    let scene = picture("hdr_scene", HDR_FORMAT);
    let editor = picture("hdr_editor", editor_format);
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("hdr_present_bind_group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&scene),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&editor),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: uniforms.as_entire_binding(),
            },
        ],
    });
    Pictures {
        size,
        scene,
        editor,
        bind_group,
    }
}
