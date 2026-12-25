use std::f64::consts::PI;

use glam::{DVec3, Vec3, Vec3A};

use super::air::{densities, extinction, horizon, Ray, GROUND};
use super::sky_view::{direction, gather};
use super::*;

const NOON: f32 = 54.0;

fn sun_at(degrees: f32) -> Vec3 {
    let (up, along) = degrees.to_radians().sin_cos();
    Vec3::new(along, up, 0.0)
}

fn under(degrees: f32, haze: f32) -> SkyInputs {
    SkyInputs {
        haze,
        towards_sun: sun_at(degrees),
        light: Vec3::ONE,
    }
}

/// A look `degrees` over the horizontal, `round` degrees about up from the Sun.
fn look(degrees: f32, round: f32) -> Vec3 {
    let (up, along) = degrees.to_radians().sin_cos();
    let (side, ahead) = round.to_radians().sin_cos();
    Vec3::new(along * ahead, up, along * side)
}

fn luminance(light: Vec3) -> f32 {
    light.dot(Vec3::new(0.2126, 0.7152, 0.0722))
}

/// Uniform numbers in [0, 1): xorshift64*.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// A direction whose cosine from `axis` is `cosine`, at any turn about it.
    fn around(&mut self, axis: DVec3, cosine: f64) -> DVec3 {
        let (across, along) = axis.any_orthonormal_pair();
        let (sin, cos) = (2.0 * PI * self.next()).sin_cos();
        let radius = (1.0 - cosine * cosine).max(0.0).sqrt();
        ((across * cos + along * sin) * radius + axis * cosine).normalize()
    }
}

/// What light paths from the eye bring back, each followed through every scattering by the air's own phase functions: the
/// sky the tables approximate, with none of their steps, rows or even glow.
struct EveryBounce {
    sun: DVec3,
    haze: f32,
    channel: usize,
}

impl EveryBounce {
    fn ray(from: DVec3, dir: DVec3) -> Ray {
        let radius = from.length();
        Ray {
            radius,
            cosine: from.dot(dir) / radius,
        }
    }

    /// The shares of the light a kilometre takes at `at` that molecules and haze scatter on, and what it takes.
    fn takes(&self, at: DVec3) -> (f64, f64, f64) {
        let amount = densities((at.length() - GROUND) as f32);
        let taken = |amount: Vec3| f64::from(extinction(amount, self.haze)[self.channel]);
        let molecules = taken(Vec3::new(amount.x, 0.0, 0.0));
        let haze = taken(Vec3::new(0.0, amount.y, 0.0)) * 3.996 / 8.396;
        (molecules, haze, taken(amount))
    }

    fn sunlight(&self, at: DVec3) -> f64 {
        let ray = Self::ray(at, self.sun);
        if ray.cosine < horizon(ray.radius) {
            return 0.0;
        }
        f64::from((-extinction(ray.depth(48), self.haze)).exp()[self.channel])
    }

    fn molecule_phase(cosine: f64) -> f64 {
        3.0 / (16.0 * PI) * (1.0 + cosine * cosine)
    }

    /// Haze's phase function, and the simpler one like it that directions are drawn from.
    fn haze_phases(cosine: f64) -> (f64, f64) {
        let even = 0.36 / (4.0 * PI * (1.64 - 1.6 * cosine).powf(1.5));
        (even * 1.5 * (1.0 + cosine * cosine) / 2.64, even)
    }

    /// One path's light along `dir`.
    fn path(&self, mut dir: DVec3, random: &mut Random) -> f64 {
        let densest = f64::from(extinction(Vec3::ONE, self.haze)[self.channel]);
        let mut at = DVec3::new(0.0, EYE, 0.0);
        let (mut share, mut light) = (1.0, 0.0);
        for bounce in 0..60 {
            let ray = Self::ray(at, dir);
            let below = ray.cosine < horizon(ray.radius);
            let end = if below {
                ray.to_ground()
            } else {
                ray.to_edge()
            };
            let mut way = 0.0;
            let met = loop {
                way -= (1.0 - random.next()).ln() / densest;
                if way >= end {
                    break None;
                }
                let takes = self.takes(at + dir * way);
                if random.next() * densest < takes.2 {
                    break Some(takes);
                }
            };
            if let Some((molecules, haze, taken)) = met {
                at += dir * way;
                share *= (molecules + haze) / taken;
                let by_molecules = molecules / (molecules + haze);
                let to_sun = dir.dot(self.sun);
                let phase = by_molecules * Self::molecule_phase(to_sun)
                    + (1.0 - by_molecules) * Self::haze_phases(to_sun).0;
                light += share * phase * self.sunlight(at);
                let drawn = random.next();
                let cosine = if random.next() < by_molecules {
                    let cosine = 1.0 - 2.0 * drawn;
                    share *= Self::molecule_phase(cosine) * 4.0 * PI;
                    cosine
                } else {
                    let q = 0.36 / (0.2 + 1.6 * drawn);
                    let cosine = (1.64 - q * q) / 1.6;
                    let (phase, even) = Self::haze_phases(cosine);
                    share *= phase / even;
                    cosine
                };
                dir = random.around(dir, cosine);
            } else if below {
                let up = (at + dir * end).normalize();
                at = up * (GROUND + 1e-6);
                share *= 0.3;
                light += share / PI * up.dot(self.sun).max(0.0) * self.sunlight(at);
                let cosine = random.next().sqrt();
                dir = random.around(up, cosine);
            } else {
                break;
            }
            // Dim paths end at random, and the rest carry their share.
            if bounce > 3 {
                let kept = share.clamp(0.0, 0.95);
                if random.next() >= kept {
                    break;
                }
                share /= kept;
            }
        }
        light
    }

