//! The traced modes' punctual lights, the ray tracer's ambient and the path tracer's environment on a real adapter: lit where raster
//! lights, the analytic radiance, traced shadows.

use std::sync::Arc;
use std::time::Duration;

use glam::{DVec3, Mat4, Vec2, Vec3, Vec4};
use kataglyphis_render_core::photo_sun::{cube_direction, turn_about_up};
use kataglyphis_webgpu_renderer::asset::skybox::CubemapFaces;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::{FurnaceSettings, RenderMode, TraceSettings};
use kataglyphis_webgpu_renderer::scene::{
    CpuLight, CpuLightKind, CpuMaterial, CpuPrimitive, CpuScene, MaterialLayers, Vertex,
};
use kataglyphis_webgpu_renderer::{EquirectImage, ForwardRenderer, GpuContext, OrbitCamera};

mod common;
#[path = "common/direct.rs"]
mod direct;

const SIZE: u32 = 64;

/// A renderer with its traced scene built, lit by the scene's punctual lights alone: no sun, no sky light, no bloom or SSAO.
struct Rig {
    gpu: GpuContext,
    renderer: ForwardRenderer,
    camera: OrbitCamera,
}

impl Rig {
    fn new(scene: &CpuScene, camera: OrbitCamera) -> Option<Self> {
        let gpu = GpuContext::headless_or_skip()?;
        let mut renderer = ForwardRenderer::new(&gpu, SIZE, SIZE);
        renderer.upload_scene(&gpu, scene);
        renderer.set_trace_source(Arc::new(scene.clone()));
        renderer.bloom_strength = 0.0;
        renderer.ssao_strength = 0.0;
        renderer.light_color_intensity.w = 0.0;
        renderer.light_dir_ambient.w = 0.0;
        renderer.trace_settings = TraceSettings {
            samples_per_pixel: 16,
            max_bounces: 2,
            furnace: None,
            ..TraceSettings::default()
        };
        let built = renderer
            .tracer_mut()
            .finish_build(&gpu, Duration::from_secs(120));
        assert!(built, "{:?}", renderer.trace_status());
        Some(Self {
            gpu,
            renderer,
            camera,
        })
    }

    /// The HDR radiance after `frames` frames in `mode`.
    fn radiance(&mut self, mode: RenderMode, frames: u32) -> Vec<Vec3> {
        self.renderer.render_mode = mode;
        for _ in 0..frames {
            self.renderer
                .render_to_pixels(&self.gpu, SIZE, SIZE, &self.camera)
                .expect("renders");
        }
        let bits = self
            .renderer
            .read_hdr_target(&self.gpu)
            .expect("reads back");
        bits.as_chunks::<4>()
            .0
            .iter()
            .map(|p| Vec3::new(half_to_f32(p[0]), half_to_f32(p[1]), half_to_f32(p[2])))
            .collect()
    }

    /// Where each pixel centre's camera ray meets the ground (x, z), as `trace_shading.slang`'s `camera_ray` casts it.
    fn ground(&self) -> Vec<Vec2> {
        let inverse = self.camera.view_projection(1.0).inverse();
        (0..SIZE * SIZE)
            .map(|i| {
                let (px, py) = ((i % SIZE) as f32 + 0.5, (i / SIZE) as f32 + 0.5);
                let ndc = Vec2::new(px / SIZE as f32 * 2.0 - 1.0, 1.0 - py / SIZE as f32 * 2.0);
                let near = inverse.project_point3(ndc.extend(0.0));
                let far = inverse.project_point3(ndc.extend(1.0));
                let hit = near + (far - near) * (near.y / (near.y - far.y));
                Vec2::new(hit.x, hit.z)
            })
            .collect()
    }
}

fn vertex(position: Vec3, normal: Vec3) -> Vertex {
    Vertex {
        position: position.to_array(),
        normal: normal.to_array(),
        uv: [0.0, 0.0],
        tangent: [1.0, 0.0, 0.0, 1.0],
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0; 4],
        uv1: [0.0, 0.0],
    }
}

/// A white dielectric of `roughness`.
fn white(roughness: f32) -> CpuMaterial {
    CpuMaterial {
        metallic_factor: 0.0,
        roughness_factor: roughness,
        ..CpuMaterial::default()
    }
}

