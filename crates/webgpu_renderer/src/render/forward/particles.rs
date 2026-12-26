//! The scene's particles in the frame: their clock, their buffers while there is an emitter, and the row that draws them.

use glam::UVec2;
use kataglyphis_render_core::particles::{ParticleClock, ParticleFrame, ParticleView};

use super::frame::FrameView;
use super::readback::read_buffer;
use super::ForwardRenderer;
use crate::context::GpuContext;
use crate::render::gpu_timing::TimedPass;
use crate::render::graph::Resource;
use crate::render::particles::{
    Particle, ParticlePipelines, ParticlePool, ParticleSources, SpriteInputs,
};

#[derive(Default)]
pub(super) struct ParticlePass {
    /// Compiled by the first frame with an emitter, or by a shader reload.
    pipelines: Option<ParticlePipelines>,
    /// There while there is an emitter.
    pool: Option<ParticlePool>,
    clock: ParticleClock,
}

impl ParticlePass {
    /// A shader reload's pipelines; the living go on.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn replace_pipelines(&mut self, pipelines: ParticlePipelines) {
        self.pipelines = Some(pipelines);
    }
}

impl ForwardRenderer {
    /// `step_s` seconds later on the particles' clock, which the next frame simulates as one step; paused, none.
    pub fn advance_particles(&mut self, step_s: f32) {
        self.step_particles(self.particles.clock_step(step_s));
    }

    /// The same past [`Self::particles`]' own clock: a paused one moves on by `step_s`.
    pub fn step_particles(&mut self, step_s: f32) {
        self.particle_pass.clock.advance(step_s);
    }

    /// Everybody is gone, and the births begin with the first one again.
    pub fn restart_particles(&mut self) {
        self.particle_pass.clock.restart();
    }

    /// Whether this frame draws particles.
    pub(super) fn shows_particles(&self) -> bool {
        !self.debug_view.is_on() && !self.particles.emitters.is_empty()
    }

    /// This frame's step and view; without an emitter it lets the buffers go.
    pub(super) fn prepare_particles(&mut self, gpu: &GpuContext, view: &FrameView) {
        if self.particles.emitters.is_empty() {
            self.particle_pass.pool = None;
            self.particle_pass.clock.restart();
            return;
        }
        if !self.shows_particles() {
            return;
        }
        let picture = if self.temporal_runs() {
            self.targets.output_size
        } else {
            self.targets.size
        };
        let pass = &mut self.particle_pass;
        pass.pipelines
            .get_or_insert_with(|| ParticlePipelines::new(&gpu.device, ParticleSources::shipped()));
        let step = pass.clock.take_step(&self.particles.emitters);
        if step.starts_over {
            pass.pool = None;
        }
        let frame = ParticleFrame::new(
            &step,
            &ParticleView {
                view: view.view,
                lens: view.lens,
                depth_lens: view.projection,
                picture: UVec2::from(picture),
                depth: UVec2::new(view.width, view.height),
                fog: view.fog,
            },
        );
        pass.pool
            .get_or_insert_with(|| ParticlePool::new(gpu, &step))
            .write(&gpu.queue, &frame);
    }

    /// The particles over the picture; the graph adds the row where [`Self::shows_particles`].
    pub(super) fn encode_particles(&self, gpu: &GpuContext, encoder: &mut wgpu::CommandEncoder) {
        let pass = &self.particle_pass;
        let (Some(pipelines), Some(pool)) = (&pass.pipelines, &pass.pool) else {
            log::error!("the particles' row ran on a frame that prepared none");
            return;
        };
        let scope = self.gpu_timing.scope(TimedPass::Particles);
        let inputs = SpriteInputs {
            picture: self.targets.picture(),
            depth: self.targets.view(Resource::Depth),
            fog_volume: self.fog_pass.view(),
        };
        pool.encode(&gpu.device, encoder, (pipelines, scope), &inputs);
    }

    /// Bytes of the particles' buffers; 0 without an emitter.
    #[doc(hidden)]
    pub fn particle_buffer_bytes(&self) -> u64 {
        let pool = self.particle_pass.pool.as_ref();
        pool.map_or(0, ParticlePool::bytes)
    }

    /// Every slot after the last frame, and how many sprites it drew.
    /// Stalls on a readback, so tests and diagnostics only.
    #[doc(hidden)]
    pub fn read_particles(&self, gpu: &GpuContext) -> anyhow::Result<(Vec<Particle>, u32)> {
        let Some(pool) = self.particle_pass.pool.as_ref() else {
            return Ok((Vec::new(), 0));
        };
        let slots = bytemuck::pod_collect_to_vec(&read_buffer(gpu, &pool.slots)?);
        let draw: Vec<u32> = bytemuck::pod_collect_to_vec(&read_buffer(gpu, &pool.draw_args)?);
        Ok((slots, draw[1]))
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use kataglyphis_render_core::particles::Emitter;

    use super::*;
    use crate::scene::camera::OrbitCamera;

    /// More slots than a workgroup sorts alone: every slot has its place, the living from the back, the dead at the end.
    #[test]
    fn the_order_holds_every_slot_once_and_the_living_from_the_back() {
        let Some(gpu) = GpuContext::headless_or_skip() else {
            return;
        };
        let mut renderer = ForwardRenderer::new(&gpu, 8, 8);
        let crowd = |seed| Emitter {
            rate: 900.0,
            budget: 3000,
            seed,
            ..Emitter::sparks(Vec3::ZERO, 1.0)
        };
        renderer.particles.emitters = vec![crowd(1), crowd(2)];
        renderer.advance_particles(1.3);
        let camera = OrbitCamera::default();
        renderer
            .render_to_pixels(&gpu, 8, 8, &camera)
            .expect("renders");
        let (slots, drawn) = renderer.read_particles(&gpu).expect("reads back");
        let pool = renderer.particle_pass.pool.as_ref().expect("a pool");
        let order: Vec<[u32; 2]> =
            bytemuck::pod_collect_to_vec(&read_buffer(&gpu, &pool.order).expect("reads back"));
        let mut places: Vec<u32> = order.iter().map(|[_, slot]| *slot).collect();
        let view = camera.view();
        let depths: Vec<f32> = places[..drawn as usize]
            .iter()
            .map(|&slot| &slots[slot as usize])
            .inspect(|particle| assert!(particle.is_alive()))
            .map(|particle| -view.transform_point3(particle.position.into()).z)
            .collect();
        assert!(drawn > 1000, "only {drawn} live");
        assert!(depths.is_sorted_by(|a, b| *a >= b - 1e-5));
        let alive = slots.iter().filter(|particle| particle.is_alive()).count();
        assert_eq!(alive, drawn as usize);
        places.sort_unstable();
        assert!(places.iter().copied().eq(0..8192), "6000 slots, padded");
    }
}