    fn mean(&self, dir: Vec3, paths: u32) -> f64 {
        let mut random = Random(0x9E37_79B9_7F4A_7C15);
        let dir = dir.as_dvec3().normalize();
        (0..paths).map(|_| self.path(dir, &mut random)).sum::<f64>() / f64::from(paths)
    }
}

#[test]
fn the_sky_is_what_following_every_bounce_finds() {
    // By day within 6 %, half of it these paths' own noise; under a setting Sun the even glow is 8 % short in blue.
    for (degrees, most) in [(NOON, 0.06), (15.0, 0.08), (3.0, 0.12)] {
        let sky = Atmosphere::new(&under(degrees, 1.0));
        for dir in [
            look(90.0, 0.0),
            look(30.0, 60.0),
            look(3.0, 180.0),
            look(-20.0, 90.0),
        ] {
            for channel in 0..3 {
                let every = EveryBounce {
                    sun: sun_at(degrees).as_dvec3().normalize(),
                    haze: 1.0,
                    channel,
                }
                .mean(dir, 20_000);
                let ours = f64::from(sky.radiance(dir, sun_at(degrees))[channel]);
                assert!(
                    (ours / every - 1.0).abs() < most,
                    "the Sun at {degrees}, along {dir}, channel {channel}: {ours} against {every}"
                );
            }
        }
    }
}

#[test]
fn straight_up_lies_each_kinds_whole_column() {
    let up = Ray {
        radius: GROUND,
        cosine: 1.0,
    };
    // An exponential's column is its scale height, and the ozone's tent holds half of its 30 km.
    let expected = Vec3::new(8.0, 1.2, 15.0);
    let depth = up.depth(40);
    assert!(
        ((depth - expected) / expected).abs().max_element() < 0.01,
        "{depth}"
    );
}

#[test]
fn the_sunlight_table_holds_what_steps_along_each_ray_find() {
    let air = Air::new(&Depths::new(), 1.0);
    let mut worst = 0.0_f32;
    for height in [0.02, 0.5, 2.0, 9.0, 25.0, 70.0] {
        let radius = GROUND + height;
        let low = horizon(radius);
        for slope in 0..60 {
            // From just clear of the Sun's setting disk to the zenith, closest at the horizon.
            let cosine = low + 0.006 + (0.994 - low) * (f64::from(slope) / 59.0).powi(2);
            let exact = (-extinction(Ray { radius, cosine }.depth(1000), 1.0)).exp();
            let table = air.sunlight(&Level::new(radius), cosine as f32);
            worst = worst.max((table - exact).abs().max_element());
        }
    }
    assert!(
        worst < 0.01,
        "the table strays {worst} from the light along a ray"
    );
}

#[test]
fn the_table_holds_the_sky_between_its_texels() {
    let mut random = Random(77);
    let air = Air::new(&Depths::new(), 1.0);
    for degrees in [NOON, 10.0, 0.0] {
        let sky = Atmosphere::new(&under(degrees, 1.0));
        let mut worst = 0.0_f32;
        for _ in 0..200 {
            let up = (1.9 * random.next() - 0.95) as f32;
            let dir = look(up.asin().to_degrees(), (random.next() * 360.0) as f32);
            let fine = luminance(sky_view::along(&air, dir, sun_at(degrees), 300).into());
            let table = luminance(sky.radiance(dir, sun_at(degrees)));
            worst = worst.max((table / fine - 1.0).abs());
        }
        assert!(
            worst < 0.04,
            "the Sun at {degrees}: the table strays {worst}"
        );
    }
}