/// A quad from four counter-clockwise corners, its normal theirs.
fn quad(corners: [Vec3; 4], material: CpuMaterial) -> CpuPrimitive {
    let normal = (corners[1] - corners[0])
        .cross(corners[2] - corners[0])
        .normalize();
    CpuPrimitive {
        vertices: corners.iter().map(|&c| vertex(c, normal)).collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material,
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// A 20 x 20 rough white ground at y = 0, facing up.
fn ground_plane() -> CpuPrimitive {
    quad(
        [
            Vec3::new(-10.0, 0.0, -10.0),
            Vec3::new(-10.0, 0.0, 10.0),
            Vec3::new(10.0, 0.0, 10.0),
            Vec3::new(10.0, 0.0, -10.0),
        ],
        white(1.0),
    )
}

fn point_light(position: Vec3, intensity: f32, range: f32) -> CpuLight {
    CpuLight {
        kind: CpuLightKind::Point,
        color: [1.0; 3],
        intensity,
        range,
        position: position.to_array(),
        direction: [0.0, -1.0, 0.0],
        node: None,
    }
}

fn scene(primitives: Vec<CpuPrimitive>, lights: Vec<CpuLight>) -> CpuScene {
    CpuScene {
        primitives,
        lights,
        ..CpuScene::default()
    }
}

/// Straight down on the ground, 10 units up: the frame shows (x, z) within about 4 of the origin.
fn from_above() -> OrbitCamera {
    OrbitCamera {
        radius: 10.0,
        pitch_deg: 89.0,
        yaw_deg: 90.0,
        ..OrbitCamera::default()
    }
}

fn mean(values: impl Iterator<Item = f32>) -> f32 {
    let (sum, count) = values.fold((0.0, 0u32), |(s, c), v| (s + v, c + 1));
    assert!(count > 0, "an empty patch");
    sum / count as f32
}

/// Pixels brighter than a tenth of the frame's brightest, each frame's own.
fn lit(frame: &[Vec3]) -> Vec<bool> {
    let peak = frame.iter().map(|p| p.x).fold(0.0, f32::max);
    frame.iter().map(|p| p.x > peak * 0.1).collect()
}

fn iou(a: &[bool], b: &[bool]) -> f32 {
    let both = a.iter().zip(b).filter(|(x, y)| **x && **y).count();
    let either = a.iter().zip(b).filter(|(x, y)| **x || **y).count();
    both as f32 / either.max(1) as f32
}

/// `punctual_light.slang`'s inverse square and range window for a point light, at a ground point, through the BRDF.
fn point_radiance(light: &CpuLight, ground: Vec2, eye: Vec3) -> f64 {
    let p = DVec3::new(f64::from(ground.x), 0.0, f64::from(ground.y));
    let to_light = Vec3::from(light.position).as_dvec3() - p;
    let distance = to_light.length();
    let mut attenuation = 1.0 / (distance * distance);
    if light.range > 0.0 {
        let k = (1.0 - (distance / f64::from(light.range)).powi(4)).clamp(0.0, 1.0);
        attenuation *= k * k;
    }
    let v = (eye.as_dvec3() - p).normalize();
    direct::brdf_direct(
        DVec3::Y,
        v,
        to_light / distance,
        1.0,
        1.0,
        f64::from(light.intensity) * attenuation,
    )
}

/// Two point lights 1 above the ground, whose range windows end 2.29 and 1.73 from their feet.
fn ranged_point_lights() -> Vec<CpuLight> {
    vec![
        point_light(Vec3::new(0.0, 1.0, 0.0), 2.0, 2.5),
        point_light(Vec3::new(1.0, 1.0, 0.0), 4.0, 2.0),
    ]
}

/// The pixels whose ground point lies within 0.35 of the origin, and the mean analytic radiance `lights` give them.
fn centre_and_expected(rig: &Rig, lights: &[CpuLight]) -> (Vec<usize>, f32) {
    let ground = rig.ground();
    let eye = rig.camera.eye();
    let centre: Vec<usize> = (0..ground.len())
        .filter(|&i| ground[i].length() < 0.35)
        .collect();
    let expected = mean(centre.iter().map(|&i| {
        lights
            .iter()
            .map(|l| point_radiance(l, ground[i], eye))
            .sum::<f64>() as f32
    }));
    (centre, expected)
}

/// Pixels `frame` lights past both of `ranged_point_lights`' range windows.
fn lit_past_range(rig: &Rig, frame: &[Vec3]) -> usize {
    let ground = rig.ground();
    // A pixel is wider than 0.13, and the path tracer jitters inside it.
    (0..ground.len())
        .filter(|&i| ground[i].length() > 2.29 + 0.2 && ground[i].distance(Vec2::X) > 1.73 + 0.2)
        .filter(|&i| frame[i].x > 0.0)
        .count()
}

/// Two ranged point lights over the ground: the path tracer picks one a sample, so its 1/pdf decides the level.
#[test]
fn point_lights_light_the_discs_raster_lights_at_their_analytic_radiance() {
    let lights = ranged_point_lights();
    let Some(mut rig) = Rig::new(&scene(vec![ground_plane()], lights.clone()), from_above()) else {
        return;
    };
    let raster = rig.radiance(RenderMode::Raster, 1);
    let traced = rig.radiance(RenderMode::PathTraced, 12);
    let overlap = iou(&lit(&raster), &lit(&traced));
    let (centre, expected) = centre_and_expected(&rig, &lights);
    let (raster_centre, traced_centre) = (
        mean(centre.iter().map(|&i| raster[i].x)),
        mean(centre.iter().map(|&i| traced[i].x)),
    );
    eprintln!(
        "lit IoU {overlap:.3}; centre over {} pixels: analytic {expected:.4}, raster {raster_centre:.4}, traced {traced_centre:.4}",
        centre.len()
    );
    assert!(
        overlap > 0.9,
        "the traced discs are not raster's: IoU {overlap}"
    );
    assert!(
        (raster_centre / expected - 1.0).abs() < 0.01,
        "raster {raster_centre} against {expected}"
    );
    assert!(
        (traced_centre / expected - 1.0).abs() < 0.03,
        "traced {traced_centre} against {expected}"
    );
    assert_eq!(
        lit_past_range(&rig, &traced),
        0,
        "light past the range windows"
    );
}

/// The ray tracer adds every punctual light at the pixel centre, as the C++ closest-hit shader does: no pick, no noise.
#[test]
fn the_ray_traced_mode_lights_the_discs_raster_lights_at_their_analytic_radiance() {
    let lights = ranged_point_lights();
    let Some(mut rig) = Rig::new(&scene(vec![ground_plane()], lights.clone()), from_above()) else {
        return;
    };
    let raster = rig.radiance(RenderMode::Raster, 1);
    let traced = rig.radiance(RenderMode::RayTraced, 1);
    let overlap = iou(&lit(&raster), &lit(&traced));
    let (centre, expected) = centre_and_expected(&rig, &lights);
    let traced_centre = mean(centre.iter().map(|&i| traced[i].x));
    eprintln!(
        "ray traced: lit IoU {overlap:.3}; centre over {} pixels: analytic {expected:.4}, traced {traced_centre:.4}",
        centre.len()
    );
    assert!(
        overlap > 0.95,
        "the ray-traced discs are not raster's: IoU {overlap}"
    );
    assert!(
        (traced_centre / expected - 1.0).abs() < 0.01,
        "ray traced {traced_centre} against {expected}"
    );
    assert_eq!(
        lit_past_range(&rig, &traced),
        0,
        "light past the range windows"
    );
}

/// A spot cone's cut: nothing past the outer cone, everything inside the inner one, where raster lights it.
#[test]
fn a_spot_light_cuts_its_cone_where_raster_does() {
    let (inner, outer) = (20f32.to_radians(), 30f32.to_radians());
    let spot = CpuLight {
        kind: CpuLightKind::Spot {
            cos_inner: inner.cos(),
            cos_outer: outer.cos(),
        },
        ..point_light(Vec3::new(0.0, 2.0, 0.0), 8.0, 0.0)
    };
    let Some(mut rig) = Rig::new(&scene(vec![ground_plane()], vec![spot]), from_above()) else {
        return;
    };
    let raster = rig.radiance(RenderMode::Raster, 1);
    let traced = rig.radiance(RenderMode::PathTraced, 8);
    let overlap = iou(&lit(&raster), &lit(&traced));
    let ground = rig.ground();
    // A pixel is wider than 0.13, and the path tracer jitters inside it.
    let outside = (0..ground.len()).filter(|&i| ground[i].length() > 2.0 * outer.tan() + 0.2);
    let inside: Vec<usize> = (0..ground.len())
        .filter(|&i| ground[i].length() < 2.0 * inner.tan() - 0.2)
        .collect();
    let leaked = outside.filter(|&i| traced[i].x > 0.0).count();
    let dark = inside.iter().filter(|&&i| traced[i].x <= 0.0).count();
    eprintln!(
        "spot: lit IoU {overlap:.3}, {leaked} pixels lit past the cone, {dark} of {} dark inside",
        inside.len()
    );
    assert!(
        overlap > 0.9,
        "the traced cone is not raster's: IoU {overlap}"
    );
    assert_eq!(leaked, 0, "light past the outer cone");
    assert_eq!(dark, 0, "dark inside the inner cone");
}

/// The ground and a point light at (2.5, 1, 0) behind a wall at x = 1.5.
fn walled_point_light() -> CpuScene {
    let wall = quad(
        [
            Vec3::new(1.5, 0.0, 1.0),
            Vec3::new(1.5, 0.0, -1.0),
            Vec3::new(1.5, 1.5, -1.0),
            Vec3::new(1.5, 1.5, 1.0),
        ],
        white(1.0),
    );
    let light = point_light(Vec3::new(2.5, 1.0, 0.0), 6.0, 0.0);
    scene(vec![ground_plane(), wall], vec![light])
}

/// The wall's shadow covers the origin; the rays to (0, 3.2) pass beside the wall.
const BEHIND_THE_WALL: Vec2 = Vec2::ZERO;
const BESIDE_THE_WALL: Vec2 = Vec2::new(0.0, 3.2);

/// The pixels whose ground point lies within 0.25 of `centre`.
fn patch_pixels(ground: &[Vec2], centre: Vec2) -> Vec<usize> {
    (0..ground.len())
        .filter(|&i| ground[i].distance(centre) < 0.25)
        .collect()
}

/// The mean of `frame` over `patch_pixels`.
fn patch(ground: &[Vec2], frame: &[Vec3], centre: Vec2) -> f32 {
    mean(patch_pixels(ground, centre).iter().map(|&i| frame[i].x))
}

/// A wall between a point light and the ground: the traced shadow ray and raster's cube both darken the ground behind it.
#[test]
fn a_point_light_casts_a_traced_shadow_behind_an_occluder() {
    let Some(mut rig) = Rig::new(&walled_point_light(), from_above()) else {
        return;
    };
    // The unshadowed raster frame is the reference both shadows are measured against.
    rig.renderer.shadows.punctual = false;
    let raster = rig.radiance(RenderMode::Raster, 1);
    rig.renderer.shadows.punctual = true;
    let cube = rig.radiance(RenderMode::Raster, 1);
    let traced = rig.radiance(RenderMode::PathTraced, 8);
    let ground = rig.ground();
    let (behind, beside) = (BEHIND_THE_WALL, BESIDE_THE_WALL);
    let (raster_shadow, cube_shadow, traced_shadow) = (
        patch(&ground, &raster, behind),
        patch(&ground, &cube, behind),
        patch(&ground, &traced, behind),
    );
    let (raster_lit, cube_lit, traced_lit) = (
        patch(&ground, &raster, beside),
        patch(&ground, &cube, beside),
        patch(&ground, &traced, beside),
    );
    eprintln!("behind the wall: unshadowed {raster_shadow:.4}, cube {cube_shadow:.4}, traced {traced_shadow:.4}; beside it: unshadowed {raster_lit:.4}, cube {cube_lit:.4}, traced {traced_lit:.4}");
    assert!(
        traced_shadow < raster_shadow * 0.1,
        "no traced shadow: {traced_shadow} against {raster_shadow}"
    );
    assert!(
        cube_shadow < raster_shadow * 0.1,
        "no raster cube shadow: {cube_shadow} against {raster_shadow}"
    );
    assert!(
        (0.85..1.25).contains(&(traced_lit / raster_lit)),
        "the unshadowed ground: {traced_lit} against {raster_lit}"
    );
    assert!(
        (cube_lit / raster_lit - 1.0).abs() < 0.02,
        "the cube shadows the open ground: {cube_lit} against {raster_lit}"
    );
}

/// The ray tracer's negative control: each punctual light's own shadow ray leaves the ground behind the wall black.
#[test]
fn the_ray_traced_mode_shadows_a_point_light_behind_an_occluder() {
    let walled = walled_point_light();
    let Some(mut rig) = Rig::new(&walled, from_above()) else {
        return;
    };
    rig.renderer.shadows.punctual = false;
    let raster = rig.radiance(RenderMode::Raster, 1);
    let traced = rig.radiance(RenderMode::RayTraced, 1);
    let ground = rig.ground();
    let eye = rig.camera.eye();
    let expected = mean(
        patch_pixels(&ground, BESIDE_THE_WALL)
            .iter()
            .map(|&i| point_radiance(&walled.lights[0], ground[i], eye) as f32),
    );
    let (raster_shadow, traced_shadow) = (
        patch(&ground, &raster, BEHIND_THE_WALL),
        patch(&ground, &traced, BEHIND_THE_WALL),
    );
    let (raster_lit, traced_lit) = (
        patch(&ground, &raster, BESIDE_THE_WALL),
        patch(&ground, &traced, BESIDE_THE_WALL),
    );
    eprintln!("ray traced, behind the wall: unshadowed {raster_shadow:.4}, traced {traced_shadow:.4}; beside it: analytic {expected:.5}, unshadowed {raster_lit:.5}, traced {traced_lit:.5}");
    assert!(
        traced_shadow < raster_shadow * 0.1,
        "no ray-traced shadow: {traced_shadow} against {raster_shadow}"
    );
    assert!(
        (traced_lit / expected - 1.0).abs() < 0.01,
        "the unshadowed ground: {traced_lit} against {expected}"
    );
    // Without a normal map raster keeps the geometric normal; the flat fallback's tilt read +2.2 % here.
    assert!(
        (raster_lit / expected - 1.0).abs() < 0.01,
        "raster's unshadowed ground: {raster_lit} against {expected}"
    );
}

/// A white card of roughness 0.5 filling the view head on, lit by the sky alone.
fn card_head_on() -> Option<Rig> {
    card_of(white(0.5), Vec::new())
}

/// A card facing +Z that fills the view, lit by the sky and `lights`.
fn card_of(material: CpuMaterial, lights: Vec<CpuLight>) -> Option<Rig> {
    let card = quad(
        [
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
        ],
        material,
    );
    let head_on = OrbitCamera {
        radius: 2.0,
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    };
    let mut rig = Rig::new(&scene(vec![card], lights), head_on)?;
    rig.renderer.light_dir_ambient = Vec4::new(0.0, 1.0, 0.0, 1.0);
    Some(rig)
}

/// The mean radiance of the 16 x 16 pixels at the frame's centre.
fn centre_patch(frame: &[Vec3]) -> Vec3 {
    let start = SIZE / 2 - 8;
    let patch: Vec<usize> = (start..start + 16)
        .flat_map(|y| (start..start + 16).map(move |x| (y * SIZE + x) as usize))
        .collect();
    Vec3::new(
        mean(patch.iter().map(|&i| frame[i].x)),
        mean(patch.iter().map(|&i| frame[i].y)),
        mean(patch.iter().map(|&i| frame[i].z)),
    )
}

/// C++ `TheSkyLightsShadowedGroundInEveryRasterAndRayTracedFrame`: the ray tracer adds the raster's ambient term, the analytic sky
/// without an environment and the baked IBL with one, so the card reads the raster's radiance either way.
#[test]
fn the_ray_traced_ambient_is_the_rasters_with_and_without_an_environment() {
    let Some(mut rig) = card_head_on() else {
        return;
    };
    let environment = Vec3::new(0.8, 0.4, 0.2);
    let mut traced_tints = Vec::new();
    for loaded in [false, true] {
        if loaded {
            rig.renderer.set_environment(
                &rig.gpu,
                &EquirectImage::constant(32, 16, environment.to_array()),
            );
        }
        let raster = centre_patch(&rig.radiance(RenderMode::Raster, 1));
        let traced = centre_patch(&rig.radiance(RenderMode::RayTraced, 1));
        let relative = traced / raster;
        eprintln!(
            "environment {loaded}: raster {raster}, ray traced {traced}, relative {relative}"
        );
        assert!(
            raster.min_element() > 0.02,
            "the raster card is unlit: {raster}"
        );
        for c in relative.to_array() {
            assert!(
                (0.97..1.03).contains(&c),
                "environment {loaded}: the ray-traced ambient {traced} against the raster's {raster}"
            );
        }
        traced_tints.push(traced.x / traced.z);
    }
    // The orange environment, not the blue analytic sky, lights the card once it is loaded.
    assert!(
        traced_tints[0] < 1.0 && traced_tints[1] > 2.0,
        "red over blue, analytic then loaded: {traced_tints:?}"
    );
}

/// A white card under a constant coloured environment: a bounce that misses sees that colour, so the card converges to it times E(mu) of about 0.99.
#[test]
fn a_bounce_that_misses_sees_the_loaded_environment() {
    let Some(mut rig) = card_head_on() else {
        return;
    };
    let environment = Vec3::new(0.8, 0.4, 0.2);
    rig.renderer.set_environment(
        &rig.gpu,
        &EquirectImage::constant(32, 16, environment.to_array()),
    );
    let measured = centre_patch(&rig.radiance(RenderMode::PathTraced, 12));
    let relative = measured / environment;
    eprintln!("card under the environment {environment}: {measured}, relative {relative}");
    for c in relative.to_array() {
        assert!(
            (0.95..1.01).contains(&c),
            "the card is not lit by the environment: {relative}"
        );
    }
}

/// A dim sky with a patch of `radius` degrees around `towards`. The patch has no blue, so no search takes it for a sun.
fn patched_sky(towards: Vec3, radius: f32, patch: Vec3) -> EquirectImage {
    let (width, height) = (512, 256);
    let mut sky = EquirectImage::constant(width, height, [0.05; 3]);
    for (i, texel) in sky.rgba32f.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i as u32 % width, i as u32 / width);
        // The inverse of `equirect_uv` in ibl.slang.
        let longitude = ((x as f32 + 0.5) / width as f32 - 0.5) * std::f32::consts::TAU;
        let latitude = (0.5 - (y as f32 + 0.5) / height as f32) * std::f32::consts::PI;
        let (up, along) = latitude.sin_cos();
        let dir = Vec3::new(along * longitude.cos(), up, along * longitude.sin());
        if dir.dot(towards) > radius.to_radians().cos() {
            *texel = patch.extend(1.0).to_array();
        }
    }
    sky
}

