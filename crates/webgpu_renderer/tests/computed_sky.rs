//! The sky computed from the Sun and the air, on a real adapter: every mode draws it, lights with it and turns it with
//! the Sun. What it should look like comes from `render_core::atmosphere`, which the shaders only read a table of.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec3};
use kataglyphis_render_core::atmosphere::{Atmosphere, FarAir, SkyInputs, HORIZON_DIP};
use kataglyphis_webgpu_renderer::asset::skybox::CubemapFaces;
use kataglyphis_webgpu_renderer::render::forward::{RasterPath, SkyMode};
use kataglyphis_webgpu_renderer::render::ibl::{half_to_f32, ENV_SIZE, IRRADIANCE_SIZE};
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{CpuMaterial, CpuPrimitive, CpuScene, Vertex};
use kataglyphis_webgpu_renderer::{EquirectImage, ForwardRenderer, GpuContext, OrbitCamera};

const W: u32 = 96;
const H: u32 = 64;
const MODES: [(RasterPath, RenderMode); 4] = [
    (RasterPath::Forward, RenderMode::Raster),
    (RasterPath::Deferred, RenderMode::Raster),
    (RasterPath::Forward, RenderMode::RayTraced),
    (RasterPath::Forward, RenderMode::PathTraced),
];
/// `sky_view.slang`'s.
const SUN_DISK_GAIN: f32 = 10.0;

/// A direction `height` degrees over the horizontal at `azimuth` degrees about up.
fn towards(height: f32, azimuth: f32) -> Vec3 {
    let (up, along) = height.to_radians().sin_cos();
    let (z, x) = azimuth.to_radians().sin_cos();
    Vec3::new(along * x, up, along * z)
}

fn mirror() -> CpuMaterial {
    CpuMaterial {
        metallic_factor: 1.0,
        roughness_factor: 0.0,
        ..CpuMaterial::default()
    }
}

fn chalk() -> CpuMaterial {
    CpuMaterial {
        metallic_factor: 0.0,
        roughness_factor: 1.0,
        ..CpuMaterial::default()
    }
}