#[test]
fn each_texel_is_read_back_along_its_own_direction() {
    let sky = Atmosphere::new(&under(20.0, 1.0));
    for row in 0..SKY_VIEW_HEIGHT {
        for column in (0..SKY_VIEW_WIDTH).step_by(7) {
            let texel = Vec3A::from_slice(&sky.texels()[row * SKY_VIEW_WIDTH + column]);
            let read = Vec3A::from(sky.radiance(direction(row, column), sun_at(20.0)));
            // The two rows on the horizon share one elevation, so rounding picks one of them.
            if row != SKY_VIEW_HEIGHT / 2 - 1 && row != SKY_VIEW_HEIGHT / 2 {
                let off = ((read - texel) / texel).abs().max_element();
                assert!(off < 5e-3, "row {row}, column {column}: {read} for {texel}");
            }
        }
    }
}

#[test]
fn noon_is_blue_and_a_low_sun_is_red() {
    let noon = Atmosphere::new(&under(NOON, 1.0));
    let zenith = noon.radiance(Vec3::Y, sun_at(NOON));
    assert!(
        zenith.z > 2.0 * zenith.y && zenith.y > 1.5 * zenith.x,
        "{zenith}"
    );
    let dusk = Atmosphere::new(&under(2.0, 1.0));
    let ahead = dusk.radiance(look(2.0, 0.0), sun_at(2.0));
    assert!(
        ahead.x > 2.0 * ahead.y && ahead.y > 2.0 * ahead.z,
        "{ahead}"
    );
    let sunlight = dusk.sunlight();
    assert!(
        sunlight.x > 2.0 * sunlight.y && sunlight.y > 4.0 * sunlight.z,
        "{sunlight}"
    );
}

#[test]
fn the_suns_light_fades_as_it_sinks_and_is_gone_under_the_horizon() {
    let mut sky = Atmosphere::new(&under(90.0, 1.0));
    let mut before = sky.sunlight();
    assert!(
        before.min_element() > 0.7,
        "straight down it keeps most: {before}"
    );
    for tenths in (-20..900).rev() {
        let degrees = tenths as f32 * 0.1;
        sky.update(&under(degrees, 1.0));
        let light = sky.sunlight();
        assert!(
            light.cmple(before + 1e-6).all(),
            "{degrees}: {light} after {before}"
        );
        if degrees < -1.1 {
            assert_eq!(light, Vec3::ZERO, "{degrees}: it has set");
        }
        before = light;
    }
}

#[test]
fn haze_dims_the_sun_and_spreads_a_white_glow_around_it() {
    let [clear, hazy] = [0.0, 6.0].map(|haze| Atmosphere::new(&under(NOON, haze)));
    assert!(clear.sunlight().cmpgt(hazy.sunlight()).all());
    let beside = |sky: &Atmosphere| sky.radiance(look(NOON, 15.0), sun_at(NOON));
    let (blue, white) = (beside(&clear), beside(&hazy));
    assert!(
        luminance(white) > 2.0 * luminance(blue),
        "{white} over {blue}"
    );
    assert!(
        blue.z / blue.x > 3.0 * white.z / white.x,
        "{white} over {blue}"
    );
}

#[test]
fn an_update_bakes_the_sky_a_fresh_start_would_and_only_when_something_changed() {
    let mut sky = Atmosphere::new(&under(NOON, 1.0));
    assert!(!sky.update(&under(NOON, 1.0)), "nothing changed");
    let turned = SkyInputs {
        towards_sun: 3.0 * Vec3::new(0.0, sun_at(NOON).y, sun_at(NOON).x),
        ..under(NOON, 1.0)
    };
    let mut bright = under(20.0, 3.0);
    bright.light = Vec3::new(5.0, 4.0, 3.0);
    for inputs in [under(20.0, 1.0), under(20.0, 3.0), bright, under(NOON, 1.0)] {
        assert!(sky.update(&inputs), "{inputs:?}");
        let fresh = Atmosphere::new(&inputs);
        assert_eq!(sky.texels(), fresh.texels(), "{inputs:?}");
        assert_eq!(sky.sunlight(), fresh.sunlight());
        assert_eq!(sky.means(), fresh.means());
    }
    let before = sky.texels().to_vec();
    sky.update(&turned);
    let same = |(a, b): (&[f32; 4], &[f32; 4])| (0..3).all(|c| (a[c] - b[c]).abs() <= 1e-4 * b[c]);
    assert!(
        sky.texels().iter().zip(&before).all(same),
        "the azimuth is the shader's"
    );
}

