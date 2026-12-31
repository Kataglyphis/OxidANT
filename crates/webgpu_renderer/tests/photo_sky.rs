//! The photo sky turns about up with the light's azimuth: on a real adapter the frame shows the sun the light lights,
//! and what the sky lights turns with it. Under it lies a ground that the light falls on.

use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec2, Vec3, Vec4};
use kataglyphis_webgpu_renderer::asset::skybox::CubemapFaces;
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{CpuMaterial, CpuPrimitive, CpuScene, Vertex};
use kataglyphis_webgpu_renderer::{EquirectImage, ForwardRenderer, GpuContext, OrbitCamera};

const SIZE: u32 = 64;

/// The direction a cube texel looks at, as `cube_direction` in `ibl.slang`.
fn texel_dir(face: usize, u: f32, v: f32) -> Vec3 {
    let (a, b) = (2.0 * u - 1.0, 1.0 - 2.0 * v);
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

/// Six faces: a bright disk of 6 degrees about `sun`, `sky` elsewhere.
fn photo_of(size: u32, sun: Vec3, sky: impl Fn(Vec3) -> [u8; 3]) -> CubemapFaces {
    let edge = size as usize;
    let cos = 6.0_f32.to_radians().cos();
    let mut rgba8 = Vec::with_capacity(6 * edge * edge * 4);
    for face in 0..6 {
        for y in 0..edge {
            for x in 0..edge {
                let u = (x as f32 + 0.5) / size as f32;
                let v = (y as f32 + 0.5) / size as f32;
                let dir = texel_dir(face, u, v);
                let [r, g, b] = if dir.dot(sun) > cos {
                    [255; 3]
                } else {
                    sky(dir)
                };
                rgba8.extend([r, g, b, 255]);
            }
        }
    }
    CubemapFaces { size, rgba8 }
}

/// A dim sky about its sun.
fn photo_with_sun(size: u32, sun: Vec3) -> CubemapFaces {
    photo_of(size, sun, |_| [90; 3])
}

/// A camera at the origin's orbit looking along `dir`.
fn looking_along(dir: Vec3) -> OrbitCamera {
    let offset = -dir.normalize();
    OrbitCamera {
        target: Vec3::ZERO,
        radius: 2.0,
        yaw_deg: offset.z.atan2(offset.x).to_degrees(),
        pitch_deg: offset.y.asin().to_degrees(),
        ..OrbitCamera::default()
    }
}

/// The mean HDR radiance of the frame's centre 8 by 8 texels, from the last frame rendered.
fn centre_radiance(renderer: &ForwardRenderer, gpu: &GpuContext) -> Vec3 {
    let bits = renderer.read_hdr_target(gpu).expect("reads back");
    let texels = bits.as_chunks::<4>().0;
    let mut sum = Vec3::ZERO;
    for y in 28..36 {
        for x in 28..36 {
            let [red, green, blue, _] = texels[(y * SIZE + x) as usize].map(half_to_f32);
            sum += Vec3::new(red, green, blue);
        }
    }
    sum / 64.0
}

#[test]
fn the_photo_sun_is_drawn_where_the_light_is() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    // The photo's sun sits high toward +X; the light comes from another azimuth at a lower elevation.
    let sun = Vec3::new(1.0, 0.45, 0.3).normalize();
    let light = Vec3::new(-0.6, 0.5, 0.8).normalize();
    // The sun keeps its elevation and takes the light's azimuth.
    let planar = Vec2::new(sun.x, sun.z).length();
    let azimuth = Vec2::new(light.x, light.z).normalize() * planar;
    let under_light = Vec3::new(azimuth.x, sun.y, azimuth.y).normalize();

    let mut renderer = ForwardRenderer::new(&gpu, SIZE, SIZE);
    renderer.set_skybox(&gpu, &photo_with_sun(SIZE, sun));
    renderer.light_dir_ambient = Vec4::new(light.x, light.y, light.z, 0.15);

    renderer
        .render_to_pixels(&gpu, SIZE, SIZE, &looking_along(under_light))
        .expect("renders");
    let drawn = centre_radiance(&renderer, &gpu).x;
    assert!(
        drawn > 3.0,
        "the frame centre looks where the light is and sees {drawn}, not the photo's sun"
    );

    // The photo's own place is sky once the photo has turned away from it.
    renderer
        .render_to_pixels(&gpu, SIZE, SIZE, &looking_along(sun))
        .expect("renders");
    let photo_place = centre_radiance(&renderer, &gpu).x;
    assert!(
        photo_place < 1.0,
        "the frame still shows the sun where the photo had it: {photo_place}"
    );
}

