//! The deferred raster path: a single-sample G-buffer pass, then one pass that lights it
//! full-screen with the forward lighting and draws the sky and blended geometry over it. With reflections the lit
//! surfaces come first, then what they mirror of each other, then the rest.

use super::frame::FrameView;
use super::main_pass::{hdr_target, ForwardPipelineSet, PipelineSource, SceneTargets, WindingSets};
use super::primitive::GpuPrimitive;
use super::{sky, ForwardRenderer, DEPTH_FORMAT, HDR_FORMAT};
use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::gpu_timing::TimedPass;
use crate::render::graph::Resource;
use crate::render::pipeline_desc::{create_fullscreen_pipeline, FullscreenPipeline};
use kataglyphis_render_core::debug_view::DebugView;
use kataglyphis_render_core::lens::FAR_DEPTH;

// Moved to kataglyphis_render_core, which the C++ engine links without wgpu.
pub use kataglyphis_render_core::raster_path::RasterPath;

/// `fs_gbuffer`'s targets in order: normal and metallic, albedo and occlusion, roughness and emissive, dielectric.
pub(super) const GBUFFER_FORMATS: [wgpu::TextureFormat; 4] = [
    wgpu::TextureFormat::Rgba16Float,
    wgpu::TextureFormat::Rgba8UnormSrgb,
    wgpu::TextureFormat::Rgba16Float,
    wgpu::TextureFormat::Rgba8Unorm,
];

/// The G-buffer targets in `GBUFFER_FORMATS` order.
const GBUFFER: [Resource; 4] = [
    Resource::GBufferNormal,
    Resource::GBufferAlbedo,
    Resource::GBufferMaterial,
    Resource::GBufferDielectric,
];

/// Group 0 binding 18 of the lighting pass, mirroring `DeferredUniforms` in forward.slang.
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct DeferredUniforms {
    inv_view_proj: [[f32; 4]; 4],
    /// x: the roughness up to which a surface mirrors the picture.
    reflections: [f32; 4],
}

struct DeferredPipelines {
    /// The G-buffer pipelines for opaque draws and single-sample blend ones, counter-clockwise fronts.
    upright: ForwardPipelineSet,
    /// Clockwise fronts, built the first frame a mirrored primitive is drawn.
    mirrored: Option<ForwardPipelineSet>,
    /// `fs_main` over the lit picture for materials with layers, and its clockwise twin: built once a scene has one.
    layered: Option<ForwardPipelineSet>,
    layered_mirrored: Option<ForwardPipelineSet>,
    /// `fs_main` with a depth of its own for transmissive materials, and its clockwise twin: built once a scene has one.
    glass: Option<ForwardPipelineSet>,
    glass_mirrored: Option<ForwardPipelineSet>,
    lighting: wgpu::RenderPipeline,
    /// The sky at one sample, drawn in the lighting pass.
    sky: wgpu::RenderPipeline,
    /// `fs_reflections` over the lit picture, built the first frame that mirrors it, and by every reload.
    reflections: Option<wgpu::RenderPipeline>,
}

impl DeferredPipelines {
    /// Builds the sets `primitives` need and no frame before needed.
    fn follow_scene(
        &mut self,
        device: &wgpu::Device,
        source: &PipelineSource<'_>,
        primitives: &[GpuPrimitive],
    ) {
        let clockwise = wgpu::FrontFace::Cw;
        let mirrored = primitives.iter().any(GpuPrimitive::needs_clockwise);
        if mirrored && self.mirrored.is_none() {
            self.mirrored = Some(create_deferred_pipeline_set(
                device,
                source,
                clockwise,
                Default::default(),
            ));
        }
        let upright = wgpu::FrontFace::Ccw;
        if primitives.iter().any(GpuPrimitive::has_layers) {
            let build = |front| create_layered_pipeline_set(device, source, front);
            self.layered.get_or_insert_with(|| build(upright));
            if mirrored {
                self.layered_mirrored
                    .get_or_insert_with(|| build(clockwise));
            }
        }
        if primitives.iter().any(GpuPrimitive::is_glass) {
            let build = |front| create_glass_pipeline_set(device, source, front);
            self.glass.get_or_insert_with(|| build(upright));
            if mirrored {
                self.glass_mirrored.get_or_insert_with(|| build(clockwise));
            }
        }
    }

