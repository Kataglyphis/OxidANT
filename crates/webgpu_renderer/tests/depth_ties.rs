//! A depth tie between opaque draws goes to the last draw, as in the C++ renderer, and only surfaces at one depth tie.

use glam::{Mat4, Vec3, Vec4};
use kataglyphis_render_core::framing::NEAR_FAR_RATIO;
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::scene::Vertex;
use kataglyphis_webgpu_renderer::{
    CpuMaterial, CpuPrimitive, CpuScene, ForwardRenderer, GpuContext, OrbitCamera,
};

const SIZE: u32 = 64;

/// A unit quad in the XY plane facing +Z, in one flat colour.
fn quad(base_color: [f32; 4]) -> CpuPrimitive {
    let vertices = [[-1.0f32, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
        .iter()
        .map(|[x, y]| Vertex {
            position: [*x, *y, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [(x + 1.0) * 0.5, (1.0 - y) * 0.5],
            tangent: [1.0, 0.0, 0.0, 1.0],
            joints: [0.0; 4],
            weights: [0.0; 4],
            color: [1.0; 4],
            uv1: [0.0, 0.0],
        })
        .collect();
    CpuPrimitive {
        vertices,
        indices: vec![0, 1, 2, 0, 2, 3],
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material: CpuMaterial {
            base_color,
            metallic_factor: 0.0,
            roughness_factor: 1.0,
            ..CpuMaterial::default()
        },
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// Mean red, green and blue over the frame's central quarter, inside the quad.
fn centre_mean(pixels: &[u8]) -> [f64; 3] {
    let (lo, hi) = (SIZE * 3 / 8, SIZE * 5 / 8);
    let mut sum = [0.0; 3];
    let mut n = 0.0;
    for y in lo..hi {
        for x in lo..hi {
            let i = ((y * SIZE + x) * 4) as usize;
            for (c, s) in sum.iter_mut().enumerate() {
                *s += f64::from(pixels[i + c]);
            }
            n += 1.0;
        }
    }
    sum.map(|s| s / n)
}

const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];

/// Straight at the quads from in front of them.
fn facing(radius: f32) -> OrbitCamera {
    OrbitCamera {
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        radius,
        ..OrbitCamera::default()
    }
}

/// The centre's mean colour on both raster paths, with and without SSAO's prepass.
fn centres(
    gpu: &GpuContext,
    quads: [CpuPrimitive; 2],
    camera: &OrbitCamera,
) -> Vec<(String, [f64; 3])> {
    let scene = CpuScene {
        primitives: quads.into(),
        ..CpuScene::default()
    };
    let mut centres = Vec::new();
    for path in [RasterPath::Forward, RasterPath::Deferred] {
        for ssao_strength in [0.0, 0.7] {
            let mut renderer = ForwardRenderer::new(gpu, SIZE, SIZE);
            renderer.upload_scene(gpu, &scene);
            renderer.light_dir_ambient = Vec4::new(0.0, 0.0, 1.0, 0.3);
            renderer.raster_path = path;
            renderer.ssao_strength = ssao_strength;
            let pixels = renderer
                .render_to_pixels(gpu, SIZE, SIZE, camera)
                .expect("headless render must succeed");
            let centre = centre_mean(&pixels);
            let name = format!("{path:?} with SSAO {ssao_strength}");
            println!("{name}: centre mean {centre:.1?}");
            centres.push((name, centre));
        }
    }
    centres
}

/// Two quads on the same vertices, red drawn first: green must win on both raster paths, with and without SSAO.
#[test]
fn a_coplanar_tie_goes_to_the_last_opaque_draw() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    for (name, [r, g, b]) in centres(&gpu, [quad(RED), quad(GREEN)], &facing(4.0)) {
        assert!(
            g > 2.0 * r.max(b),
            "{name}: the centre is r={r:.1} g={g:.1} b={b:.1}, so the first coplanar draw (red) won the depth tie"
        );
    }
}

/// Two quads 4 m apart at the far end of an 8 km scene, the nearer one drawn first, between the planes the framing
/// fits: a depth from 0 to 1 is one float for both, and the last draw covers the nearer one.
#[test]
fn a_nearer_surface_far_away_is_no_tie() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let placed = |base_color, z| CpuPrimitive {
        transform: Mat4::from_translation(Vec3::new(0.0, 0.0, z))
            * Mat4::from_scale(Vec3::splat(3_000.0)),
        ..quad(base_color)
    };
    let camera = OrbitCamera {
        near: 16_000.0 / NEAR_FAR_RATIO,
        far: 16_000.0,
        ..facing(8_000.0)
    };
    for (name, [r, g, b]) in centres(&gpu, [placed(RED, 0.0), placed(GREEN, -4.0)], &camera) {
        assert!(
            r > 2.0 * g.max(b),
            "{name}: the centre is r={r:.1} g={g:.1} b={b:.1}, so the farther quad (green) covers the nearer one"
        );
    }
}
