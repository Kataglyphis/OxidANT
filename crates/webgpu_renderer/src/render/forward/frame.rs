//! The frame's CPU prologue and epilogue: per-frame uniforms, the camera view, submit and readbacks.

use glam::{Mat4, Vec3};
use kataglyphis_render_core::debug_view::depth_reach;
use kataglyphis_render_core::{fog::FogParams, lens, lod::LodView, sun};

use super::cloud_pass::placeholder;
use super::frame_graph::{FramePass, FramePlan};
use super::{ForwardRenderer, HDR_FORMAT};
use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::bounds::Frustum;
use crate::render::buffer_desc;
use crate::render::clouds::CloudParams;
use crate::render::clouds::CLOUD_SHADOW_FORMAT;
use crate::render::ssao::AO_FORMAT;
use crate::render::tonemap::TonemapPass;
use crate::scene::camera::OrbitCamera;
use crate::scene::CpuLight;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct FrameUniforms {
    view_proj: [[f32; 4]; 4],
    light_space: [[f32; 4]; 4],
    light_space_1: [[f32; 4]; 4],
    light_space_2: [[f32; 4]; 4],
    light_dir_ambient: [f32; 4],
    light_color_intensity: [f32; 4],
    camera_position: [f32; 4],
    cascade_splits: [f32; 4],
    /// x: cascades (0 = off), y: PCF radius, z: strength, w: punctual cubes drawn.
    shadow_params: [f32; 4],
    shadow_view_dir: [f32; 4],
    /// xyz: per cascade; w: the tangent of the sun's angular radius, 0 for a hard sun.
    shadow_bias_scale: [f32; 4],
    /// x: SSAO strength, 0 on a frame without it; y: the depth of a point infinitely far away; z: 1 with
    /// contact shadows; w: the textures' level bias.
    ambient_occlusion: [f32; 4],
    /// x: 1 while the clouds shadow the sun, so binding 2 holds this frame's bake.
    cloud_shadow_gate: [f32; 4],
    /// The clouds as the cloud march packs them, which `cloud_unpack` reads in the shader.
    cloud_params: CloudParams,
    fog: FogParams,
    /// x: the debug view's value, y: how far the depth view reaches.
    debug_view: [f32; 4],
    /// x, y: 1 while rays find the sun's share of the light, and the sky's; z: the picture's width.
    traced_shares: [f32; 4],
    /// The view's axes in the world; w: 1 with bent normals.
    view_right: [f32; 4],
    view_up: [f32; 4],
    view_back: [f32; 4],
}

/// Group 2 of the forward and shadow layouts: the per-frame uniforms, SSAO's targets, the cloud-shadow map, the fog's
/// volume, the traced shares and the picture behind the glass.
/// With it the forward, the lighting and the reflections pipelines have all 16 textures that WebGPU grants a stage.
pub(super) struct FrameBinding {
    /// Read only to build the forward and shadow pipeline layouts.
    pub(super) layout: wgpu::BindGroupLayout,
    pub(super) uniform_buffer: wgpu::Buffer,
    /// What a frame without SSAO binds, its strength then zero.
    no_occlusion: wgpu::TextureView,
    /// What a frame without traced shares binds, and never reads.
    no_shares: wgpu::Buffer,
    /// What a frame without glass binds, which nothing reads then.
    nothing_behind: wgpu::TextureView,
    pub(super) bind_group: wgpu::BindGroup,
}