/// The path-traced frame with the sky's table, then without it.
fn with_and_without_the_table(rig: &mut Rig, frames: u32) -> [Vec<Vec3>; 2] {
    [true, false].map(|sample_sky| {
        rig.renderer.trace_settings.sample_sky = sample_sky;
        rig.radiance(RenderMode::PathTraced, frames)
    })
}

/// Both pictures have one mean, to four standard errors by their pixels' own differences and a thousandth for the half
/// floats; those errors stay below `most` of the picture, or the comparison says nothing.
fn assert_one_mean(name: &str, [with, without]: &[Vec<Vec3>; 2], most: f32) {
    assert!(with != without, "{name}: no table took part");
    for channel in 0..3 {
        let level = mean(without.iter().map(|p| p[channel]));
        let apart: Vec<f32> = with
            .iter()
            .zip(without)
            .map(|(a, b)| a[channel] - b[channel])
            .collect();
        let offset = mean(apart.iter().copied());
        let spread = mean(apart.iter().map(|d| (d - offset).powi(2))).sqrt();
        let tolerance = 4.0 * spread / (apart.len() as f32).sqrt() + 1e-3 * level;
        eprintln!("{name}, channel {channel}: {level} without the table, {offset} more with it, to {tolerance}");
        assert!(
            tolerance < most * level,
            "{name}: noise of {tolerance} hides a wrong mean of {level}"
        );
        assert!(
            offset.abs() < tolerance,
            "{name}: the table moves the mean {level} by {offset}, past {tolerance}"
        );
    }
}

