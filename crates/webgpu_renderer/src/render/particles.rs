//! The GPU particles' pipelines, buffers and commands: one step for every slot, the sort, and one indirect draw.

use bytemuck::{Pod, Zeroable};
use kataglyphis_render_core::particles::{
    sort_steps, ParticleFrame, ParticleStep, SortUniforms, PARTICLE_WORKGROUP,
};

use crate::context::GpuContext;
use crate::render::bind_layout;
use crate::render::buffer_desc;
use crate::render::forward::HDR_FORMAT;
use crate::render::gpu_timing::PassScope;
use crate::render::pipeline_desc;

/// The sprite's four corners, then the instances the simulation counts, from the first vertex and instance on.
const NOBODY_DRAWN: [u32; 4] = [4, 0, 0, 0];
const KEY_AND_SLOT_BYTES: u64 = 8;
const SORT_UNIFORM_BYTES: u64 = std::mem::size_of::<SortUniforms>() as u64;

/// `particle_frame.slang`'s struct of this name: one slot.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Particle {
    pub position: [f32; 3],
    pub age: f32,
    pub velocity: [f32; 3],
    /// 0 where nobody was born yet.
    pub life: f32,
}

impl Particle {
    pub fn is_alive(&self) -> bool {
        self.age < self.life
    }
}

/// The WGSL the pipelines are built from.
#[derive(Clone, Copy)]
pub struct ParticleSources<'a> {
    pub simulate: &'a str,
    pub sprites: &'a str,
}

impl ParticleSources<'static> {
    /// From the WGSL this crate was built with.
    pub fn shipped() -> Self {
        Self {
            simulate: include_str!("../shaders/particles_simulate.wgsl"),
            sprites: include_str!("../shaders/particles_sprites.wgsl"),
        }
    }
}

pub struct ParticlePipelines {
    simulate_layout: wgpu::BindGroupLayout,
    simulate: wgpu::ComputePipeline,
    sort: wgpu::ComputePipeline,
    sort_local: wgpu::ComputePipeline,
    sprite_layout: wgpu::BindGroupLayout,
    sprites: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
}

impl ParticlePipelines {
    pub fn new(device: &wgpu::Device, sources: ParticleSources<'_>) -> Self {
        let simulate_layout = simulate_layout(device);
        let layout = pipeline_desc::single_layout(device, "particle_simulate", &simulate_layout);
        let module = shader(device, "particle_simulate_shader", sources.simulate);
        let kernel = |entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&layout),
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let sprite_layout = sprite_layout(device);
        Self {
            simulate: kernel("cs_simulate"),
            sort: kernel("cs_sort"),
            sort_local: kernel("cs_sort_local"),
            simulate_layout,
            sprites: sprite_pipeline(device, &sprite_layout, sources.sprites),
            sprite_layout,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("particle_fog_sampler"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
        }
    }
}

fn shader(device: &wgpu::Device, label: &str, wgsl: &str) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    })
}

fn simulate_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let compute = wgpu::ShaderStages::COMPUTE;
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("particle_simulate_bind_group_layout"),
        entries: &[
            bind_layout::uniform(0, compute),
            bind_layout::storage_buffer(1, compute, false),
            bind_layout::storage_buffer(2, compute, false),
            bind_layout::storage_buffer(3, compute, false),
            bind_layout::dynamic_uniform(4, compute, SORT_UNIFORM_BYTES),
        ],
    })
}

fn sprite_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let (vertex, fragment) = (wgpu::ShaderStages::VERTEX, wgpu::ShaderStages::FRAGMENT);
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("particle_sprite_bind_group_layout"),
        entries: &[
            bind_layout::uniform(0, vertex | fragment),
            bind_layout::storage_buffer(1, vertex, true),
            bind_layout::storage_buffer(2, vertex, true),
            bind_layout::texture_2d(3, fragment, false),
            bind_layout::texture(
                4,
                vertex,
                wgpu::TextureSampleType::Float { filterable: true },
                wgpu::TextureViewDimension::D3,
                false,
            ),
            bind_layout::sampler(5, vertex, wgpu::SamplerBindingType::Filtering),
        ],
    })
}

