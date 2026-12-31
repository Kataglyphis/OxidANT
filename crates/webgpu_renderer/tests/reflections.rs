//! Screen-space reflections against where a mirror puts what stands before it, and against a furnace.

use glam::{Mat4, Vec2, Vec3};
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::fxaa::FxaaMode;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::scene::{CpuMaterial, CpuPrimitive, CpuScene, Vertex};
use kataglyphis_webgpu_renderer::{EquirectImage, ForwardRenderer, GpuContext, OrbitCamera};

const W: u32 = 160;
const H: u32 = 120;
/// `screen_reflection.slang`'s SSR_EDGE and SSR_FACING.
const EDGE: f32 = 0.1;
const FACING: f32 = 0.2;

/// A parallelogram from `corner` along `u` and `v`, facing their cross product.
fn quad(corner: Vec3, u: Vec3, v: Vec3, material: &CpuMaterial) -> CpuPrimitive {
    let vertices = [corner, corner + u, corner + u + v, corner + v].map(|position| Vertex {
        position: position.to_array(),
        normal: u.cross(v).normalize().to_array(),
        color: [1.0; 4],
        ..bytemuck::Zeroable::zeroed()
    });
    CpuPrimitive {
        vertices: vertices.to_vec(),
        indices: vec![0, 1, 2, 0, 2, 3],
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material: material.clone(),
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// An axis-aligned box from `low` to `high`.
#[derive(Clone, Copy)]
struct Block {
    low: Vec3,
    high: Vec3,
}

impl Block {
    fn faces(self, material: &CpuMaterial) -> Vec<CpuPrimitive> {
        let size = self.high - self.low;
        let (x, y, z) = (Vec3::X * size.x, Vec3::Y * size.y, Vec3::Z * size.z);
        [
            (self.low, z, y),
            (self.low, x, z),
            (self.low, y, x),
            (self.high, -y, -z),
            (self.high, -z, -x),
            (self.high, -x, -y),
        ]
        .map(|(corner, u, v)| quad(corner, u, v, material))
        .to_vec()
    }

    /// Where the ray from `origin` along `way` enters the box, and the normal there.
    fn entered(self, origin: Vec3, way: Vec3) -> Option<(Vec3, Vec3)> {
        let (a, b) = ((self.low - origin) / way, (self.high - origin) / way);
        let (enters, leaves) = (a.min(b), a.max(b));
        let t = enters.max_element();
        if t < 0.0 || t > leaves.min_element() {
            return None;
        }
        let axis = Vec3::AXES[enters.max_position()];
        Some((origin + way * t, -axis * way.dot(axis).signum()))
    }
}

/// A floor of eight by eight about the origin that mirrors, as rough as `roughness`.
fn mirror(roughness: f32) -> CpuPrimitive {
    let steel = CpuMaterial {
        base_color: [1.0; 4],
        metallic_factor: 1.0,
        roughness_factor: roughness,
        ..CpuMaterial::default()
    };
    let corner = Vec3::new(-4.0, 0.0, 4.0);
    quad(corner, Vec3::X * 8.0, Vec3::NEG_Z * 8.0, &steel)
}

/// A colour that is what it is under any light.
fn glowing(color: [f32; 3]) -> CpuMaterial {
    CpuMaterial {
        base_color: [color[0], color[1], color[2], 1.0],
        unlit: true,
        ..CpuMaterial::default()
    }
}

/// The deferred path under a sky of one colour alone, without what blurs or darkens a pixel.
fn renderer_over(
    gpu: &GpuContext,
    sky: [f32; 3],
    primitives: Vec<CpuPrimitive>,
) -> ForwardRenderer {
    let mut renderer = ForwardRenderer::new(gpu, W, H);
    renderer.upload_scene(
        gpu,
        &CpuScene {
            primitives,
            ..CpuScene::default()
        },
    );
    renderer.set_environment(gpu, &EquirectImage::constant(64, 32, sky));
    renderer.light_color_intensity.w = 0.0;
    renderer.light_dir_ambient.w = 1.0;
    renderer.sky_visibility = false;
    renderer.ssao_strength = 0.0;
    renderer.bloom_strength = 0.0;
    renderer.temporal = false;
    renderer.fxaa = FxaaMode::Off;
    renderer.raster_path = RasterPath::Deferred;
    renderer.reflections.enabled = true;
    renderer
}

fn picture(
    renderer: &mut ForwardRenderer,
    gpu: &GpuContext,
    camera: &OrbitCamera,
) -> Vec<[f32; 3]> {
    renderer
        .render_to_pixels(gpu, W, H, camera)
        .expect("renders");
    let bits = renderer.read_hdr_target(gpu).expect("reads back");
    let texels = bits.as_chunks::<4>().0.iter();
    texels
        .map(|&[r, g, b, _]| [r, g, b].map(half_to_f32))
        .collect()
}

/// The share of `block` in what the floor mirrors at a pixel, by geometry; `None` where the block hides the floor.
fn mirrored_share(block: Block, camera: &OrbitCamera, pixel: (u32, u32)) -> Option<f32> {
    let view_proj = camera.view_projection(W as f32 / H as f32);
    let size = Vec2::new(W as f32, H as f32);
    let uv = (Vec2::new(pixel.0 as f32, pixel.1 as f32) + 0.5) / size;
    let ndc = Vec2::new(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    let eye = camera.eye();
    let way = (view_proj.inverse().project_point3(ndc.extend(0.5)) - eye).normalize();
    let floor = eye - way * (eye.y / way.y);
    if way.y >= 0.0 || floor.abs().max_element() > 4.0 || block.entered(eye, way).is_some() {
        return None;
    }
    let aside = Vec3::new(way.x, -way.y, way.z);
    let Some((met, normal)) = block.entered(floor, aside) else {
        return Some(0.0);
    };
    let seen = view_proj.project_point3(met);
    let uv = Vec2::new(seen.x * 0.5 + 0.5, 0.5 - seen.y * 0.5);
    let edge = uv.min(1.0 - uv) / EDGE;
    if normal.dot(eye - met) <= 0.0 || edge.min_element() <= 0.0 {
        return Some(0.0);
    }
    let inside = edge.min(Vec2::ONE);
    Some(inside.x * inside.y * (normal.dot(-aside) / FACING).clamp(0.0, 1.0))
}

fn orbit(target: Vec3, (radius, yaw_deg, pitch_deg): (f32, f32, f32)) -> OrbitCamera {
    OrbitCamera {
        target,
        radius,
        yaw_deg,
        pitch_deg,
        ..OrbitCamera::default()
    }
}

/// A red box over a mirror under a blue sky: the floor is red where a mirrored ray meets a side the picture shows, as
/// far as the shader counts it, and blue everywhere else, from three sides, with the box on the floor and above it.
#[test]
fn a_mirror_floor_shows_a_box_where_geometry_puts_it() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let standing = Block {
        low: Vec3::new(-0.6, 0.0, -0.4),
        high: Vec3::new(0.5, 0.9, 0.4),
    };
    let floating = Block {
        low: Vec3::new(-0.6, 0.5, -0.4),
        high: Vec3::new(0.5, 1.1, 0.4),
    };
    for (name, block) in [("standing", standing), ("floating", floating)] {
        let mut primitives = vec![mirror(0.0)];
        primitives.extend(block.faces(&glowing([1.0, 0.0, 0.0])));
        let mut renderer = renderer_over(&gpu, [0.0, 0.0, 1.0], primitives);
        for yaw in [0.0, 35.0, 200.0] {
            let camera = orbit(Vec3::Y * 0.3, (3.5, yaw, 25.0));
            let found = picture(&mut renderer, &gpu, &camera);
            let share = |x: u32, y: u32| mirrored_share(block, &camera, (x, y));
            let (mut reflected, mut clear, mut wrong) = (0, 0, 0);
            for (x, y) in (1..H - 1).flat_map(|y| (1..W - 1).map(move |x| (x, y))) {
                let around = (y - 1..=y + 1).flat_map(|y| (x - 1..=x + 1).map(move |x| (x, y)));
                let shares: Option<Vec<f32>> = around.map(|(x, y)| share(x, y)).collect();
                let Some(shares) = shares else { continue };
                // Beside an edge of the mirrored box a pixel's centre alone does not say which side it shows.
                if shares.iter().any(|s| (s - shares[4]).abs() > 0.3) {
                    continue;
                }
                let [red, _, blue] = found[(y * W + x) as usize];
                let expected = shares[4];
                reflected += u32::from(expected > 0.5);
                clear += u32::from(expected == 0.0);
                let off = (red - expected).abs().max((blue - (1.0 - expected)).abs());
                wrong += u32::from(off > 0.1);
            }
            eprintln!("{name} from {yaw}: {reflected} pixels mirror the box, {clear} the sky, {wrong} are off");
            assert!(reflected > 300 && clear > 1000, "{name} from {yaw}");
            let checked = reflected + clear;
            assert!(
                wrong * 500 < checked,
                "{name} from {yaw}: {wrong} of {checked}"
            );
        }
    }
}

/// A wall higher than the picture: away from its foot, the reflection thins out before the ray leaves the picture's
/// top, row by row, so nothing pops while the camera turns.
#[test]
fn a_reflection_fades_out_before_the_pictures_edge() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let wall = quad(
        Vec3::new(-4.0, 0.0, -1.0),
        Vec3::X * 8.0,
        Vec3::Y * 6.0,
        &glowing([1.0, 0.0, 0.0]),
    );
    let mut renderer = renderer_over(&gpu, [0.0, 0.0, 1.0], vec![mirror(0.0), wall]);
    let camera = orbit(Vec3::new(0.0, 0.3, 0.0), (3.0, 90.0, 20.0));
    let found = picture(&mut renderer, &gpu, &camera);
    let column: Vec<f32> = (0..H).map(|y| found[(y * W + W / 2) as usize][0]).collect();
    let last = *column.last().expect("rows");
    let step = column.windows(2).map(|p| (p[1] - p[0]).abs());
    let steepest = step.fold(0.0, f32::max);
    eprintln!(
        "the wall {} on top, its reflection {last} at the bottom, {steepest} the largest step",
        column[0]
    );
    assert!(column[0] > 0.99, "the wall itself");
    assert!(
        last < 0.01,
        "the bottom row mirrors what lies over the picture"
    );
    assert!(steepest < 0.2, "a step of {steepest} between two rows");
}

/// Where all shines alike, a mirror cannot tell the box from the sky: what the picture gives, the sky no longer does.
#[test]
fn a_furnace_shows_no_light_counted_twice() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let block = Block {
        low: Vec3::new(-0.6, 0.0, -0.4),
        high: Vec3::new(0.5, 0.9, 0.4),
    };
    let camera = orbit(Vec3::Y * 0.3, (3.5, 35.0, 25.0));
    for roughness in [0.05, 0.2, 0.35] {
        let mut primitives = vec![mirror(roughness)];
        primitives.extend(block.faces(&glowing([1.0; 3])));
        let mut renderer = renderer_over(&gpu, [1.0; 3], primitives);
        let with = picture(&mut renderer, &gpu, &camera);
        renderer.reflections.enabled = false;
        let without = picture(&mut renderer, &gpu, &camera);
        let differs = with.iter().zip(&without);
        let largest = differs
            .map(|(a, b)| (a[0] - b[0]).abs())
            .fold(0.0, f32::max);
        eprintln!("roughness {roughness}: the largest difference is {largest}");
        assert!(largest < 0.01, "roughness {roughness}: {largest}");
    }
}