    fn layered_sets(&self) -> Option<WindingSets<'_>> {
        Some(WindingSets {
            upright: self.layered.as_ref()?,
            mirrored: self.layered_mirrored.as_ref(),
        })
    }

    fn glass_sets(&self) -> Option<WindingSets<'_>> {
        Some(WindingSets {
            upright: self.glass.as_ref()?,
            mirrored: self.glass_mirrored.as_ref(),
        })
    }

    fn sets(&self) -> WindingSets<'_> {
        WindingSets {
            upright: &self.upright,
            mirrored: self.mirrored.as_ref(),
        }
    }
}

/// What the deferred path adds, built on its first frame so a forward-only renderer never pays for it.
pub(super) struct DeferredResources {
    pipelines: DeferredPipelines,
    lighting_layout: wgpu::BindGroupLayout,
    reflections_layout: wgpu::BindGroupLayout,
    uniform_buffer: wgpu::Buffer,
    /// The lighting group over this frame's G-buffer; `None` while no frame defers.
    targets: Option<GBufferTargets>,
    /// The reflections' group over it and the two pyramids; `None` while no frame mirrors the picture.
    mirrored: Option<MirrorTargets>,
}

/// The pyramids the reflections read, compared by identity, and the pass's group 0 over them and the G-buffer.
struct MirrorTargets {
    pyramids: [wgpu::TextureView; 2],
    bind_group: wgpu::BindGroup,
}

/// The pool's G-buffer views and the lighting pass's group 0 over them.
struct GBufferTargets {
    /// Compared by identity with the pool's, so a moved target rebuilds the group.
    views: [wgpu::TextureView; 4],
    /// The depth target `bind_group` reads, compared by identity so a resize rebuilds both.
    depth: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
}

/// What the lighting pass's group 0 binds besides the G-buffer itself.
struct LightingInputs<'a> {
    layout: &'a wgpu::BindGroupLayout,
    depth: &'a wgpu::TextureView,
    shadow_map: &'a wgpu::TextureView,
    shadow_sampler: &'a wgpu::Sampler,
    uniforms: &'a wgpu::Buffer,
}

impl GBufferTargets {
    fn new(
        device: &wgpu::Device,
        inputs: &LightingInputs<'_>,
        views: [wgpu::TextureView; 4],
    ) -> Self {
        let bind_group = lighting_bind_group(device, inputs, &views);
        Self {
            views,
            depth: inputs.depth.clone(),
            bind_group,
        }
    }

    /// Cleared, then stored for the lighting pass; uncovered texels stay cleared and are never read.
    fn color_attachments(&self) -> [Option<wgpu::RenderPassColorAttachment<'_>>; 4] {
        self.views.each_ref().map(|view| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })
        })
    }
}

impl ForwardRenderer {
    /// The G-buffer pass: the opaque draws.
    pub(super) fn encode_gbuffer(&mut self, encoder: &mut wgpu::CommandEncoder, view: &FrameView) {
        self.encode_gbuffer_pass(encoder, view);
    }

    /// The lighting pass, in place of the forward pass's shading, then the blended draws.
    pub(super) fn encode_lighting(&mut self, encoder: &mut wgpu::CommandEncoder, view: &FrameView) {
        self.encode_deferred_lighting(encoder, view);
    }

    /// Lets the last deferred frame's G-buffer go, which the lighting group would keep alive.
    pub(super) fn drop_gbuffer_bindings(&mut self) {
        if let Some(deferred) = self.deferred.as_mut() {
            deferred.targets = None;
            deferred.mirrored = None;
        }
    }

    /// The lighting group around the shadow map `sync_shadow_map` reallocated; nothing before the first deferred frame.
    pub(super) fn rebind_deferred_shadow_map(&mut self, device: &wgpu::Device) {
        let Some(deferred) = self.deferred.as_mut() else {
            return;
        };
        let Some(gbuffer) = deferred.targets.as_mut() else {
            return;
        };
        let inputs = LightingInputs {
            layout: &deferred.lighting_layout,
            depth: &gbuffer.depth,
            shadow_map: &self.shadow.view,
            shadow_sampler: &self.shadow.sampler,
            uniforms: &deferred.uniform_buffer,
        };
        gbuffer.bind_group = lighting_bind_group(device, &inputs, &gbuffer.views);
    }