fn sprite_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    wgsl: &str,
) -> wgpu::RenderPipeline {
    let module = shader(device, "particle_sprite_shader", wgsl);
    let layout = pipeline_desc::single_layout(device, "particle_sprites", layout);
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("particle_sprite_pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: HDR_FORMAT,
                blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                // A temporal mean's alpha counts its frames.
                write_mask: wgpu::ColorWrites::COLOR,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        // The sprites compare the scene's depth themselves, for their soft edges.
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

/// What the sprites read of the frame beside their own buffers.
pub struct SpriteInputs<'a> {
    pub picture: &'a wgpu::TextureView,
    pub depth: &'a wgpu::TextureView,
    pub fog_volume: &'a wgpu::TextureView,
}

/// One layout of emitters' buffers; a new one holds nobody.
pub struct ParticlePool {
    frame: wgpu::Buffer,
    pub(crate) slots: wgpu::Buffer,
    pub(crate) order: wgpu::Buffer,
    pub(crate) draw_args: wgpu::Buffer,
    /// Every dispatch of the sort, each at its own dynamic offset.
    sort_uniforms: wgpu::Buffer,
    sort_stride: u32,
    sort: Vec<SortUniforms>,
    places: u32,
}

impl ParticlePool {
    pub fn new(gpu: &GpuContext, step: &ParticleStep) -> Self {
        let device = &gpu.device;
        let places = step.places();
        let sort = sort_steps(places);
        let sort_stride = device
            .limits()
            .min_uniform_buffer_offset_alignment
            .max(SORT_UNIFORM_BYTES as u32);
        let sort_uniforms = buffer_desc::uniform(
            device,
            "particle_sort_uniforms",
            u64::from(sort_stride) * sort.len() as u64,
        );
        for (index, uniforms) in sort.iter().enumerate() {
            let at = u64::from(sort_stride) * index as u64;
            gpu.queue
                .write_buffer(&sort_uniforms, at, bytemuck::bytes_of(uniforms));
        }
        let slot_bytes = u64::from(step.slots) * std::mem::size_of::<Particle>() as u64;
        Self {
            frame: buffer_desc::uniform(
                device,
                "particle_frame",
                std::mem::size_of::<ParticleFrame>() as u64,
            ),
            slots: buffer_desc::storage_src(device, "particle_slots", slot_bytes),
            order: buffer_desc::storage_src(
                device,
                "particle_order",
                u64::from(places) * KEY_AND_SLOT_BYTES,
            ),
            draw_args: buffer_desc::indirect_args_dst(
                device,
                "particle_draw_args",
                std::mem::size_of_val(&NOBODY_DRAWN) as u64,
            ),
            sort_uniforms,
            sort_stride,
            sort,
            places,
        }
    }

    /// Bytes of the buffers.
    pub fn bytes(&self) -> u64 {
        [
            &self.frame,
            &self.slots,
            &self.order,
            &self.draw_args,
            &self.sort_uniforms,
        ]
        .map(wgpu::Buffer::size)
        .iter()
        .sum()
    }

    /// This frame's uniforms, and a draw of nobody for the simulation to count into.
    pub fn write(&self, queue: &wgpu::Queue, frame: &ParticleFrame) {
        queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(frame));
        queue.write_buffer(&self.draw_args, 0, bytemuck::cast_slice(&NOBODY_DRAWN));
    }

    /// The step, the sort and the sprites over `inputs.picture`.
    pub fn encode(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        (pipelines, scope): (&ParticlePipelines, PassScope<'_>),
        inputs: &SpriteInputs<'_>,
    ) {
        self.encode_simulation(device, encoder, pipelines, scope);
        let group = self.sprite_group(device, pipelines, inputs);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("particle_sprites"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: inputs.picture,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: None,
            timestamp_writes: scope.render_writes(1, 2),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipelines.sprites);
        pass.set_bind_group(0, &group, &[]);
        pass.draw_indirect(&self.draw_args, 0);
    }

    fn encode_simulation(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        pipelines: &ParticlePipelines,
        scope: PassScope<'_>,
    ) {
        let step = wgpu::BufferBinding {
            buffer: &self.sort_uniforms,
            offset: 0,
            size: wgpu::BufferSize::new(SORT_UNIFORM_BYTES),
        };
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("particle_simulate_bind_group"),
            layout: &pipelines.simulate_layout,
            entries: &[
                entry(0, self.frame.as_entire_binding()),
                entry(1, self.slots.as_entire_binding()),
                entry(2, self.order.as_entire_binding()),
                entry(3, self.draw_args.as_entire_binding()),
                entry(4, wgpu::BindingResource::Buffer(step)),
            ],
        });
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("particle_simulation"),
            timestamp_writes: scope.compute_writes(0, 2),
        });
        pass.set_pipeline(&pipelines.simulate);
        pass.set_bind_group(0, &group, &[0]);
        pass.dispatch_workgroups(self.places / PARTICLE_WORKGROUP, 1, 1);
        for (index, step) in self.sort.iter().enumerate() {
            pass.set_pipeline(if step.is_local() {
                &pipelines.sort_local
            } else {
                &pipelines.sort
            });
            pass.set_bind_group(0, &group, &[self.sort_stride * index as u32]);
            pass.dispatch_workgroups(step.workgroups(self.places), 1, 1);
        }
    }

    /// Made anew each frame: the picture, its depth and the fog's volume are replaced elsewhere.
    fn sprite_group(
        &self,
        device: &wgpu::Device,
        pipelines: &ParticlePipelines,
        inputs: &SpriteInputs<'_>,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("particle_sprite_bind_group"),
            layout: &pipelines.sprite_layout,
            entries: &[
                entry(0, self.frame.as_entire_binding()),
                entry(1, self.slots.as_entire_binding()),
                entry(2, self.order.as_entire_binding()),
                entry(3, wgpu::BindingResource::TextureView(inputs.depth)),
                entry(4, wgpu::BindingResource::TextureView(inputs.fog_volume)),
                entry(5, wgpu::BindingResource::Sampler(&pipelines.sampler)),
            ],
        })
    }
}

