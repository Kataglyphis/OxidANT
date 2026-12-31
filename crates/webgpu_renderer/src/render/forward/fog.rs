//! Height fog: the numbers every pass that draws into the picture sees it with, and the volume that says how much of the
//! Sun's light reaches it.

use glam::Vec3;
use kataglyphis_assets::bounds::transform_aabb;
use kataglyphis_render_core::fog::{FogParams, FogView};
use kataglyphis_render_core::shader_limits::{FOG_COLUMNS, FOG_ROWS, FOG_SLICES, FOG_WORKGROUP};

use super::ForwardRenderer;
use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::gpu_timing::TimedPass;
use crate::render::tracer::RenderMode;
use crate::scene::camera::OrbitCamera;

/// One share a texel: core WebGPU lets a compute pass write few formats that a sampler also filters.
const FOG_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The pass that fills the volume, with the layouts of its groups 0, 1 and 2.
pub(super) struct FogPipeline {
    pipeline: wgpu::ComputePipeline,
    /// The cascades and their comparison sampler, at the lit passes' bindings.
    cascade_layout: wgpu::BindGroupLayout,
    /// The volume it writes.
    volume_layout: wgpu::BindGroupLayout,
    /// The lit passes' group 2 without the volume, which no pass may write and sample at once.
    frame_layout: wgpu::BindGroupLayout,
}

pub(super) struct FogPass {
    /// Compiled by the first frame that fills the volume, or by a shader reload.
    pipeline: Option<FogPipeline>,
    /// Made the first frame the fog is on, and kept.
    volume: Option<wgpu::TextureView>,
    /// What the passes bind until then, and never read: no fog is shadowed yet.
    placeholder: wgpu::TextureView,
    /// The scene's box at the last upload, which the fog lies in: no animation moves it.
    pub(super) rest_bounds: Option<(Vec3, Vec3)>,
}

impl FogPass {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        Self {
            pipeline: None,
            volume: None,
            placeholder: volume(device, "fog_placeholder", [1; 3]),
            rest_bounds: None,
        }
    }

    /// What the passes that draw into the picture bind.
    pub(super) fn view(&self) -> &wgpu::TextureView {
        self.volume.as_ref().unwrap_or(&self.placeholder)
    }

    /// A shader reload's pipeline; the next frame fills the volume with it.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn replace_pipeline(&mut self, pipeline: FogPipeline) {
        self.pipeline = Some(pipeline);
    }
}

fn volume(
    device: &wgpu::Device,
    label: &str,
    [columns, rows, slices]: [u32; 3],
) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        // TEXTURE_2D_SHAPE_OK: the 3D volume over the view.
        label: Some(label),
        size: wgpu::Extent3d {
            width: columns,
            height: rows,
            depth_or_array_layers: slices,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: FOG_FORMAT,
        usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

impl FogPipeline {
    /// `cs_fog_volume` of `wgsl`; a shader reload builds it inside its error scope.
    pub(super) fn new(device: &wgpu::Device, wgsl: &str) -> Self {
        let compute = wgpu::ShaderStages::COMPUTE;
        let cascade_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fog_cascade_bind_group_layout"),
            entries: &[
                bind_layout::texture(
                    1,
                    compute,
                    wgpu::TextureSampleType::Depth,
                    wgpu::TextureViewDimension::D2Array,
                    false,
                ),
                bind_layout::sampler(2, compute, wgpu::SamplerBindingType::Comparison),
            ],
        });
        let volume_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fog_volume_bind_group_layout"),
            entries: &[bind_layout::storage_texture(
                0,
                compute,
                wgpu::StorageTextureAccess::WriteOnly,
                FOG_FORMAT,
                wgpu::TextureViewDimension::D3,
            )],
        });
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fog_frame_bind_group_layout"),
            entries: &[
                bind_layout::uniform(0, compute),
                bind_layout::texture_2d(2, compute, false),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("fog_volume_pipeline_layout"),
            // Without a gap: Safari takes no layout that leaves a group out.
            bind_group_layouts: &[
                Some(&cascade_layout),
                Some(&volume_layout),
                Some(&frame_layout),
            ],
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fog_volume_shader"),
            source: wgpu::ShaderSource::Wgsl(wgsl.into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("fog_volume_pipeline"),
            layout: Some(&layout),
            module: &module,
            entry_point: Some("cs_fog_volume"),
            compilation_options: Default::default(),
            cache: None,
        });
        Self {
            pipeline,
            cascade_layout,
            volume_layout,
            frame_layout,
        }
    }

    /// From the WGSL this crate was built with.
    fn shipped(device: &wgpu::Device) -> Self {
        Self::new(device, include_str!("../../shaders/fog_volume.wgsl"))
    }
}

fn entry(binding: u32, resource: wgpu::BindingResource<'_>) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource }
}

impl ForwardRenderer {
    /// Whether something may shadow this frame's fog, so that the volume is filled; the path tracer asks its rays.
    pub(super) fn fog_is_shadowed(&self) -> bool {
        self.fog.enabled
            && !self.debug_view.is_on()
            && self.drawn_mode() != RenderMode::PathTraced
            && (self.shadows.active_cascades() > 0 || self.cloud_shadow_gate())
    }

