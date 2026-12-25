//! Screen-space reflections' settings, and the two pyramids the deferred path's reflections read: the nearest depths,
//! over which a mirrored ray finds its way, and the lit picture, whose levels blur as a rough surface does.

use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::gpu_timing::PassScope;
use crate::render::pipeline_desc::{self, FullscreenPipeline};

/// The nearest depths' format, which holds a depth as the depth buffer does.
pub(crate) const NEAREST_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
/// Levels of the lit picture: the last one's texels blur over 64 pixels.
const LIT_LEVELS: u32 = 7;

/// How the deferred path's surfaces mirror the picture itself.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ReflectionSettings {
    pub enabled: bool,
    /// Surfaces rougher than this mirror the sky alone; their reflection of the picture fades out before it.
    pub roughness: f32,
}

impl Default for ReflectionSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            roughness: 0.4,
        }
    }
}

impl ReflectionSettings {
    /// The settings within what the shader takes; a roughness that is no number mirrors nothing.
    pub(crate) fn sanitized(self) -> Self {
        let roughness = if self.roughness.is_nan() {
            0.0
        } else {
            self.roughness.clamp(0.0, 1.0)
        };
        Self {
            enabled: self.enabled && roughness > 0.0,
            roughness,
        }
    }
}

/// The nearest depths' size and levels over a picture of `size`: the first level halves it, the last one is a texel.
pub(crate) fn nearest_levels(size: (u32, u32)) -> ((u32, u32), u32) {
    let half = ((size.0 / 2).max(1), (size.1 / 2).max(1));
    (half, whole_chain(half))
}

/// The lit picture's levels, the picture itself the first one.
pub(crate) fn lit_levels(size: (u32, u32)) -> u32 {
    whole_chain(size).min(LIT_LEVELS)
}

fn whole_chain(size: (u32, u32)) -> u32 {
    size.0.max(size.1).max(1).ilog2() + 1
}

/// The four steps' pipelines from one WGSL module; a shader reload builds them inside its error scope.
pub struct ReflectionPipelines {
    nearest_first: wgpu::RenderPipeline,
    nearest: wgpu::RenderPipeline,
    lit_first: wgpu::RenderPipeline,
    lit: wgpu::RenderPipeline,
}

impl ReflectionPipelines {
    fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, wgsl: &str) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("reflection_levels_shader"),
            source: wgpu::ShaderSource::Wgsl(wgsl.into()),
        });
        let layout = pipeline_desc::single_layout(device, "reflection_levels_layout", layout);
        let pipeline = |fs_entry, format| {
            pipeline_desc::create_fullscreen_pipeline(
                device,
                FullscreenPipeline {
                    label: fs_entry,
                    layout: &layout,
                    module: &shader,
                    vs_entry: "vs_main",
                    fs_entry,
                    format,
                    blend: None,
                },
            )
        };
        let lit = crate::render::forward::HDR_FORMAT;
        Self {
            nearest_first: pipeline("fs_nearest_first", NEAREST_FORMAT),
            nearest: pipeline("fs_nearest", NEAREST_FORMAT),
            lit_first: pipeline("fs_lit_first", lit),
            lit: pipeline("fs_lit", lit),
        }
    }
}

/// What the pyramids are made of this frame, and the textures they fill.
#[derive(Clone, Copy)]
pub struct ReflectionTargets<'a> {
    pub depth: &'a wgpu::TextureView,
    pub lit: &'a wgpu::TextureView,
    pub nearest_depths: &'a wgpu::Texture,
    pub lit_levels: &'a wgpu::Texture,
}

/// One level: the group it reads and the view it fills.
struct Level {
    group: wgpu::BindGroup,
    target: wgpu::TextureView,
}

/// Each pyramid's levels, held while the frame graph backs them.
struct Bound {
    nearest: Vec<Level>,
    lit: Vec<Level>,
}

pub struct ReflectionLevels {
    pipelines: ReflectionPipelines,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    bound: Option<Bound>,
}

