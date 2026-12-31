//! The raster modes' ambient light under the baked sky visibility, against the path tracer, which needs none.

use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec3, Vec3Swizzles};
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::fxaa::FxaaMode;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{CpuMaterial, CpuPrimitive, CpuScene, Vertex};
use kataglyphis_webgpu_renderer::{ForwardRenderer, GpuContext, OrbitCamera};

const SIZE: u32 = 96;

/// The four-cornered face about `centre`, its front towards `normal`, reaching `u` and `v` each way.
fn face(centre: Vec3, normal: Vec3, u: Vec3, v: Vec3) -> CpuPrimitive {
    let front = u.cross(v).dot(normal) > 0.0;
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let vertices = corners.map(|(a, b)| Vertex {
        position: (centre + u * a + v * b).to_array(),
        normal: normal.to_array(),
        color: [1.0; 4],
        ..bytemuck::Zeroable::zeroed()
    });
    CpuPrimitive {
        vertices: vertices.to_vec(),
        indices: if front {
            vec![0, 1, 2, 0, 2, 3]
        } else {
            vec![0, 2, 1, 0, 3, 2]
        },
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material: CpuMaterial {
            base_color: [0.5, 0.5, 0.5, 1.0],
            metallic_factor: 0.0,
            roughness_factor: 1.0,
            ..CpuMaterial::default()
        },
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// A floor of 4 by 4 between walls 4 high whose insides face it.
fn courtyard() -> CpuScene {
    let mut primitives = vec![face(Vec3::ZERO, Vec3::Y, Vec3::X * 2.0, Vec3::Z * 2.0)];
    for normal in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let along = Vec3::new(normal.z, 0.0, normal.x) * 2.0;
        primitives.push(face(
            Vec3::Y * 2.0 - normal * 2.0,
            normal,
            along,
            Vec3::Y * 2.0,
        ));
    }
    CpuScene {
        primitives,
        ..CpuScene::default()
    }
}

/// Lit by the sky alone, without what hides or smooths a pixel's own radiance.
fn sky_lit(gpu: &GpuContext, scene: &CpuScene) -> ForwardRenderer {
    let mut renderer = ForwardRenderer::new(gpu, SIZE, SIZE);
    renderer.upload_scene(gpu, scene);
    let scene = Arc::new(scene.clone());
    renderer.set_sky_visibility_source(Arc::clone(&scene));
    renderer.set_trace_source(scene);
    renderer.light_color_intensity.w = 0.0;
    renderer.light_dir_ambient.w = 1.0;
    renderer.bloom_strength = 0.0;
    renderer.ssao_strength = 0.0;
    renderer.temporal = false;
    renderer.fxaa = FxaaMode::Off;
    renderer
}

fn radiance(renderer: &mut ForwardRenderer, gpu: &GpuContext, camera: &OrbitCamera) -> Vec<f32> {
    renderer
        .render_to_pixels(gpu, SIZE, SIZE, camera)
        .expect("renders");
    let bits = renderer.read_hdr_target(gpu).expect("reads back");
    let texels = bits.as_chunks::<4>().0.iter();
    texels
        .map(|p| (half_to_f32(p[0]) + half_to_f32(p[1]) + half_to_f32(p[2])) / 3.0)
        .collect()
}

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len() as f32
}

fn rms(a: &[f32], b: &[f32]) -> f32 {
    let squares: Vec<f32> = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).collect();
    mean(&squares).sqrt()
}

/// Straight down on the floor, whose middle fills the frame.
fn above() -> OrbitCamera {
    OrbitCamera {
        target: Vec3::Y * 0.1,
        radius: 3.0,
        yaw_deg: 0.0,
        pitch_deg: 89.0,
        ..OrbitCamera::default()
    }
}

