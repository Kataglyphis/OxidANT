//! The air over the ground: what it holds at each height, how far a ray runs through it, how much of the Sun's light
//! comes through, and what it scatters.

use std::f32::consts::PI;

use glam::{Vec3, Vec3A};

use super::table::{mix, Between};

/// The radii of the ground and of the air's edge, in kilometres as every length here; f64, since a height is their
/// small difference.
pub(super) const GROUND: f64 = 6360.0;
const EDGE: f64 = 6460.0;
/// The Sun's angular radius, over which its light fades as it sets.
const SUN_RADIUS: f32 = 0.004_65;
/// The share of the light that the ground sends back.
pub const GROUND_ALBEDO: f32 = 0.3;

/// What a kilometre scatters or absorbs where each kind is densest, for red, green and blue.
const MOLECULES: Vec3A = Vec3A::new(5.802e-3, 13.558e-3, 33.1e-3);
const OZONE: Vec3A = Vec3A::new(0.650e-3, 1.881e-3, 0.085e-3);
const HAZE_SCATTERS: f32 = 3.996e-3;
const HAZE_ABSORBS: f32 = 4.4e-3;

/// The sunlight table: by the distance to the horizon, and by the way to the air's edge.
const SUNLIGHT_WIDTH: usize = 256;
const SUNLIGHT_HEIGHT: usize = 64;
const DEPTH_STEPS: usize = 40;

/// The glow table's edge: by height, and by the Sun's height there.
const GLOW_SIZE: usize = 32;
/// The glow's rays: slopes over the whole sphere, turns over the half of it that mirrors the other, steps along each.
const GLOW_SLOPES: usize = 16;
const GLOW_TURNS: usize = 8;
const GLOW_STEPS: usize = 32;
/// The lowest Sun in the glow table, as a cosine from the zenith below 0; the last glow is gone long before.
const GLOW_LOWEST: f32 = 0.25;
/// The share of the glow table's columns for a Sun under the horizontal, where the glow changes fastest.
const GLOW_LOW_SHARE: f32 = 1.0 / 3.0;

/// How dense the molecules, the haze and the ozone are at `height`, each 1 at its densest.
pub(super) fn densities(height: f32) -> Vec3 {
    let height = height.max(0.0);
    Vec3::new(
        (-height / 8.0).exp(),
        (-height / 1.2).exp(),
        (1.0 - (height - 25.0).abs() / 15.0).max(0.0),
    )
}

/// What `amount` of the three kinds takes out of light: per kilometre for densities, in all for kilometres of them.
pub(super) fn extinction(amount: Vec3, haze: f32) -> Vec3A {
    MOLECULES * amount.x
        + Vec3A::splat((HAZE_SCATTERS + HAZE_ABSORBS) * haze * amount.y)
        + OZONE * amount.z
}

/// The cosine of the horizon's angle from the zenith.
pub(super) fn horizon(radius: f64) -> f64 {
    let ratio = (GROUND / radius).min(1.0);
    -(1.0 - ratio * ratio).sqrt()
}

/// A ray by its start's radius and the cosine of its angle from the zenith there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ray {
    pub radius: f64,
    pub cosine: f64,
}

impl Ray {
    fn way_to(self, sphere: f64, side: f64) -> f64 {
        let along = self.radius * self.cosine;
        let half_chord = (along * along - self.radius * self.radius + sphere * sphere).max(0.0);
        (side * half_chord.sqrt() - along).max(0.0)
    }

    pub fn to_edge(self) -> f64 {
        self.way_to(EDGE, 1.0)
    }

    pub fn to_ground(self) -> f64 {
        self.way_to(GROUND, -1.0)
    }

    fn radius_after(self, way: f64) -> f64 {
        (self.radius * self.radius + way * way + 2.0 * self.radius * self.cosine * way).sqrt()
    }

