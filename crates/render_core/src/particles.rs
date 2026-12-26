//! GPU particles, for both renderers: the editors' emitters, how many births a step brings, and the numbers that
//! `shaders/particles/` simulates, sorts and draws them from. The CPU never sees a particle.

use std::ops::RangeInclusive;

use glam::{Mat4, UVec2, Vec2, Vec3};

use crate::clamp::{axes_within, within};
use crate::fog::FogParams;

/// `particle_frame.slang`'s PARTICLE_EMITTERS.
pub const MAX_EMITTERS: usize = 4;
/// `simulate.slang`'s SORT_LOCAL: how many places a workgroup sorts in its own memory.
pub const SORT_LOCAL: u32 = 256;
/// How many slots or comparisons a workgroup of the other two kernels takes.
pub const PARTICLE_WORKGROUP: u32 = 64;

pub const POSITION_RANGE: RangeInclusive<f32> = -1e6..=1e6;
pub const RADIUS_RANGE: RangeInclusive<f32> = 0.0..=100.0;
/// Half the cone's opening; 180 is every direction.
pub const CONE_RANGE: RangeInclusive<f32> = 0.0..=180.0;
/// Births a second, before the budget limits them.
pub const RATE_RANGE: RangeInclusive<f32> = 0.0..=5000.0;
pub const LIFE_RANGE: RangeInclusive<f32> = 0.05..=20.0;
/// The share a birth's life may lie above or below the set one.
pub const LIFE_SPREAD_RANGE: RangeInclusive<f32> = 0.0..=0.9;
pub const SPEED_RANGE: RangeInclusive<f32> = 0.0..=100.0;
pub const SPEED_SPREAD_RANGE: RangeInclusive<f32> = 0.0..=1.0;
/// Downwards; a negative one lifts.
pub const GRAVITY_RANGE: RangeInclusive<f32> = -50.0..=50.0;
pub const DRAG_RANGE: RangeInclusive<f32> = 0.0..=10.0;
pub const SIZE_RANGE: RangeInclusive<f32> = 0.001..=50.0;
pub const BRIGHTNESS_RANGE: RangeInclusive<f32> = 0.0..=100.0;
pub const OPACITY_RANGE: RangeInclusive<f32> = 0.0..=1.0;
pub const SOFTNESS_RANGE: RangeInclusive<f32> = 0.0..=20.0;
/// Slots an emitter owns; the most living at once.
pub const BUDGET_RANGE: RangeInclusive<u32> = 16..=16384;
/// The clock's speed, in particle seconds a second.
pub const CLOCK_RANGE: RangeInclusive<f32> = 0.0..=4.0;

/// How a sprite meets the picture behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleBlend {
    /// Covers it by its opacity.
    Blended,
    /// Adds its light.
    Additive,
}

/// One source of particles; lengths are in scene units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emitter {
    /// The middle of the ball births come from.
    pub position: Vec3,
    pub radius: f32,
    /// The axis of the cone they leave in, of any length; up where it has none.
    pub direction: Vec3,
    pub cone_deg: f32,
    pub rate: f32,
    pub life: f32,
    pub life_spread: f32,
    pub speed: f32,
    pub speed_spread: f32,
    pub gravity: f32,
    /// The share of its speed a particle loses a second, at first.
    pub drag: f32,
    /// A sprite's width at its birth and at its end.
    pub size: [f32; 2],
    /// Linear colours at its birth and at its end, which `brightness` multiplies.
    pub color: [[f32; 3]; 2],
    pub brightness: f32,
    pub opacity: [f32; 2],
    pub blend: ParticleBlend,
    /// The sun and the sky light it, so the colour is a surface's; without, it shines by itself.
    pub lit: bool,
    /// How far before a surface it begins to fade.
    pub softness: f32,
    /// Another one draws other random numbers.
    pub seed: u32,
    pub budget: u32,
}

impl Emitter {
    /// Glowing sparks that spray about `size` high from `at` and fall.
    pub fn sparks(at: Vec3, size: f32) -> Self {
        Self {
            position: at,
            radius: 0.05 * size,
            direction: Vec3::Y,
            cone_deg: 35.0,
            rate: 300.0,
            life: 1.2,
            life_spread: 0.5,
            speed: 4.0 * size,
            speed_spread: 0.5,
            gravity: 6.0 * size,
            drag: 0.4,
            size: [0.06 * size, 0.02 * size],
            color: [[1.0, 0.7, 0.3], [1.0, 0.2, 0.03]],
            brightness: 12.0,
            opacity: [1.0, 1.0],
            blend: ParticleBlend::Additive,
            lit: false,
            softness: 0.05 * size,
            seed: 1,
            budget: 1024,
        }
        .sanitized()
    }