impl FrameBinding {
    /// `fog` is bound until the first [`Self::bind_inputs`], and never read before it.
    pub(super) fn new(device: &wgpu::Device, fog: &wgpu::TextureView) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame_bind_group_layout"),
            entries: &[
                bind_layout::uniform(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
                bind_layout::texture_2d(1, wgpu::ShaderStages::FRAGMENT, true),
                // r32float, which core WebGPU does not filter: the shader blends its four texels itself.
                bind_layout::texture_2d(2, wgpu::ShaderStages::FRAGMENT, false),
                bind_layout::texture(
                    3,
                    wgpu::ShaderStages::FRAGMENT,
                    wgpu::TextureSampleType::Float { filterable: true },
                    wgpu::TextureViewDimension::D3,
                    false,
                ),
                bind_layout::storage_buffer(4, wgpu::ShaderStages::FRAGMENT, true),
                bind_layout::texture_2d(5, wgpu::ShaderStages::FRAGMENT, true),
                bind_layout::texture_2d(6, wgpu::ShaderStages::FRAGMENT, true),
            ],
        });
        let uniform_buffer = buffer_desc::uniform(
            device,
            "frame_uniforms",
            std::mem::size_of::<FrameUniforms>() as wgpu::BufferAddress,
        );
        let no_occlusion = placeholder(device, "frame_occlusion_placeholder", AO_FORMAT);
        let no_shares = buffer_desc::storage_dst(device, "frame_shares_placeholder", 8);
        let no_cloud_shadow = placeholder(
            device,
            "frame_cloud_shadow_placeholder",
            CLOUD_SHADOW_FORMAT,
        );
        let nothing_behind = placeholder(device, "frame_scene_behind_placeholder", HDR_FORMAT);
        let bind_group = frame_bind_group(
            device,
            &layout,
            [&uniform_buffer, &no_shares],
            [
                &no_occlusion,
                &no_cloud_shadow,
                fog,
                &no_occlusion,
                &nothing_behind,
            ],
        );
        Self {
            layout,
            uniform_buffer,
            no_occlusion,
            no_shares,
            nothing_behind,
            bind_group,
        }
    }

    /// Binds SSAO's `occlusion` and hidden `way` and the picture `behind` the glass, the pool's this frame, and the traced
    /// `shares`, or the placeholder for any of them, the cloud-shadow map and the fog's volume.
    pub(super) fn bind_inputs(
        &mut self,
        device: &wgpu::Device,
        [occlusion, way, behind]: [Option<&wgpu::TextureView>; 3],
        shares: Option<&wgpu::Buffer>,
        cloud_shadow: &wgpu::TextureView,
        fog: &wgpu::TextureView,
    ) {
        self.bind_group = frame_bind_group(
            device,
            &self.layout,
            [&self.uniform_buffer, shares.unwrap_or(&self.no_shares)],
            [
                occlusion.unwrap_or(&self.no_occlusion),
                cloud_shadow,
                fog,
                way.unwrap_or(&self.no_occlusion),
                behind.unwrap_or(&self.nothing_behind),
            ],
        );
    }
}

fn frame_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    [uniform_buffer, shares]: [&wgpu::Buffer; 2],
    [occlusion, cloud_shadow, fog, way, behind]: [&wgpu::TextureView; 5],
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("frame_bind_group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(occlusion),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(cloud_shadow),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(fog),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: shares.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::TextureView(way),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: wgpu::BindingResource::TextureView(behind),
            },
        ],
    })
}

/// What every pass of one frame reads from the camera and the scene targets' size.
pub(super) struct FrameView {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) view_proj: Mat4,
    /// The two factors of `view_proj`, which the light binning bounds spheres in; the projection with the frame's jitter.
    pub(super) view: Mat4,
    pub(super) projection: Mat4,
    /// `projection` without the jitter.
    pub(super) lens: Mat4,
    /// `view_proj` without the jitter.
    pub(super) steady_view_proj: Mat4,
    /// `view_proj`, or the view the debug lines hold in its place: what `frustum` and the draw cull are of.
    pub(super) culling: Mat4,
    pub(super) frustum: Frustum,
    pub(super) eye: Vec3,
    /// What the levels of detail are picked by; `None` draws every mesh in full.
    pub(super) lod: Option<LodView>,
    pub(super) fog: FogParams,
}

impl ForwardRenderer {
    /// The Sun takes the direction and colour of the light [`crate::scene::CpuScene::take_sun`] found and keeps its intensity: glTF
    /// gives lux, the renderer no exposure for it.
    pub fn adopt_sun(&mut self, sun: &CpuLight) {
        let toward = -Vec3::from_array(sun.direction);
        self.light_dir_ambient = toward.extend(self.light_dir_ambient.w);
        self.light_color_intensity =
            Vec3::from_array(sun.color).extend(self.light_color_intensity.w);
    }