    /// Kilometres of each kind at its densest up to the air's edge; short steps first, where the air is dense.
    pub fn depth(self, steps: usize) -> Vec3 {
        let way = self.to_edge();
        let mut depth = Vec3::ZERO;
        let mut start = 0.0;
        for step in 1..=steps {
            let share = step as f64 / steps as f64;
            let end = way * share * share;
            let middle = self.radius_after(0.5 * (start + end));
            depth += densities((middle - GROUND) as f32) * (end - start) as f32;
            start = end;
        }
        depth
    }
}

/// [`Ray::depth`] for every height and slope over the horizon. Haze only scales one of the three kinds, so one table
/// serves every haziness.
pub(super) struct Depths(Vec<Vec3>);

impl Depths {
    pub fn new() -> Self {
        let reach = (EDGE * EDGE - GROUND * GROUND).sqrt();
        let mut table = Vec::with_capacity(SUNLIGHT_WIDTH * SUNLIGHT_HEIGHT);
        for row in 0..SUNLIGHT_HEIGHT {
            let to_horizon = reach * row as f64 / (SUNLIGHT_HEIGHT - 1) as f64;
            let radius = (to_horizon * to_horizon + GROUND * GROUND).sqrt();
            let (nearest, furthest) = (EDGE - radius, to_horizon + reach);
            for column in 0..SUNLIGHT_WIDTH {
                let share = column as f64 / (SUNLIGHT_WIDTH - 1) as f64;
                let way = nearest + (furthest - nearest) * share;
                let cosine = if way > 0.0 {
                    let rise = reach * reach - to_horizon * to_horizon - way * way;
                    (rise / (2.0 * radius * way)).clamp(-1.0, 1.0)
                } else {
                    1.0
                };
                table.push(Ray { radius, cosine }.depth(DEPTH_STEPS));
            }
        }
        Self(table)
    }
}

/// A height, with its places in the tables, which every lookup there shares.
#[derive(Clone, Copy)]
pub(super) struct Level {
    pub radius: f64,
    horizon: f32,
    /// How much the cosine changes across the Sun's radius on the horizon.
    sun_radius: f32,
    /// The way to the air's edge, straight up, and one over what the longest adds to it.
    nearest: f64,
    per_way: f64,
    sunlight: Between,
    glow: Between,
}

impl Level {
    pub fn new(radius: f64) -> Self {
        let reach = (EDGE * EDGE - GROUND * GROUND).sqrt();
        let to_horizon = (radius * radius - GROUND * GROUND).max(0.0).sqrt();
        let nearest = EDGE - radius;
        let height = ((radius - GROUND) / (EDGE - GROUND)).max(0.0) as f32;
        Self {
            radius,
            horizon: horizon(radius) as f32,
            sun_radius: SUN_RADIUS * (GROUND / radius) as f32,
            nearest,
            per_way: 1.0 / (to_horizon + reach - nearest).max(1e-6),
            sunlight: Between::new((to_horizon / reach) as f32, SUNLIGHT_HEIGHT),
            glow: Between::new(height.sqrt(), GLOW_SIZE),
        }
    }
}

/// Where the glow table holds a Sun at `cosine` from the zenith, 0 to 1; both sides of the horizontal are finest there.
fn glow_column(cosine: f32) -> f32 {
    if cosine < 0.0 {
        GLOW_LOW_SHARE * (1.0 - (-cosine / GLOW_LOWEST).min(1.0).sqrt())
    } else {
        GLOW_LOW_SHARE + (1.0 - GLOW_LOW_SHARE) * cosine.min(1.0).sqrt()
    }
}

/// The heights of the Sun the glow table holds.
fn glow_suns() -> impl Iterator<Item = f32> {
    (0..GLOW_SIZE).map(|column| glow_sun(column as f32 / (GLOW_SIZE - 1) as f32))
}

