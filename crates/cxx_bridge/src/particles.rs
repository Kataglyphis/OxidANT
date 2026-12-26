//! The GPU particles, in the C++ namespace `kataglyphis::oxidant::particles`: the emitters' presets and ranges, their
//! clock and births, the uniforms and the sort's steps, all `kataglyphis_render_core::particles`'.

use glam::{Mat4, UVec2, Vec3};
use kataglyphis_render_core::particles as core;

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::particles")]
pub mod ffi {
    /// `Emitter` field for field.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct Emitter {
        position: [f32; 3],
        radius: f32,
        direction: [f32; 3],
        cone_deg: f32,
        rate: f32,
        life: f32,
        life_spread: f32,
        speed: f32,
        speed_spread: f32,
        gravity: f32,
        drag: f32,
        /// At birth and at the end, as the colours and opacities below.
        size: [f32; 2],
        color_start: [f32; 3],
        color_end: [f32; 3],
        brightness: f32,
        opacity: [f32; 2],
        /// It adds its light; else it covers what is behind.
        additive: bool,
        lit: bool,
        softness: f32,
        budget: u32,
        seed: u32,
    }

    /// Both ends included.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ParticleRange {
        min: f32,
        max: f32,
    }

    /// The PARTICLES controls' ranges; the position's holds for each axis.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ParticleRanges {
        /// The most emitters a scene has.
        max_emitters: u32,
        position: ParticleRange,
        radius: ParticleRange,
        cone_deg: ParticleRange,
        rate: ParticleRange,
        life: ParticleRange,
        life_spread: ParticleRange,
        speed: ParticleRange,
        speed_spread: ParticleRange,
        gravity: ParticleRange,
        drag: ParticleRange,
        size: ParticleRange,
        brightness: ParticleRange,
        opacity: ParticleRange,
        softness: ParticleRange,
        clock: ParticleRange,
        min_budget: u32,
        max_budget: u32,
    }

    /// What the buffers and dispatches of a step are sized by.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ParticleStep {
        /// Every emitter's budget; 0 without an emitter.
        slots: u32,
        /// The places the sort works on.
        places: u32,
        /// The slots hold nobody of these emitters yet and must be zeroed.
        starts_over: bool,
    }

    /// `ParticleView` with both lenses in Vulkan's clip space, whose y counts down; matrices column by column.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct ParticleView {
        view: [f32; 16],
        /// Without temporal anti-aliasing's jitter.
        lens: [f32; 16],
        depth_lens: [f32; 16],
        picture: [u32; 2],
        depth: [u32; 2],
        /// `fog.slang`'s FogParams.
        fog: [f32; 52],
    }

    /// One dispatch of the sort: `simulate.slang`'s SortStep, and who runs it.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ParticleSort {
        half_block: u32,
        flip: u32,
        whole: u32,
        /// The kernel that works in a workgroup's memory runs it.
        local: bool,
        workgroups: u32,
    }

    extern "Rust" {
        fn particle_ranges() -> ParticleRanges;
        /// Glowing sparks that spray about `size` high from `at` and fall.
        fn particle_sparks(at: &[f32; 3], size: f32) -> Emitter;
        /// Grey smoke that rises from `at` and widens to more than `size`.
        fn particle_smoke(at: &[f32; 3], size: f32) -> Emitter;
        /// Births a second: the set rate, or what the budget has room for.
        fn particle_drawn_rate(emitter: &Emitter) -> f32;
        /// How much particle time `step_s` seconds are; none while paused.
        fn particle_clock_step(playing: bool, speed: f32, step_s: f32) -> f32;
        /// The bytes of `particle_frame.slang`'s ParticleFrame.
        fn particle_frame_bytes() -> usize;
        /// `sort_steps` of `ParticleStep::places`.
        fn particle_sort(places: u32) -> Vec<ParticleSort>;

        type ParticleClock;

        fn new_particle_clock() -> Box<ParticleClock>;
        /// The `waited_s` seconds since the last kept step as one step of `emitters`. It counts once it is kept, so a frame
        /// that is dropped takes the same one again.
        fn take_particle_step(
            self: &mut ParticleClock,
            emitters: &[Emitter],
            waited_s: f64,
        ) -> ParticleStep;
        /// The taken step's ParticleFrame as `seen`; empty before the first one.
        fn particle_frame(self: &ParticleClock, seen: &ParticleView) -> Vec<u8>;
        /// The taken step was drawn.
        fn keep_particle_step(self: &mut ParticleClock);
        /// The next step begins with nobody alive and the first birth's number.
        fn restart_particles(self: &mut ParticleClock);
    }
}

