//! The traced modes' texture levels: a ray reads a texture as wide as what it stands for, where level 0 would sparkle.

use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec3, Vec4};
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::{RenderMode, TraceSettings};
use kataglyphis_webgpu_renderer::scene::{
    AlphaMode, CpuMaterial, CpuPrimitive, CpuSampler, CpuScene, CpuTexture, CpuTextureRef, Vertex,
};
use kataglyphis_webgpu_renderer::{ForwardRenderer, GpuContext, OrbitCamera};

const SIZE: u32 = 96;
const TEXELS: u32 = 64;
/// Rows of the floor 25 m to 100 m away, whose pixels cover many texels, and rows whose texels each cover many pixels.
const FAR: std::ops::Range<u32> = 35..40;
const NEAR: std::ops::Range<u32> = 80..95;

/// Black and white texels in turn both ways, repeated; their mean is half the light.
fn checks() -> CpuTextureRef {
    let texel = |i: u32| [[0, 0, 0, 255], [255; 4]][((i % TEXELS + i / TEXELS) % 2) as usize];
    CpuTextureRef {
        texture: Arc::new(CpuTexture {
            width: TEXELS,
            height: TEXELS,
            rgba8: (0..TEXELS * TEXELS).flat_map(texel).collect(),
            compressed: None,
        }),
        sampler: CpuSampler::default(),
        srgb: true,
    }
}

