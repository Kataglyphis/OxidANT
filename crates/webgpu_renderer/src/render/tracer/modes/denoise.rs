//! The denoiser between the path tracer's accumulation and its resolve: `denoise_passes.slang`'s join, then its filter,
//! each pass reaching twice as far as the last, and one that settles between the two.

use kataglyphis_render_core::denoise::{DenoiseUniforms, DenoiseView, PASSES};

use super::passes::KERNEL_GROUP_SIZE;
use crate::context::GpuContext;
use crate::render::{bind_layout, buffer_desc, pipeline_desc};

/// What one frame denoises: a mean of `samples` from `view`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DenoiseFrame {
    pub view: DenoiseView,
    pub samples: u64,
}

/// The pipelines and the uniforms, a slot for each pass at the device's offset alignment.
pub struct Denoiser {
    layout: wgpu::BindGroupLayout,
    join: wgpu::ComputePipeline,
    filter: wgpu::ComputePipeline,
    uniforms: wgpu::Buffer,
    stride: u64,
}

/// One output's pictures: the two last views' light and surfaces, and the two lights the passes take turns in.
pub struct DenoiseTargets {
    /// By the picture of a view that is written, then by the light that is read.
    groups: [[wgpu::BindGroup; 2]; 2],
    light: wgpu::Buffer,
}

impl DenoiseTargets {
    /// The light the last pass wrote.
    pub fn light(&self) -> &wgpu::Buffer {
        &self.light
    }
}

impl Denoiser {
    pub fn new(device: &wgpu::Device, wgsl: &str) -> Self {
        let compute = wgpu::ShaderStages::COMPUTE;
        let size = std::mem::size_of::<DenoiseUniforms>() as u64;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("denoise_layout"),
            entries: &[
                bind_layout::dynamic_uniform(0, compute, size),
                bind_layout::storage_buffer(1, compute, true),
                bind_layout::storage_buffer(2, compute, true),
                bind_layout::storage_buffer(3, compute, false),
                bind_layout::storage_buffer(4, compute, true),
                bind_layout::storage_buffer(5, compute, false),
            ],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("denoise"),
            source: wgpu::ShaderSource::Wgsl(wgsl.into()),
        });
        let pipeline_layout =
            pipeline_desc::single_layout(device, "denoise_pipeline_layout", &layout);
        let pipeline = |entry_point: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry_point),
                layout: Some(&pipeline_layout),
                module: &module,
                entry_point: Some(entry_point),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            })
        };
        let stride = size.next_multiple_of(u64::from(
            device.limits().min_uniform_buffer_offset_alignment,
        ));
        Self {
            join: pipeline("cs_join"),
            filter: pipeline("cs_filter"),
            uniforms: buffer_desc::uniform(device, "denoise_uniforms", stride * PASSES as u64),
            layout,
            stride,
        }
    }

    /// Pictures for an output of `pixels` whose path tracer writes `traced`.
    pub fn targets(
        &self,
        device: &wgpu::Device,
        traced: &wgpu::Buffer,
        pixels: u64,
    ) -> DenoiseTargets {
        let storage = |label, bytes| buffer_desc::storage_src(device, label, pixels.max(1) * bytes);
        let views = [0, 1].map(|_| storage("denoise_view", 16));
        let lights = [0, 1].map(|_| storage("denoise_light", 8));
        let uniforms = wgpu::BufferBinding {
            buffer: &self.uniforms,
            offset: 0,
            size: wgpu::BufferSize::new(std::mem::size_of::<DenoiseUniforms>() as u64),
        };
        let group = |written: usize, from: usize| {
            let resources = [
                wgpu::BindingResource::Buffer(uniforms.clone()),
                traced.as_entire_binding(),
                views[1 - written].as_entire_binding(),
                views[written].as_entire_binding(),
                lights[from].as_entire_binding(),
                lights[1 - from].as_entire_binding(),
            ];
            let entries: Vec<_> = (0..)
                .zip(resources)
                .map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource })
                .collect();
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("denoise_group"),
                layout: &self.layout,
                entries: &entries,
            })
        };
        let groups = [0, 1].map(|written| [0, 1].map(|from| group(written, from)));
        let light = lights[(PASSES - 1) % 2].clone();
        DenoiseTargets { groups, light }
    }

    /// Records the join into the first light, then the other passes from one light into the other.
    pub fn encode(
        &self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        targets: &DenoiseTargets,
        size: (u32, u32),
        frame: &DenoiseFrame,
    ) {
        for pass in 0..PASSES {
            let uniforms = frame.view.uniforms(size, frame.samples, pass);
            gpu.queue.write_buffer(
                &self.uniforms,
                pass as u64 * self.stride,
                bytemuck::bytes_of(&uniforms),
            );
        }
        let groups = &targets.groups[frame.view.written()];
        let mut recorded = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("denoise"),
            timestamp_writes: None,
        });
        for pass in 0..PASSES {
            recorded.set_pipeline(if pass == 0 { &self.join } else { &self.filter });
            let offset = (pass as u64 * self.stride) as u32;
            recorded.set_bind_group(0, &groups[(pass + 1) % 2], &[offset]);
            recorded.dispatch_workgroups(
                size.0.div_ceil(KERNEL_GROUP_SIZE),
                size.1.div_ceil(KERNEL_GROUP_SIZE),
                1,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    #[test]
    fn denoise_uniforms_matches_its_wgsl() {
        assert_matches_wgsl(
            &pod_layout!(DenoiseUniforms {
                size,
                clip_to_world,
                last_world_to_clip,
                last_clip_to_world,
                last
            }),
            &wgsl("denoise_passes.wgsl"),
            "DenoiseFrame_std140_0",
        );
    }
}