    /// The deferred resources over `shader` and `sky_shader`: the renderer's own, or a reload's.
    pub(super) fn build_deferred(
        &self,
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        sky_shader: &wgpu::ShaderModule,
    ) -> DeferredResources {
        let lighting_layout = create_lighting_bind_group_layout(device);
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("deferred_lighting_pipeline_layout"),
            bind_group_layouts: &[
                Some(&lighting_layout),
                Some(&self.ibl.layout),
                Some(&self.frame.layout),
                Some(&self.lights.layout),
            ],
            immediate_size: 0,
        });
        let source = PipelineSource {
            shader,
            layout: &self.main.layout,
        };
        let pipelines = DeferredPipelines {
            upright: create_deferred_pipeline_set(
                device,
                &source,
                wgpu::FrontFace::Ccw,
                Default::default(),
            ),
            mirrored: None,
            layered: None,
            layered_mirrored: None,
            glass: None,
            glass_mirrored: None,
            lighting: create_lighting_pipeline(device, shader, &pipeline_layout),
            sky: sky::sky_pipeline(device, sky_shader, &self.sky.pipeline_layout, 1),
            reflections: None,
        };
        let uniform_buffer = buffer_desc::uniform(
            device,
            "deferred_uniforms",
            std::mem::size_of::<DeferredUniforms>() as wgpu::BufferAddress,
        );
        DeferredResources {
            pipelines,
            lighting_layout,
            reflections_layout: create_reflections_bind_group_layout(device),
            uniform_buffer,
            targets: None,
            mirrored: None,
        }
    }

    /// The reflections' pipeline over `shader` into `deferred`.
    pub(super) fn build_reflections(
        &self,
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        deferred: &mut DeferredResources,
    ) {
        // Without the lights' group: a mirror reads what they lit.
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("reflections_pipeline_layout"),
            bind_group_layouts: &[
                Some(&deferred.reflections_layout),
                Some(&self.ibl.layout),
                Some(&self.frame.layout),
            ],
            immediate_size: 0,
        });
        let pipeline = FullscreenPipeline {
            label: "reflections_pipeline",
            layout: &layout,
            module: shader,
            vs_entry: "vs_deferred_lighting",
            fs_entry: "fs_reflections",
            format: HDR_FORMAT,
            blend: None,
        };
        deferred.pipelines.reflections = Some(create_fullscreen_pipeline(device, pipeline));
    }

    /// The reflections' pipeline and group on a frame that backs their pyramids; the group goes on one that does not.
    fn prepare_reflections(&self, device: &wgpu::Device, deferred: &mut DeferredResources) {
        let pyramid = |resource| self.targets.get(resource).cloned();
        let pyramids = pyramid(Resource::NearestDepths).zip(pyramid(Resource::LitLevels));
        let (Some((nearest, lit)), Some(gbuffer)) = (pyramids, deferred.targets.as_ref()) else {
            deferred.mirrored = None;
            return;
        };
        let pyramids = [nearest, lit];
        let kept = |m: &MirrorTargets| m.pyramids == pyramids;
        if !deferred.mirrored.as_ref().is_some_and(kept) {
            let bind_group = reflections_bind_group(
                device,
                &deferred.reflections_layout,
                gbuffer,
                &pyramids,
                &deferred.uniform_buffer,
            );
            deferred.mirrored = Some(MirrorTargets {
                pyramids,
                bind_group,
            });
        }
        if deferred.pipelines.reflections.is_none() {
            self.build_reflections(device, &self.main.shader, deferred);
        }
    }

    /// Builds what this frame needs, follows a resize and a mirrored primitive, and writes the view inverse.
    pub(super) fn prepare_deferred(&mut self, gpu: &GpuContext, view: &FrameView) {
        let device = &gpu.device;
        if self.deferred.is_none() {
            self.deferred = Some(self.build_deferred(device, &self.main.shader, &self.sky.shader));
        }
        let deferred = self.deferred.as_mut().expect("built above");
        let source = PipelineSource {
            shader: &self.main.shader,
            layout: &self.main.layout,
        };
        deferred
            .pipelines
            .follow_scene(device, &source, &self.primitives);
        let depth = self.targets.view(Resource::Depth);
        let views = GBUFFER.map(|resource| self.targets.view(resource).clone());
        let stale = |t: &GBufferTargets| t.depth != *depth || t.views != views;
        if deferred.targets.as_ref().is_none_or(stale) {
            let inputs = LightingInputs {
                layout: &deferred.lighting_layout,
                depth,
                shadow_map: &self.shadow.view,
                shadow_sampler: &self.shadow.sampler,
                uniforms: &deferred.uniform_buffer,
            };
            deferred.targets = Some(GBufferTargets::new(device, &inputs, views));
            // Its group reads the G-buffer too.
            deferred.mirrored = None;
        }
        let limit = self.frame_reflections().map_or(0.0, |r| r.roughness);
        let mut deferred = self.deferred.take().expect("built above");
        self.prepare_reflections(device, &mut deferred);
        let uniforms = DeferredUniforms {
            inv_view_proj: view.view_proj.inverse().to_cols_array_2d(),
            reflections: [limit, 0.0, 0.0, 0.0],
        };
        gpu.queue
            .write_buffer(&deferred.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
        self.deferred = Some(deferred);
    }

    /// The prepared resources and this frame's G-buffer.
    fn deferred_frame(&self) -> (&DeferredResources, &GBufferTargets) {
        let deferred = self.deferred.as_ref().expect("prepare_deferred runs first");
        let targets = deferred
            .targets
            .as_ref()
            .expect("prepare_deferred runs first");
        (deferred, targets)
    }

    /// Culled opaque draws into the G-buffer and the single-sample depth.
    fn encode_gbuffer_pass(&self, encoder: &mut wgpu::CommandEncoder, view: &FrameView) {
        let (deferred, gbuffer) = self.deferred_frame();
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("gbuffer_pass"),
            color_attachments: &gbuffer.color_attachments(),
            // The single-sample target SSAO and culling read, so the forward path's resolve has nothing to do.
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: self.targets.view(Resource::Depth),
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(FAR_DEPTH),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: self
                .gpu_timing
                .scope(TimedPass::GBuffer)
                .render_writes(0, 1),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.bind_frame_groups(&mut pass);
        self.draw_opaque(&mut pass, view, self.wire_faces(deferred.pipelines.sets()))
    }

    /// The primitives with layers once more, by the forward shader: the G-buffer holds only what lies below them.
    fn draw_layered(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: &FrameView,
        sets: WindingSets<'_>,
    ) {
        if self.debug_view == DebugView::Wireframe {
            return;
        }
        for (i, prim) in self.primitives.iter().enumerate() {
            if prim.has_layers() && !self.comes_late(prim) && !self.frustum_culls(prim, view) {
                self.draw_primitive(pass, sets, i, view);
            }
        }
    }

    /// A pass over the lit picture against the G-buffer's depth, which it only tests, so a draw can sample it.
    fn begin_lit_pass<'e>(
        &self,
        encoder: &'e mut wgpu::CommandEncoder,
        label: &str,
        load: wgpu::LoadOp<wgpu::Color>,
        timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) -> wgpu::RenderPass<'e> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(label),
            color_attachments: &[Some(self.hdr_attachment(load))],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: self.targets.view(Resource::Depth),
                depth_ops: None,
                stencil_ops: None,
            }),
            timestamp_writes,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }

    fn hdr_attachment(
        &self,
        load: wgpu::LoadOp<wgpu::Color>,
    ) -> wgpu::RenderPassColorAttachment<'_> {
        wgpu::RenderPassColorAttachment {
            view: self.targets.view(Resource::HdrColor),
            resolve_target: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
            depth_slice: None,
        }
    }

    /// Lights the G-buffer, then draws the layered materials, the sky and blended geometry against its depth; with
    /// reflections the surfaces mirror each other before the sky and what comes late, which no mirror shows. Glass is drawn
    /// over a copy of all that, with the blended geometry after it.
    fn encode_deferred_lighting(&self, encoder: &mut wgpu::CommandEncoder, view: &FrameView) {
        let (deferred, gbuffer) = self.deferred_frame();
        let mirrored = (deferred.pipelines.reflections.as_ref()).zip(deferred.mirrored.as_ref());
        let depth = self.targets.get(Resource::GlassDepth);
        let glass = depth.zip(deferred.pipelines.glass_sets());
        let glass_passes = usize::from(glass.is_some());
        // The passes after the reflections are timed with them.
        let lighting = self.gpu_timing.scope(TimedPass::DeferredLighting);
        let own_passes = if mirrored.is_some() {
            1
        } else {
            1 + glass_passes
        };
        let mut last = (lighting, 1, 2);
        let mut pass = self.begin_lit_pass(
            encoder,
            "deferred_lighting_pass",
            wgpu::LoadOp::Clear(self.background()),
            lighting.render_writes(0, own_passes),
        );
        pass.set_pipeline(&deferred.pipelines.lighting);
        pass.set_bind_group(0, &gbuffer.bind_group, &[]);
        self.bind_frame_groups(&mut pass);
        pass.draw(0..3, 0..1);
        self.draw_layered_sets(&mut pass, view, deferred);
        if let Some((pipeline, mirrored)) = mirrored {
            drop(pass);
            let scope = self.gpu_timing.scope(TimedPass::Reflections);
            let levels = self.post.reflections.passes();
            let count = levels + 2 + glass_passes;
            self.post.reflections.encode(encoder, scope, count);
            let writes = scope.render_writes(levels, count);
            self.encode_reflections(encoder, pipeline, mirrored, writes);
            let writes = scope.render_writes(levels + 1, count);
            let load = wgpu::LoadOp::Load;
            pass = self.begin_lit_pass(encoder, "deferred_sky_pass", load, writes);
            last = (scope, levels + 2, count);
            self.bind_frame_groups(&mut pass);
            // The G-buffer, and so the reflections, know nothing of the layers: they are drawn over what those left.
            self.draw_layered_sets(&mut pass, view, deferred);
        }
        if !self.debug_view.is_on() {
            self.sky.draw_with(&mut pass, &deferred.pipelines.sky);
        }
        if let Some((depth, sets)) = glass {
            drop(pass);
            self.copy_depth_for_glass(encoder);
            self.encode_scene_behind(encoder);
            let (scope, sub, count) = last;
            pass = self.begin_glass_pass(encoder, depth, scope.render_writes(sub, count));
            self.bind_frame_groups(&mut pass);
            self.draw_glass(&mut pass, view, sets);
        }
        self.draw_blended(&mut pass, view, deferred.pipelines.sets());
        self.draw_wireframe(&mut pass, view, 1);
        self.aids.lines.draw(&mut pass, 1);
    }

    fn draw_layered_sets(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: &FrameView,
        deferred: &DeferredResources,
    ) {
        if let Some(sets) = deferred.pipelines.layered_sets() {
            self.draw_layered(pass, view, sets);
        }
    }

    /// What the lit surfaces mirror of the picture, in place of the sky's reflection there.
    fn encode_reflections(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pipeline: &wgpu::RenderPipeline,
        mirrored: &MirrorTargets,
        timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("reflections_pass"),
            color_attachments: &[Some(self.hdr_attachment(wgpu::LoadOp::Load))],
            depth_stencil_attachment: None,
            timestamp_writes,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &mirrored.bind_group, &[]);
        pass.set_bind_group(1, &self.ibl.bind_group, &[]);
        pass.set_bind_group(2, &self.frame.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    /// The scene's depth for the glass to test and write: what reads `Depth` later is to find what lies behind.
    fn copy_depth_for_glass(&self, encoder: &mut wgpu::CommandEncoder) {
        let texture = |resource| self.targets.texture(resource).expect("a frame with glass");
        let depth = texture(Resource::Depth);
        encoder.copy_texture_to_texture(
            depth.as_image_copy(),
            texture(Resource::GlassDepth).as_image_copy(),
            depth.size(),
        );
    }

    /// The lit picture once more, for the glass over it and `depth`, which nothing else tests or keeps.
    fn begin_glass_pass<'e>(
        &self,
        encoder: &'e mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) -> wgpu::RenderPass<'e> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("deferred_glass_pass"),
            color_attachments: &[Some(self.hdr_attachment(wgpu::LoadOp::Load))],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }
}