fn range(range: std::ops::RangeInclusive<f32>) -> ffi::ParticleRange {
    ffi::ParticleRange {
        min: *range.start(),
        max: *range.end(),
    }
}

pub fn particle_ranges() -> ffi::ParticleRanges {
    guarded(
        || ffi::ParticleRanges {
            max_emitters: core::MAX_EMITTERS as u32,
            position: range(core::POSITION_RANGE),
            radius: range(core::RADIUS_RANGE),
            cone_deg: range(core::CONE_RANGE),
            rate: range(core::RATE_RANGE),
            life: range(core::LIFE_RANGE),
            life_spread: range(core::LIFE_SPREAD_RANGE),
            speed: range(core::SPEED_RANGE),
            speed_spread: range(core::SPEED_SPREAD_RANGE),
            gravity: range(core::GRAVITY_RANGE),
            drag: range(core::DRAG_RANGE),
            size: range(core::SIZE_RANGE),
            brightness: range(core::BRIGHTNESS_RANGE),
            opacity: range(core::OPACITY_RANGE),
            softness: range(core::SOFTNESS_RANGE),
            clock: range(core::CLOCK_RANGE),
            min_budget: *core::BUDGET_RANGE.start(),
            max_budget: *core::BUDGET_RANGE.end(),
        },
        nothing,
    )
}

pub fn particle_sparks(at: &[f32; 3], size: f32) -> ffi::Emitter {
    guarded(
        || bridged(&core::Emitter::sparks((*at).into(), size)),
        nothing,
    )
}

pub fn particle_smoke(at: &[f32; 3], size: f32) -> ffi::Emitter {
    guarded(
        || bridged(&core::Emitter::smoke((*at).into(), size)),
        nothing,
    )
}

pub fn particle_drawn_rate(emitter: &ffi::Emitter) -> f32 {
    guarded(|| core_emitter(emitter).sanitized().drawn_rate(), nothing)
}

pub fn particle_clock_step(playing: bool, speed: f32, step_s: f32) -> f32 {
    guarded(
        || {
            let settings = core::ParticleSettings {
                playing,
                speed,
                ..Default::default()
            };
            settings.clock_step(step_s)
        },
        nothing,
    )
}

pub fn particle_frame_bytes() -> usize {
    guarded(std::mem::size_of::<core::ParticleFrame>, nothing)
}

pub fn particle_sort(places: u32) -> Vec<ffi::ParticleSort> {
    guarded(
        || {
            let sort = |step: &core::SortUniforms| ffi::ParticleSort {
                half_block: step.half_block,
                flip: step.flip,
                whole: step.whole,
                local: step.is_local(),
                workgroups: step.workgroups(places),
            };
            core::sort_steps(places).iter().map(sort).collect()
        },
        nothing,
    )
}

/// `render_core`'s clock, held by the C++ engine: as of the last kept step, and as the taken one leaves it.
#[derive(Default)]
pub struct ParticleClock {
    kept: core::ParticleClock,
    taken: Option<(core::ParticleClock, core::ParticleStep)>,
}

pub fn new_particle_clock() -> Box<ParticleClock> {
    guarded(Box::default, nothing)
}

impl ParticleClock {
    pub fn take_particle_step(
        &mut self,
        emitters: &[ffi::Emitter],
        waited_s: f64,
    ) -> ffi::ParticleStep {
        guarded(
            || {
                let emitters: Vec<core::Emitter> = emitters.iter().map(core_emitter).collect();
                let mut clock = self.kept.clone();
                clock.advance(waited_s as f32);
                let step = clock.take_step(&emitters);
                self.taken = Some((clock, step));
                ffi::ParticleStep {
                    slots: step.slots,
                    places: step.places(),
                    starts_over: step.starts_over,
                }
            },
            nothing,
        )
    }

    pub fn particle_frame(&self, seen: &ffi::ParticleView) -> Vec<u8> {
        guarded(
            || {
                let frame = |(_, step): &(core::ParticleClock, core::ParticleStep)| {
                    bytemuck::bytes_of(&vulkan_frame(step, seen)).to_vec()
                };
                self.taken.as_ref().map(frame).unwrap_or_default()
            },
            nothing,
        )
    }

