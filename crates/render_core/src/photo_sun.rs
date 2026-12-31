//! The photo sky under the scene's Sun: `sun_mask.slang`'s search for the photo's own, run on the CPU over the decoded
//! faces, the yaw that turns the sky under the light, and the ground that light falls on.

use std::f32::consts::{PI, TAU};

use glam::Vec3;

use crate::atmosphere::GROUND_ALBEDO;
use crate::color::{aces_tonemap_inverse, srgb_to_linear};

/// The environment the search reads: the bake's 128-texel cube, as `ENV_SIZE`.
pub const ENVIRONMENT_EDGE: usize = 128;
/// The bake's `ENV_MIPS`: the coarse grid reads mip 4, the fine grid and the ring mip 2.
const ENVIRONMENT_MIPS: usize = 5;
/// The most sub-texel taps per environment texel, as `fs_skybox_to_cube` takes.
const MAX_TAPS: usize = 16;
const COARSE_LOD: f32 = 4.0;
const FINE_LOD: f32 = 2.0;
const COARSE_LATITUDES: i32 = 18;
const COARSE_LONGITUDES: i32 = 36;
/// tan(1.5 degrees): the fine grid's step.
const FINE_STEP: f32 = 0.026_185_92;
const FINE_HALF: i32 = 6;
/// The disk the bake masks, 10 degrees; its cap fades out between there and the ring.
const DISK_COS: f32 = 0.984_807_7;
const RING_COS: f32 = 0.978_147_6;
const RING_SIN: f32 = 0.207_911_69;
const RING_TAPS: usize = 16;
/// A disk that outshines its ring this much is a sun.
const CONTRAST: f32 = 3.0;

/// A sky's radiance along a unit direction at a mip of its cube, as `ISkyRadiance`.
pub trait SkyRadiance {
    fn radiance(&self, dir: Vec3, lod: f32) -> Vec3;
}

/// The sun a search found: `dir` is zero when the sky has none, and `ring` is the sky that takes its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunMask {
    pub dir: Vec3,
    pub ring: Vec3,
}

impl SunMask {
    /// `sun_masked`: the `radiance` a sky keeps towards `dir`, no more than the ring's inside the sun's disk.
    pub fn masked(&self, radiance: Vec3, dir: Vec3) -> Vec3 {
        let t = ((dir.dot(self.dir) - RING_COS) / (DISK_COS - RING_COS)).clamp(0.0, 1.0);
        radiance.lerp(radiance.min(self.ring), t * t * (3.0 - 2.0 * t))
    }
}

/// A sun outshines its sky in every channel; a photo's blue glow around it only in green and blue.
pub fn sun_mask_level(c: Vec3) -> f32 {
    c.min_element()
}

/// A unit vector across `n`; the fine grid and the ring lie in the plane it spans with `n`.
pub fn sun_search_tangent(n: Vec3) -> Vec3 {
    let up = if n.y.abs() < 0.999 { Vec3::Y } else { Vec3::X };
    up.cross(n).normalize()
}

/// The brightest coarse cell, twice re-centred on what outshines half of it: a photo's flat-topped disk has no peak.
pub fn find_sun<S: SkyRadiance + ?Sized>(sky: &S) -> SunMask {
    let mut centre = Vec3::Y;
    let mut coarse_peak = 0.0_f32;
    for j in 0..COARSE_LATITUDES {
        let lat = (10.0 * j as f32 - 85.0).to_radians();
        for i in 0..COARSE_LONGITUDES {
            let lon = (10.0 * i as f32).to_radians();
            let dir = Vec3::new(lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin());
            let level = sun_mask_level(sky.radiance(dir, COARSE_LOD));
            if level > coarse_peak {
                coarse_peak = level;
                centre = dir;
            }
        }
    }
    let mut peak = 0.0_f32;
    for _ in 0..2 {
        let t = sun_search_tangent(centre);
        let b = centre.cross(t);
        let mut weighted = Vec3::ZERO;
        for y in -FINE_HALF..=FINE_HALF {
            for x in -FINE_HALF..=FINE_HALF {
                let dir = (centre + (x as f32 * t + y as f32 * b) * FINE_STEP).normalize();
                let level = sun_mask_level(sky.radiance(dir, FINE_LOD));
                peak = peak.max(level);
                weighted += (level - 0.5 * coarse_peak).max(0.0) * dir;
            }
        }
        if weighted.length_squared() > 0.0 {
            centre = weighted.normalize();
        }
    }
    let t = sun_search_tangent(centre);
    let b = centre.cross(t);
    let mut ring = Vec3::ZERO;
    for k in 0..RING_TAPS {
        let phi = TAU * (k as f32 + 0.5) / RING_TAPS as f32;
        let dir = centre * RING_COS + (phi.cos() * t + phi.sin() * b) * RING_SIN;
        ring += sky.radiance(dir, FINE_LOD);
    }
    let ring = ring / RING_TAPS as f32;
    let dir = if peak > CONTRAST * sun_mask_level(ring) {
        centre
    } else {
        Vec3::ZERO
    };
    SunMask { dir, ring }
}

