//! How far the sun's size spreads a shadow's edge, in every mode. A straight edge cuts the sun's disk along a line, so the
//! share of it a point still sees has a closed form, and the ground's light over the unshadowed ground's is that share.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec2, Vec3};
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{CpuMaterial, CpuPrimitive, CpuScene, Vertex};
use kataglyphis_webgpu_renderer::{ForwardRenderer, GpuContext, OrbitCamera};

const W: u32 = 240;
const H: u32 = 96;
const MODES: [(RasterPath, RenderMode); 4] = [
    (RasterPath::Forward, RenderMode::Raster),
    (RasterPath::Deferred, RenderMode::Raster),
    (RasterPath::Forward, RenderMode::RayTraced),
    (RasterPath::Forward, RenderMode::PathTraced),
];
/// Path-traced samples a pixel's mean holds.
const SAMPLES: u32 = 32;

fn to_sun() -> Vec3 {
    Vec3::new(0.25, 1.0, 0.15).normalize()
}

/// A white quad at height `y` over `x` and from -8 to 8 along z.
fn quad(y: f32, x: (f32, f32)) -> CpuPrimitive {
    card(y, x, (-8.0, 8.0))
}

fn card(y: f32, (x0, x1): (f32, f32), (z0, z1): (f32, f32)) -> CpuPrimitive {
    let vertices = [(x0, z0), (x0, z1), (x1, z1), (x1, z0)].map(|(x, z)| Vertex {
        position: [x, y, z],
        normal: [0.0, 1.0, 0.0],
        uv: [0.0; 2],
        tangent: [1.0, 0.0, 0.0, 1.0],
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0; 4],
        uv1: [0.0; 2],
    });
    CpuPrimitive {
        vertices: vertices.to_vec(),
        indices: vec![0, 1, 2, 0, 2, 3],
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material: CpuMaterial {
            metallic_factor: 0.0,
            roughness_factor: 1.0,
            ..CpuMaterial::default()
        },
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// The sun alone over `primitives`, its shadows at full strength.
fn renderer_over(gpu: &GpuContext, primitives: Vec<CpuPrimitive>) -> ForwardRenderer {
    let scene = CpuScene {
        primitives,
        ..CpuScene::default()
    };
    let mut renderer = ForwardRenderer::new(gpu, W, H);
    renderer.upload_scene(gpu, &scene);
    renderer.light_dir_ambient = to_sun().extend(0.0);
    renderer.bloom_strength = 0.0;
    renderer.ssao_strength = 0.0;
    renderer.shadows.strength = 1.0;
    renderer.shadows.distance = 15.0;
    renderer.trace_settings.samples_per_pixel = SAMPLES;
    renderer.trace_settings.max_bounces = 1;
    renderer.set_trace_source(Arc::new(scene));
    let built = renderer
        .tracer_mut()
        .finish_build(gpu, Duration::from_secs(120));
    assert!(built, "{:?}", renderer.trace_status());
    renderer
}

/// Looks down on the middle of the shadow's edge from below the card, so the card is never in view.
fn camera(height: f32) -> OrbitCamera {
    let sun = to_sun();
    OrbitCamera {
        target: -sun * (height / sun.y) + Vec3::Y * height,
        radius: 0.6 * height,
        yaw_deg: 90.0,
        pitch_deg: 80.0,
        ..OrbitCamera::default()
    }
}

/// One frame's radiance per pixel.
fn frame(
    gpu: &GpuContext,
    renderer: &mut ForwardRenderer,
    (path, mode): (RasterPath, RenderMode),
    camera: &OrbitCamera,
) -> Vec<f32> {
    renderer.raster_path = path;
    renderer.render_mode = mode;
    renderer.reset_accumulation();
    renderer
        .render_to_pixels(gpu, W, H, camera)
        .expect("renders");
    assert_eq!(renderer.drawn_mode(), mode, "the frame drew another mode");
    let hdr = renderer.read_hdr_target(gpu).expect("reads back");
    hdr.as_chunks::<4>()
        .0
        .iter()
        .map(|texel| half_to_f32(texel[1]))
        .collect()
}

/// The ground's point under each pixel.
fn ground_points(camera: &OrbitCamera) -> Vec<Vec3> {
    let to_world = camera.view_projection(W as f32 / H as f32).inverse();
    let eye = camera.eye();
    (0..W * H)
        .map(|index| {
            let x = ((index % W) as f32 + 0.5) / W as f32 * 2.0 - 1.0;
            let y = 1.0 - ((index / W) as f32 + 0.5) / H as f32 * 2.0;
            let direction = to_world.project_point3(Vec3::new(x, y, 0.5)) - eye;
            eye - direction * (eye.y / direction.y)
        })
        .collect()
}

/// The share of a sun `size` degrees across that a point on the ground sees past a card over x > 0 at `height`.
fn sun_in_view(point: Vec3, height: f32, size: f32) -> f32 {
    let sun = to_sun();
    let (t, b) = sun.any_orthonormal_pair();
    // The ray towards the disk's point d meets the card where past(sun + tan * (t d.x + b d.y)) is positive.
    let past = |ray: Vec3| point.x * ray.y + height * ray.x;
    let across = Vec2::new(past(t), past(b)).length() * (0.5 * size).to_radians().tan();
    let x = (-past(sun) / across).clamp(-1.0, 1.0);
    0.5 + (x * (1.0 - x * x).sqrt() + x.asin()) / PI
}

/// How the measured shares stray from the expected ones: over every pixel, and each tenth of the penumbra's mean at worst.
fn strays(measured: &[f32], expected: &[f32]) -> (f32, f32) {
    let edge: Vec<(f32, f32)> = measured
        .iter()
        .copied()
        .zip(expected.iter().copied())
        .filter(|(_, e)| (0.001..0.999).contains(e))
        .collect();
    assert!(edge.len() > 300, "{} pixels in the penumbra", edge.len());
    let rms = (edge.iter().map(|(m, e)| (m - e) * (m - e)).sum::<f32>() / edge.len() as f32).sqrt();
    let worst = (0..10)
        .filter_map(|tenth| {
            let inside: Vec<f32> = edge
                .iter()
                .filter(|(_, e)| (e * 10.0) as usize == tenth)
                .map(|(m, e)| m - e)
                .collect();
            (!inside.is_empty()).then(|| (inside.iter().sum::<f32>() / inside.len() as f32).abs())
        })
        .fold(0.0, f32::max);
    (rms, worst)
}

#[test]
fn a_shadows_edge_spreads_over_the_suns_disk_in_every_mode() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut open = renderer_over(&gpu, vec![quad(0.0, (-12.0, 12.0))]);
    let mut failures = Vec::new();
    for (height, sizes) in [(4.0, [2.0, 5.0, 10.0]), (1.5, [3.0, 5.0, 10.0])] {
        let camera = camera(height);
        let points = ground_points(&camera);
        let mut under = renderer_over(
            &gpu,
            vec![quad(0.0, (-12.0, 12.0)), quad(height, (0.0, 10.0))],
        );
        for mode in MODES {
            for size in sizes {
                open.sun_angular_size = size;
                under.sun_angular_size = size;
                let lit = frame(&gpu, &mut open, mode, &camera);
                let shadowed = frame(&gpu, &mut under, mode, &camera);
                let measured: Vec<f32> = shadowed.iter().zip(&lit).map(|(s, l)| s / l).collect();
                let expected: Vec<f32> = points
                    .iter()
                    .map(|point| sun_in_view(*point, height, size))
                    .collect();
                let (rms, worst) = strays(&measured, &expected);
                let name = format!("{mode:?}, a card {height} up, a sun of {size} degrees");
                eprintln!("{name}: strays {rms:.4} (rms), {worst:.4} (a tenth's mean, at worst)");
                if rms > 0.08 || worst > 0.05 {
                    failures.push(name);
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// A leaf high over the ground covers a part of the Sun and never its rim, where the ray-traced mode's first rays go.
#[test]
fn a_leaf_smaller_than_the_sun_shades_the_ground_that_rays_see() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    const HEIGHT: f32 = 4.0;
    const LEAF: f32 = 0.09;
    const SIZE: f32 = 5.0;
    let camera = camera(HEIGHT);
    let points = ground_points(&camera);
    let ground = || quad(0.0, (-12.0, 12.0));
    let leaf = card(HEIGHT, (-LEAF, LEAF), (-LEAF, LEAF));
    let mut open = renderer_over(&gpu, vec![ground()]);
    let mut under = renderer_over(&gpu, vec![ground(), leaf]);
    // How much of the Sun the leaf takes from a point: the points of the disk whose rays meet it.
    let taken = |point: Vec3| {
        const POINTS: u32 = 1024;
        let (t, b) = to_sun().any_orthonormal_pair();
        let spread = (0.5 * SIZE).to_radians().tan();
        let meets = |index: &u32| {
            let turn = *index as f32 * 2.399_963;
            let r = ((*index as f32 + 0.5) / POINTS as f32).sqrt() * spread;
            let ray = to_sun() + t * (r * turn.cos()) + b * (r * turn.sin());
            let at = point + ray * (HEIGHT / ray.y);
            at.x.abs() < LEAF && at.z.abs() < LEAF
        };
        (0..POINTS).filter(meets).count() as f32 / POINTS as f32
    };
    let middle: Vec<(usize, f32)> = points
        .iter()
        .enumerate()
        .filter(|(_, point)| point.distance(camera.target) < 0.12)
        .map(|(index, point)| (index, taken(*point)))
        .collect();
    assert!(middle.len() > 60, "{} pixels", middle.len());
    let expected = middle.iter().map(|(_, taken)| taken).sum::<f32>() / middle.len() as f32;
    assert!(expected > 0.2, "the leaf takes {expected} of the Sun");
    for mode in [MODES[2], MODES[3]] {
        open.sun_angular_size = SIZE;
        under.sun_angular_size = SIZE;
        let lit = frame(&gpu, &mut open, mode, &camera);
        let shaded = frame(&gpu, &mut under, mode, &camera);
        let dark = middle.iter().map(|(at, _)| 1.0 - shaded[*at] / lit[*at]);
        let dark = dark.sum::<f32>() / middle.len() as f32;
        eprintln!("{mode:?}: the leaf takes {dark:.4} of the light, by its size {expected:.4}");
        // A pixel whose five rays all miss the leaf counts as lit: 0.03 in the mean. The rim's four alone lose 0.18.
        assert!((dark - expected).abs() < 0.05, "{mode:?}: {dark}");
    }
}

/// Under a table in a roof's half shade the map shows the table's top only up to the roof, too low there to shade that
/// far. The table goes on under the roof all the same, so nothing leaks between the two.
#[test]
fn no_light_leaks_into_a_tables_shadow_under_a_roofs_edge() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    const TABLE: f32 = 0.7;
    const ROOF: f32 = 8.0;
    let camera = camera(TABLE);
    let sun = to_sun();
    // The roof's edge throws its shadow through the middle of the table's.
    let edge = sun.x / sun.y * (ROOF - TABLE);
    let ground = || quad(0.0, (-12.0, 12.0));
    let mut open = renderer_over(&gpu, vec![ground()]);
    let covers = vec![ground(), quad(TABLE, (-1.5, 1.5)), quad(ROOF, (edge, 12.0))];
    let mut under = renderer_over(&gpu, covers);
    for mode in MODES {
        for size in [0.53, 2.0, 5.0] {
            open.sun_angular_size = size;
            under.sun_angular_size = size;
            let lit = frame(&gpu, &mut open, mode, &camera);
            let shaded = frame(&gpu, &mut under, mode, &camera);
            let shares = shaded.iter().zip(&lit).map(|(s, l)| s / l);
            let brightest = shares.fold(0.0, f32::max);
            eprintln!("{mode:?}, a sun of {size} degrees: {brightest:.4} of it leaks in at most");
            assert!(brightest < 0.03, "{mode:?}, {size} degrees: {brightest}");
        }
    }
}

/// Without a size every ray agrees, so an edge is as sharp as the map or the pixel; with one it spreads. Without soft
/// edges the shadow maps draw any sun as one without a size, and the shadow rays go by its size all the same.
#[test]
fn a_sun_without_a_size_casts_a_hard_edge_in_every_mode() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let height = 4.0;
    let camera = camera(height);
    let mut open = renderer_over(&gpu, vec![quad(0.0, (-12.0, 12.0))]);
    let mut under = renderer_over(
        &gpu,
        vec![quad(0.0, (-12.0, 12.0)), quad(height, (0.0, 10.0))],
    );
    for renderer in [&mut open, &mut under] {
        renderer.shadows.pcf_radius = 0;
    }
    for mode in MODES {
        let mut under_a_sun = |size: f32, soft_edges: bool| {
            for renderer in [&mut open, &mut under] {
                renderer.sun_angular_size = size;
                renderer.shadows.soft_edges = soft_edges;
            }
            let lit = frame(&gpu, &mut open, mode, &camera);
            let shadowed = frame(&gpu, &mut under, mode, &camera);
            let share = shadowed.iter().zip(&lit).map(|(s, l)| s / l);
            (share.filter(|s| (0.05..0.95).contains(s)).count(), shadowed)
        };
        let (hard, hard_frame) = under_a_sun(0.0, true);
        let (soft, soft_frame) = under_a_sun(5.0, true);
        let (_, without) = under_a_sun(5.0, false);
        let mapped = mode.1 == RenderMode::Raster;
        assert!(
            without == if mapped { hard_frame } else { soft_frame },
            "{mode:?}: soft edges steer the shadow maps' filter alone"
        );
        eprintln!("{mode:?}: {hard} pixels partly lit by a hard sun, {soft} by one of 5 degrees");
        // The edge crosses every row once, and a pixel's jitter or a texel's border spans two at most.
        assert!(hard <= 2 * H as usize, "{mode:?}: {hard}");
        assert!(soft > 10 * H as usize, "{mode:?}: {soft}");
    }
}