    /// Grey smoke that rises from `at`, slows and widens to more than `size`.
    pub fn smoke(at: Vec3, size: f32) -> Self {
        Self {
            position: at,
            radius: 0.2 * size,
            direction: Vec3::Y,
            cone_deg: 15.0,
            rate: 24.0,
            life: 4.0,
            life_spread: 0.25,
            speed: size,
            speed_spread: 0.3,
            gravity: -0.15 * size,
            drag: 0.4,
            size: [0.4 * size, 1.8 * size],
            color: [[0.6; 3], [0.45; 3]],
            brightness: 1.0,
            opacity: [0.35, 0.1],
            blend: ParticleBlend::Blended,
            lit: true,
            softness: 0.4 * size,
            seed: 2,
            budget: 256,
        }
        .sanitized()
    }

    /// Every field in its range, one that is not finite at a value of its own.
    pub fn sanitized(&self) -> Self {
        let color = |rgb: [f32; 3]| rgb.map(|c| within(c, 1.0, &(0.0..=1.0)));
        Self {
            position: axes_within(self.position, Vec3::ZERO, &POSITION_RANGE),
            radius: within(self.radius, 0.0, &RADIUS_RANGE),
            direction: self.direction.normalize_or(Vec3::Y),
            cone_deg: within(self.cone_deg, 0.0, &CONE_RANGE),
            rate: within(self.rate, 0.0, &RATE_RANGE),
            life: within(self.life, 1.0, &LIFE_RANGE),
            life_spread: within(self.life_spread, 0.0, &LIFE_SPREAD_RANGE),
            speed: within(self.speed, 0.0, &SPEED_RANGE),
            speed_spread: within(self.speed_spread, 0.0, &SPEED_SPREAD_RANGE),
            gravity: within(self.gravity, 0.0, &GRAVITY_RANGE),
            drag: within(self.drag, 0.0, &DRAG_RANGE),
            size: self.size.map(|size| within(size, 0.1, &SIZE_RANGE)),
            color: self.color.map(color),
            brightness: within(self.brightness, 1.0, &BRIGHTNESS_RANGE),
            opacity: self.opacity.map(|o| within(o, 1.0, &OPACITY_RANGE)),
            softness: within(self.softness, 0.0, &SOFTNESS_RANGE),
            budget: self
                .budget
                .clamp(*BUDGET_RANGE.start(), *BUDGET_RANGE.end()),
            ..*self
        }
    }

    /// Births a second: the set rate, or what the budget has room for when every particle lives its longest.
    pub fn drawn_rate(&self) -> f32 {
        let longest = self.life * (1.0 + self.life_spread);
        self.rate.min(self.budget as f32 / longest)
    }
}

/// The scene's emitters and their clock; without an emitter the renderers do nothing for them.
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleSettings {
    /// The first [`MAX_EMITTERS`] are drawn.
    pub emitters: Vec<Emitter>,
    /// Off holds every particle where it is.
    pub playing: bool,
    pub speed: f32,
}

impl Default for ParticleSettings {
    fn default() -> Self {
        Self {
            emitters: Vec::new(),
            playing: true,
            speed: 1.0,
        }
    }
}

impl ParticleSettings {
    /// How much particle time `step_s` seconds are; none while paused.
    pub fn clock_step(&self, step_s: f32) -> f32 {
        if self.playing {
            step_s * within(self.speed, 1.0, &CLOCK_RANGE)
        } else {
            0.0
        }
    }
}

/// An emitter's births so far.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Ledger {
    born: u64,
    /// The share of the next birth that is due already.
    owed: f64,
}

/// One step's births of an emitter: `count` of them from number `first` on, oldest first.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Births {
    first: u64,
    count: u32,
    /// How long before the step's end the last one was.
    newest_age: f32,
    interval: f32,
}