/// White and matte.
fn white() -> CpuMaterial {
    CpuMaterial {
        metallic_factor: 0.0,
        roughness_factor: 1.0,
        ..CpuMaterial::default()
    }
}

/// A square of side 2 facing `normal`, one unit from the origin.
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

/// A direction at `azimuth_deg` about up, 30 degrees above the horizon.
fn towards(azimuth_deg: f32) -> Vec3 {
    let (sin, cos) = azimuth_deg.to_radians().sin_cos();
    Vec3::new(cos, 30.0_f32.to_radians().tan(), sin).normalize()
}

/// Each way a frame is drawn.
const EVERY_MODE: [(RasterPath, RenderMode); 4] = [
    (RasterPath::Forward, RenderMode::Raster),
    (RasterPath::Deferred, RenderMode::Raster),
    (RasterPath::Forward, RenderMode::RayTraced),
    (RasterPath::Forward, RenderMode::PathTraced),
];

/// A box of side 2 about the origin, lit by `environment` and drawn without post effects.
fn boxed(gpu: &GpuContext, material: &CpuMaterial, environment: &EquirectImage) -> ForwardRenderer {
    let normals = [
        Vec3::X,
        Vec3::Z,
        Vec3::NEG_X,
        Vec3::NEG_Z,
        Vec3::Y,
        Vec3::NEG_Y,
    ];
    let scene = CpuScene {
        primitives: normals.map(|normal| side(normal, material)).to_vec(),
        ..CpuScene::default()
    };
    let mut renderer = ForwardRenderer::new(gpu, SIZE, SIZE);
    renderer.upload_scene(gpu, &scene);
    renderer.set_environment(gpu, environment);
    renderer.bloom_strength = 0.0;
    renderer.ssao_strength = 0.0;
    renderer.trace_settings.samples_per_pixel = 64;
    renderer.trace_settings.max_bounces = 2;
    renderer.set_trace_source(Arc::new(scene));
    let built = renderer
        .tracer_mut()
        .finish_build(gpu, Duration::from_secs(120));
    assert!(built, "{:?}", renderer.trace_status());
    renderer
}

/// Draws the box from 5 units away and checks that the frame came from the mode asked for.
fn draw_from(renderer: &mut ForwardRenderer, gpu: &GpuContext, yaw_deg: f32, pitch_deg: f32) {
    let mode = renderer.render_mode;
    let camera = OrbitCamera {
        target: Vec3::ZERO,
        radius: 5.0,
        yaw_deg,
        pitch_deg,
        ..OrbitCamera::default()
    };
    renderer.reset_accumulation();
    renderer
        .render_to_pixels(gpu, SIZE, SIZE, &camera)
        .expect("renders");
    assert_eq!(renderer.drawn_mode(), mode, "the frame drew another mode");
}

/// The box's two sides in view: their mean HDR radiance, green, left and right of the edge between them.
fn sides_in_view(renderer: &ForwardRenderer, gpu: &GpuContext) -> [f32; 2] {
    let bits = renderer.read_hdr_target(gpu).expect("reads back");
    let texels = bits.as_chunks::<4>().0;
    [20..30, 34..44].map(|columns: std::ops::Range<u32>| {
        let mut sum = 0.0;
        for y in 28..38 {
            for x in columns.clone() {
                sum += half_to_f32(texels[(y * SIZE + x) as usize][1]);
            }
        }
        sum / 100.0
    })
}

/// A box looks alike from each side, so turning the sun and the camera together by a quarter changes nothing it shows,
/// unless its sky light stayed behind. The sun itself is off: the sky alone lights the box.
#[test]
fn the_photo_skys_light_turns_with_the_sun_in_every_mode() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    // Bright towards +X and dark towards -X, so each of the box's sides takes another light.
    let photo = photo_of(SIZE, towards(10.0), |dir| {
        let byte = (110.0 + 90.0 * dir.x) as u8;
        [byte; 3]
    });
    let mut renderer = boxed(
        &gpu,
        &white(),
        &EquirectImage::from_cubemap(&photo, 256, 128),
    );
    renderer.set_skybox(&gpu, &photo);
    renderer.light_color_intensity.w = 0.0;

    for (path, mode) in EVERY_MODE {
        renderer.raster_path = path;
        renderer.render_mode = mode;
        let mut seen = |sun_deg: f32, camera_deg: f32| {
            renderer.light_dir_ambient = towards(sun_deg).extend(1.0);
            draw_from(&mut renderer, &gpu, camera_deg, 0.0);
            sides_in_view(&renderer, &gpu)
        };
        let before = seen(40.0, 45.0);
        let turned = seen(130.0, 135.0);
        let camera_alone = seen(40.0, 135.0);
        eprintln!(
            "{path:?} {mode:?}: {before:?}, turned {turned:?}, the camera alone {camera_alone:?}"
        );
        for half in 0..2 {
            assert!(
                (turned[half] - before[half]).abs() < 0.02 * before[half],
                "{path:?} {mode:?}: the box's sky light stayed behind the sun: {before:?}, turned {turned:?}"
            );
            // The control: a light that stays behind is far outside that bound.
            assert!(
                (camera_alone[half] - before[half]).abs() > 0.1 * before[half],
                "{path:?} {mode:?}: every side takes the same light, so the test sees nothing"
            );
        }
    }
}

