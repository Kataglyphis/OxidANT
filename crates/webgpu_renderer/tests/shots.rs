//! F12's picture beside the screen's: what one camera cannot see, the mode it draws in and its times are its own.

use std::sync::Arc;
use std::time::{Duration, Instant};

use glam::{Mat4, Vec3};
use kataglyphis_webgpu_renderer::render::tracer::{RenderMode, TraceStage, TraceStatus};
use kataglyphis_webgpu_renderer::{
    load_gltf, CpuMaterial, CpuPrimitive, CpuScene, ForwardRenderer, GpuContext, OrbitCamera,
};

const SIDE: u32 = 128;

/// A small cube before and one behind a large one, along z; in one colour, a missing one would not show before the large.
fn cubes() -> CpuScene {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/tests/assets/cube.gltf");
    let cube = load_gltf(path).expect("cube.gltf must load").primitives[0].clone();
    let placed = |z: f32, size: f32, base_color: [f32; 4]| CpuPrimitive {
        transform: Mat4::from_translation(Vec3::Z * z) * Mat4::from_scale(Vec3::splat(size)),
        material: CpuMaterial {
            base_color,
            ..cube.material.clone()
        },
        ..cube.clone()
    };
    CpuScene {
        primitives: vec![
            placed(0.0, 4.0, [0.8, 0.8, 0.8, 1.0]),
            placed(5.0, 1.0, [0.8, 0.1, 0.1, 1.0]),
            placed(-5.0, 1.0, [0.1, 0.1, 0.8, 1.0]),
        ],
        ..CpuScene::default()
    }
}

fn renderer_of(gpu: &GpuContext) -> ForwardRenderer {
    let mut renderer = ForwardRenderer::new(gpu, SIDE, SIDE);
    renderer.upload_scene(gpu, &cubes());
    renderer
}

/// Level with the cubes, from +z at 90 degrees and from -z at -90.
fn camera(yaw_deg: f32) -> OrbitCamera {
    OrbitCamera {
        radius: 9.0,
        yaw_deg,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    }
}

/// `count` frames on the screen, and the last one's display bytes.
fn frames(gpu: &GpuContext, renderer: &mut ForwardRenderer, count: u32) -> Vec<u8> {
    let mut pixels = Vec::new();
    for _ in 0..count {
        pixels = renderer
            .render_to_pixels(gpu, SIDE, SIDE, &camera(90.0))
            .expect("the frame reads back");
    }
    pixels
}

/// A shot from behind.
fn shot(gpu: &GpuContext, renderer: &mut ForwardRenderer) -> Vec<u8> {
    renderer
        .render_shot(gpu, (SIDE, SIDE), &camera(-90.0))
        .expect("the shot reads back")
}

/// The large cube hides another small one from either side.
#[test]
fn a_shot_and_the_screen_cull_what_their_own_cameras_cannot_see() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let expected = shot(&gpu, &mut renderer_of(&gpu));
    for queries in [true, false] {
        let mut renderer = renderer_of(&gpu);
        renderer.occlusion_queries_enabled = queries;
        renderer.gpu_culling_enabled = !queries;
        let settled = frames(&gpu, &mut renderer, 4);
        assert_eq!(
            renderer.occlusion_cull_stats(),
            (2, 3),
            "queries {queries}: the screen draws the cube behind"
        );
        assert!(
            shot(&gpu, &mut renderer) == expected,
            "queries {queries}: the shot lacks the cube only it sees"
        );
        assert!(
            frames(&gpu, &mut renderer, 1) == settled,
            "queries {queries}: the screen lacks the cube only it sees"
        );
        assert_eq!(
            renderer.occlusion_cull_stats(),
            (2, 3),
            "queries {queries}: the screen's measurement is gone"
        );
    }
}

/// Its frames are one mode's: the scene that gets ready while they are drawn is the screen's to trace.
#[test]
fn a_shot_stays_in_the_mode_it_began_in() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut renderer = renderer_of(&gpu);
    renderer.temporal = true;
    let raster = shot(&gpu, &mut renderer);
    renderer.set_trace_source(Arc::new(cubes()));
    renderer.render_mode = RenderMode::PathTraced;
    let tracer = renderer.tracer_mut();
    tracer.options.upload_bytes_per_frame = 256;
    let deadline = Instant::now() + Duration::from_secs(120);
    while !matches!(tracer.status(), TraceStatus::Building(at) if at.stage == TraceStage::Uploading)
    {
        assert!(Instant::now() < deadline, "{:?}", tracer.status());
        tracer.advance(&gpu, true);
        std::thread::sleep(Duration::from_millis(2));
    }
    // The shot's first frame uploads the rest.
    tracer.options.upload_bytes_per_frame = u64::MAX;
    assert_eq!(renderer.drawn_mode(), RenderMode::Raster);
    assert!(
        shot(&gpu, &mut renderer) == raster,
        "the shot changed its mode"
    );
    assert_eq!(renderer.drawn_mode(), RenderMode::PathTraced);
}

/// The automatic render scale steers by the screen's timings, and a shot has another size.
#[test]
fn a_shot_leaves_the_screens_timings() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    if !gpu.supports_timestamps {
        assert!(!GpuContext::gpu_required(), "no TIMESTAMP_QUERY");
        return;
    }
    let mut renderer = renderer_of(&gpu);
    renderer.temporal = true;
    assert!(renderer.enable_gpu_timing(&gpu));
    frames(&gpu, &mut renderer, 16);
    let timings = renderer.gpu_timings_ms();
    assert!(!timings.is_empty());
    shot(&gpu, &mut renderer);
    assert_eq!(renderer.gpu_timings_ms(), timings);
    assert!(renderer.gpu_timing_available(), "the screen is timed on");
}
