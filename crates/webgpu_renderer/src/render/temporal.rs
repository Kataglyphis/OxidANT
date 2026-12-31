//! Temporal anti-aliasing: this frame's HDR picture joins the mean of the last ones, which this pass keeps, before the
//! exposure, bloom and the tonemap read it. `kataglyphis_render_core::temporal` says where in its pixels a frame samples.

use kataglyphis_render_core::temporal::Resolve;

use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::forward::HDR_FORMAT;
use crate::render::gpu_timing::PassScope;
use crate::render::pipeline_desc::{self, FullscreenPipeline};
use crate::render::texture::create_2d_texture;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct TemporalUniforms {
    reprojection: [[f32; 4]; 4],
    /// xy: the jitter in NDC; z: the depth of a point infinitely far away.
    view: [f32; 4],
    /// x: the most frames a pixel's mean spans, 0 without a history; y: 1 while the picture stands still; z: 1 with a motion picture.
    mean: [f32; 4],
}

/// The resolve of the scene alone and of the scene under its clouds, from one WGSL module; a shader reload builds them
/// inside its error scope.
pub struct TemporalPipelines {
    pixels: Pair,
    /// They read the MSAA samples of a scene below the output's size one by one.
    samples: Pair,
}

struct Pair {
    scene: wgpu::RenderPipeline,
    clouds: wgpu::RenderPipeline,
}

impl TemporalPipelines {
    fn new(device: &wgpu::Device, layouts: &Layouts, wgsl: &str) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("temporal_shader"),
            source: wgpu::ShaderSource::Wgsl(wgsl.into()),
        });
        let pixels =
            pipeline_desc::single_layout(device, "temporal_pipeline_layout", &layouts.frame);
        let samples = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("temporal_samples_pipeline_layout"),
            bind_group_layouts: &[Some(&layouts.frame), Some(&layouts.samples)],
            immediate_size: 0,
        });
        let make = |layout: &wgpu::PipelineLayout, entry: &str, label: &str| {
            pipeline_desc::create_fullscreen_pipeline(
                device,
                FullscreenPipeline {
                    label,
                    layout,
                    module: &shader,
                    vs_entry: "vs_main",
                    fs_entry: entry,
                    format: HDR_FORMAT,
                    blend: None,
                },
            )
        };
        Self {
            pixels: Pair {
                scene: make(&pixels, "fs_main", "temporal_pipeline"),
                clouds: make(&pixels, "fs_clouds", "temporal_clouds_pipeline"),
            },
            samples: Pair {
                scene: make(&samples, "fs_samples", "temporal_samples_pipeline"),
                clouds: make(
                    &samples,
                    "fs_clouds_samples",
                    "temporal_clouds_samples_pipeline",
                ),
            },
        }
    }
}

/// What the resolve reads and writes this frame.
#[derive(Clone, Copy)]
pub struct TemporalTargets<'a> {
    pub scene: &'a wgpu::TextureView,
    /// The scene's MSAA samples, on a frame whose mean reads them.
    pub samples: Option<&'a wgpu::TextureView>,
    pub depth: &'a wgpu::TextureView,
    /// The clouds over the scene, or any texture on a frame without them.
    pub clouds: &'a wgpu::TextureView,
    /// What moved by itself, or any texture on a frame where nothing did.
    pub motion: &'a wgpu::TextureView,
    pub exposure: &'a wgpu::Buffer,
    /// The resolved picture's texture and its view.
    pub resolved: (&'a wgpu::Texture, &'a wgpu::TextureView),
}

/// The targets and the group that reads them, held while the frame graph backs them.
struct Bound {
    resolved: (wgpu::Texture, wgpu::TextureView),
    bind_group: wgpu::BindGroup,
    samples: Option<wgpu::BindGroup>,
}

/// Group 0: what every resolve reads; group 1: the MSAA samples.
struct Layouts {
    frame: wgpu::BindGroupLayout,
    samples: wgpu::BindGroupLayout,
}

pub struct TemporalPass {
    pipelines: TemporalPipelines,
    layouts: Layouts,
    uniform_buffer: wgpu::Buffer,
    /// The last resolved picture, and in alpha the frames each pixel's mean spans; kept while the size holds.
    history: Option<wgpu::Texture>,
    bound: Option<Bound>,
}