/// A pixel's standard deviation from what its neighbour shows, which is all noise on a card under a distant sky.
fn noise(frame: &[Vec3]) -> f32 {
    let row = SIZE as usize;
    let beside = (0..frame.len()).filter(|i| i % row + 1 < row);
    (mean(beside.map(|i| (frame[i].x - frame[i + 1].x).powi(2))) / 2.0).sqrt()
}

/// A patch of the sky as wide as a dozen Suns lights a card: the table finds it in every sample, a bounce in few.
#[test]
fn the_sky_table_quiets_a_small_bright_patch_and_keeps_the_mean() {
    let towards = Vec3::new(0.5, 0.6, 0.7).normalize();
    let metal = CpuMaterial {
        metallic_factor: 1.0,
        ..white(0.5)
    };
    for (name, material, gain) in [
        ("a white dielectric", white(0.5), 10.0),
        ("a rough metal", metal, 4.0),
    ] {
        let Some(mut rig) = card_of(material, Vec::new()) else {
            return;
        };
        let sky = patched_sky(towards, 3.0, Vec3::new(300.0, 60.0, 0.0));
        rig.renderer.set_environment(&rig.gpu, &sky);
        let frames = with_and_without_the_table(&mut rig, 12);
        let [quiet, loud] = [noise(&frames[0]), noise(&frames[1])];
        eprintln!("{name}: a pixel strays {quiet} with the table, {loud} without");
        assert!(
            quiet * gain < loud,
            "{name}: a pixel strays {quiet} with the table, {loud} without"
        );
        let wide = patched_sky(towards, 12.0, Vec3::new(20.0, 4.0, 0.0));
        rig.renderer.set_environment(&rig.gpu, &wide);
        assert_one_mean(name, &with_and_without_the_table(&mut rig, 12), 0.03);
    }
}