impl Ledger {
    /// The births `step_s` brings; of more than fit the budget only the last, as the ring would take only them.
    fn step(&mut self, emitter: &Emitter, step_s: f64) -> Births {
        let rate = f64::from(emitter.drawn_rate());
        let due = self.owed + rate * step_s;
        let whole = due.floor();
        self.owed = due - whole;
        let born = self.born + whole as u64;
        let count = (whole as u64).min(u64::from(emitter.budget)) as u32;
        self.born = born;
        // No birth reads the interval of a rate of 0.
        let interval = 1.0 / rate.max(1e-9);
        Births {
            first: born - u64::from(count),
            count,
            newest_age: (self.owed * interval) as f32,
            interval: interval as f32,
        }
    }
}

/// `particle_frame.slang`'s struct of this name, which says what each number is.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ParticleEmitter {
    pub place: [f32; 4],
    pub aim: [f32; 4],
    pub pace: [f32; 4],
    pub pull: [f32; 4],
    pub color_start: [f32; 4],
    pub color_end: [f32; 4],
    pub look: [f32; 4],
    pub births_age: [f32; 4],
    pub births: [u32; 4],
    pub traits: [u32; 4],
}

/// [`ParticleEmitter::traits`]: the sprite adds its light.
const ADDITIVE: u32 = 1;
/// [`ParticleEmitter::traits`]: the sun and the sky light it.
const LIT: u32 = 2;

impl ParticleEmitter {
    /// Emitter number `index`, whose slots begin at `first_slot`.
    fn new(emitter: &Emitter, births: &Births, (index, first_slot): (u32, u32)) -> Self {
        let [start, end] = emitter
            .color
            .map(|c| Vec3::from_array(c) * emitter.brightness);
        let additive = u32::from(emitter.blend == ParticleBlend::Additive) * ADDITIVE;
        Self {
            place: emitter.position.extend(emitter.radius).to_array(),
            aim: emitter
                .direction
                .extend(emitter.cone_deg.to_radians().cos())
                .to_array(),
            pace: [
                emitter.speed,
                emitter.speed_spread,
                emitter.life,
                emitter.life_spread,
            ],
            pull: [0.0, -emitter.gravity, 0.0, emitter.drag],
            color_start: start.extend(emitter.opacity[0]).to_array(),
            color_end: end.extend(emitter.opacity[1]).to_array(),
            look: [
                0.5 * emitter.size[0],
                0.5 * emitter.size[1],
                emitter.softness,
                0.0,
            ],
            births_age: [births.newest_age, births.interval, 0.0, 0.0],
            births: [
                first_slot,
                emitter.budget,
                (births.first % u64::from(emitter.budget)) as u32,
                births.count,
            ],
            traits: [
                // The hash takes 32 bits of it.
                births.first as u32,
                // Two emitters of one seed must not draw alike.
                emitter.seed.wrapping_add(index.wrapping_mul(0x9e37_79b9)),
                additive | (u32::from(emitter.lit) * LIT),
                0,
            ],
        }
    }
}

/// What a frame simulates: the emitters with this step's births.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleStep {
    pub emitters: [ParticleEmitter; MAX_EMITTERS],
    pub count: u32,
    /// Every emitter's budget.
    pub slots: u32,
    pub seconds: f32,
    /// The slots hold nobody of these emitters yet and must be zeroed.
    pub starts_over: bool,
}

impl ParticleStep {
    /// The places the sort works on: a power of two, and a workgroup's worth at least.
    pub fn places(&self) -> u32 {
        self.slots.next_power_of_two().max(SORT_LOCAL)
    }
}

/// The time that passed since the last drawn frame, and every emitter's births so far.
#[derive(Clone, Debug, Default)]
pub struct ParticleClock {
    waiting_s: f64,
    ledgers: Vec<Ledger>,
    /// Each emitter's budget at the last step: another layout moves every particle's slot.
    budgets: Vec<u32>,
}

impl ParticleClock {
    /// `step_s` seconds of particle time for the next drawn frame.
    pub fn advance(&mut self, step_s: f32) {
        if step_s.is_finite() {
            self.waiting_s += f64::from(step_s.max(0.0));
        }
    }

    /// The next step begins with nobody alive and the first birth's number.
    pub fn restart(&mut self) {
        *self = Self::default();
    }