/// The floor between its walls: without the grid it is as bright as in the open, with it as the path tracer finds it.
#[test]
fn a_courtyards_floor_takes_the_light_the_path_tracer_finds() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut renderer = sky_lit(&gpu, &courtyard());
    let camera = above();
    renderer.trace_settings.samples_per_pixel = 16;
    assert!(renderer
        .tracer_mut()
        .finish_build(&gpu, Duration::from_secs(120)));
    renderer.render_mode = RenderMode::PathTraced;
    let mut traced = Vec::new();
    for _ in 0..16 {
        traced = radiance(&mut renderer, &gpu, &camera);
    }
    renderer.render_mode = RenderMode::Raster;
    for path in [RasterPath::Forward, RasterPath::Deferred] {
        renderer.raster_path = path;
        renderer.sky_visibility = false;
        let open = radiance(&mut renderer, &gpu, &camera);
        renderer.sky_visibility = true;
        assert!(renderer.finish_sky_visibility(&gpu, Duration::from_secs(120)));
        let hidden = radiance(&mut renderer, &gpu, &camera);
        let (before, after) = (rms(&open, &traced), rms(&hidden, &traced));
        eprintln!(
            "{path:?}: traced {}, open {} ({before} off), through the grid {} ({after} off)",
            mean(&traced),
            mean(&open),
            mean(&hidden)
        );
        assert!(
            mean(&open) > 1.4 * mean(&traced),
            "{path:?}: nothing to put right"
        );
        assert!(after < 0.4 * before, "{path:?}: {after} against {before}");
    }
}

/// An open floor loses nothing, and neither does a scene whose grid is switched off or a scene without a source.
#[test]
fn an_open_floor_keeps_its_light() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let floor = CpuScene {
        primitives: vec![face(Vec3::ZERO, Vec3::Y, Vec3::X * 2.0, Vec3::Z * 2.0)],
        ..CpuScene::default()
    };
    let mut renderer = sky_lit(&gpu, &floor);
    let camera = above();
    renderer.sky_visibility = false;
    let open = radiance(&mut renderer, &gpu, &camera);
    assert!(!renderer.sky_visibility_baked(), "off, and yet it baked");
    renderer.sky_visibility = true;
    assert!(renderer.finish_sky_visibility(&gpu, Duration::from_secs(120)));
    let through = radiance(&mut renderer, &gpu, &camera);
    let worst = open.iter().zip(&through).map(|(a, b)| (a - b).abs() / a);
    let worst = worst.fold(0.0, f32::max);
    eprintln!("the open floor's light moved by {worst} at most");
    assert!(worst < 0.03, "{worst}");
    renderer.upload_scene(&gpu, &floor);
    assert_eq!(
        radiance(&mut renderer, &gpu, &camera),
        open,
        "a new scene keeps no grid"
    );
}

/// The bake keeps what surfaces send back and the shader counts it in grounds, whose colour both must agree on.
#[test]
fn the_shader_knows_the_grounds_albedo() {
    let slang = include_str!("../../../shaders/common/sky_visibility.slang");
    let albedo = kataglyphis_render_core::atmosphere::GROUND_ALBEDO;
    assert!(slang.contains(&format!("static const float SKY_GROUND_ALBEDO = {albedo};")));
}

/// The faces of the box from `low` to `high` whose outsides show.
fn block(low: Vec3, high: Vec3) -> Vec<CpuPrimitive> {
    let (centre, half) = ((low + high) * 0.5, (high - low) * 0.5);
    [Vec3::X, Vec3::Y, Vec3::Z]
        .into_iter()
        .flat_map(|axis| {
            let (u, v) = (axis.yzx() * half, axis.zxy() * half);
            [axis, -axis].map(|normal| face(centre + normal * half, normal, u, v))
        })
        .collect()
}

/// The courtyard with a crate on its floor and a balcony: feet, corners and an underside that SSAO reaches.
fn furnished(roughness: f32, metallic: f32) -> CpuScene {
    let mut scene = courtyard();
    scene
        .primitives
        .extend(block(Vec3::new(-0.6, 0.0, -0.9), Vec3::new(0.2, 0.7, -0.1)));
    scene.primitives.extend(block(
        Vec3::new(-2.0, 1.0, -2.0),
        Vec3::new(2.0, 1.15, -1.4),
    ));
    for primitive in &mut scene.primitives {
        primitive.material.roughness_factor = roughness;
        primitive.material.metallic_factor = metallic;
    }
    scene
}

