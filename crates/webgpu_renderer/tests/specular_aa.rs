//! Specular anti-aliasing: a highlight smaller than a pixel gives off the same light wherever it falls between the pixels.

use glam::{Mat4, Vec3};
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::scene::{CpuMaterial, CpuPrimitive, CpuScene, Vertex};
use kataglyphis_webgpu_renderer::{ForwardRenderer, GpuContext, OrbitCamera};

const W: u32 = 240;
const H: u32 = 180;
const COLUMNS: u32 = 8;
const ROWS: u32 = 6;
/// The balls' radius in pixels.
const RADIUS: f32 = 5.0;
/// From one ball to the next in pixels: every ball lies elsewhere between the pixels.
const PITCH: f32 = 27.37;

/// A polished metal ball of `radius` about `centre`.
fn ball(centre: Vec3, radius: f32) -> CpuPrimitive {
    let (columns, rows) = (48u32, 24u32);
    let mut vertices = Vec::new();
    for row in 0..=rows {
        let (sin, cos) = (std::f32::consts::PI * row as f32 / rows as f32).sin_cos();
        for column in 0..=columns {
            let (east, north) =
                (std::f32::consts::TAU * column as f32 / columns as f32).sin_cos();
            let n = Vec3::new(sin * north, cos, sin * east);
            vertices.push(Vertex {
                position: (centre + n * radius).to_array(),
                normal: n.to_array(),
                uv: [0.0; 2],
                tangent: [0.0; 4],
                joints: [0.0; 4],
                weights: [0.0; 4],
                color: [1.0; 4],
                uv1: [0.0; 2],
            });
        }
    }
    let mut indices = Vec::new();
    for row in 0..rows {
        for column in 0..columns {
            let a = row * (columns + 1) + column;
            let b = a + columns + 1;
            indices.extend([a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    CpuPrimitive {
        vertices,
        indices,
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material: CpuMaterial {
            base_color: [1.0; 4],
            metallic_factor: 1.0,
            roughness_factor: 0.1,
            ..CpuMaterial::default()
        },
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

#[test]
fn a_highlight_smaller_than_a_pixel_shines_the_same_between_the_pixels() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let camera = OrbitCamera {
        target: Vec3::ZERO,
        radius: 40.0,
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        fov_y_deg: 10.0,
        ..OrbitCamera::default()
    };
    let pixel = 2.0 * camera.radius * (0.5 * camera.fov_y_deg.to_radians()).tan() / H as f32;
    let place = |column: u32, row: u32| {
        let across = (column as f32 - (COLUMNS - 1) as f32 * 0.5) * PITCH;
        let up = (row as f32 - (ROWS - 1) as f32 * 0.5) * PITCH;
        (across, up)
    };
    let balls = (0..ROWS * COLUMNS).map(|index| {
        let (across, up) = place(index % COLUMNS, index / COLUMNS);
        ball(Vec3::new(across, up, 0.0) * pixel, RADIUS * pixel)
    });
    let scene = CpuScene {
        primitives: balls.collect(),
        ..CpuScene::default()
    };
    let mut renderer = ForwardRenderer::new(&gpu, W, H);
    renderer.upload_scene(&gpu, &scene);
    renderer.skybox_enabled = false;
    renderer.shadows.enabled = false;
    renderer.bloom_strength = 0.0;
    renderer.ssao_strength = 0.0;
    // The Sun alone, high behind the camera: its highlight lies well inside each ball.
    renderer.light_dir_ambient = Vec3::new(0.3, 0.4, 1.0).normalize().extend(0.0);
    renderer.light_color_intensity.w = 5.0;
    for path in RasterPath::ALL {
        renderer.raster_path = path;
        renderer
            .render_to_pixels(&gpu, W, H, &camera)
            .expect("renders");
        let hdr = renderer.read_hdr_target(&gpu).expect("reads back");
        let red = |x: u32, y: u32| half_to_f32(hdr[((y * W + x) * 4) as usize]);
        let light: Vec<f32> = (0..ROWS * COLUMNS)
            .map(|index| {
                let (across, up) = place(index % COLUMNS, index / COLUMNS);
                let (x, y) = (W as f32 * 0.5 + across, H as f32 * 0.5 - up);
                let reach = RADIUS + 2.0;
                let mut sum = 0.0;
                for row in (y - reach) as u32..=(y + reach) as u32 {
                    for column in (x - reach) as u32..=(x + reach) as u32 {
                        sum += red(column, row);
                    }
                }
                sum
            })
            .collect();
        let mean = light.iter().sum::<f32>() / light.len() as f32;
        let variance = light.iter().map(|l| (l - mean).powi(2)).sum::<f32>() / light.len() as f32;
        let spread = variance.sqrt() / mean;
        eprintln!("{path:?}: a ball gives off {mean:.3}, spread {spread:.3}");
        assert!(mean > 0.1, "{path:?}: the balls are dark");
        assert!(spread < 0.2, "{path:?}: the highlights sparkle by {spread}");
    }
}
