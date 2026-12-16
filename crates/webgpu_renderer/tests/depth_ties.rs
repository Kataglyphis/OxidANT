//! A depth tie between opaque draws goes to the last draw (`LessEqual`), as in the C++ renderer.

use glam::{Mat4, Vec4};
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

/// Two quads on the same vertices, red drawn first: green must win on both raster paths, with and without SSAO.
#[test]
fn a_coplanar_tie_goes_to_the_last_opaque_draw() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let camera = OrbitCamera {
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    };
    let scene = CpuScene {
        primitives: vec![quad([1.0, 0.0, 0.0, 1.0]), quad([0.0, 1.0, 0.0, 1.0])],
        ..CpuScene::default()
    };
    for path in [RasterPath::Forward, RasterPath::Deferred] {
        for ssao_strength in [0.0, 0.7] {
            let mut renderer = ForwardRenderer::new(&gpu, SIZE, SIZE);
            renderer.upload_scene(&gpu, &scene);
            renderer.light_dir_ambient = Vec4::new(0.0, 0.0, 1.0, 0.3);
            renderer.raster_path = path;
            renderer.ssao_strength = ssao_strength;
            let pixels = renderer
                .render_to_pixels(&gpu, SIZE, SIZE, &camera)
                .expect("headless render must succeed");
            let [r, g, b] = centre_mean(&pixels);
            println!("{path:?} ssao {ssao_strength}: centre mean r={r:.1} g={g:.1} b={b:.1}");
            assert!(
                g > 2.0 * r.max(b),
                "{path:?} with SSAO {ssao_strength}: the centre is r={r:.1} g={g:.1} b={b:.1}, \
                 so the first coplanar draw (red) won the depth tie"
            );
        }
    }
}