/// The environment the bake searches: the unmasked 128-texel cube with its mips, linear radiance.
pub struct PhotoEnvironment {
    mips: Vec<CubeLevel>,
}

/// One mip: six square faces back to back, each row-major.
struct CubeLevel {
    edge: usize,
    texels: Vec<Vec3>,
}

impl PhotoEnvironment {
    /// The environment `fs_skybox_to_cube` builds from six sRGB RGBA8 faces of `size` texels; `None` for short faces.
    pub fn new(faces: [&[u8]; 6], size: u32) -> Option<Self> {
        let source = size as usize;
        let face_len = source * source * 4;
        if source == 0 || faces.iter().any(|face| face.len() < face_len) {
            return None;
        }
        let radiance: [f32; 256] =
            std::array::from_fn(|byte| aces_tonemap_inverse(srgb_to_linear(byte as u8)));
        // Each texel averages the taps under its footprint, as the GPU bake's per-tap inverse does.
        let taps = source.div_ceil(ENVIRONMENT_EDGE).clamp(1, MAX_TAPS);
        let mut texels = Vec::with_capacity(6 * ENVIRONMENT_EDGE * ENVIRONMENT_EDGE);
        for face in faces {
            for y in 0..ENVIRONMENT_EDGE {
                for x in 0..ENVIRONMENT_EDGE {
                    let mut sum = Vec3::ZERO;
                    for j in 0..taps {
                        for i in 0..taps {
                            let u = (x as f32 + (i as f32 + 0.5) / taps as f32)
                                / ENVIRONMENT_EDGE as f32;
                            let v = (y as f32 + (j as f32 + 0.5) / taps as f32)
                                / ENVIRONMENT_EDGE as f32;
                            let col = ((u * source as f32) as usize).min(source - 1);
                            let row = ((v * source as f32) as usize).min(source - 1);
                            let texel = &face[(row * source + col) * 4..][..3];
                            sum += Vec3::new(
                                radiance[texel[0] as usize],
                                radiance[texel[1] as usize],
                                radiance[texel[2] as usize],
                            );
                        }
                    }
                    texels.push(sum / (taps * taps) as f32);
                }
            }
        }
        Some(Self::with_mips(texels))
    }

    /// The environment a sky of `radiance`, by unit direction, gives with one look a texel.
    pub fn of(radiance: impl Fn(Vec3) -> Vec3) -> Self {
        let mut texels = Vec::with_capacity(6 * ENVIRONMENT_EDGE * ENVIRONMENT_EDGE);
        let centre = |x: usize| (x as f32 + 0.5) / ENVIRONMENT_EDGE as f32;
        for face in 0..6 {
            for y in 0..ENVIRONMENT_EDGE {
                for x in 0..ENVIRONMENT_EDGE {
                    let dir = cube_direction(face, centre(x), centre(y));
                    texels.push(radiance(dir.normalize()));
                }
            }
        }
        Self::with_mips(texels)
    }

    /// The sun as a unit direction in the cube's frame; `None` when the sky shows none.
    pub fn sun(&self) -> Option<Vec3> {
        let dir = find_sun(self).dir;
        (dir != Vec3::ZERO).then_some(dir)
    }

    /// The full-size texels, face by face and row by row.
    pub fn texels(&self) -> &[Vec3] {
        &self.mips[0].texels
    }

    fn with_mips(texels: Vec<Vec3>) -> Self {
        let mut mips = Vec::with_capacity(ENVIRONMENT_MIPS);
        let mut level = CubeLevel {
            edge: ENVIRONMENT_EDGE,
            texels,
        };
        for _ in 1..ENVIRONMENT_MIPS {
            let next = halve(&level);
            mips.push(level);
            level = next;
        }
        mips.push(level);
        Self { mips }
    }
}