#[test]
fn wild_inputs_bake_a_finite_sky() {
    let wild = SkyInputs {
        haze: f32::NAN,
        towards_sun: Vec3::ZERO,
        light: Vec3::new(f32::INFINITY, 1.0, 1.0),
    };
    let sky = Atmosphere::new(&wild);
    assert!(sky.texels().iter().flatten().all(|c| c.is_finite()));
    for degrees in [90.0, 0.0, -0.7, -5.0, -40.0, -90.0] {
        for haze in [0.0, 10.0] {
            let sky = Atmosphere::new(&under(degrees, haze));
            let fine = |c: &f32| c.is_finite() && *c >= 0.0;
            assert!(sky.texels().iter().flatten().all(fine), "{degrees}, {haze}");
            let lights = [sky.sunlight(), sky.means()[0], sky.means()[1]];
            assert!(lights.iter().all(|light| light.to_array().iter().all(fine)));
        }
    }
}

#[test]
fn the_means_weigh_each_direction_by_its_solid_angle() {
    let half = SKY_VIEW_HEIGHT / 2;
    let ones = vec![Vec3A::ONE; SKY_VIEW_WIDTH * half];
    // The sphere's zones above and below the dipped horizon.
    let dip = f64::from(HORIZON_DIP).sin();
    for (first, share) in [(half, 1.0 + dip), (0, 1.0 - dip)] {
        let expected = (2.0 * PI * share) as f32;
        let angle = gather(&ones, first).x;
        assert!(
            (angle / expected - 1.0).abs() < 2e-3,
            "{angle} for {expected}"
        );
    }
    let sky = Atmosphere::new(&under(NOON, 1.0));
    let [above, below] = sky.means();
    assert!(above.z > above.x, "the sky is blue: {above}");
    assert!(
        (below.z / below.x - 1.0).abs() < 0.2,
        "the ground is grey: {below}"
    );
}

#[test]
fn the_horizon_dips_as_the_shader_has_it() {
    let dip = horizon(EYE).acos() - 0.5 * PI;
    assert!((f64::from(HORIZON_DIP) - dip).abs() < 1e-8, "{dip}");
}

#[test]
fn settings_stay_in_the_editors_range() {
    let settings = |haze: f32, distance: f32| AtmosphereSettings {
        enabled: true,
        haze,
        distance,
    };
    assert_eq!(settings(-1.0, -1.0).sanitized(), settings(0.0, 0.0));
    assert_eq!(settings(99.0, 99.0).sanitized(), settings(10.0, 50.0));
    let unknown = settings(f32::NAN, f32::NAN).sanitized();
    assert_eq!(unknown, settings(1.0, 0.0));
    let standard = AtmosphereSettings::default();
    assert_eq!(standard.sanitized(), standard);
    assert!(!standard.enabled, "the photo sky stays the default");
    assert_eq!(standard.distance, 0.0, "no air before a room");
}

/// Half a kilometre up: Hillaire's numbers, thinned by the molecules' 8 km and the haze's 1.2.
#[test]
fn far_air_takes_what_the_eyes_height_does() {
    let sky = Atmosphere::new(&under(NOON, 2.0));
    let air = sky.far_air(10.0);
    let (molecules, haze) = ((-0.5f32 / 8.0).exp(), 2.0 * (-0.5f32 / 1.2).exp());
    let expected = Vec3::new(5.802, 13.558, 33.1) * molecules + Vec3::splat(8.396) * haze;
    assert!((air.takes / (expected * 1e-2) - 1.0).abs().max_element() < 1e-4);
    // What the molecules and the haze scatter of what the way takes; the haze keeps the rest.
    let scattered = (air.molecules + air.haze) / sky.sunlight();
    let kept = 1.0 - Vec3::splat(4.4 * haze) / expected;
    assert!((scattered / kept - 1.0).abs().max_element() < 1e-4);
    for none in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(sky.far_air(none), FarAir::default(), "{none}");
    }
}

/// What stands far enough away fades into the sky behind it: the ground's horizon is the end of the same air.
#[test]
fn far_air_without_an_end_looks_like_the_horizon() {
    for height in [NOON, 20.0] {
        let sky = Atmosphere::new(&under(height, 1.0));
        let air = sky.far_air(1.0);
        for round in [30.0, 90.0, 180.0] {
            let dir = look(0.0, round);
            let cosine = dir.dot(sun_at(height));
            let phases = EveryBounce::haze_phases(f64::from(cosine)).0 as f32;
            let molecules = EveryBounce::molecule_phase(f64::from(cosine)) as f32;
            let end = air.molecules * molecules + air.haze * phases + air.glow;
            let ratio = luminance(end) / luminance(sky.radiance(dir, sun_at(height)));
            assert!((0.7..1.3).contains(&ratio), "{height}, {round}: {ratio}");
        }
    }
}

#[test]
fn a_set_sun_leaves_the_far_air_dark() {
    let night = Atmosphere::new(&under(-30.0, 1.0)).far_air(10.0);
    assert_eq!((night.molecules, night.haze), (Vec3::ZERO, Vec3::ZERO));
    assert!(night.takes.min_element() > 0.0 && night.glow.max_element() < 1e-3);
}