/// A rectangle of these corners, one texel `texel` wide.
fn sheet([a, b, c, d]: [Vec3; 4], texel: f32, material: CpuMaterial) -> CpuPrimitive {
    let (along, up) = (b - a, d - a);
    let normal = along.cross(up).normalize();
    let size = [along.length(), up.length()].map(|side| side / texel / TEXELS as f32);
    let vertex = |position: Vec3, [u, v]: [f32; 2]| Vertex {
        position: position.to_array(),
        normal: normal.to_array(),
        uv: [u * size[0], v * size[1]],
        tangent: along.normalize().extend(1.0).to_array(),
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0; 4],
        uv1: [0.0; 2],
    };
    CpuPrimitive {
        vertices: vec![
            vertex(a, [0.0, 0.0]),
            vertex(b, [1.0, 0.0]),
            vertex(c, [1.0, 1.0]),
            vertex(d, [0.0, 1.0]),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material,
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// A horizontal square of `half` metres to each side, facing up.
fn floor(half: f32) -> [Vec3; 4] {
    [[-1.0, 1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]]
        .map(|[x, z]| Vec3::new(x * half, 0.0, z * half))
}

fn unlit_checks() -> CpuMaterial {
    CpuMaterial {
        unlit: true,
        base_color_texture: Some(checks()),
        ..CpuMaterial::default()
    }
}

/// Two metres over the floor, towards its horizon.
fn over_the_floor() -> OrbitCamera {
    OrbitCamera {
        target: Vec3::ZERO,
        radius: 11.5,
        yaw_deg: 90.0,
        pitch_deg: 10.0,
        fov_y_deg: 60.0,
        far: 400.0,
        ..OrbitCamera::default()
    }
}

/// The green of a frame's HDR target after `frames` frames of one path a pixel; None without an adapter.
fn shades(
    primitives: Vec<CpuPrimitive>,
    camera: &OrbitCamera,
    (path, mode): (RasterPath, RenderMode),
    frames: u32,
) -> Option<Vec<f32>> {
    let gpu = GpuContext::headless_or_skip()?;
    let scene = CpuScene {
        primitives,
        ..CpuScene::default()
    };
    let mut renderer = ForwardRenderer::new(&gpu, SIZE, SIZE);
    renderer.upload_scene(&gpu, &scene);
    renderer.set_trace_source(Arc::new(scene));
    assert!(renderer
        .tracer_mut()
        .finish_build(&gpu, Duration::from_secs(120)));
    (renderer.raster_path, renderer.render_mode) = (path, mode);
    renderer.trace_settings = TraceSettings {
        samples_per_pixel: 1,
        max_bounces: 2,
        ..TraceSettings::default()
    };
    (renderer.bloom_strength, renderer.ssao_strength) = (0.0, 0.0);
    // No sun and no sky: a surface shows its own colour or what its paths meet.
    renderer.light_dir_ambient = Vec4::new(0.0, 1.0, 0.0, 0.0);
    renderer.light_color_intensity = Vec4::ZERO;
    for _ in 0..frames {
        renderer
            .render_to_pixels(&gpu, SIZE, SIZE, camera)
            .expect("renders");
    }
    let bits = renderer.read_hdr_target(&gpu).expect("reads back");
    let texels = bits.as_chunks::<4>().0.iter();
    Some(texels.map(|p| half_to_f32(p[1])).collect())
}

/// Mean and standard deviation over the middle half of these rows.
fn spread(shades: &[f32], rows: std::ops::Range<u32>) -> (f32, f32) {
    let band: Vec<f32> = rows
        .flat_map(|y| (SIZE / 4..3 * SIZE / 4).map(move |x| shades[(y * SIZE + x) as usize]))
        .collect();
    let mean = band.iter().sum::<f32>() / band.len() as f32;
    let variance = band.iter().map(|s| (s - mean).powi(2)).sum::<f32>() / band.len() as f32;
    (mean, variance.sqrt())
}

/// Far away the checks are their mean in the first frame of both traced modes; close by they stay as sharp as raster's.
#[test]
fn a_floors_checks_are_calm_far_away_and_sharp_close_by() {
    let floor = || vec![sheet(floor(200.0), 0.25, unlit_checks())];
    let seen = |mode| shades(floor(), &over_the_floor(), mode, 1);
    let Some(raster) = seen((RasterPath::Deferred, RenderMode::Raster)) else {
        return;
    };
    let ((grey, _), (_, near)) = (spread(&raster, FAR), spread(&raster, NEAR));
    println!("raster: far {:?}, near {near}", spread(&raster, FAR));
    // Checks between which the sampler blends spread by a sixth.
    assert!(near > 0.12, "no checks close by: {near}");
    for mode in [RenderMode::RayTraced, RenderMode::PathTraced] {
        let traced = seen((RasterPath::Forward, mode)).expect("an adapter");
        let (mean, far) = spread(&traced, FAR);
        let (_, close) = spread(&traced, NEAR);
        println!("{mode:?}: far {mean} +- {far}, near {close}");
        assert!((mean - grey).abs() < 0.02, "{mode:?}: {mean} for {grey}");
        assert!(far < 0.08, "{mode:?} sparkles far away: {far}");
        assert!(
            close > 0.9 * near,
            "{mode:?} blurs the checks: {close} of {near}"
        );
    }
}

/// The ray tracer has the level and the anisotropy that raster's derivatives give, so their pictures agree.
#[test]
fn the_ray_tracer_reads_a_slanted_texture_as_raster_does() {
    let seen = |mode| {
        shades(
            vec![sheet(floor(200.0), 0.05, unlit_checks())],
            &over_the_floor(),
            mode,
            1,
        )
    };
    let Some(raster) = seen((RasterPath::Deferred, RenderMode::Raster)) else {
        return;
    };
    let traced = seen((RasterPath::Forward, RenderMode::RayTraced)).expect("an adapter");
    // Below the horizon; the sheet's end and the sky above differ by their edge alone.
    let floor = (FAR.start * SIZE) as usize..(SIZE * SIZE) as usize;
    let off = raster[floor.clone()]
        .iter()
        .zip(&traced[floor.clone()])
        .map(|(a, b)| (a - b).abs())
        .sum::<f32>()
        / floor.len() as f32;
    println!("off raster by {off}");
    // The finest level everywhere would be off by a tenth.
    assert!(off < 0.03, "{off}");
}

/// A mirror shows the far floor calm too: its bounce stays as narrow as the camera's ray.
#[test]
fn a_mirror_keeps_what_it_shows_calm_and_sharp() {
    let mirror = CpuMaterial {
        base_color: [1.0; 4],
        metallic_factor: 1.0,
        roughness_factor: 0.0,
        ..CpuMaterial::default()
    };
    // Upright behind the camera's target, so the lower half of its picture is the floor behind the camera.
    let wall = [[-40.0, 0.0], [40.0, 0.0], [40.0, 60.0], [-40.0, 60.0]]
        .map(|[x, y]| Vec3::new(x, y, -1.0));
    let scene = |texel| {
        vec![
            sheet(wall, 1.0, mirror.clone()),
            sheet(floor(200.0), texel, unlit_checks()),
        ]
    };
    let camera = OrbitCamera {
        target: Vec3::new(0.0, 2.0, 0.0),
        radius: 6.0,
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        fov_y_deg: 60.0,
        far: 400.0,
        ..OrbitCamera::default()
    };
    // Rows of the mirror just under its horizon, some 40 m to 100 m of floor away.
    let far = 50..54;
    let mode = (RasterPath::Forward, RenderMode::PathTraced);
    let Some(fine) = shades(scene(0.05), &camera, mode, 1) else {
        return;
    };
    let coarse = shades(scene(8.0), &camera, mode, 1).expect("an adapter");
    let ((mean, calm), (_, sharp)) = (spread(&fine, far.clone()), spread(&coarse, far));
    println!("fine {mean} +- {calm}, coarse {sharp}");
    assert!(mean > 0.4, "the mirror shows no floor: {mean}");
    assert!(calm < 0.1, "the mirrored floor sparkles: {calm}");
    assert!(sharp > 0.1, "the mirror blurs large checks: {sharp}");
}

/// A bounce off a rough surface stands for a part of its lobe: fine emissive checks light a card without sparkle, and as
/// much as their mean does.
#[test]
fn fine_emissive_checks_light_a_card_as_evenly_as_their_mean() {
    let white = CpuMaterial {
        base_color: [0.8, 0.8, 0.8, 1.0],
        metallic_factor: 0.0,
        roughness_factor: 1.0,
        ..CpuMaterial::default()
    };
    let lamp = |checked: bool| CpuMaterial {
        base_color: [0.0, 0.0, 0.0, 1.0],
        emissive_factor: if checked { [2.0; 3] } else { [1.0; 3] },
        emissive_texture: checked.then(checks),
        alpha_mode: AlphaMode::Opaque,
        ..CpuMaterial::default()
    };
    let ceiling = floor(60.0).map(|corner| Vec3::new(corner.x, 1.5, -corner.z));
    let camera = OrbitCamera {
        target: Vec3::ZERO,
        radius: 1.2,
        pitch_deg: 60.0,
        far: 400.0,
        ..OrbitCamera::default()
    };
    let lit = |checked, frames| {
        let scene = vec![
            sheet(floor(4.0), 1.0, white.clone()),
            sheet(ceiling, 0.01, lamp(checked)),
        ];
        let mode = (RasterPath::Forward, RenderMode::PathTraced);
        shades(scene, &camera, mode, frames).map(|picture| spread(&picture, 24..72))
    };
    let Some((even, _)) = lit(false, 16) else {
        return;
    };
    let (mean, _) = lit(true, 16).expect("an adapter");
    let ((_, plain), (_, checked)) = (lit(false, 1).unwrap(), lit(true, 1).unwrap());
    println!("even {even} +- {plain}, checked {mean} +- {checked} in one frame");
    assert!(even > 0.3, "the ceiling lights nothing: {even}");
    assert!((mean / even - 1.0).abs() < 0.02, "{mean} against {even}");
    // The finest level would add a third of the mean to every path's noise.
    assert!(checked < plain + 0.05 * even, "{checked} against {plain}");
}