/// The lighting pass's group 0: the shadow map, the G-buffer `views`, its depth and the uniforms.
fn lighting_bind_group(
    device: &wgpu::Device,
    inputs: &LightingInputs<'_>,
    views: &[wgpu::TextureView; 4],
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("deferred_lighting_bind_group"),
        layout: inputs.layout,
        entries: &[
            texture_entry(1, inputs.shadow_map),
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(inputs.shadow_sampler),
            },
            texture_entry(14, &views[0]),
            texture_entry(15, &views[1]),
            texture_entry(16, &views[2]),
            texture_entry(17, inputs.depth),
            wgpu::BindGroupEntry {
                binding: 18,
                resource: inputs.uniforms.as_entire_binding(),
            },
            texture_entry(19, &views[3]),
        ],
    })
}

/// The reflections' group 0: the lighting pass's without the shadow map, and the pyramids of depths and of the picture.
fn reflections_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    gbuffer: &GBufferTargets,
    [nearest, lit]: &[wgpu::TextureView; 2],
    uniforms: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("reflections_bind_group"),
        layout,
        entries: &[
            texture_entry(14, &gbuffer.views[0]),
            texture_entry(15, &gbuffer.views[1]),
            texture_entry(16, &gbuffer.views[2]),
            texture_entry(17, &gbuffer.depth),
            wgpu::BindGroupEntry {
                binding: 18,
                resource: uniforms.as_entire_binding(),
            },
            texture_entry(19, &gbuffer.views[3]),
            texture_entry(21, nearest),
            texture_entry(22, lit),
        ],
    })
}