    /// Everything the passes read, written before the frame's encoder exists, and the frame's graph.
    pub(super) fn prepare_frame(
        &mut self,
        gpu: &GpuContext,
        tonemap: &mut TonemapPass,
        (scene, output): ((u32, u32), (u32, u32)),
        camera: &OrbitCamera,
    ) -> (FrameView, FramePlan) {
        let (width, height) = (scene.0.max(1), scene.1.max(1));
        let output = (output.0.max(1), output.1.max(1));
        self.sync_shadow_map(&gpu.device);
        self.update_computed_sky(gpu);
        self.apply_model_transform(gpu);
        self.apply_scene_edits(gpu);
        self.update_sky_visibility(gpu);
        // Before the plan: whether the noise still has to be filled decides its row.
        self.ensure_cloud_march(gpu);
        self.ensure_fog_volume(gpu);
        self.collect_moves();
        let plan = self.plan_frame(gpu, tonemap.output_format(), ((width, height), output));
        self.prepare_traced();
        self.prepare_traced_shares(gpu, plan.runs(FramePass::TracedOcclusion));
        self.prepare_clouds(gpu);
        self.rebuild_post_inputs(gpu);
        self.bind_tonemap_inputs(gpu, tonemap);
        self.prepare_fxaa(gpu, tonemap);
        self.write_post_settings(gpu, tonemap);
        self.write_ibl_uniforms(gpu);

        self.update_joint_matrices(gpu);
        self.apply_morph_targets(gpu);
        self.ensure_mirrored_pipelines(&gpu.device);
        self.prepare_wireframe(gpu);
        self.reset_culling_on_mode_change();

        let view = self.prepare_view(gpu, camera, width, height);
        // Before any pass records: a finer level swaps views in the primitives' bind groups.
        self.stream_textures(gpu, &view);
        if plan.runs(FramePass::DrawCull) {
            self.prepare_draw_cull(gpu, &view);
        }
        if plan.runs(FramePass::GBuffer) {
            self.prepare_deferred(gpu, &view);
        }
        self.write_sky_uniforms(gpu, &view);
        self.prepare_punctual_shadows(gpu);
        self.bin_lights(&view);
        self.write_frame_uniforms(gpu, &view);
        self.prepare_debug_lines(gpu, &view);
        self.write_light_grid(gpu);
        self.write_dirty_prim_uniforms(gpu);
        self.write_temporal(gpu, &view);
        self.prepare_particles(gpu, &view);
        (view, plan)
    }

    /// The camera's view for this frame, plus the SSAO projection and the cascade fit it drives.
    fn prepare_view(
        &mut self,
        gpu: &GpuContext,
        camera: &OrbitCamera,
        width: u32,
        height: u32,
    ) -> FrameView {
        let aspect = width as f32 / height as f32;
        let view = camera.view();
        let lens = camera.projection(aspect);
        let projection =
            self.begin_temporal(view, lens, ((width, height), self.targets.output_size));
        let view_proj = projection * view;
        let culling = self.culling_view(view_proj);
        let frustum = Frustum::from_view_proj(&culling);
        let sun = view.transform_vector3(self.light_dir_ambient.truncate());
        let sun = sun.normalize_or_zero().extend(self.contact_reach());
        self.post
            .ssao
            .write_uniforms(&gpu.queue, projection, self.ssao_radius, sun);
        self.update_cascades(camera, aspect);
        FrameView {
            width,
            height,
            view_proj,
            view,
            projection,
            lens,
            steady_view_proj: lens * view,
            culling,
            frustum,
            eye: camera.eye(),
            // The lens without the frame's jitter, or a level at its limit would flicker with it.
            lod: self
                .lod_enabled
                .then(|| LodView::new(camera.eye(), lens.y_axis.y, height)),
            fog: self.fog_params(camera, lens),
        }
    }

    /// The tangent of the sun's angular radius, which every shadow it casts softens by.
    pub(super) fn sun_tan_radius(&self) -> f32 {
        sun::tan_radius(self.sun_angular_size)
    }