/// [`glow_column`]'s inverse.
fn glow_sun(column: f32) -> f32 {
    if column < GLOW_LOW_SHARE {
        let down = 1.0 - column / GLOW_LOW_SHARE;
        -GLOW_LOWEST * down * down
    } else {
        let up = (column - GLOW_LOW_SHARE) / (1.0 - GLOW_LOW_SHARE);
        up * up
    }
}

/// Rayleigh's phase function: how much of the scattered light leaves along a ray, per steradian.
fn molecule_phase(cosine: f32) -> f32 {
    3.0 / (16.0 * PI) * (1.0 + cosine * cosine)
}

/// Cornette and Shanks' phase function for haze, which sends most light on ahead.
fn haze_phase(cosine: f32) -> f32 {
    const G: f32 = 0.8;
    let spread = 1.0 + G * G - 2.0 * G * cosine;
    let ahead = (1.0 - G * G) * (1.0 + cosine * cosine);
    3.0 / (8.0 * PI) * ahead / ((2.0 + G * G) * spread * spread.sqrt())
}

/// A piece of a ray: how much of the light that arrives there each kind scatters into the ray and on to its start.
struct Step {
    level: Level,
    way: f32,
    molecules: Vec3A,
    haze: Vec3A,
}

/// A ray cut into steps up to the ground or the air's edge.
pub(super) struct Path {
    radius: f32,
    steps: Vec<Step>,
    /// The way to the ground and what of its light comes back, for a ray that meets it.
    ground: Option<(f32, Vec3A)>,
}

/// The Sun as a ray sees it: the cosines of its angles from the zenith at the ray's start and from the ray itself.
#[derive(Clone, Copy)]
pub(super) struct SunAngles {
    pub height: f32,
    pub from_ray: f32,
}

impl SunAngles {
    /// The cosine of its angle from the zenith `way` along a ray from `start` to `radius`.
    fn height_after(self, start: f32, way: f32, radius: f32) -> f32 {
        (start * self.height + way * self.from_ray) / radius
    }
}

/// Air that is alike everywhere: what a kilometre of it takes, and what an endless way through it sends back, by what
/// scattered it.
pub(super) struct Even {
    pub takes: Vec3A,
    pub molecules: Vec3A,
    pub haze: Vec3A,
    pub glow: Vec3A,
}

/// Rays from one height in every direction, and what each sends back of a light that comes evenly from all around.
struct Around {
    rays: Vec<(f32, Path)>,
    kept: Vec3A,
}

impl Around {
    fn new(air: &Air, radius: f64) -> Self {
        let rays: Vec<(f32, Path)> = (0..GLOW_SLOPES)
            .map(|slope| {
                let cosine = 1.0 - 2.0 * (slope as f64 + 0.5) / GLOW_SLOPES as f64;
                let below = cosine < horizon(radius);
                let path = air.path(Ray { radius, cosine }, below, GLOW_STEPS, 1);
                (cosine as f32, path)
            })
            .collect();
        let steps = rays.iter().flat_map(|(_, path)| &path.steps);
        let kept = steps.map(|step| step.molecules + step.haze).sum::<Vec3A>() / GLOW_SLOPES as f32;
        Self { rays, kept }
    }

    /// The mean over all directions of `light`, which takes a ray's slope, the ray and how it lies to the Sun.
    fn mean(&self, sun_height: f32, light: impl Fn(f32, &Path, SunAngles) -> Vec3A) -> Vec3A {
        let sun_across = (1.0 - sun_height * sun_height).max(0.0).sqrt();
        let mut sum = Vec3A::ZERO;
        for (cosine, path) in &self.rays {
            let across = (1.0 - cosine * cosine).sqrt() * sun_across;
            for turn in 0..GLOW_TURNS {
                let azimuth = (turn as f32 + 0.5) / GLOW_TURNS as f32 * PI;
                let sun = SunAngles {
                    height: sun_height,
                    from_ray: across * azimuth.cos() + cosine * sun_height,
                };
                sum += light(*cosine, path, sun);
            }
        }
        sum / (GLOW_SLOPES * GLOW_TURNS) as f32
    }
}