/// A coated plastic, a cloth and a brushed metal, whose bounces pick from more lobes than a plain surface's.
fn layered_cards() -> [(&'static str, CpuMaterial); 3] {
    let coat = MaterialLayers {
        clearcoat: 1.0,
        clearcoat_roughness: 0.3,
        ..MaterialLayers::NONE
    };
    let sheen = MaterialLayers {
        sheen_color: [1.0, 0.8, 0.6],
        sheen_roughness: 0.4,
        ..MaterialLayers::NONE
    };
    let stretched = MaterialLayers {
        anisotropy: 0.8,
        anisotropy_rotation: 0.6,
        ..MaterialLayers::NONE
    };
    let card = |base_color, metallic_factor, layers| CpuMaterial {
        base_color,
        metallic_factor,
        layers,
        ..white(0.5)
    };
    [
        ("a coat", card([0.3, 0.1, 0.1, 1.0], 0.0, coat)),
        ("a cloth", card([0.1, 0.1, 0.1, 1.0], 0.0, sheen)),
        (
            "a brushed metal",
            card([0.9, 0.8, 0.7, 1.0], 1.0, stretched),
        ),
    ]
}

/// The table's light takes every lobe of a layered surface, and its bounces make room for it by the density of them all.
#[test]
fn the_sky_table_keeps_the_mean_of_layered_surfaces() {
    // Where the coat and the metal mirror the view, and low over the card, where the cloth shines.
    for towards in [Vec3::new(0.2, 0.25, 0.95), Vec3::new(0.7, 0.6, 0.3)].map(Vec3::normalize) {
        for (name, material) in layered_cards() {
            let Some(mut rig) = card_of(material, Vec::new()) else {
                return;
            };
            let small = patched_sky(towards, 3.0, Vec3::new(300.0, 60.0, 0.0));
            rig.renderer.set_environment(&rig.gpu, &small);
            let frames = with_and_without_the_table(&mut rig, 4);
            let [quiet, loud] = [noise(&frames[0]), noise(&frames[1])];
            let name = format!("{name}, the sky's patch towards {towards}");
            eprintln!("{name}: a pixel strays {quiet} with the table, {loud} without");
            assert!(
                quiet * 2.0 < loud,
                "{name}: {quiet} with the table, {loud} without"
            );
            let wide = patched_sky(towards, 12.0, Vec3::new(20.0, 4.0, 0.0));
            rig.renderer.set_environment(&rig.gpu, &wide);
            assert_one_mean(&name, &with_and_without_the_table(&mut rig, 16), 0.03);
        }
    }
}

/// Six faces of a dim sky with a saturated sun towards `sun`.
fn photo_with_a_sun(sun: Vec3) -> CubemapFaces {
    let size = 64;
    let centre = |x: usize| (x as f32 + 0.5) / size as f32;
    let mut rgba8 = Vec::with_capacity(6 * size * size * 4);
    for face in 0..6 {
        for i in 0..size * size {
            let dir = cube_direction(face, centre(i % size), centre(i / size)).normalize();
            let level = if dir.dot(sun) > 0.995 { 255 } else { 90 };
            rgba8.extend([level, level, level, 255]);
        }
    }
    CubemapFaces {
        size: size as u32,
        rgba8,
    }
}

/// The photo's sun is a quarter turn from the light, so the sky turns: an unturned table would draw behind the card.
#[test]
fn the_sky_table_turns_with_the_sky() {
    let Some(mut rig) = card_head_on() else {
        return;
    };
    let photo = photo_with_a_sun(Vec3::new(0.0, 0.5, 0.9).normalize());
    rig.renderer.set_skybox(&rig.gpu, &photo);
    rig.renderer.light_dir_ambient = Vec4::new(1.0, 0.5, 0.0, 1.0);
    let yaw = rig.renderer.sky_yaw();
    assert!(yaw.abs() > 1.4, "the sky turns by {yaw} only");
    let towards = Vec3::new(0.2, 0.5, 0.8).normalize();
    let sky = patched_sky(
        turn_about_up(towards, yaw),
        3.0,
        Vec3::new(300.0, 60.0, 0.0),
    );
    rig.renderer.set_environment(&rig.gpu, &sky);
    let frames = with_and_without_the_table(&mut rig, 12);
    let [quiet, loud] = [noise(&frames[0]), noise(&frames[1])];
    eprintln!("turned by {yaw}: a pixel strays {quiet} with the table, {loud} without");
    assert!(
        quiet * 10.0 < loud,
        "{quiet} with the table, {loud} without"
    );
    // Drawn elsewhere, the patch would be quiet too, but lost: a bounce that finds it leaves its light to the table.
    assert_one_mean("a turned patch", &frames, 0.1);
}

/// A small floor and a wall beside it, which light each other and see the ground below the horizon past the floor.
fn floor_and_wall() -> Option<Rig> {
    let floor = quad(
        [
            Vec3::new(-2.0, 0.0, -2.0),
            Vec3::new(-2.0, 0.0, 2.0),
            Vec3::new(2.0, 0.0, 2.0),
            Vec3::new(2.0, 0.0, -2.0),
        ],
        white(1.0),
    );
    let wall = quad(
        [
            Vec3::new(-2.0, -1.0, 2.0),
            Vec3::new(-2.0, -1.0, -2.0),
            Vec3::new(-2.0, 3.0, -2.0),
            Vec3::new(-2.0, 3.0, 2.0),
        ],
        white(0.4),
    );
    let camera = OrbitCamera {
        radius: 5.0,
        yaw_deg: 20.0,
        pitch_deg: 25.0,
        ..OrbitCamera::default()
    };
    let mut rig = Rig::new(&scene(vec![floor, wall], Vec::new()), camera)?;
    rig.renderer.trace_settings.max_bounces = 4;
    rig.renderer.light_dir_ambient = Vec4::new(0.8, 0.5, 0.4, 1.0);
    Some(rig)
}

/// Over several bounces, where Russian roulette and the light between surfaces join in.
#[test]
fn the_sky_table_keeps_the_mean_over_several_bounces() {
    let Some(mut rig) = floor_and_wall() else {
        return;
    };
    rig.renderer.light_color_intensity.w = 3.0;
    rig.renderer.light_dir_ambient = Vec4::new(0.8, 0.1, 0.4, 1.0);
    rig.renderer.atmosphere.enabled = true;
    let computed = with_and_without_the_table(&mut rig, 6);
    assert_one_mean("the computed sky and its low Sun", &computed, 0.02);
    rig.renderer.atmosphere.enabled = false;

    rig.renderer.light_dir_ambient = Vec4::new(0.8, 0.5, 0.4, 1.0);
    let photo = photo_with_a_sun(Vec3::new(0.0, 0.5, 0.9).normalize());
    rig.renderer.set_skybox(&rig.gpu, &photo);
    let towards = turn_about_up(
        Vec3::new(0.6, 0.6, -0.2).normalize(),
        rig.renderer.sky_yaw(),
    );
    let window = patched_sky(towards, 12.0, Vec3::new(20.0, 4.0, 0.0));
    rig.renderer.set_environment(&rig.gpu, &window);
    assert!(rig.renderer.sky_ground().x > 0.1, "no sunlit ground");
    let turned = with_and_without_the_table(&mut rig, 6);
    assert_one_mean("a turned window over a sunlit ground", &turned, 0.05);
}

/// One segment has no bounce to share the sky with, the furnace no sky, and an even sky nothing the bounces miss.
#[test]
fn nothing_changes_where_the_sky_table_has_no_part() {
    let light = point_light(Vec3::new(0.3, 0.4, 1.5), 5.0, 0.0);
    let Some(mut rig) = card_of(white(0.5), vec![light]) else {
        return;
    };
    let assert_unmoved = |rig: &mut Rig, name: &str| {
        let [with, without] = with_and_without_the_table(rig, 1);
        assert!(mean(with.iter().map(|p| p.x)) > 0.01, "{name}: black");
        assert!(with == without, "{name}: the table changes the picture");
    };
    let towards = Vec3::new(0.5, 0.6, 0.7).normalize();
    let window = patched_sky(towards, 12.0, Vec3::new(20.0, 4.0, 0.0));
    rig.renderer.set_environment(&rig.gpu, &window);
    rig.renderer.trace_settings.max_bounces = 1;
    assert_unmoved(&mut rig, "one segment");
    rig.renderer.trace_settings.max_bounces = 3;
    let [with, without] = with_and_without_the_table(&mut rig, 1);
    assert!(with != without, "the table changes nothing at all");
    rig.renderer.trace_settings.furnace = Some(FurnaceSettings::default());
    assert_unmoved(&mut rig, "the furnace");
    rig.renderer.trace_settings.furnace = None;
    for level in [0.0, 0.6] {
        let even = EquirectImage::constant(32, 16, [level; 3]);
        rig.renderer.set_environment(&rig.gpu, &even);
        assert_unmoved(&mut rig, "an even environment");
    }
    rig.renderer.clear_environment(&rig.gpu);
    assert_unmoved(&mut rig, "the gradient");
}