fn texture_entry(binding: u32, view: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: wgpu::BindingResource::TextureView(view),
    }
}

/// G-buffer pipelines for opaque materials and single-sample blend ones for the lighting pass; `bias` moves the opaque
/// faces' depth, by nothing outside a wireframe.
pub(super) fn create_deferred_pipeline_set(
    device: &wgpu::Device,
    source: &PipelineSource<'_>,
    front_face: wgpu::FrontFace,
    bias: wgpu::DepthBiasState,
) -> ForwardPipelineSet {
    let gbuffer = GBUFFER_FORMATS.map(|format| {
        Some(wgpu::ColorTargetState {
            format,
            blend: None,
            write_mask: wgpu::ColorWrites::ALL,
        })
    });
    let blend = [Some(hdr_target(true))];
    ForwardPipelineSet::build(
        device,
        source,
        front_face,
        [
            &SceneTargets::opaque("fs_gbuffer", &gbuffer, 1, bias),
            &SceneTargets::blended("fs_main", &blend, 1),
        ],
        "deferred_pipeline",
    )
}

/// The forward shader at one sample over the lit G-buffer, against the depth its own primitives left there.
fn create_layered_pipeline_set(
    device: &wgpu::Device,
    source: &PipelineSource<'_>,
    front_face: wgpu::FrontFace,
) -> ForwardPipelineSet {
    let targets = [Some(hdr_target(false))];
    let again = SceneTargets::again("fs_main", &targets, 1);
    ForwardPipelineSet::build_unblended(device, source, front_face, &again, "deferred_layered")
}