/// The air of one haziness under a Sun of one unit of light.
pub(super) struct Air {
    haze: f32,
    /// The Sun's light through the air.
    sunlight: Vec<Vec3A>,
    /// Light scattered more than once, which comes from all around alike.
    glow: Vec<Vec3A>,
    /// The sky's light on flat ground, for each of the glow's heights of the Sun.
    skylight: Vec<Vec3A>,
}

impl Air {
    /// The glow after Hillaire: light scattered twice comes evenly from all around, so each further time returns the
    /// same share of it. Beyond Hillaire's, the ground sends back the sky's light too, not only the Sun's.
    pub fn new(depths: &Depths, haze: f32) -> Self {
        let through = |depth: &Vec3| (-extinction(*depth, haze)).exp();
        let mut air = Self {
            haze,
            sunlight: depths.0.iter().map(through).collect(),
            glow: vec![Vec3A::ZERO; GLOW_SIZE * GLOW_SIZE],
            skylight: vec![Vec3A::ZERO; GLOW_SIZE],
        };
        let heights: Vec<Around> = (0..GLOW_SIZE)
            .map(|row| {
                let share = row as f64 / (GLOW_SIZE - 1) as f64;
                Around::new(&air, GROUND + (EDGE - GROUND) * share * share)
            })
            .collect();
        air.add_glow(&heights, |air, path, sun| {
            air.scattered_evenly(path, sun)
                + air.off_ground(path, sun, |height| air.sun_on_ground(height))
        });
        air.skylight = air.sky_on_ground(&heights[0]);
        air.add_glow(&heights, |air, path, sun| {
            air.off_ground(path, sun, |height| air.skylight(height))
        });
        air.skylight = air.sky_on_ground(&heights[0]);
        air
    }

    /// Adds what comes of `light`, a ray's light after its first scattering, for each height and each height of the Sun.
    fn add_glow(&mut self, heights: &[Around], light: impl Fn(&Self, &Path, SunAngles) -> Vec3A) {
        let mut glow = Vec::with_capacity(self.glow.len());
        for around in heights {
            for sun in glow_suns() {
                let mean = around.mean(sun, |_, path, sun| light(self, path, sun));
                glow.push(mean / (Vec3A::ONE - around.kept));
            }
        }
        for (old, new) in self.glow.iter_mut().zip(glow) {
            *old += new;
        }
    }

    fn sky_on_ground(&self, ground: &Around) -> Vec<Vec3A> {
        let from_above = |cosine: f32, path: &Path, sun: SunAngles| {
            if cosine > 0.0 {
                self.light_along(path, sun) * cosine
            } else {
                Vec3A::ZERO
            }
        };
        glow_suns()
            .map(|sun| ground.mean(sun, from_above) * (4.0 * PI))
            .collect()
    }

    /// The Sun's light at a level, its angle from the zenith given by `cosine`; it goes out as the disk sinks.
    pub fn sunlight(&self, level: &Level, cosine: f32) -> Vec3A {
        let over = cosine.max(level.horizon);
        let way = Ray {
            radius: level.radius,
            cosine: f64::from(over),
        }
        .to_edge();
        let column = Between::new(
            ((way - level.nearest) * level.per_way) as f32,
            SUNLIGHT_WIDTH,
        );
        let risen = ((cosine - level.horizon) / (2.0 * level.sun_radius) + 0.5).clamp(0.0, 1.0);
        let share = risen * risen * (3.0 - 2.0 * risen);
        mix(&self.sunlight, SUNLIGHT_WIDTH, column, level.sunlight) * share
    }

    fn glow(&self, level: &Level, cosine: f32) -> Vec3A {
        let column = Between::new(glow_column(cosine), GLOW_SIZE);
        mix(&self.glow, GLOW_SIZE, column, level.glow)
    }