/// A 2x2 box average per face: a texel sits on the corner of its four parents.
fn halve(parent: &CubeLevel) -> CubeLevel {
    let edge = parent.edge / 2;
    let plane = parent.edge * parent.edge;
    let mut texels = Vec::with_capacity(6 * edge * edge);
    for face in 0..6 {
        for y in 0..edge {
            for x in 0..edge {
                let at = |dx: usize, dy: usize| {
                    parent.texels[face * plane + (2 * y + dy) * parent.edge + 2 * x + dx]
                };
                texels.push((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) * 0.25);
            }
        }
    }
    CubeLevel { edge, texels }
}

impl CubeLevel {
    /// Bilinear within a face, clamped at its edges: the seams cost a fraction of a texel.
    fn sample(&self, dir: Vec3) -> Vec3 {
        let (face, u, v) = face_uv(dir);
        let edge = self.edge as f32;
        let fx = u * edge - 0.5;
        let fy = v * edge - 0.5;
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let plane = self.edge * self.edge;
        let texel = |x: f32, y: f32| {
            let x = x.clamp(0.0, edge - 1.0) as usize;
            let y = y.clamp(0.0, edge - 1.0) as usize;
            self.texels[face * plane + y * self.edge + x]
        };
        let top = texel(x0, y0).lerp(texel(x0 + 1.0, y0), tx);
        let bottom = texel(x0, y0 + 1.0).lerp(texel(x0 + 1.0, y0 + 1.0), tx);
        top.lerp(bottom, ty)
    }
}

impl SkyRadiance for PhotoEnvironment {
    fn radiance(&self, dir: Vec3, lod: f32) -> Vec3 {
        let level = (lod.round().max(0.0) as usize).min(self.mips.len() - 1);
        self.mips[level].sample(dir)
    }
}

/// `cube_direction` before it is normalized: where the middle of a cube of half-edge 1 sees `u`, `v` of a face.
pub fn cube_direction(face: usize, u: f32, v: f32) -> Vec3 {
    let (a, b) = (2.0 * u - 1.0, 1.0 - 2.0 * v);
    match face {
        0 => Vec3::new(1.0, b, -a),
        1 => Vec3::new(-1.0, b, a),
        2 => Vec3::new(a, 1.0, -b),
        3 => Vec3::new(a, -1.0, b),
        4 => Vec3::new(a, b, 1.0),
        _ => Vec3::new(-a, b, -1.0),
    }
}

/// The face and its uv that `dir` looks at, in the OpenGL and WebGPU order the faces are stored in.
fn face_uv(dir: Vec3) -> (usize, f32, f32) {
    let a = dir.abs();
    if a.x >= a.y && a.x >= a.z {
        let s = 1.0 / a.x;
        if dir.x > 0.0 {
            (0, (1.0 - dir.z * s) * 0.5, (1.0 - dir.y * s) * 0.5)
        } else {
            (1, (1.0 + dir.z * s) * 0.5, (1.0 - dir.y * s) * 0.5)
        }
    } else if a.y >= a.z {
        let s = 1.0 / a.y;
        if dir.y > 0.0 {
            (2, (1.0 + dir.x * s) * 0.5, (1.0 + dir.z * s) * 0.5)
        } else {
            (3, (1.0 + dir.x * s) * 0.5, (1.0 - dir.z * s) * 0.5)
        }
    } else {
        let s = 1.0 / a.z;
        if dir.z > 0.0 {
            (4, (1.0 + dir.x * s) * 0.5, (1.0 - dir.y * s) * 0.5)
        } else {
            (5, (1.0 - dir.x * s) * 0.5, (1.0 - dir.y * s) * 0.5)
        }
    }
}

/// The photo's sun as a unit direction in the cube's frame; `None` when the photo shows none.
pub fn photo_sun(faces: [&[u8]; 6], size: u32) -> Option<Vec3> {
    PhotoEnvironment::new(faces, size)?.sun()
}

/// The yaw about +Y, in radians, that puts the photo's sun under `light_towards`.
pub fn sky_yaw(photo_sun: Vec3, light_towards: Vec3) -> f32 {
    let yaw = azimuth(light_towards) - azimuth(photo_sun);
    (yaw + PI).rem_euclid(TAU) - PI
}

/// The radiance of level ground under `sunlight` from `towards_sun`, of any length: what a photo sky, whose own ground
/// is as dark whatever the Sun does, lights a scene with from below. The computed sky's table holds the same ground.
pub fn ground_light(towards_sun: Vec3, sunlight: Vec3) -> Vec3 {
    let height = towards_sun.normalize_or_zero().y.max(0.0);
    sunlight * height * (GROUND_ALBEDO / PI)
}