/// `scene` from two sides on the deferred path, each view with what the path tracer finds there.
fn beside_the_path_tracer(
    gpu: &GpuContext,
    scene: &CpuScene,
    mut check: impl FnMut(usize, &mut ForwardRenderer, &OrbitCamera, &[f32]),
) {
    let mut renderer = sky_lit(gpu, scene);
    renderer.raster_path = RasterPath::Deferred;
    renderer.trace_settings.samples_per_pixel = 16;
    let patience = Duration::from_secs(120);
    assert!(renderer.tracer_mut().finish_build(gpu, patience));
    assert!(renderer.finish_sky_visibility(gpu, patience));
    for (view, (yaw_deg, pitch_deg)) in [(60.0, 35.0), (110.0, 15.0)].into_iter().enumerate() {
        let camera = OrbitCamera {
            target: Vec3::new(0.0, 0.5, -0.8),
            radius: 2.4,
            yaw_deg,
            pitch_deg,
            ..OrbitCamera::default()
        };
        renderer.render_mode = RenderMode::PathTraced;
        renderer.reset_accumulation();
        let mut traced = Vec::new();
        for _ in 0..16 {
            traced = radiance(&mut renderer, gpu, &camera);
        }
        renderer.render_mode = RenderMode::Raster;
        check(view, &mut renderer, &camera, &traced);
    }
}

/// SSAO with and without bent normals, both over the baked sky visibility: no surface strays further from the path tracer
/// with them, and what scatters the sky's light comes closer. A metal has no diffuse light to bend.
#[test]
fn bent_normals_bring_the_diffuse_light_closer_to_the_path_tracer() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut strayed = Vec::new();
    for (name, roughness, metallic) in [
        ("plaster", 1.0, 0.0),
        ("varnish", 0.4, 0.0),
        ("steel", 0.2, 1.0),
    ] {
        let scene = furnished(roughness, metallic);
        beside_the_path_tracer(&gpu, &scene, |view, renderer, camera, traced| {
            for strength in [0.7, 1.0] {
                renderer.ssao_strength = strength;
                let [plain, bent] = [false, true].map(|bent| {
                    renderer.bent_normals = bent;
                    let found = radiance(renderer, &gpu, camera);
                    (rms(&found, traced), mean(&found) - mean(traced))
                });
                let case = format!(
                    "{name}, view {view}, SSAO {strength}: off (rms, mean) {plain:.5?}, bent {bent:.5?}"
                );
                eprintln!("{case}, traced {:.4}", mean(traced));
                let closer = bent.0 < plain.0 || (metallic == 1.0 && bent == plain);
                if !closer {
                    strayed.push(case);
                }
            }
        });
    }
    assert!(strayed.is_empty(), "{strayed:#?}");
}

/// The furnished courtyard's floor in steel and varnish comes closer to the path tracer with the picture in it. A mirror in
/// a mirror may stray a little: the picture has the light the second one sends to the eye, not to the first.
#[test]
fn reflections_bring_a_smooth_floor_closer_to_the_path_tracer() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut strayed = Vec::new();
    for (name, roughness, metallic, everywhere) in [
        ("a mirror", 0.05, 1.0, false),
        ("brushed steel", 0.3, 1.0, false),
        ("varnish", 0.1, 0.0, false),
        ("steel all around", 0.2, 1.0, true),
    ] {
        let mut scene = furnished(roughness, metallic);
        if !everywhere {
            for primitive in scene.primitives.iter_mut().skip(1) {
                primitive.material.roughness_factor = 1.0;
                primitive.material.metallic_factor = 0.0;
            }
        }
        beside_the_path_tracer(&gpu, &scene, |view, renderer, camera, traced| {
            let mut off = |reflections| {
                renderer.reflections.enabled = reflections;
                let found = radiance(renderer, &gpu, camera);
                (rms(&found, traced), mean(&found) - mean(traced))
            };
            let (without, with) = (off(false), off(true));
            let case = format!(
                "{name}, view {view}: off (rms, mean) {without:.5?}, with reflections {with:.5?}"
            );
            eprintln!("{case}, traced {:.4}", mean(traced));
            let most = if everywhere { 1.1 } else { 1.0 };
            if with.0 >= without.0 * most {
                strayed.push(case);
            }
        });
    }
    assert!(strayed.is_empty(), "{strayed:#?}");
}