impl ReflectionLevels {
    pub fn new(gpu: &GpuContext) -> Self {
        let device = &gpu.device;
        let fragment = wgpu::ShaderStages::FRAGMENT;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("reflection_levels_bind_group_layout"),
            entries: &[
                bind_layout::texture(
                    0,
                    fragment,
                    wgpu::TextureSampleType::Depth,
                    wgpu::TextureViewDimension::D2,
                    false,
                ),
                bind_layout::texture_2d(1, fragment, false),
                bind_layout::texture_2d(2, fragment, true),
                bind_layout::sampler(3, fragment, wgpu::SamplerBindingType::Filtering),
            ],
        });
        let shipped = include_str!("../shaders/reflection_levels.wgsl");
        Self {
            pipelines: ReflectionPipelines::new(device, &layout, shipped),
            layout,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("reflection_levels_sampler"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            bound: None,
        }
    }

    /// The pipelines `wgsl` builds against this pass's layout, for [`Self::replace_pipelines`].
    pub fn compile(&self, device: &wgpu::Device, wgsl: &str) -> ReflectionPipelines {
        ReflectionPipelines::new(device, &self.layout, wgsl)
    }

    /// Swaps in a reload's pipelines; the levels' groups stay.
    pub fn replace_pipelines(&mut self, pipelines: ReflectionPipelines) {
        self.pipelines = pipelines;
    }

    /// Binds `targets`, the pool's this frame; `None` lets the bound ones go.
    pub fn bind(&mut self, device: &wgpu::Device, targets: Option<ReflectionTargets<'_>>) {
        self.bound = targets.map(|targets| {
            // Each step reads one of the three; the lit picture, which none of them writes, fills the others' places.
            let group = |depths: &wgpu::TextureView, lit: &wgpu::TextureView| {
                let view = |binding, view| wgpu::BindGroupEntry {
                    binding,
                    resource: wgpu::BindingResource::TextureView(view),
                };
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("reflection_levels_bind_group"),
                    layout: &self.layout,
                    entries: &[
                        view(0, targets.depth),
                        view(1, depths),
                        view(2, lit),
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                    ],
                })
            };
            Bound {
                nearest: levels(targets.nearest_depths, targets.lit, |below| {
                    group(below, targets.lit)
                }),
                lit: levels(targets.lit_levels, targets.lit, |below| {
                    group(targets.lit, below)
                }),
            }
        });
    }

    /// Render passes [`Self::encode`] records.
    pub fn passes(&self) -> usize {
        self.bound
            .as_ref()
            .map_or(0, |bound| bound.nearest.len() + bound.lit.len())
    }

    /// Fills both pyramids, sub-passes 0 to [`Self::passes`] - 1 of `count`; nothing while unbound.
    pub fn encode(&self, encoder: &mut wgpu::CommandEncoder, scope: PassScope<'_>, count: usize) {
        let Some(bound) = self.bound.as_ref() else {
            log::error!("the reflections ran on a frame that backs no pyramids");
            return;
        };
        let pipelines = &self.pipelines;
        let chains = [
            (&bound.nearest, &pipelines.nearest_first, &pipelines.nearest),
            (&bound.lit, &pipelines.lit_first, &pipelines.lit),
        ];
        let steps = chains.into_iter().flat_map(|(levels, first, others)| {
            levels
                .iter()
                .enumerate()
                .map(move |(index, level)| (if index == 0 { first } else { others }, level))
        });
        for (step, (pipeline, level)) in steps.enumerate() {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("reflection_level"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &level.target,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: scope.render_writes(step, count),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &level.group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

/// Every level of `texture` with the group that reads the one below it, `source` below the first.
fn levels(
    texture: &wgpu::Texture,
    source: &wgpu::TextureView,
    group: impl Fn(&wgpu::TextureView) -> wgpu::BindGroup,
) -> Vec<Level> {
    let views = (0..texture.mip_level_count()).map(|level| {
        texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("reflection_level_view"),
            base_mip_level: level,
            mip_level_count: Some(1),
            ..Default::default()
        })
    });
    let mut below = source.clone();
    views
        .map(|target| Level {
            group: group(&std::mem::replace(&mut below, target.clone())),
            target,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_depths_halve_down_to_a_texel_and_the_lit_picture_stops_at_64_pixels() {
        assert_eq!(nearest_levels((1920, 1080)), ((960, 540), 10));
        assert_eq!(nearest_levels((1921, 1081)), ((960, 540), 10));
        assert_eq!(nearest_levels((1, 1)), ((1, 1), 1));
        assert_eq!(nearest_levels((3, 1)), ((1, 1), 1));
        assert_eq!(lit_levels((1920, 1080)), 7);
        assert_eq!(lit_levels((17, 5)), 5);
        assert_eq!(lit_levels((1, 1)), 1);
    }

    #[test]
    fn settings_the_shader_cannot_take_mirror_nothing() {
        let on = |roughness| {
            ReflectionSettings {
                enabled: true,
                roughness,
            }
            .sanitized()
        };
        assert_eq!(on(0.4).roughness, 0.4);
        assert_eq!(on(7.0).roughness, 1.0);
        for none in [0.0, -1.0, f32::NAN] {
            assert!(!on(none).enabled, "{none}");
        }
        assert!(!ReflectionSettings::default().enabled);
    }
}