    pub fn keep_particle_step(&mut self) {
        guarded(
            || {
                if let Some((clock, _)) = self.taken.take() {
                    self.kept = clock;
                }
            },
            nothing,
        );
    }

    pub fn restart_particles(&mut self) {
        guarded(|| *self = Self::default(), nothing);
    }
}

/// `render_core` counts clip space's y up, so the lenses go there turned and the finished matrix comes back.
fn vulkan_frame(step: &core::ParticleStep, seen: &ffi::ParticleView) -> core::ParticleFrame {
    let turned = Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0));
    let mut frame = core::ParticleFrame::new(
        step,
        &core::ParticleView {
            view: Mat4::from_cols_array(&seen.view),
            lens: turned * Mat4::from_cols_array(&seen.lens),
            depth_lens: turned * Mat4::from_cols_array(&seen.depth_lens),
            picture: UVec2::from_array(seen.picture),
            depth: UVec2::from_array(seen.depth),
            fog: bytemuck::pod_read_unaligned(bytemuck::cast_slice(&seen.fog)),
        },
    );
    frame.view_proj = (turned * Mat4::from_cols_array_2d(&frame.view_proj)).to_cols_array_2d();
    frame
}

fn bridged(emitter: &core::Emitter) -> ffi::Emitter {
    ffi::Emitter {
        position: emitter.position.to_array(),
        radius: emitter.radius,
        direction: emitter.direction.to_array(),
        cone_deg: emitter.cone_deg,
        rate: emitter.rate,
        life: emitter.life,
        life_spread: emitter.life_spread,
        speed: emitter.speed,
        speed_spread: emitter.speed_spread,
        gravity: emitter.gravity,
        drag: emitter.drag,
        size: emitter.size,
        color_start: emitter.color[0],
        color_end: emitter.color[1],
        brightness: emitter.brightness,
        opacity: emitter.opacity,
        additive: emitter.blend == core::ParticleBlend::Additive,
        lit: emitter.lit,
        softness: emitter.softness,
        budget: emitter.budget,
        seed: emitter.seed,
    }
}

fn core_emitter(emitter: &ffi::Emitter) -> core::Emitter {
    core::Emitter {
        position: emitter.position.into(),
        radius: emitter.radius,
        direction: emitter.direction.into(),
        cone_deg: emitter.cone_deg,
        rate: emitter.rate,
        life: emitter.life,
        life_spread: emitter.life_spread,
        speed: emitter.speed,
        speed_spread: emitter.speed_spread,
        gravity: emitter.gravity,
        drag: emitter.drag,
        size: emitter.size,
        color: [emitter.color_start, emitter.color_end],
        brightness: emitter.brightness,
        opacity: emitter.opacity,
        blend: if emitter.additive {
            core::ParticleBlend::Additive
        } else {
            core::ParticleBlend::Blended
        },
        lit: emitter.lit,
        softness: emitter.softness,
        budget: emitter.budget,
        seed: emitter.seed,
    }
}

#[cfg(test)]
mod tests {
    use kataglyphis_render_core::lens;
    use kataglyphis_render_core::viewport::SceneViewport;

    use super::*;

    fn seen(lens: Mat4, depth_lens: Mat4) -> ffi::ParticleView {
        ffi::ParticleView {
            view: Mat4::from_translation(Vec3::new(0.0, -1.0, -5.0)).to_cols_array(),
            lens: lens.to_cols_array(),
            depth_lens: depth_lens.to_cols_array(),
            picture: [200, 100],
            depth: [100, 50],
            fog: std::array::from_fn(|index| index as f32),
        }
    }

    #[test]
    fn an_emitter_crosses_and_comes_back_whole() {
        for preset in [
            core::Emitter::sparks(Vec3::ONE, 2.0),
            core::Emitter::smoke(Vec3::NEG_ONE, 0.5),
        ] {
            assert_eq!(core_emitter(&bridged(&preset)), preset);
        }
        let at = [1.0, 2.0, 3.0];
        let sparks = core::Emitter::sparks(at.into(), 2.0);
        assert_eq!(particle_sparks(&at, 2.0), bridged(&sparks));
        assert!(particle_sparks(&at, 2.0).additive);
        let smoke = core::Emitter::smoke(at.into(), 2.0);
        assert_eq!(particle_smoke(&at, 2.0), bridged(&smoke));
        let crowded = ffi::Emitter {
            rate: 1000.0,
            life: 2.0,
            life_spread: 0.5,
            budget: 300,
            ..particle_smoke(&at, 1.0)
        };
        assert_eq!(particle_drawn_rate(&crowded), 100.0);
    }