/// The cube direction a drawn direction looks up once the sky turns by `yaw`, as `sky.slang` turns it.
pub fn turn_about_up(dir: Vec3, yaw: f32) -> Vec3 {
    let (sin, cos) = yaw.sin_cos();
    Vec3::new(cos * dir.x + sin * dir.z, dir.y, cos * dir.z - sin * dir.x)
}

fn azimuth(dir: Vec3) -> f32 {
    dir.z.atan2(dir.x)
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::atmosphere::{Atmosphere, SkyInputs};

    struct DiskSky {
        sky: Vec3,
        disk: Vec3,
        disk_dir: Vec3,
        disk_cos: f32,
    }

    impl SkyRadiance for DiskSky {
        fn radiance(&self, dir: Vec3, _lod: f32) -> Vec3 {
            if dir.dot(self.disk_dir) > self.disk_cos {
                self.disk
            } else {
                self.sky
            }
        }
    }

    fn floats(value: &serde_json::Value) -> Vec<f32> {
        value
            .as_array()
            .expect("an array of numbers")
            .iter()
            .map(|n| n.as_f64().expect("a number") as f32)
            .collect()
    }

    fn assert_within(name: &str, got: Vec3, want: &serde_json::Value, abs: f32, rel: f32) {
        let want = floats(want);
        for (component, (g, w)) in got.to_array().iter().zip(want).enumerate() {
            assert!(
                (g - w).abs() <= abs + rel * w.abs(),
                "{name}: component {component} is {g}, the GPU reference {w}"
            );
        }
    }

    /// Six RGBA8 faces: `sun_byte` within `radius` of `sun`, `sky_byte` elsewhere.
    fn photo(edge: usize, sun: Vec3, radius: f32, sky_byte: u8, sun_byte: u8) -> Vec<Vec<u8>> {
        let cos = radius.cos();
        (0..6)
            .map(|face| {
                let mut bytes = Vec::with_capacity(edge * edge * 4);
                for y in 0..edge {
                    for x in 0..edge {
                        let u = (x as f32 + 0.5) / edge as f32;
                        let v = (y as f32 + 0.5) / edge as f32;
                        let byte = if cube_direction(face, u, v).normalize().dot(sun) > cos {
                            sun_byte
                        } else {
                            sky_byte
                        };
                        bytes.extend([byte, byte, byte, 255]);
                    }
                }
                bytes
            })
            .collect()
    }

    fn faces(bytes: &[Vec<u8>]) -> [&[u8]; 6] {
        std::array::from_fn(|face| bytes[face].as_slice())
    }

    #[test]
    fn find_sun_meets_the_gpu_vectors() {
        let doc: serde_json::Value =
            serde_json::from_str(include_str!("../../../shaders/tests/vectors/sun_mask.json"))
                .expect("the vectors parse");
        let cases = doc["cases"].as_array().expect("a cases list");
        assert!(cases.len() >= 20, "the vectors lost their cases");
        for case in cases {
            let name = case["name"].as_str().expect("a case name");
            let input = &case["inputs"];
            let sky = DiskSky {
                sky: Vec3::from_slice(&floats(&input["sky"])),
                disk: Vec3::from_slice(&floats(&input["disk"])),
                disk_dir: Vec3::from_slice(&floats(&input["disk_dir"])),
                disk_cos: floats(&input["disk_cos"])[0],
            };
            let mask = find_sun(&sky);
            assert_within(name, mask.dir, &case["outputs"]["find_sun.dir"], 1e-4, 1e-3);
            assert_within(
                name,
                mask.ring,
                &case["outputs"]["find_sun.ring"],
                1e-5,
                1e-4,
            );
            let radiance = Vec3::from_slice(&floats(&input["radiance"]));
            let masked = mask.masked(radiance, Vec3::from_slice(&floats(&input["dir"])));
            assert_within(name, masked, &case["outputs"]["sun_masked"], 1e-4, 1e-3);
        }
    }

    #[test]
    fn a_cube_direction_and_its_place_are_the_shaders() {
        let doc: serde_json::Value = serde_json::from_str(include_str!(
            "../../../shaders/tests/vectors/sky_table.json"
        ))
        .expect("the vectors parse");
        let cases = doc["cases"].as_array().expect("a cases list");
        assert!(cases.len() >= 20, "the vectors lost their cases");
        for case in cases {
            let name = case["name"].as_str().expect("a case name");
            let input = &case["inputs"];
            let face = floats(&input["face"])[0] as usize;
            let uv = floats(&input["uv"]);
            let dir = cube_direction(face, uv[0], uv[1]);
            let want = &case["outputs"]["cube_direction"];
            assert_within(name, dir.normalize(), want, 1e-6, 1e-5);
            let (back, u, v) = face_uv(dir);
            assert_eq!(back, face, "{name}");
            assert!(
                (u - uv[0]).abs() + (v - uv[1]).abs() < 1e-5,
                "{name}: {u}, {v}"
            );
        }
    }

    #[test]
    fn a_sky_by_direction_fills_the_cube_it_is_read_from() {
        let sky = PhotoEnvironment::of(|dir| dir);
        assert_eq!(sky.texels().len(), 6 * ENVIRONMENT_EDGE * ENVIRONMENT_EDGE);
        for dir in [Vec3::X, Vec3::NEG_Z, Vec3::new(0.3, -0.8, 0.4).normalize()] {
            for lod in [0.0, 2.0] {
                let seen = sky.radiance(dir, lod);
                assert!((seen - dir).length() < 1e-2, "{seen} towards {dir}");
            }
        }
    }

    #[test]
    fn a_photo_sun_is_found_where_it_is_drawn() {
        let sun = Vec3::new(0.3, 0.6, -0.74).normalize();
        let bytes = photo(256, sun, 6.0_f32.to_radians(), 90, 255);
        let found = photo_sun(faces(&bytes), 256).expect("the photo has a sun");
        assert!(
            found.angle_between(sun) < 1.5_f32.to_radians(),
            "found {found} for a sun at {sun}"
        );
    }

    #[test]
    fn a_photo_without_a_sun_has_none() {
        let bytes = photo(64, Vec3::X, 0.0, 90, 90);
        assert_eq!(photo_sun(faces(&bytes), 64), None);
    }

    #[test]
    fn the_turned_sky_draws_its_sun_at_the_light() {
        let sun = Vec3::new(1.0, 0.4, 0.0).normalize();
        let light = Vec3::new(-0.5, 0.7, 0.5).normalize();
        let yaw = sky_yaw(sun, light);
        assert!((-PI..=PI).contains(&yaw));
        // The sky looks up `turn_about_up(dir, yaw)`, so the drawn sun sits where that lookup gives `sun`.
        let drawn = turn_about_up(sun, -yaw);
        assert!((turn_about_up(drawn, yaw) - sun).length() < 1e-5);
        assert!(
            (drawn.y - sun.y).abs() < 1e-6,
            "the sun keeps its elevation"
        );
        let drawn_flat = Vec2::new(drawn.x, drawn.z).normalize();
        let light_flat = Vec2::new(light.x, light.z).normalize();
        assert!(drawn_flat.dot(light_flat) > 0.999_99);
    }

    #[test]
    fn the_ground_sends_back_its_share_of_the_light_that_falls_on_it() {
        let sunlight = Vec3::new(5.0, 4.0, 2.0);
        let overhead = ground_light(Vec3::Y * 7.0, sunlight);
        assert!((overhead - sunlight * 0.3 / PI).length() < 1e-6);
        let at_30_degrees = ground_light(Vec3::new(3.0_f32.sqrt(), 1.0, 0.0), sunlight);
        assert!((at_30_degrees - 0.5 * overhead).length() < 1e-6);
        assert_eq!(
            ground_light(Vec3::new(1.0, -0.2, 0.0), sunlight),
            Vec3::ZERO,
            "a set Sun"
        );
        assert_eq!(
            ground_light(Vec3::ZERO, sunlight),
            Vec3::ZERO,
            "no direction"
        );
    }

    /// The computed sky draws this ground and what the sky itself lights it with, which is blue.
    #[test]
    fn the_computed_sky_stands_over_the_same_ground() {
        let towards_sun = Vec3::new(0.5, 0.8, 0.3);
        let sky = Atmosphere::new(&SkyInputs {
            haze: 0.0,
            towards_sun,
            light: Vec3::splat(5.0),
        });
        let ground = ground_light(towards_sun, sky.sunlight());
        let drawn = sky.radiance(Vec3::NEG_Y, towards_sun) / ground;
        assert!((1.0..1.1).contains(&drawn.x), "in red {drawn}");
        assert!(
            (1.0..1.5).contains(&drawn.z) && drawn.z > drawn.x,
            "in blue {drawn}"
        );
    }
}