/// What the setting leaves alone, to the last bit: a floor past the roughness limit or under a coat, the forward path,
/// and everything while it is off.
#[test]
fn a_rough_or_coated_floor_and_the_forward_path_stay_as_they_are() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let block = Block {
        low: Vec3::new(-0.6, 0.0, -0.4),
        high: Vec3::new(0.5, 0.9, 0.4),
    };
    let camera = orbit(Vec3::Y * 0.3, (3.5, 35.0, 25.0));
    let mut coated = mirror(0.05);
    coated.material.layers.clearcoat = 1.0;
    let cases = [
        ("smooth", mirror(0.05), RasterPath::Deferred, true),
        ("rough", mirror(0.41), RasterPath::Deferred, false),
        ("coated", coated, RasterPath::Deferred, false),
        ("forward", mirror(0.05), RasterPath::Forward, false),
    ];
    for (name, floor, path, changes) in cases {
        let mut primitives = vec![floor];
        primitives.extend(block.faces(&glowing([1.0, 0.0, 0.0])));
        let mut renderer = renderer_over(&gpu, [0.0, 0.0, 1.0], primitives);
        renderer.raster_path = path;
        let with = picture(&mut renderer, &gpu, &camera);
        renderer.reflections.enabled = false;
        let without = picture(&mut renderer, &gpu, &camera);
        assert_eq!(with != without, changes, "{name}");
        renderer.reflections.enabled = true;
        renderer.reflections.roughness = 0.0;
        assert!(picture(&mut renderer, &gpu, &camera) == without, "{name}");
    }
}