    /// Everything that waited as one step of `emitters`, which must not be empty.
    pub fn take_step(&mut self, emitters: &[Emitter]) -> ParticleStep {
        let emitters: Vec<Emitter> = emitters
            .iter()
            .take(MAX_EMITTERS)
            .map(Emitter::sanitized)
            .collect();
        let budgets: Vec<u32> = emitters.iter().map(|emitter| emitter.budget).collect();
        let starts_over = budgets != self.budgets;
        if starts_over {
            self.ledgers = vec![Ledger::default(); emitters.len()];
            self.budgets = budgets;
        }
        let seconds = std::mem::take(&mut self.waiting_s);
        let mut step = ParticleStep {
            emitters: [ParticleEmitter::default(); MAX_EMITTERS],
            count: emitters.len() as u32,
            slots: 0,
            seconds: seconds as f32,
            starts_over,
        };
        let drawn = step.emitters.iter_mut().zip(&emitters);
        for (index, ((packed, emitter), ledger)) in drawn.zip(&mut self.ledgers).enumerate() {
            let births = ledger.step(emitter, seconds);
            *packed = ParticleEmitter::new(emitter, &births, (index as u32, step.slots));
            step.slots += emitter.budget;
        }
        step
    }
}

/// How a frame sees its particles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleView {
    /// World to view, right-handed.
    pub view: Mat4,
    /// The lens without temporal anti-aliasing's jitter, which the picture has none of.
    pub lens: Mat4,
    /// The projection the scene's depth was drawn with.
    pub depth_lens: Mat4,
    pub picture: UVec2,
    pub depth: UVec2,
    pub fog: FogParams,
}

/// `particle_frame.slang`'s struct of this name, which says what each number is.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ParticleFrame {
    pub view_proj: [[f32; 4]; 4],
    pub right: [f32; 4],
    pub up: [f32; 4],
    pub lens: [f32; 4],
    pub picture: [f32; 4],
    pub counts: [u32; 4],
    pub emitters: [ParticleEmitter; MAX_EMITTERS],
    pub fog: FogParams,
}

impl ParticleFrame {
    pub fn new(step: &ParticleStep, seen: &ParticleView) -> Self {
        let axis = |row: usize| seen.view.row(row).truncate();
        let (deep_z, deep_w) = (seen.lens.z_axis.z, seen.lens.w_axis.z);
        // The jitter shifts clip x and y by a share of the depth, so its picture by the same everywhere.
        let jitter = seen.lens.z_axis - seen.depth_lens.z_axis;
        let shift = Vec2::new(0.5 * jitter.x, -0.5 * jitter.y);
        let (picture, depth) = (seen.picture.as_vec2(), seen.depth.as_vec2());
        Self {
            view_proj: (seen.lens * seen.view).to_cols_array_2d(),
            right: axis(0).extend(step.seconds).to_array(),
            // The depth where the stored one is 1.
            up: axis(1).extend(deep_w / (1.0 + deep_z)).to_array(),
            lens: [deep_z, deep_w, shift.x, shift.y],
            picture: [1.0 / picture.x, 1.0 / picture.y, depth.x, depth.y],
            counts: [step.slots, step.places(), step.count, 0],
            emitters: step.emitters,
            fog: seen.fog,
        }
    }
}

/// `simulate.slang`'s SortStep.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SortUniforms {
    pub half_block: u32,
    pub flip: u32,
    pub whole: u32,
    pub _pad: u32,
}

impl SortUniforms {
    /// Whether the kernel that works in a workgroup's memory runs this step.
    pub fn is_local(&self) -> bool {
        self.half_block == 0
    }

    /// The workgroups that take this step through `places`.
    pub fn workgroups(&self, places: u32) -> u32 {
        if self.is_local() {
            places / SORT_LOCAL
        } else {
            places / 2 / PARTICLE_WORKGROUP
        }
    }
}