/// The side of the box from -1 to 1 that faces `normal`.
fn side(normal: Vec3, material: &CpuMaterial) -> CpuPrimitive {
    let across = if normal.y == 0.0 { Vec3::Y } else { Vec3::X };
    let along = across.cross(normal);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    CpuPrimitive {
        vertices: corners
            .map(|(a, b)| Vertex {
                position: (normal + a * along + b * across).to_array(),
                normal: normal.to_array(),
                uv: [0.0; 2],
                tangent: along.extend(1.0).to_array(),
                joints: [0.0; 4],
                weights: [0.0; 4],
                color: [1.0; 4],
                uv1: [0.0; 2],
            })
            .to_vec(),
        indices: vec![0, 1, 2, 0, 2, 3],
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material: material.clone(),
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// A box under the computed sky.
struct Stage {
    gpu: GpuContext,
    renderer: ForwardRenderer,
}

impl Stage {
    fn new(material: &CpuMaterial) -> Option<Self> {
        let gpu = GpuContext::headless_or_skip()?;
        let normals = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z, Vec3::Y];
        let scene = CpuScene {
            primitives: normals.map(|normal| side(normal, material)).to_vec(),
            ..CpuScene::default()
        };
        let mut renderer = ForwardRenderer::new(&gpu, W, H);
        renderer.upload_scene(&gpu, &scene);
        renderer.atmosphere.enabled = true;
        renderer.bloom_strength = 0.0;
        renderer.ssao_strength = 0.0;
        renderer.trace_settings.samples_per_pixel = 32;
        renderer.trace_settings.max_bounces = 2;
        renderer.set_trace_source(Arc::new(scene));
        let built = renderer
            .tracer_mut()
            .finish_build(&gpu, Duration::from_secs(120));
        assert!(built, "{:?}", renderer.trace_status());
        Some(Self { gpu, renderer })
    }

    /// The Sun towards `sun`, and how strongly the sky lights the scene.
    fn set_sun(&mut self, sun: Vec3, sky_light: f32) {
        self.renderer.light_dir_ambient = sun.extend(sky_light);
    }

    /// The sky the settings ask for, computed apart from the renderer.
    fn sky(&self) -> Atmosphere {
        let light = self.renderer.light_color_intensity;
        Atmosphere::new(&SkyInputs {
            haze: self.renderer.atmosphere.haze,
            towards_sun: self.renderer.light_dir_ambient.truncate(),
            light: light.truncate() * light.w,
        })
    }

    /// One frame's radiance per pixel.
    fn frame(&mut self, (path, mode): (RasterPath, RenderMode), camera: &OrbitCamera) -> Vec<Vec3> {
        self.renderer.raster_path = path;
        self.renderer.render_mode = mode;
        self.renderer.reset_accumulation();
        self.renderer
            .render_to_pixels(&self.gpu, W, H, camera)
            .expect("renders");
        assert_eq!(self.renderer.drawn_mode(), mode, "another mode was drawn");
        let hdr = self
            .renderer
            .read_hdr_target(&self.gpu)
            .expect("reads back");
        hdr.as_chunks::<4>()
            .0
            .iter()
            .map(|texel| Vec3::from_slice(&texel.map(half_to_f32)))
            .collect()
    }
}

/// Looks along `dir`, its back to the box.
fn away_along(dir: Vec3) -> OrbitCamera {
    OrbitCamera {
        target: 10.0 * dir,
        radius: 5.0,
        yaw_deg: (-dir.z).atan2(-dir.x).to_degrees(),
        pitch_deg: (-dir.y).asin().to_degrees(),
        ..OrbitCamera::default()
    }
}

/// The direction each pixel's centre looks along.
fn looks(camera: &OrbitCamera) -> Vec<Vec3> {
    let to_world = camera.view_projection(W as f32 / H as f32).inverse();
    let eye = camera.eye();
    (0..W * H)
        .map(|index| {
            let x = ((index % W) as f32 + 0.5) / W as f32 * 2.0 - 1.0;
            let y = 1.0 - ((index / W) as f32 + 0.5) / H as f32 * 2.0;
            (to_world.project_point3(Vec3::new(x, y, 0.5)) - eye).normalize()
        })
        .collect()
}

/// How far `dir` looks over the sky's horizon, in radians.
fn over_horizon(dir: Vec3) -> f32 {
    dir.y.asin() + HORIZON_DIP
}

/// The largest relative difference of a channel.
fn off(seen: Vec3, expected: Vec3) -> f32 {
    ((seen - expected) / expected).abs().max_element()
}

/// Down to a low red Sun, whose own disk the horizon cuts.
#[test]
fn every_mode_draws_the_sky_and_the_sun_in_it() {
    const SIZE: f32 = 10.0;
    let Some(mut stage) = Stage::new(&chalk()) else {
        return;
    };
    stage.renderer.sun_angular_size = SIZE;
    let camera_fov = OrbitCamera::default().fov_y_deg;
    let pixel = (camera_fov / H as f32).to_radians();
    let rim = (0.5 * SIZE).to_radians();
    for (height, azimuth) in [(20.0, 30.0), (3.0, 200.0)] {
        let sun = towards(height, azimuth);
        stage.set_sun(sun, 1.0);
        let camera = away_along(towards(8.0, azimuth + 10.0));
        let (sky, looks) = (stage.sky(), looks(&camera));
        for mode in MODES {
            let seen = stage.frame(mode, &camera);
            assert_eq!(stage.renderer.sky_mode(), SkyMode::Atmosphere);
            // Pixels on the ground, in the sky and in the disk, and the worst of each.
            let mut parts = [(0, 0.0_f32); 3];
            for (seen, dir) in seen.iter().zip(&looks) {
                let (over, from_sun) = (over_horizon(*dir), dir.angle_between(sun));
                // A pixel on an edge sees both of its sides, and the disk's own edge is soft.
                if over.abs() < pixel || (from_sun - rim).abs() < pixel + 0.12 * rim {
                    continue;
                }
                let in_disk = over > 0.0 && from_sun < rim;
                let mut expected = sky.radiance(*dir, sun);
                if in_disk {
                    expected += SUN_DISK_GAIN * sky.sunlight();
                }
                let part = &mut parts[if in_disk { 2 } else { usize::from(over > 0.0) }];
                *part = (part.0 + 1, part.1.max(off(*seen, expected)));
            }
            eprintln!("the Sun at {height}, {mode:?}: ground, sky and disk {parts:?}");
            // A path-traced pixel averages the sky over itself.
            let most = if mode.1 == RenderMode::PathTraced {
                0.05
            } else {
                0.01
            };
            for ((pixels, worst), least) in parts.into_iter().zip([1000, 2000, 60]) {
                assert!(pixels >= least, "{mode:?}: only {pixels} pixels to compare");
                assert!(
                    worst < most,
                    "the Sun at {height}, {mode:?}: {worst} off the sky"
                );
            }
        }
    }
}

/// The side of the box a ray meets away from the side's edges, by its normal.
fn side_met(eye: Vec3, dir: Vec3) -> Option<Vec3> {
    let near = (-dir.signum() - eye) / dir;
    let first = near.max_element();
    let at = (eye + first * dir).abs();
    let normal = Vec3::select(near.cmpeq(Vec3::splat(first)), -dir.signum(), Vec3::ZERO);
    let across = Vec3::select(normal.cmpeq(Vec3::ZERO), at, Vec3::ZERO);
    (first > 0.0 && across.max_element() < 0.93).then_some(normal)
}

/// Two sides of a mirrored box show the sky a quarter turn to each side of the camera, wherever the Sun is.
#[test]
fn a_mirror_shows_the_sky_that_is_there_in_every_mode() {
    let Some(mut stage) = Stage::new(&mirror()) else {
        return;
    };
    let camera = OrbitCamera {
        target: Vec3::ZERO,
        radius: 3.2,
        yaw_deg: 45.0,
        pitch_deg: 0.0,
        fov_y_deg: 60.0,
        ..OrbitCamera::default()
    };
    let eye = camera.eye();
    let mirrored: Vec<(usize, Vec3)> = looks(&camera)
        .into_iter()
        .enumerate()
        .filter_map(|(pixel, dir)| Some((pixel, dir.reflect(side_met(eye, dir)?))))
        // A mirror's lobe still spreads a few degrees, which only the horizon shows.
        .filter(|(_, dir)| over_horizon(*dir).abs() > 5.0_f32.to_radians())
        .collect();
    assert!(mirrored.len() > 800, "{} pixels to compare", mirrored.len());
    // Neither Sun lights a side the camera sees.
    for (azimuth, other) in [(205.0, 295.0), (250.0, 160.0)] {
        let sun = towards(15.0, azimuth);
        stage.set_sun(sun, 1.0);
        let sky = stage.sky();
        // The control: a sky that stayed behind while the Sun turned a quarter is far outside the bound below.
        let behind = towards(15.0, other);
        let moved = mirrored
            .iter()
            .map(|(_, dir)| off(sky.radiance(*dir, behind), sky.radiance(*dir, sun)));
        let moved = moved.sum::<f32>() / mirrored.len() as f32;
        assert!(moved > 0.15, "a turned sky looks much the same: {moved}");
        for mode in MODES {
            let seen = stage.frame(mode, &camera);
            let strays = mirrored
                .iter()
                .map(|(pixel, dir)| off(seen[*pixel], sky.radiance(*dir, sun)));
            let (sum, worst) = strays.fold((0.0, 0.0_f32), |(sum, worst), stray| {
                (sum + stray, worst.max(stray))
            });
            let mean = sum / mirrored.len() as f32;
            eprintln!(
                "the Sun at {azimuth}, {mode:?}: {mean} off, {worst} at worst; behind {moved}"
            );
            assert!(
                mean < 0.03,
                "the Sun at {azimuth}, {mode:?}: the mirror is {mean} off the sky"
            );
        }
    }
}

/// The direction a cube texel looks at, as `cube_direction` in `ibl.slang`.
fn texel_dir(face: u32, texel: usize, size: u32) -> Vec3 {
    let at = |index: usize| 2.0 * (index as f32 + 0.5) / size as f32 - 1.0;
    let (a, b) = (at(texel % size as usize), -at(texel / size as usize));
    match face {
        0 => Vec3::new(1.0, b, -a),
        1 => Vec3::new(-1.0, b, a),
        2 => Vec3::new(a, 1.0, -b),
        3 => Vec3::new(a, -1.0, b),
        4 => Vec3::new(a, b, 1.0),
        _ => Vec3::new(-a, b, -1.0),
    }
    .normalize()
}

/// The sky's mean over the half of the sphere about each of `axes`, weighed by the cosine: what a surface there is lit by.
fn cosine_means<const N: usize>(axes: [Vec3; N], sky: impl Fn(Vec3) -> Vec3) -> [Vec3; N] {
    const ROWS: usize = 180;
    let mut sums = [(Vec3::ZERO, 0.0_f32); N];
    for row in 0..ROWS {
        let up = (row as f32 + 0.5) / ROWS as f32 * 2.0 - 1.0;
        for column in 0..ROWS {
            let round = (column as f32 + 0.5) / ROWS as f32 * 2.0 * PI;
            let flat = (1.0 - up * up).sqrt();
            let dir = Vec3::new(flat * round.cos(), up, flat * round.sin());
            let radiance = sky(dir);
            for ((light, weight), axis) in sums.iter_mut().zip(axes) {
                let cosine = dir.dot(axis).max(0.0);
                *light += radiance * cosine;
                *weight += cosine;
            }
        }
    }
    sums.map(|(light, weight)| light / weight)
}

/// The maps are baked with the Sun towards +X, wherever it is: the shaders turn what they look up.
#[test]
fn the_baked_maps_hold_the_sky_and_what_it_lights_with() {
    let Some(mut stage) = Stage::new(&chalk()) else {
        return;
    };
    stage.set_sun(towards(12.0, 75.0), 1.0);
    stage.frame(MODES[0], &OrbitCamera::default());
    let (sky, baked_sun) = (stage.sky(), towards(12.0, 0.0));
    let maps = stage
        .renderer
        .environment()
        .expect("the sky lights the scene");
    let axes = [0, 1, 2, 3, 4, 5].map(|face| texel_dir(face, 0, 1));
    let expected = cosine_means(axes, |dir| sky.radiance(dir, baked_sun));
    let mut astray = 0.0_f32;
    for (face, expected) in (0..6).zip(expected) {
        let mut worst = 0.0_f32;
        for (texel, seen) in maps
            .read_environment_face(&stage.gpu, face, 0)
            .iter()
            .enumerate()
        {
            let dir = texel_dir(face, texel, ENV_SIZE);
            // The ground and the sky meet there, and rounding picks one of them.
            if over_horizon(dir).abs() > 1e-4 {
                worst = worst.max(off(Vec3::from(*seen), sky.radiance(dir, baked_sun)));
            }
        }
        let light = maps.read_irradiance_face(&stage.gpu, face);
        let middle = (IRRADIANCE_SIZE / 2 * (IRRADIANCE_SIZE + 1)) as usize;
        let row = IRRADIANCE_SIZE as usize;
        let around = [middle, middle - 1, middle - row, middle - row - 1];
        let lit = around
            .map(|texel| Vec3::from(light[texel]))
            .iter()
            .sum::<Vec3>()
            / 4.0;
        eprintln!("face {face}: the sky {worst} off, its light {lit} for {expected}");
        assert!(worst < 0.005, "face {face} holds another sky: {worst} off");
        astray = astray.max((lit - expected).abs().max_element() / expected.max_element());
    }
    // The light's filter reads coarse mips, which carry some of the horizon's glow across it.
    assert!(
        astray < 0.03,
        "the light strays by {astray} of its brightest channel"
    );
}

/// The box's sunlit sides under no sky light: their radiance is the Sun's light times what they reflect of it.
#[test]
fn the_air_dims_and_reddens_the_suns_light_in_every_mode() {
    let Some(mut stage) = Stage::new(&chalk()) else {
        return;
    };
    let camera = OrbitCamera {
        target: Vec3::ZERO,
        radius: 5.0,
        yaw_deg: 45.0,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    };
    let eye = camera.eye();
    let on_box: Vec<usize> = looks(&camera)
        .into_iter()
        .enumerate()
        .filter_map(|(pixel, dir)| side_met(eye, dir).map(|_| pixel))
        .collect();
    assert!(on_box.len() > 300, "{} pixels on the box", on_box.len());
    for height in [25.0, 3.0, -3.0] {
        stage.set_sun(towards(height, 40.0), 0.0);
        let light = stage.renderer.light_color_intensity;
        let share = stage.sky().sunlight() / (light.truncate() * light.w);
        for mode in MODES {
            let mut mean = |atmosphere: bool| {
                stage.renderer.atmosphere.enabled = atmosphere;
                let seen = stage.frame(mode, &camera);
                on_box.iter().map(|pixel| seen[*pixel]).sum::<Vec3>() / on_box.len() as f32
            };
            let (over_the_air, through_it) = (mean(false), mean(true));
            let kept = through_it / over_the_air;
            eprintln!("the Sun at {height}, {mode:?}: {over_the_air} becomes {through_it}, {kept} for {share}");
            assert!(over_the_air.min_element() > 0.05, "the Sun lights the box");
            assert!(
                (kept - share).abs().max_element() < 0.005,
                "{mode:?}: {kept} for {share}"
            );
        }
    }
}

/// The light of an endless way through `air` along `dir`: its two kinds' phase functions and the glow.
fn endless(air: &FarAir, dir: Vec3, sun: Vec3) -> Vec3 {
    let cosine = dir.dot(sun);
    let even = 3.0 / (16.0 * PI) * (1.0 + cosine * cosine);
    let ahead = 0.72 / (2.64 * (1.64 - 1.6 * cosine).powf(1.5));
    (air.molecules + air.haze * ahead) * even + air.glow
}

/// The box through as much air as the settings say, against the same box without any; the sky is the same behind both.
#[test]
fn the_air_before_the_box_dims_it_and_sends_its_own_light_in_every_mode() {
    const DISTANCE: f32 = 40.0;
    let Some(mut stage) = Stage::new(&chalk()) else {
        return;
    };
    let camera = OrbitCamera {
        target: Vec3::ZERO,
        radius: 5.0,
        yaw_deg: 45.0,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    };
    let (eye, looks) = (camera.eye(), looks(&camera));
    let sun = towards(25.0, 40.0);
    stage.set_sun(sun, 1.0);
    let air = stage.sky().far_air(DISTANCE);
    // The box is open below, which changes nothing of its size.
    let size = Vec3::splat(2.0).length();
    for mode in MODES {
        let mut frame = |distance: f32| {
            stage.renderer.atmosphere.distance = distance;
            stage.frame(mode, &camera)
        };
        let (clear, seen) = (frame(0.0), frame(DISTANCE));
        let (mut on_box, mut in_sky, mut worst, mut least) = (0, 0, 0.0_f32, f32::MAX);
        for ((clear, seen), dir) in clear.iter().zip(&seen).zip(&looks) {
            let near = (-dir.signum() - eye) / dir;
            let way = near.max_element();
            if side_met(eye, *dir).is_some() {
                let left = (-air.takes * way / size).exp();
                let expected = *clear * left + endless(&air, *dir, sun) * (1.0 - left);
                worst = worst.max(off(*seen, expected));
                least = least.min(off(*seen, *clear));
                on_box += 1;
            } else if (eye + way * *dir).abs().max_element() > 1.1 {
                assert_eq!(seen, clear, "{mode:?}: the sky has its air already");
                in_sky += 1;
            }
        }
        eprintln!(
            "{mode:?}: {worst} off over {on_box} pixels, {least} from the clear box at least"
        );
        assert!(
            on_box > 300 && in_sky > 1000,
            "{on_box} and {in_sky} pixels"
        );
        assert!(least > 0.1, "{mode:?}: the air shows on every pixel");
        assert!(worst < 0.01, "{mode:?}: {worst} off the air");
    }
    stage.renderer.atmosphere.enabled = false;
    let photo = |stage: &mut Stage, distance: f32| {
        stage.renderer.atmosphere.distance = distance;
        stage.frame(MODES[0], &camera)
    };
    let same = photo(&mut stage, 0.0) == photo(&mut stage, DISTANCE);
    assert!(same, "another sky has no such air");
}

/// Whatever is loaded while the computed sky shows waits for the photo's return.
#[test]
fn the_photos_light_returns_when_the_computed_sky_goes() {
    let Some(mut stage) = Stage::new(&chalk()) else {
        return;
    };
    let camera = OrbitCamera::default();
    let one_colour = |radiance: [f32; 3]| EquirectImage::constant(8, 4, radiance);
    stage.set_sun(towards(30.0, 40.0), 1.0);
    // Before the sky's first frame, when there are no maps of it yet.
    stage
        .renderer
        .set_environment(&stage.gpu, &one_colour([0.9, 0.1, 0.1]));
    let computed = stage.frame(MODES[0], &camera);
    stage.renderer.clear_environment(&stage.gpu);
    assert!(
        stage.frame(MODES[0], &camera) == computed,
        "the maps were not the sky's"
    );

    stage.renderer.atmosphere.enabled = false;
    let faces = CubemapFaces::solid([[40, 90, 160, 255]; 6]);
    stage.renderer.set_skybox(&stage.gpu, &faces);
    stage
        .renderer
        .set_environment(&stage.gpu, &one_colour([0.1, 0.1, 0.9]));
    let photo = stage.frame(MODES[0], &camera);
    assert!(photo != computed, "the photo looks like the computed sky");
    stage.renderer.atmosphere.enabled = true;
    assert!(
        stage.frame(MODES[0], &camera) == computed,
        "the sky changed meanwhile"
    );
    stage.renderer.atmosphere.enabled = false;
    assert!(
        stage.frame(MODES[0], &camera) == photo,
        "the photo's light is gone"
    );
}
