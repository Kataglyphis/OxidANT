//! What the transmissive surfaces show: the lit picture without them and its depth, and the smaller levels frosted glass reads.

use super::targets::RenderTargets;
use super::{ForwardRenderer, HDR_FORMAT};
use crate::render::bind_layout;
use crate::render::graph::Resource;
use crate::render::pipeline_desc::{self, FullscreenPipeline};

/// `scene_behind.slang`'s two draws.
pub(super) struct BehindPipelines {
    copy: wgpu::RenderPipeline,
    half: wgpu::RenderPipeline,
}

/// The passes and what they are bound to.
pub(super) struct SceneBehind {
    pipelines: BehindPipelines,
    copy_layout: wgpu::BindGroupLayout,
    half_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// One draw a level, the finest first: its target and what it reads; none on a frame without glass.
    levels: Vec<(wgpu::TextureView, wgpu::BindGroup)>,
}

impl SceneBehind {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let fragment = wgpu::ShaderStages::FRAGMENT;
        let copy_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene_behind_copy_layout"),
            entries: &[
                bind_layout::texture_2d(0, fragment, true),
                bind_layout::texture(
                    2,
                    fragment,
                    wgpu::TextureSampleType::Depth,
                    wgpu::TextureViewDimension::D2,
                    false,
                ),
            ],
        });
        let half_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene_behind_half_layout"),
            entries: &[
                bind_layout::texture_2d(0, fragment, true),
                bind_layout::sampler(1, fragment, wgpu::SamplerBindingType::Filtering),
            ],
        });
        let shipped = include_str!("../../shaders/scene_behind.wgsl");
        Self {
            pipelines: create_pipelines(device, [&copy_layout, &half_layout], shipped),
            copy_layout,
            half_layout,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("scene_behind_sampler"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            levels: Vec::new(),
        }
    }

    /// Follows the pool's targets; a frame without glass lets them go.
    pub(super) fn bind(&mut self, device: &wgpu::Device, targets: &RenderTargets) {
        self.levels.clear();
        let Ok(picture) = targets.texture(Resource::SceneBehind) else {
            return;
        };
        let level = |mip: u32| {
            picture.create_view(&wgpu::TextureViewDescriptor {
                label: Some("scene_behind_level"),
                base_mip_level: mip,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let copy = [
            texture_entry(0, targets.view(Resource::HdrColor)),
            texture_entry(2, targets.view(Resource::Depth)),
        ];
        self.levels
            .push((level(0), bind_group(device, &self.copy_layout, &copy)));
        for mip in 1..picture.mip_level_count() {
            let finer = &self.levels[mip as usize - 1].0;
            let sampler = wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&self.sampler),
            };
            let half = [texture_entry(0, finer), sampler];
            let group = bind_group(device, &self.half_layout, &half);
            self.levels.push((level(mip), group));
        }
    }

    /// The pipelines `wgsl` builds against these layouts; a shader reload builds them inside its error scope.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn compile(&self, device: &wgpu::Device, wgsl: &str) -> BehindPipelines {
        create_pipelines(device, [&self.copy_layout, &self.half_layout], wgsl)
    }

    /// Swaps in a reload's pipelines; the bind groups stay.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn replace_pipelines(&mut self, pipelines: BehindPipelines) {
        self.pipelines = pipelines;
    }
}

impl ForwardRenderer {
    /// Takes the picture and the depth as they are now, then halves them level by level.
    pub(super) fn encode_scene_behind(&self, encoder: &mut wgpu::CommandEncoder) {
        let behind = &self.post.scene_behind;
        for (level, (target, group)) in behind.levels.iter().enumerate() {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene_behind"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(if level == 0 {
                &behind.pipelines.copy
            } else {
                &behind.pipelines.half
            });
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

fn texture_entry(binding: u32, view: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: wgpu::BindingResource::TextureView(view),
    }
}

fn bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    entries: &[wgpu::BindGroupEntry<'_>],
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scene_behind_bind_group"),
        layout,
        entries,
    })
}

fn create_pipelines(
    device: &wgpu::Device,
    [copy, half]: [&wgpu::BindGroupLayout; 2],
    wgsl: &str,
) -> BehindPipelines {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("scene_behind_shader"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let pipeline = |label: &str, layout: &wgpu::BindGroupLayout, fs_entry: &str| {
        let layout = pipeline_desc::single_layout(device, label, layout);
        pipeline_desc::create_fullscreen_pipeline(
            device,
            FullscreenPipeline {
                label,
                layout: &layout,
                module: &module,
                vs_entry: "vs_main",
                fs_entry,
                format: HDR_FORMAT,
                blend: None,
            },
        )
    };
    BehindPipelines {
        copy: pipeline("scene_behind_copy", copy, "fs_copy"),
        half: pipeline("scene_behind_half", half, "fs_half"),
    }
}
