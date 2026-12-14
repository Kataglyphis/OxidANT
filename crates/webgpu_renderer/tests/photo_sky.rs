//! The photo sky turns about up with the light's azimuth: on a real adapter the frame shows the sun the light lights.

use glam::{Vec2, Vec3, Vec4};
use kataglyphis_webgpu_renderer::asset::skybox::CubemapFaces;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::{ForwardRenderer, GpuContext, OrbitCamera};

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

/// Six faces: a bright disk of 6 degrees about `sun`, a dim sky elsewhere.
fn photo_with_sun(size: u32, sun: Vec3) -> CubemapFaces {
    let edge = size as usize;
    let cos = 6.0_f32.to_radians().cos();
    let mut rgba8 = Vec::with_capacity(6 * edge * edge * 4);
    for face in 0..6 {
        for y in 0..edge {
            for x in 0..edge {
                let u = (x as f32 + 0.5) / size as f32;
                let v = (y as f32 + 0.5) / size as f32;
                let byte = if texel_dir(face, u, v).dot(sun) > cos {
                    255
                } else {
                    90
                };
                rgba8.extend([byte, byte, byte, 255]);
            }
        }
    }
    CubemapFaces { size, rgba8 }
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
fn centre_radiance(renderer: &ForwardRenderer, gpu: &GpuContext) -> f32 {
    let bits = renderer.read_hdr_target(gpu).expect("reads back");
    let texels = bits.as_chunks::<4>().0;
    let mut sum = 0.0;
    for y in 28..36 {
        for x in 28..36 {
            sum += half_to_f32(texels[(y * SIZE + x) as usize][0]);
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
    let drawn = centre_radiance(&renderer, &gpu);
    assert!(
        drawn > 3.0,
        "the frame centre looks where the light is and sees {drawn}, not the photo's sun"
    );

    // The photo's own place is sky once the photo has turned away from it.
    renderer
        .render_to_pixels(&gpu, SIZE, SIZE, &looking_along(sun))
        .expect("renders");
    let photo_place = centre_radiance(&renderer, &gpu);
    assert!(
        photo_place < 1.0,
        "the frame still shows the sun where the photo had it: {photo_place}"
    );
}