    /// Per-frame data: write ONCE, shared by every primitive via @group(2).
    fn write_frame_uniforms(&mut self, gpu: &GpuContext, view: &FrameView) {
        let cascades = &self.shadow.cascade_matrices;
        let eye = view.eye;
        let shadows = self.shadows.sanitized();
        let [bias_0, bias_1, bias_2] = self.shadow.bias_scales;
        let traced = self.traced_shares();
        // 0 is a sun without a size, whose edges the PCF square alone softens.
        let edge_spread = if shadows.soft_edges {
            self.sun_tan_radius()
        } else {
            0.0
        };
        let bent = f32::from(u8::from(self.frame_bent_normals()));
        let axis = |row: usize| view.view.row(row).truncate();
        let frame_uniforms = FrameUniforms {
            view_proj: view.view_proj.to_cols_array_2d(),
            light_space: cascades[0].to_cols_array_2d(),
            light_space_1: cascades[1].to_cols_array_2d(),
            light_space_2: cascades[2].to_cols_array_2d(),
            light_dir_ambient: self.light_dir_ambient.to_array(),
            light_color_intensity: self.sun_light().to_array(),
            camera_position: [eye.x, eye.y, eye.z, self.lights.punctual_count as f32],
            cascade_splits: [
                self.shadow.cascade_splits[0],
                self.shadow.cascade_splits[1],
                self.lights.tile_counts.0 as f32,
                self.lights.tile_counts.1 as f32,
            ],
            shadow_params: [
                self.shadows.active_cascades() as f32,
                shadows.pcf_radius as f32,
                shadows.strength,
                self.punctual_shadow_cubes() as f32,
            ],
            shadow_view_dir: self.shadow.view_dir.extend(0.0).to_array(),
            shadow_bias_scale: [bias_0, bias_1, bias_2, edge_spread],
            ambient_occlusion: [
                self.frame_ssao_strength(),
                lens::depth_at_infinity(&view.projection),
                f32::from(u8::from(self.contact_reach() > 0.0)),
                self.mip_bias(),
            ],
            cloud_shadow_gate: [f32::from(u8::from(self.cloud_shadow_gate())), 0.0, 0.0, 0.0],
            cloud_params: self.clouds.params_at(self.cloud_time_seconds),
            fog: view.fog,
            debug_view: self.debug_uniforms(view),
            traced_shares: [
                f32::from(u8::from(traced.sun)),
                f32::from(u8::from(traced.sky)),
                view.width as f32,
                0.0,
            ],
            view_right: axis(0).extend(bent).to_array(),
            view_up: axis(1).extend(0.0).to_array(),
            view_back: axis(2).extend(0.0).to_array(),
        };
        gpu.queue.write_buffer(
            &self.frame.uniform_buffer,
            0,
            bytemuck::bytes_of(&frame_uniforms),
        );
    }

    /// What the shaders draw this frame's debug view from.
    fn debug_uniforms(&self, view: &FrameView) -> [f32; 4] {
        [
            f32::from(self.debug_view.value()),
            depth_reach(view.eye, self.shadow.view_dir, self.scene_bounds),
            0.0,
            0.0,
        ]
    }

    /// Re-uploads the uniforms of every primitive whose model or material moved.
    fn write_dirty_prim_uniforms(&mut self, gpu: &GpuContext) {
        for prim in &mut self.primitives {
            if !prim.uniforms_dirty {
                continue;
            }
            gpu.queue.write_buffer(
                &prim.uniform_buffer,
                0,
                bytemuck::bytes_of(&prim.uniforms()),
            );
            prim.uniforms_dirty = false;
        }
    }

    /// Resolves the timestamps, submits the frame and starts its non-blocking readbacks.
    pub(super) fn finish_frame(&mut self, gpu: &GpuContext, mut encoder: wgpu::CommandEncoder) {
        // In the frame's encoder: a second submit would serialise against the frame it measures.
        self.gpu_timing.resolve(&mut encoder);
        self.post
            .histogram
            .record_exposure(&mut encoder, self.auto_exposure);
        gpu.queue.submit(Some(encoder.finish()));
        self.gpu_timing.end_frame(&gpu.device);
        self.post.histogram.end_frame(&gpu.device);
        self.culling.draw_cull.end_frame(&gpu.device);
        self.apply_draw_stats();
        // Non-blocking, and only diagnostics: the next frame's draw cull reads the measurements on the GPU.
        self.culling.occlusion.end_frame(&gpu.device);
        // The culling paths are exclusive, so only the enabled one has readbacks in flight.
        if self.gpu_culling_enabled {
            if let Some(gpu_cull) = self.culling.gpu_culling.as_mut() {
                gpu_cull.end_frame(&gpu.device);
            }
        }
    }
}

#[cfg(test)]
mod wgsl_layout {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn frame_uniforms_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(FrameUniforms {
                view_proj,
                light_space,
                light_space_1,
                light_space_2,
                light_dir_ambient,
                light_color_intensity,
                camera_position,
                cascade_splits,
                shadow_params,
                shadow_view_dir,
                shadow_bias_scale,
                ambient_occlusion,
                cloud_shadow_gate,
                cloud_params,
                fog,
                debug_view,
                traced_shares,
                view_right,
                view_up,
                view_back
            }),
            &wgsl("forward.wgsl"),
            "FrameUniforms_std140_0",
        );
    }
}
