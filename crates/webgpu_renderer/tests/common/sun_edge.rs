//! The sun alone over a white ground and what hangs over it, and the share of the sun's disk its light should be.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec2, Vec3};
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::scene::{CpuMaterial, CpuPrimitive, CpuScene, Vertex};
use kataglyphis_webgpu_renderer::{ForwardRenderer, GpuContext, OrbitCamera};

pub const W: u32 = 240;
pub const H: u32 = 96;
/// Path-traced samples a pixel's mean holds.
const SAMPLES: u32 = 32;

pub fn to_sun() -> Vec3 {
    Vec3::new(0.25, 1.0, 0.15).normalize()
}

/// A white quad at height `y` over `x` and from -8 to 8 along z.
pub fn quad(y: f32, x: (f32, f32)) -> CpuPrimitive {
    card(y, x, (-8.0, 8.0))
}

pub fn card(y: f32, (x0, x1): (f32, f32), (z0, z1): (f32, f32)) -> CpuPrimitive {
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

/// The sun alone over `primitives`, its shadows at full strength and its traced scene not yet built.
pub fn unbuilt_over(gpu: &GpuContext, primitives: Vec<CpuPrimitive>) -> ForwardRenderer {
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
    renderer
}

pub fn build(gpu: &GpuContext, renderer: &mut ForwardRenderer) {
    let built = renderer
        .tracer_mut()
        .finish_build(gpu, Duration::from_secs(120));
    assert!(built, "{:?}", renderer.trace_status());
}

/// [`unbuilt_over`], built.
pub fn renderer_over(gpu: &GpuContext, primitives: Vec<CpuPrimitive>) -> ForwardRenderer {
    let mut renderer = unbuilt_over(gpu, primitives);
    build(gpu, &mut renderer);
    renderer
}

/// Looks down on the middle of the shadow's edge from below the card, so the card is never in view.
pub fn camera(height: f32) -> OrbitCamera {
    let sun = to_sun();
    OrbitCamera {
        target: -sun * (height / sun.y) + Vec3::Y * height,
        radius: 0.6 * height,
        yaw_deg: 90.0,
        pitch_deg: 80.0,
        ..OrbitCamera::default()
    }
}

/// One more frame's radiance per pixel.
pub fn radiance(
    gpu: &GpuContext,
    renderer: &mut ForwardRenderer,
    (width, height): (u32, u32),
    camera: &OrbitCamera,
) -> Vec<f32> {
    renderer
        .render_to_pixels(gpu, width, height, camera)
        .expect("renders");
    let hdr = renderer.read_hdr_target(gpu).expect("reads back");
    hdr.as_chunks::<4>()
        .0
        .iter()
        .map(|texel| half_to_f32(texel[1]))
        .collect()
}

/// The ground's point under each pixel.
pub fn ground_points(camera: &OrbitCamera) -> Vec<Vec3> {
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
pub fn sun_in_view(point: Vec3, height: f32, size: f32) -> f32 {
    let sun = to_sun();
    let (t, b) = sun.any_orthonormal_pair();
    // The ray towards the disk's point d meets the card where past(sun + tan * (t d.x + b d.y)) is positive.
    let past = |ray: Vec3| point.x * ray.y + height * ray.x;
    let across = Vec2::new(past(t), past(b)).length() * (0.5 * size).to_radians().tan();
    let x = (-past(sun) / across).clamp(-1.0, 1.0);
    0.5 + (x * (1.0 - x * x).sqrt() + x.asin()) / PI
}

/// How the measured shares stray from the expected ones: over every pixel, and each tenth of the penumbra's mean at worst.
pub fn strays(measured: &[f32], expected: &[f32]) -> (f32, f32) {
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