/// The bitonic sort of `places`, [`ParticleStep::places`] of them, dispatch by dispatch.
pub fn sort_steps(places: u32) -> Vec<SortUniforms> {
    let step = |half_block, flip, whole| SortUniforms {
        half_block,
        flip,
        whole,
        _pad: 0,
    };
    let mut steps = vec![step(0, 0, 1)];
    let mut block = SORT_LOCAL * 2;
    while block <= places {
        steps.push(step(block / 2, 1, 0));
        let mut half_block = block / 4;
        while half_block >= SORT_LOCAL {
            steps.push(step(half_block, 0, 0));
            half_block /= 2;
        }
        steps.push(step(0, 0, 0));
        block *= 2;
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lens;
    use crate::viewport::SceneViewport;

    /// 100 births a second that live for one second.
    fn steady() -> Emitter {
        Emitter {
            rate: 100.0,
            life: 1.0,
            life_spread: 0.0,
            ..Emitter::sparks(Vec3::ZERO, 1.0)
        }
    }

    #[test]
    fn the_presets_and_a_sane_emitter_are_as_they_are() {
        for preset in [
            Emitter::sparks(Vec3::ONE, 2.0),
            Emitter::smoke(Vec3::ONE, 2.0),
        ] {
            assert_eq!(preset.sanitized(), preset);
            assert_eq!(
                preset.drawn_rate(),
                preset.rate,
                "its budget has room for it"
            );
        }
        let huge = Emitter::sparks(Vec3::ONE, 1e9);
        assert_eq!(huge.speed, *SPEED_RANGE.end());
    }

    #[test]
    fn a_wild_emitter_is_held_to_its_ranges() {
        let wild = Emitter {
            position: Vec3::new(f32::NAN, 1e9, 3.0),
            radius: -1.0,
            direction: Vec3::ZERO,
            cone_deg: 500.0,
            rate: f32::INFINITY,
            life: 0.0,
            life_spread: 1.0,
            speed: -3.0,
            speed_spread: 2.0,
            gravity: -1e3,
            drag: f32::NAN,
            size: [0.0, 1e9],
            color: [[-1.0, 0.5, 2.0], [f32::NAN; 3]],
            brightness: 1e9,
            opacity: [2.0, -1.0],
            softness: f32::NAN,
            budget: 0,
            ..steady()
        }
        .sanitized();
        assert_eq!(wild.position, Vec3::new(0.0, 1e6, 3.0));
        assert_eq!((wild.radius, wild.cone_deg), (0.0, 180.0));
        assert_eq!(wild.direction, Vec3::Y);
        assert_eq!((wild.rate, wild.life, wild.life_spread), (0.0, 0.05, 0.9));
        assert_eq!((wild.speed, wild.speed_spread), (0.0, 1.0));
        assert_eq!((wild.gravity, wild.drag), (-50.0, 0.0));
        assert_eq!(wild.size, [0.001, 50.0]);
        assert_eq!(wild.color, [[0.0, 0.5, 1.0], [1.0; 3]]);
        assert_eq!((wild.brightness, wild.opacity), (100.0, [1.0, 0.0]));
        assert_eq!((wild.softness, wild.budget), (0.0, 16));
    }

    #[test]
    fn the_budget_limits_the_rate_so_that_no_slot_is_taken_from_the_living() {
        let crowded = Emitter {
            rate: 1000.0,
            life: 2.0,
            life_spread: 0.5,
            budget: 300,
            ..steady()
        };
        assert_eq!(crowded.drawn_rate(), 100.0, "300 slots of 3 s each");
    }

    #[test]
    fn the_clock_runs_at_its_speed_and_a_paused_one_stands() {
        let mut settings = ParticleSettings::default();
        assert!(settings.emitters.is_empty(), "off by default");
        assert_eq!(settings.clock_step(0.5), 0.5);
        settings.speed = 100.0;
        assert_eq!(settings.clock_step(0.5), 2.0, "held to 4x");
        settings.playing = false;
        assert_eq!(settings.clock_step(0.5), 0.0);
    }

    /// Whatever the steps, a second brings the rate's births, each as old as its number says.
    #[test]
    fn births_come_at_the_rate_whatever_the_steps() {
        for steps in [1_u32, 7, 64] {
            let mut clock = ParticleClock::default();
            let mut next = 0;
            for index in 1..=steps {
                clock.advance(1.005 / steps as f32);
                let step = clock.take_step(&[steady()]);
                let [emitter, ..] = step.emitters;
                let now = 1.005 * index as f32 / steps as f32;
                let [_, budget, place, count] = emitter.births;
                assert_eq!((emitter.traits[0], place, budget), (next, next, 1024));
                next += count;
                let born_at = next as f32 / 100.0;
                let age = emitter.births_age[0];
                assert!((now - age - born_at).abs() < 1e-4, "{now} {age} {born_at}");
                assert_eq!(emitter.births_age[1], 0.01);
            }
            assert_eq!(next, 100, "{steps} steps");
        }
    }

    #[test]
    fn a_long_wait_brings_only_the_births_the_budget_holds() {
        let emitter = Emitter {
            budget: 128,
            ..steady()
        };
        let mut clock = ParticleClock::default();
        clock.advance(10.005);
        let [packed, ..] = clock.take_step(&[emitter]).emitters;
        assert_eq!(packed.traits[0], 872, "the last 128 of 1000");
        assert_eq!(packed.births, [0, 128, 872 % 128, 128]);
        clock.advance(0.01);
        let [packed, ..] = clock.take_step(&[emitter]).emitters;
        assert_eq!((packed.traits[0], packed.births[3]), (1000, 1));
    }

    #[test]
    fn no_rate_and_no_time_bring_no_birth() {
        let mut clock = ParticleClock::default();
        for wait in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            clock.advance(wait);
        }
        let step = clock.take_step(&[steady()]);
        assert_eq!((step.seconds, step.emitters[0].births[3]), (0.0, 0));
        clock.advance(100.0);
        let silent = Emitter {
            rate: 0.0,
            ..steady()
        };
        let step = clock.take_step(&[silent]);
        assert_eq!((step.seconds, step.emitters[0].births[3]), (100.0, 0));
        assert!(step.emitters[0]
            .births_age
            .iter()
            .all(|age| age.is_finite()));
    }

    #[test]
    fn another_layout_or_a_restart_starts_everybody_over() {
        let mut clock = ParticleClock::default();
        let mut step = |emitters: &[Emitter], restart: bool| {
            if restart {
                clock.restart();
            }
            clock.advance(0.1);
            let step = clock.take_step(emitters);
            (step.starts_over, step.emitters[0].traits[0])
        };
        let faster = Emitter {
            speed: 9.0,
            ..steady()
        };
        let roomier = Emitter {
            budget: 2048,
            ..steady()
        };
        assert_eq!(step(&[steady()], false), (true, 0));
        assert_eq!(step(&[faster], false), (false, 10), "an edit goes on");
        assert_eq!(step(&[steady(), steady()], false), (true, 0));
        assert_eq!(step(&[roomier, steady()], false), (true, 0));
        assert_eq!(step(&[roomier, steady()], true), (true, 0));
    }

    #[test]
    fn emitters_share_the_slots_out_and_never_draw_alike() {
        let mut clock = ParticleClock::default();
        clock.advance(0.1);
        let smoke = Emitter::smoke(Vec3::X, 1.0);
        let step = clock.take_step(&[steady(), smoke, steady(), steady(), steady()]);
        assert_eq!(
            (step.count, step.slots),
            (4, 3 * 1024 + 256),
            "four at most"
        );
        assert_eq!(step.places(), 4096);
        let firsts = step.emitters.map(|emitter| emitter.births[0]);
        assert_eq!(firsts, [0, 1024, 1280, 2304]);
        assert_eq!(step.emitters.map(|e| e.traits[2]), [1, 2, 1, 1]);
        assert_ne!(step.emitters[0].traits[1], step.emitters[2].traits[1]);
        let few = Emitter {
            budget: 16,
            ..steady()
        };
        assert_eq!(clock.take_step(&[few]).places(), SORT_LOCAL);
    }

    #[test]
    fn an_emitter_is_packed_as_the_shader_reads_it() {
        let emitter = Emitter {
            position: Vec3::new(1.0, 2.0, 3.0),
            radius: 4.0,
            direction: Vec3::new(0.0, 0.0, 2.0),
            cone_deg: 60.0,
            gravity: 5.0,
            drag: 0.25,
            size: [2.0, 4.0],
            color: [[0.5, 1.0, 0.25], [1.0, 0.0, 0.5]],
            brightness: 2.0,
            opacity: [0.75, 0.5],
            softness: 0.125,
            ..steady()
        };
        let [packed, ..] = ParticleClock::default().take_step(&[emitter]).emitters;
        assert_eq!(packed.place, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(packed.aim[..3], [0.0, 0.0, 1.0]);
        assert!((packed.aim[3] - 0.5).abs() < 1e-6);
        assert_eq!(packed.pace, [4.0, 0.5, 1.0, 0.0]);
        assert_eq!(packed.pull, [0.0, -5.0, 0.0, 0.25]);
        assert_eq!(packed.color_start, [1.0, 2.0, 0.5, 0.75]);
        assert_eq!(packed.color_end, [2.0, 0.0, 1.0, 0.5]);
        assert_eq!(packed.look, [1.0, 2.0, 0.125, 0.0]);
    }

    /// A point's place in the depth buffer is its place in the picture and the shift, and its depth reads back.
    #[test]
    fn a_frame_finds_the_jittered_depth_under_a_point_of_the_picture() {
        let eye = Vec3::new(3.0, 4.0, 9.0);
        let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
        let steady_lens = lens::perspective(50.0, 1.6, 0.1, 500.0, SceneViewport::FULL);
        let mut jittered = steady_lens;
        jittered.z_axis.x += 0.003;
        jittered.z_axis.y -= 0.007;
        let seen = ParticleView {
            view,
            lens: steady_lens,
            depth_lens: jittered,
            picture: UVec2::new(640, 400),
            depth: UVec2::new(320, 200),
            fog: FogParams::default(),
        };
        let step = ParticleClock::default().take_step(&[steady()]);
        let frame = ParticleFrame::new(&step, &seen);
        let uv = |lens: Mat4, point: Vec3| {
            let clip = lens * view * point.extend(1.0);
            let ndc = clip.truncate() / clip.w;
            (Vec2::new(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y), ndc.z)
        };
        for point in [Vec3::ZERO, Vec3::new(1.0, -2.0, 0.5), Vec3::splat(-30.0)] {
            let (drawn, _) = uv(steady_lens, point);
            let (stored_at, stored) = uv(jittered, point);
            let shift = Vec2::new(frame.lens[2], frame.lens[3]);
            assert!((drawn + shift - stored_at).length() < 1e-5, "{point}");
            let depth = frame.lens[1] / (stored + frame.lens[0]);
            let expected = -view.transform_point3(point).z;
            assert!((depth / expected - 1.0).abs() < 1e-3, "{point}: {depth}");
        }
        assert!((frame.up[3] - 0.1).abs() < 1e-5, "the near plane");
        assert_eq!(frame.picture, [1.0 / 640.0, 1.0 / 400.0, 320.0, 200.0]);
        assert_eq!(frame.counts, [1024, 1024, 1, 0]);
        let right = Vec3::from_slice(&frame.right[..3]);
        assert!(right.dot(eye).abs() < 1e-5 && (right.length() - 1.0).abs() < 1e-5);
    }

    /// `simulate.slang`'s three loops over a plain list.
    fn sorted(mut keys: Vec<u32>) -> Vec<u32> {
        let exchange = |keys: &mut [u32], half: usize, flip: bool| {
            for index in 0..keys.len() / 2 {
                let (start, inside) = (index / half * half * 2, index % half);
                let low = start + inside;
                let high = if flip {
                    start + 2 * half - 1 - inside
                } else {
                    low + half
                };
                if keys[high] < keys[low] {
                    keys.swap(low, high);
                }
            }
        };
        let places = keys.len() as u32;
        for step in sort_steps(places) {
            if !step.is_local() {
                assert_eq!(step.workgroups(places), places / 128);
                exchange(&mut keys, step.half_block as usize, step.flip != 0);
                continue;
            }
            assert_eq!(step.workgroups(places), places / 256);
            for chunk in keys.chunks_mut(SORT_LOCAL as usize) {
                let mut block = if step.whole != 0 { 2 } else { chunk.len() };
                while block <= chunk.len() {
                    if step.whole != 0 {
                        exchange(chunk, block / 2, true);
                    }
                    let mut half = if step.whole != 0 {
                        block / 4
                    } else {
                        block / 2
                    };
                    while half > 0 {
                        exchange(chunk, half, false);
                        half /= 2;
                    }
                    block *= 2;
                }
            }
        }
        keys
    }

    #[test]
    fn the_sort_sorts_and_takes_the_dispatches_the_docs_name() {
        for places in [256_u32, 512, 4096] {
            let keys: Vec<u32> = (0..places)
                .map(|i| i.wrapping_mul(2_654_435_761) >> 7)
                .collect();
            let mut expected = keys.clone();
            expected.sort_unstable();
            assert_eq!(sorted(keys), expected, "{places}");
        }
        let dispatches = |places| sort_steps(places).len();
        assert_eq!([256, 4096, 65536].map(dispatches), [1, 15, 45]);
    }
}