/// The forward shader at one sample for the materials that show the picture behind them.
fn create_glass_pipeline_set(
    device: &wgpu::Device,
    source: &PipelineSource<'_>,
    front_face: wgpu::FrontFace,
) -> ForwardPipelineSet {
    let targets = [Some(hdr_target(false))];
    let glass = SceneTargets::opaque("fs_main", &targets, 1, Default::default());
    ForwardPipelineSet::build_unblended(device, source, front_face, &glass, "deferred_glass")
}

/// Bindings 1-2 are the shadow map as the forward group 0 has them, 14-17 and 19 the G-buffer and its depth.
fn create_lighting_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let fragment = wgpu::ShaderStages::FRAGMENT;
    let depth = |binding: u32, dimension: wgpu::TextureViewDimension| {
        let sample_type = wgpu::TextureSampleType::Depth;
        bind_layout::texture(binding, fragment, sample_type, dimension, false)
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("deferred_lighting_bind_group_layout"),
        entries: &[
            depth(1, wgpu::TextureViewDimension::D2Array),
            bind_layout::sampler(2, fragment, wgpu::SamplerBindingType::Comparison),
            bind_layout::texture_2d(14, fragment, false),
            bind_layout::texture_2d(15, fragment, false),
            bind_layout::texture_2d(16, fragment, false),
            depth(17, wgpu::TextureViewDimension::D2),
            bind_layout::uniform(18, fragment),
            bind_layout::texture_2d(19, fragment, false),
        ],
    })
}