    /// The fog as `camera` sees it through `projection`, after the cascades are fitted. Not the frame's own projection,
    /// which temporal anti-aliasing moves: the volume would waver, and the mean never hold.
    pub(super) fn fog_params(&self, camera: &OrbitCamera, projection: glam::Mat4) -> FogParams {
        let (sky, sun) = (self.cloud_ambient(), self.sun_light());
        self.fog.params(&FogView {
            bounds: self
                .fog_pass
                .rest_bounds
                .map(|(min, max)| transform_aabb(self.placed_root, min, max)),
            eye: camera.eye(),
            view: camera.view(),
            projection,
            reach: if self.fog_is_shadowed() {
                self.shadow.reach
            } else {
                0.0
            },
            // A traced shadow takes all of the light.
            shade: if self.drawn_mode().is_traced() {
                1.0
            } else {
                self.shadows.sanitized().strength
            },
            sky: [sky.top, sky.bottom],
            towards_sun: self.light_dir_ambient.truncate(),
            sun: sun.truncate() * sun.w,
            far_air: self.far_air(),
        })
    }

    /// Makes the volume the first frame the fog is on.
    pub(super) fn ensure_fog_volume(&mut self, gpu: &GpuContext) {
        if !self.fog.enabled || self.fog_pass.volume.is_some() {
            return;
        }
        let view = volume(
            &gpu.device,
            "fog_volume",
            [FOG_COLUMNS, FOG_ROWS, FOG_SLICES],
        );
        self.sky.set_fog_volume(&gpu.device, &view);
        self.fog_pass.volume = Some(view);
        // The lit passes' group 2 named the placeholder until now.
        self.post.rebuild_needed = true;
    }

    /// Fills the volume from this frame's cascades and clouds; the graph adds the row where [`Self::fog_is_shadowed`].
    pub(super) fn encode_fog_volume(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
    ) {
        let device = &gpu.device;
        let scope = self.gpu_timing.scope(TimedPass::FogVolume);
        let Some(volume) = self.fog_pass.volume.as_ref() else {
            return;
        };
        let pass = self
            .fog_pass
            .pipeline
            .get_or_insert_with(|| FogPipeline::shipped(device));
        // Made anew each frame: a new shadow map and the clouds' first one replace theirs elsewhere.
        let cascades = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fog_cascade_bind_group"),
            layout: &pass.cascade_layout,
            entries: &[
                entry(1, wgpu::BindingResource::TextureView(&self.shadow.view)),
                entry(2, wgpu::BindingResource::Sampler(&self.shadow.sampler)),
            ],
        });
        let target = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fog_volume_bind_group"),
            layout: &pass.volume_layout,
            entries: &[entry(0, wgpu::BindingResource::TextureView(volume))],
        });
        let frame = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fog_frame_bind_group"),
            layout: &pass.frame_layout,
            entries: &[
                entry(0, self.frame.uniform_buffer.as_entire_binding()),
                entry(
                    2,
                    wgpu::BindingResource::TextureView(self.cloud_pass.shadow_view()),
                ),
            ],
        });
        let mut compute = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("fog_volume_pass"),
            timestamp_writes: scope.compute_writes(0, 1),
        });
        compute.set_pipeline(&pass.pipeline);
        compute.set_bind_group(0, &cascades, &[]);
        compute.set_bind_group(1, &target, &[]);
        compute.set_bind_group(2, &frame, &[]);
        compute.dispatch_workgroups(FOG_COLUMNS / FOG_WORKGROUP, FOG_ROWS / FOG_WORKGROUP, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};
    use glam::{Vec2, Vec3};

    #[test]
    fn fog_params_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(FogParams {
                air,
                sky,
                eye,
                axis,
                corner,
                across,
                down,
                to_sun,
                sun,
                far_takes,
                far_molecules,
                far_haze,
                far_glow
            }),
            &wgsl("fog_volume.wgsl"),
            "FogParams_std140_0",
        );
    }

    /// The fog's box is the file's with its skins posed. A clip moves the scene's, which would let the fog breathe; the
    /// Model tab moves the fog with the scene.
    #[test]
    fn the_fog_lies_in_the_files_box_where_the_model_tab_puts_it() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        // A bar half a unit wide and two high, whose joints scale down positions stored as integers up to 16383.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets/skinned_bar_quantized.gltf");
        let bar = Vec3::new(0.5, 2.0, 0.5);
        let scene = crate::load_gltf(&path).expect("skinned_bar_quantized.gltf must load");
        let mut renderer = ForwardRenderer::new(&gpu, 16, 16);
        renderer.upload_scene(&gpu, &scene);
        renderer.fog.enabled = true;
        let camera = OrbitCamera::default();
        // The height of the fog's base and the size of its box.
        let lies = |renderer: &mut ForwardRenderer| {
            renderer
                .render_to_pixels(&gpu, 16, 16, &camera)
                .expect("the frame reads back");
            let [_, eye_height, thins, _] =
                renderer.fog_params(&camera, camera.projection(1.0)).air;
            Vec2::new(
                camera.eye().y - eye_height / thins,
                1.0 / (thins * renderer.fog.height),
            )
        };
        let still = lies(&mut renderer);
        assert!(
            still.distance(Vec2::new(0.0, bar.length())) < 0.01,
            "{still}"
        );
        let rests = renderer.scene_bounds;
        renderer.set_animation_time(1.0_f32);
        assert!(lies(&mut renderer).distance(still) < 1e-4);
        assert_ne!(renderer.scene_bounds, rests, "the clip rests");
        renderer.model_transform.position = Vec3::new(0.0, 3.0, 0.0);
        let moved = lies(&mut renderer);
        assert!(
            moved.distance(still + Vec2::new(3.0, 0.0)) < 1e-4,
            "{moved}"
        );
    }
}