    fn sun_on_ground(&self, cosine: f32) -> Vec3A {
        self.sunlight(&Level::new(GROUND), cosine) * cosine.max(0.0)
    }

    fn skylight(&self, cosine: f32) -> Vec3A {
        Between::new(glow_column(cosine), GLOW_SIZE).of(&self.skylight)
    }

    /// The air at `level` under a Sun at `cosine` from the zenith there.
    pub fn even(&self, level: &Level, cosine: f32) -> Even {
        let amount = densities((level.radius - GROUND) as f32);
        let takes = extinction(amount, self.haze);
        let molecules = MOLECULES * amount.x / takes;
        let haze = Vec3A::splat(HAZE_SCATTERS * self.haze * amount.y) / takes;
        let sunlight = self.sunlight(level, cosine);
        Even {
            takes,
            molecules: sunlight * molecules,
            haze: sunlight * haze,
            glow: self.glow(level, cosine) * (molecules + haze),
        }
    }

    /// `ray` in `count` steps, the k-th up to (k / `count`)^`spacing` of its way: 1 is even, 2 is finest at the start.
    pub fn path(&self, ray: Ray, meets_ground: bool, count: usize, spacing: i32) -> Path {
        let way = if meets_ground {
            ray.to_ground()
        } else {
            ray.to_edge()
        };
        let mut through = Vec3A::ONE;
        let mut start = 0.0;
        let mut steps = Vec::with_capacity(count);
        for step in 1..=count {
            let end = way * (step as f64 / count as f64).powi(spacing);
            let middle = 0.5 * (start + end);
            let level = Level::new(ray.radius_after(middle));
            let amount = densities((level.radius - GROUND) as f32);
            let taken = extinction(amount, self.haze).max(Vec3A::splat(1e-9));
            let left = (-taken * (end - start) as f32).exp();
            // The step's own air dims what it scatters: the exact integral over an even step.
            let reaches = through * (Vec3A::ONE - left) / taken;
            steps.push(Step {
                level,
                way: middle as f32,
                molecules: reaches * MOLECULES * amount.x,
                haze: reaches * (HAZE_SCATTERS * self.haze * amount.y),
            });
            through *= left;
            start = end;
        }
        Path {
            radius: ray.radius as f32,
            steps,
            ground: meets_ground.then_some((way as f32, through)),
        }
    }

    /// The light that comes along `path`: scattered from the Sun, again out of the glow, and off the ground.
    pub fn light_along(&self, path: &Path, sun: SunAngles) -> Vec3A {
        let (molecules, haze) = (molecule_phase(sun.from_ray), haze_phase(sun.from_ray));
        let mut light = Vec3A::ZERO;
        for step in &path.steps {
            let height = sun.height_after(path.radius, step.way, step.level.radius as f32);
            light += self.sunlight(&step.level, height)
                * (step.molecules * molecules + step.haze * haze)
                + self.glow(&step.level, height) * (step.molecules + step.haze);
        }
        light
            + self.off_ground(path, sun, |height| {
                self.sun_on_ground(height) + self.skylight(height)
            })
    }

    /// The Sun's light scattered into `path` as if it left each step evenly in all directions.
    fn scattered_evenly(&self, path: &Path, sun: SunAngles) -> Vec3A {
        let steps = path.steps.iter().map(|step| {
            let height = sun.height_after(path.radius, step.way, step.level.radius as f32);
            self.sunlight(&step.level, height) * (step.molecules + step.haze)
        });
        steps.sum::<Vec3A>() / (4.0 * PI)
    }

    /// What comes off the ground along `path`, whose light there `arriving` gives for the Sun's height there.
    fn off_ground(&self, path: &Path, sun: SunAngles, arriving: impl Fn(f32) -> Vec3A) -> Vec3A {
        path.ground.map_or(Vec3A::ZERO, |(way, through)| {
            let height = sun.height_after(path.radius, way, GROUND as f32);
            through * arriving(height) * (GROUND_ALBEDO / PI)
        })
    }
}