fn entry(binding: u32, resource: wgpu::BindingResource<'_>) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource }
}

#[cfg(test)]
mod tests {
    use kataglyphis_render_core::particles::ParticleEmitter;

    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn the_particle_structs_match_their_wgsl() {
        let frame = pod_layout!(ParticleFrame {
            view_proj,
            right,
            up,
            lens,
            picture,
            counts,
            emitters,
            fog
        });
        let emitter = pod_layout!(ParticleEmitter {
            place,
            aim,
            pace,
            pull,
            color_start,
            color_end,
            look,
            births_age,
            births,
            traits
        });
        let slot = pod_layout!(Particle {
            position,
            age,
            velocity,
            life
        });
        for file in ["particles_simulate.wgsl", "particles_sprites.wgsl"] {
            let wgsl = wgsl(file);
            assert_matches_wgsl(&frame, &wgsl, "ParticleFrame_std140_0");
            assert_matches_wgsl(&emitter, &wgsl, "ParticleEmitter_std140_0");
            assert_matches_wgsl(&slot, &wgsl, "Particle_std430_0");
        }
        let step = pod_layout!(SortUniforms {
            half_block,
            flip,
            whole,
            _pad
        });
        assert_matches_wgsl(&step, &wgsl("particles_simulate.wgsl"), "SortStep_std140_0");
    }
}