/// [`create_lighting_bind_group_layout`]'s G-buffer, then the pyramids of the nearest depths and of the lit picture.
fn create_reflections_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let fragment = wgpu::ShaderStages::FRAGMENT;
    let (depth, flat) = (
        wgpu::TextureSampleType::Depth,
        wgpu::TextureViewDimension::D2,
    );
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("reflections_bind_group_layout"),
        entries: &[
            bind_layout::texture_2d(14, fragment, false),
            bind_layout::texture_2d(15, fragment, false),
            bind_layout::texture_2d(16, fragment, false),
            bind_layout::texture(17, fragment, depth, flat, false),
            bind_layout::uniform(18, fragment),
            bind_layout::texture_2d(19, fragment, false),
            bind_layout::texture_2d(21, fragment, false),
            bind_layout::texture_2d(22, fragment, true),
        ],
    })
}

fn create_lighting_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("deferred_lighting_pipeline"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_deferred_lighting"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_deferred_lighting"),
            targets: &[Some(hdr_target(false))],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        // The pass attaches the depth read-only for the sky and blend draws, so this pipeline declares it unwritten.
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The colour bytes a sample writes, counted as wgpu-core counts them against the limit.
    fn bytes_per_sample(formats: &[wgpu::TextureFormat]) -> u32 {
        formats.iter().fold(0, |total, format| {
            let alignment = format
                .target_component_alignment()
                .expect("a colour format");
            let cost = format.target_pixel_byte_cost().expect("a colour format");
            total.next_multiple_of(alignment) + cost
        })
    }

    #[test]
    fn the_gbuffer_fits_webgpus_colour_bytes_per_sample() {
        let limit = wgpu::Limits::downlevel_webgl2_defaults().max_color_attachment_bytes_per_sample;
        assert_eq!(bytes_per_sample(&GBUFFER_FORMATS), 32);
        assert!(bytes_per_sample(&GBUFFER_FORMATS) <= limit, "limit {limit}");
        // Storing positions instead of rebuilding them from depth would not fit.
        let positions = [
            GBUFFER_FORMATS.as_slice(),
            &[wgpu::TextureFormat::Rgba32Float],
        ]
        .concat();
        assert!(bytes_per_sample(&positions) > limit);
    }

    /// `fs_deferred_lighting`'s rebuild on the CPU: a pixel's NDC and stored depth through the inverse.
    fn rebuilt(inv_view_proj: glam::Mat4, ndc: glam::Vec3) -> glam::Vec3 {
        inv_view_proj.project_point3(ndc)
    }

    /// The depth the G-buffer stores, not an interpolated position, is all deferred has to light with.
    #[test]
    fn the_depth_rebuild_keeps_the_arena_within_a_tenth_of_a_millimetre() {
        use crate::app::framing::NEAR_FAR_RATIO;
        use glam::Vec3;
        // An 8 km scene's clip planes, as the framing fits them.
        let far = 16_000.0;
        let camera = crate::scene::camera::OrbitCamera {
            radius: 150.0,
            near: far / NEAR_FAR_RATIO,
            far,
            ..Default::default()
        };
        let view_proj = camera.view_projection(16.0 / 9.0);
        let (eye, inverse) = (camera.eye(), view_proj.inverse());
        let ahead = (camera.target - eye).normalize();
        let side = ahead.cross(Vec3::Y).normalize();
        // Measured: 4 µm at 10 m, 12 µm at the arena's 150 m, 0.07 mm at 1 km; 0 at the eye instead gives 40 cm at 1 km.
        for (distance, tolerance) in [(10.0, 1e-4), (150.0, 1e-4), (1000.0, 1e-3)] {
            let world = eye + ahead * distance + side * (0.2 * distance);
            let error = rebuilt(inverse, view_proj.project_point3(world)).distance(world);
            eprintln!("{distance} m: rebuilt {error:.5} m off");
            assert!(error < tolerance, "{distance} m: rebuilt {error} m off");
        }
    }

    #[test]
    fn the_paths_carry_the_cpp_editor_labels() {
        let labels: Vec<&str> = RasterPath::ALL.iter().map(|p| p.label()).collect();
        assert_eq!(labels, ["Forward", "Deferred"]);
        assert_eq!(RasterPath::default(), RasterPath::Forward);
    }
}

#[cfg(test)]
mod wgsl_layout {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn deferred_uniforms_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(DeferredUniforms {
                inv_view_proj,
                reflections
            }),
            &wgsl("forward.wgsl"),
            "DeferredUniforms_std140_0",
        );
    }
}