impl TemporalPass {
    pub fn new(gpu: &GpuContext) -> Self {
        let device = &gpu.device;
        let fragment = wgpu::ShaderStages::FRAGMENT;
        let frame = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("temporal_bind_group_layout"),
            entries: &[
                bind_layout::texture_2d(0, fragment, true),
                bind_layout::texture(
                    1,
                    fragment,
                    wgpu::TextureSampleType::Depth,
                    wgpu::TextureViewDimension::D2,
                    false,
                ),
                bind_layout::texture_2d(2, fragment, true),
                bind_layout::uniform(3, fragment),
                bind_layout::storage_buffer(4, fragment, true),
                bind_layout::texture_2d(5, fragment, true),
                bind_layout::texture_2d(6, fragment, true),
            ],
        });
        let samples = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("temporal_samples_bind_group_layout"),
            entries: &[bind_layout::texture(
                0,
                fragment,
                wgpu::TextureSampleType::Float { filterable: false },
                wgpu::TextureViewDimension::D2,
                true,
            )],
        });
        let layouts = Layouts { frame, samples };
        let shipped = include_str!("../shaders/taa.wgsl");
        Self {
            pipelines: TemporalPipelines::new(device, &layouts, shipped),
            uniform_buffer: buffer_desc::uniform(
                device,
                "temporal_uniforms",
                std::mem::size_of::<TemporalUniforms>() as wgpu::BufferAddress,
            ),
            layouts,
            history: None,
            bound: None,
        }
    }

    /// The pipelines `wgsl` builds against this pass's layout, for [`Self::replace_pipelines`].
    pub fn compile(&self, device: &wgpu::Device, wgsl: &str) -> TemporalPipelines {
        TemporalPipelines::new(device, &self.layouts, wgsl)
    }

    /// Swaps in a reload's pipelines; the history and the bind group stay.
    pub fn replace_pipelines(&mut self, pipelines: TemporalPipelines) {
        self.pipelines = pipelines;
    }

    /// Hands out the history, or puts one in place of this pass's; the next [`Self::bind`] reads it if its size fits.
    pub fn exchange_history(&mut self, history: Option<wgpu::Texture>) -> Option<wgpu::Texture> {
        std::mem::replace(&mut self.history, history)
    }

    /// Binds `targets`, the pool's this frame, with a history of their size; `None` lets both go.
    pub fn bind(&mut self, device: &wgpu::Device, targets: Option<TemporalTargets<'_>>) {
        let Some(targets) = targets else {
            self.history = None;
            self.bound = None;
            return;
        };
        let (texture, view) = targets.resolved;
        let kept = self
            .history
            .take()
            .filter(|kept| kept.size() == texture.size());
        let history = kept.unwrap_or_else(|| {
            create_2d_texture(
                device,
                Some("temporal_history"),
                texture.width(),
                texture.height(),
                HDR_FORMAT,
                wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                1,
                1,
            )
        });
        let last = history.create_view(&wgpu::TextureViewDescriptor::default());
        self.bound = Some(Bound {
            resolved: (texture.clone(), view.clone()),
            bind_group: self.bind_group(device, &targets, &last),
            samples: targets.samples.map(|view| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("temporal_samples_bind_group"),
                    layout: &self.layouts.samples,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(view),
                    }],
                })
            }),
        });
        self.history = Some(history);
    }

    fn bind_group(
        &self,
        device: &wgpu::Device,
        targets: &TemporalTargets<'_>,
        last: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        let entries = [
            wgpu::BindingResource::TextureView(targets.scene),
            wgpu::BindingResource::TextureView(targets.depth),
            wgpu::BindingResource::TextureView(last),
            self.uniform_buffer.as_entire_binding(),
            targets.exposure.as_entire_binding(),
            wgpu::BindingResource::TextureView(targets.clouds),
            wgpu::BindingResource::TextureView(targets.motion),
        ];
        let entries: Vec<wgpu::BindGroupEntry<'_>> = (0..)
            .zip(entries)
            .map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource })
            .collect();
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("temporal_bind_group"),
            layout: &self.layouts.frame,
            entries: &entries,
        })
    }

    /// `moves` where the frame has a motion picture.
    pub fn write_uniforms(&self, queue: &wgpu::Queue, resolve: &Resolve, moves: bool) {
        let uniforms = TemporalUniforms {
            reprojection: resolve.reprojection.to_cols_array_2d(),
            view: [resolve.jitter.x, resolve.jitter.y, resolve.sky_depth, 0.0],
            mean: [
                resolve.frames as f32,
                f32::from(u8::from(resolve.held)),
                f32::from(u8::from(moves)),
                0.0,
            ],
        };
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
    }

    /// Records the resolve, under the clouds where `clouds`, and keeps its result for the next frame; it is sub-pass `sub` of `subs` in `scope`.
    pub fn encode(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        (scope, (sub, subs)): (PassScope<'_>, (usize, usize)),
        clouds: bool,
    ) {
        let (Some(bound), Some(history)) = (self.bound.as_ref(), self.history.as_ref()) else {
            log::error!("the temporal resolve ran on a frame that backs no target for it");
            return;
        };
        let (texture, view) = &bound.resolved;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("temporal_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: None,
            timestamp_writes: scope.render_writes(sub, subs),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let pair = if let Some(samples) = &bound.samples {
            pass.set_bind_group(1, samples, &[]);
            &self.pipelines.samples
        } else {
            &self.pipelines.pixels
        };
        pass.set_pipeline(if clouds { &pair.clouds } else { &pair.scene });
        pass.set_bind_group(0, &bound.bind_group, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        // A copy, not two textures in turn: every group that reads the picture stays bound.
        encoder.copy_texture_to_texture(
            texture.as_image_copy(),
            history.as_image_copy(),
            texture.size(),
        );
    }
}

#[cfg(test)]
mod wgsl_layout {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn temporal_uniforms_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(TemporalUniforms {
                reprojection,
                view,
                mean
            }),
            &wgsl("taa.wgsl"),
            "TemporalUniforms_std140_0",
        );
    }
}