    #[test]
    fn the_ranges_and_the_clock_are_render_cores() {
        let ranges = particle_ranges();
        assert_eq!(ranges.max_emitters as usize, core::MAX_EMITTERS);
        assert_eq!(ranges.gravity.min..=ranges.gravity.max, core::GRAVITY_RANGE);
        assert_eq!(ranges.clock.min..=ranges.clock.max, core::CLOCK_RANGE);
        assert_eq!(
            ranges.min_budget..=ranges.max_budget,
            core::BUDGET_RANGE,
            "the slider's ends"
        );
        assert_eq!(particle_clock_step(true, 2.0, 0.5), 1.0);
        assert_eq!(particle_clock_step(false, 2.0, 0.5), 0.0);
    }

    #[test]
    fn a_step_counts_once_it_is_kept() {
        let sparks = [particle_sparks(&[0.0; 3], 1.0)];
        let mut clock = new_particle_clock();
        assert!(clock
            .particle_frame(&seen(Mat4::IDENTITY, Mat4::IDENTITY))
            .is_empty());
        let first = clock.take_particle_step(&sparks, 0.5);
        assert_eq!((first.slots, first.places), (1024, 1024));
        assert!(first.starts_over);
        let view = seen(Mat4::IDENTITY, Mat4::IDENTITY);
        let frame = clock.particle_frame(&view);
        // The frame was dropped, so the next one brings the same births.
        assert_eq!(clock.take_particle_step(&sparks, 0.5), first);
        assert_eq!(clock.particle_frame(&view), frame);
        clock.keep_particle_step();
        assert!(!clock.take_particle_step(&sparks, 0.5).starts_over);
        assert_ne!(clock.particle_frame(&view), frame);
        clock.restart_particles();
        assert_eq!(clock.take_particle_step(&sparks, 0.5), first);
        assert_eq!(clock.particle_frame(&view), frame);
        clock.restart_particles();
        // Nothing was taken, so nothing is kept.
        clock.keep_particle_step();
        assert!(clock.particle_frame(&view).is_empty());
    }

    #[test]
    fn the_frame_draws_into_a_clip_space_whose_y_counts_down() {
        let up = lens::perspective(50.0, 2.0, 0.1, 100.0, SceneViewport::FULL);
        let down = |lens: Mat4| Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0)) * lens;
        let mut jittered = down(up);
        jittered.z_axis.x += 0.02;
        jittered.z_axis.y += 0.04;
        let view = seen(down(up), jittered);
        let mut clock = new_particle_clock();
        clock.take_particle_step(&[particle_sparks(&[0.0; 3], 1.0)], 0.25);
        let bytes = clock.particle_frame(&view);
        assert_eq!(bytes.len(), particle_frame_bytes());
        let frame: core::ParticleFrame = bytemuck::pod_read_unaligned(&bytes);
        let expected = down(up) * Mat4::from_cols_array(&view.view);
        assert!(Mat4::from_cols_array_2d(&frame.view_proj).abs_diff_eq(expected, 1e-6));
        assert_eq!(frame.right[3], 0.25);
        // Both axes of uv count as this clip space does, and a jitter of the lens moves clip by minus the depth.
        assert!((frame.lens[2] + 0.01).abs() < 1e-6, "{:?}", frame.lens);
        assert!((frame.lens[3] + 0.02).abs() < 1e-6, "{:?}", frame.lens);
        assert_eq!(
            bytemuck::bytes_of(&frame.fog),
            bytemuck::cast_slice::<f32, u8>(&view.fog)
        );
        assert_eq!(frame.picture, [0.005, 0.01, 100.0, 50.0]);
    }

    #[test]
    fn the_sort_covers_every_place() {
        let steps = particle_sort(1024);
        assert_eq!(steps.len(), core::sort_steps(1024).len());
        assert!(steps[0].local && steps[0].whole == 1);
        assert_eq!(steps[0].workgroups, 1024 / core::SORT_LOCAL);
        let flip = steps.iter().find(|step| !step.local).expect("a wide step");
        assert_eq!((flip.half_block, flip.flip), (256, 1));
        assert_eq!(flip.workgroups, 512 / core::PARTICLE_WORKGROUP);
    }
}