/// A photo without any light of its own.
fn black_photo() -> CubemapFaces {
    photo_of(SIZE, Vec3::ZERO, |_| [0; 3])
}

/// The light off the ground alone reaches a side turned from the sun and the underside: the photo is black. The ground
/// of albedo 0.3 lies under a sun 30 degrees high, which lights it with half of its strength.
#[test]
fn a_photo_sky_stands_over_a_sunlit_ground_in_every_mode() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let photo = black_photo();
    let mut renderer = boxed(
        &gpu,
        &white(),
        &EquirectImage::from_cubemap(&photo, 256, 128),
    );
    renderer.set_skybox(&gpu, &photo);
    renderer.light_color_intensity = Vec4::new(1.0, 0.5, 0.25, 10.0);
    let ambient = 0.5;
    let ground = ambient * 0.3 / std::f32::consts::PI * 5.0 * Vec3::new(1.0, 0.5, 0.25);
    for (path, mode) in EVERY_MODE {
        renderer.raster_path = path;
        renderer.render_mode = mode;
        renderer.light_dir_ambient = towards(180.0).extend(ambient);
        for (what, pitch, share) in [("a side", 0.0, 0.5), ("the underside", -80.0, 1.0)] {
            draw_from(&mut renderer, &gpu, 0.0, pitch);
            let lit = centre_radiance(&renderer, &gpu);
            eprintln!(
                "{path:?} {mode:?}: {what} {lit}, the ground's share {}",
                share * ground
            );
            assert!(
                (lit - share * ground).abs().max_element() < 0.03 * share * ground.x,
                "{path:?} {mode:?}: {what} takes {lit} of a ground that sends {ground}"
            );
        }
        // A set sun leaves the ground dark, and the side turned from it with it.
        renderer.light_dir_ambient = (-towards(180.0)).extend(ambient);
        draw_from(&mut renderer, &gpu, 180.0, 0.0);
        let night = centre_radiance(&renderer, &gpu);
        assert!(
            night.max_element() < 1e-4,
            "{path:?} {mode:?}: {night} under a set sun"
        );
    }
}

/// `share_below_horizon` against the bake it stands in for: the same ground painted into the photo lights every finish
/// alike, from every height the eye sees a side from. The finishes are the prefiltered map's own levels, as between two
/// of them it only interpolates.
#[test]
fn the_sunlit_ground_lights_every_finish_as_one_in_the_photo_would() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let black = black_photo();
    let radiance = 0.3 / std::f32::consts::PI * 5.0;
    let mut painted = EquirectImage::constant(256, 128, [0.0; 3]);
    let half = painted.rgba32f.len() / 2;
    for texel in painted.rgba32f[half..].as_chunks_mut::<4>().0 {
        *texel = [radiance, radiance, radiance, 1.0];
    }
    let mut worst: f32 = 0.0;
    for roughness in [0.25, 0.5, 0.75, 1.0] {
        let metal = CpuMaterial {
            metallic_factor: 1.0,
            roughness_factor: roughness,
            ..CpuMaterial::default()
        };
        let mut by_rule = boxed(&gpu, &metal, &EquirectImage::from_cubemap(&black, 256, 128));
        by_rule.set_skybox(&gpu, &black);
        let mut by_bake = boxed(&gpu, &metal, &painted);
        for pitch in [-35.0, -20.0, -8.0, 0.0, 8.0, 20.0, 35.0] {
            let [rule, bake] = [&mut by_rule, &mut by_bake].map(|renderer| {
                renderer.light_color_intensity = Vec4::new(1.0, 1.0, 1.0, 10.0);
                renderer.light_dir_ambient = towards(180.0).extend(1.0);
                draw_from(renderer, &gpu, 0.0, pitch);
                centre_radiance(renderer, &gpu).x / radiance
            });
            eprintln!(
                "roughness {roughness}, from {pitch} degrees: {rule:.4}, in the photo {bake:.4}"
            );
            worst = worst.max((rule - bake).abs());
        }
    }
    eprintln!("the rule strays {worst} of the ground's light");
    assert!(
        worst < 0.015,
        "the rule strays {worst} of the ground's light"
    );
}
