//! Animation playback asserted on what the renderer exposes: culling bounds and the drawn frame.

use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Quat, Vec3};
use kataglyphis_webgpu_renderer::asset::gltf_loader::load_gltf_slice;
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{
    ChannelValues, CpuAnimation, CpuAnimationChannel, CpuNode, Interpolation,
};
use kataglyphis_webgpu_renderer::{load_gltf, CpuScene, ForwardRenderer, GpuContext, OrbitCamera};
use serde_json::json;

fn asset(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../assets/tests/assets")
        .join(name)
}

/// cube_animated.gltf plus a static copy of its cube on a node hidden with scale 0.
fn animated_scene_with_a_hidden_cube() -> CpuScene {
    let mut scene = load_gltf(asset("cube_animated.gltf")).expect("cube_animated.gltf must load");
    let mut hidden = scene.primitives[0].clone();
    scene.nodes.push(CpuNode {
        parent: None,
        translation: Vec3::new(3.0, 0.0, 0.0),
        rotation: Quat::IDENTITY,
        scale: Vec3::ZERO,
    });
    hidden.node_index = Some(scene.nodes.len() - 1);
    hidden.transform =
        Mat4::from_scale_rotation_translation(Vec3::ZERO, Quat::IDENTITY, Vec3::new(3.0, 0.0, 0.0));
    scene.primitives.push(hidden);
    scene
}

/// A hidden node is hidden at upload; the first animation frame must not unhide it.
#[test]
fn a_zero_scale_node_stays_hidden_once_animation_runs() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let scene = animated_scene_with_a_hidden_cube();
    let hidden = scene.primitives.len() - 1;
    let mut renderer = ForwardRenderer::new(&gpu, 64, 64);
    renderer.upload_scene(&gpu, &scene);
    let (min, max) = renderer
        .primitive_world_aabb(hidden)
        .expect("hidden primitive");
    assert_eq!(min, max, "precondition: hidden at upload");

    renderer.set_animation_time(0.5);
    let (min, max) = renderer
        .primitive_world_aabb(hidden)
        .expect("hidden primitive");
    assert_eq!(
        min, max,
        "a zero-scale node must keep a zero-volume box after set_animation_time, got {min:?}..{max:?}"
    );
}

/// cube.gltf's cube on node 0, with one clip per `(name, channel)`.
fn cube_with_clips(clips: Vec<(&str, CpuAnimationChannel)>) -> CpuScene {
    let mut scene = load_gltf(asset("cube.gltf")).expect("cube.gltf must load");
    assert_eq!(scene.primitives[0].node_index, Some(0));
    scene.animations = clips
        .into_iter()
        .map(|(name, channel)| CpuAnimation {
            name: name.to_string(),
            duration: 1.0,
            channels: vec![channel],
        })
        .collect();
    scene
}

/// Node 0 held at `value` on `path`, a two-key channel.
fn hold(value: Vec3, scale: bool) -> CpuAnimationChannel {
    let values = vec![value; 2];
    CpuAnimationChannel {
        node: 0,
        times: vec![0.0, 1.0],
        values: if scale {
            ChannelValues::Scale(values)
        } else {
            ChannelValues::Translation(values)
        },
        interpolation: Interpolation::Linear,
    }
}

fn centre_x(renderer: &ForwardRenderer) -> f32 {
    let (min, max) = renderer.primitive_world_aabb(0).expect("primitive 0");
    (min.x + max.x) * 0.5
}

/// Fox.glb's Survey, Walk and Run drive the same joints; sampling all of them showed only the last.
#[test]
fn only_the_active_clip_plays() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let scene = cube_with_clips(vec![
        ("one", hold(Vec3::new(1.0, 0.0, 0.0), false)),
        ("two", hold(Vec3::new(2.0, 0.0, 0.0), false)),
    ]);
    let mut renderer = ForwardRenderer::new(&gpu, 64, 64);
    renderer.upload_scene(&gpu, &scene);
    assert_eq!(renderer.animation_names(), vec!["one", "two"]);
    assert_eq!(renderer.active_animation(), 0);

    renderer.set_animation_time(0.5);
    assert!(
        (centre_x(&renderer) - 1.0).abs() < 1e-5,
        "the first clip plays by default"
    );
    renderer.set_active_animation(1);
    renderer.set_animation_time(0.5);
    assert!(
        (centre_x(&renderer) - 2.0).abs() < 1e-5,
        "then only the selected one"
    );
    renderer.set_active_animation(7);
    assert_eq!(
        renderer.active_animation(),
        1,
        "an index past the last clip is ignored"
    );
}

#[test]
fn switching_clips_returns_undriven_nodes_to_their_rest_pose() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let scene = cube_with_clips(vec![
        ("slide", hold(Vec3::new(3.0, 0.0, 0.0), false)),
        ("grow", hold(Vec3::ONE, true)),
    ]);
    let mut renderer = ForwardRenderer::new(&gpu, 64, 64);
    renderer.upload_scene(&gpu, &scene);
    renderer.set_animation_time(0.5);
    assert!((centre_x(&renderer) - 3.0).abs() < 1e-5);
    renderer.set_active_animation(1);
    renderer.set_animation_time(0.5);
    assert!(
        centre_x(&renderer).abs() < 1e-5,
        "the slide must not linger once a clip that does not drive translation plays"
    );
}

/// An app passing f64 seconds keeps smooth playback after days of uptime.
#[test]
fn animation_time_in_f64_advances_every_frame_after_three_days() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    // The 2 s clip slides x from -1.5 to 1.5; 2^18 s is a whole number of clips.
    let scene = load_gltf(asset("cube_animated.gltf")).expect("cube_animated.gltf must load");
    let mut renderer = ForwardRenderer::new(&gpu, 64, 64);
    renderer.upload_scene(&gpu, &scene);
    let base = f64::from(1u32 << 18);
    let mut previous = f32::NEG_INFINITY;
    for k in 0..24 {
        renderer.set_animation_time(base + f64::from(k) / 144.0);
        let x = centre_x(&renderer);
        assert!(
            x > previous,
            "frame {k} did not advance the clip: {x} after {previous}"
        );
        previous = x;
    }
}

/// cube_morph.gltf: the unit cube and one target lifting every vertex 1.0 in +Y, at `weight`.
fn morph_cube(weight: f32) -> CpuScene {
    let mut scene = load_gltf(asset("cube_morph.gltf")).expect("cube_morph.gltf must load");
    scene.primitives[0].morph_weights = vec![weight];
    scene
}

/// glTF puts no range on morph weights; bounds built for [0, 1] let the frustum drop drawn geometry.
#[test]
fn morph_bounds_cover_default_weights_outside_zero_to_one() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut renderer = ForwardRenderer::new(&gpu, 64, 64);
    renderer.upload_scene(&gpu, &morph_cube(2.0));
    let (_, max) = renderer.primitive_world_aabb(0).expect("primitive 0");
    assert!(
        max.y >= 2.5 - 1e-5,
        "weight 2 lifts the top to 2.5, bounds end at {}",
        max.y
    );

    renderer.upload_scene(&gpu, &morph_cube(-1.0));
    let (min, _) = renderer.primitive_world_aabb(0).expect("primitive 0");
    assert!(
        min.y <= -1.5 + 1e-5,
        "weight -1 drops the bottom to -1.5, bounds end at {}",
        min.y
    );
}

#[test]
fn morph_bounds_follow_an_animated_weight_past_one() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut scene = morph_cube(0.0);
    let node = scene.primitives[0]
        .node_index
        .expect("the morph cube hangs from a node");
    scene.animations = vec![CpuAnimation {
        name: "swell".to_string(),
        duration: 2.0,
        channels: vec![CpuAnimationChannel {
            node,
            times: vec![0.0, 2.0],
            values: ChannelValues::MorphWeights(vec![0.0, 2.0]),
            interpolation: Interpolation::Linear,
        }],
    }];
    let mut renderer = ForwardRenderer::new(&gpu, 64, 64);
    renderer.upload_scene(&gpu, &scene);
    renderer.set_animation_time(1.5);
    let (_, max) = renderer.primitive_world_aabb(0).expect("primitive 0");
    assert!(
        max.y >= 2.0 - 1e-5,
        "weight 1.5 lifts the top to 2.0, bounds end at {}",
        max.y
    );
    let (_, scene_max) = renderer.scene_bounds().expect("scene bounds");
    assert!(scene_max.y >= 2.0 - 1e-5, "the cascades must see it too");
}

/// moving_parts.gltf without its clips, the pose its first clip has at 1 s, each part's furthest, stored in it.
fn moving_parts_stored_posed() -> CpuScene {
    let text = std::fs::read_to_string(asset("moving_parts.gltf")).expect("the fixture reads");
    let mut gltf: serde_json::Value = serde_json::from_str(&text).expect("the fixture is JSON");
    let half_turn = (-60.0f32).to_radians() * 0.5;
    gltf["nodes"][1]["translation"] = json!([-1.5, 0.7, 0.0]);
    gltf["nodes"][4]["rotation"] = json!([0.0, 0.0, half_turn.sin(), half_turn.cos()]);
    gltf["meshes"][3]["weights"] = json!([1.0, 0.5]);
    gltf["nodes"][6]["translation"] = json!([1.5, 1.8, 1.5]);
    let clips = gltf.as_object_mut().and_then(|g| g.remove("animations"));
    assert!(clips.is_some(), "the fixture has clips");
    load_gltf_slice(gltf.to_string().as_bytes()).expect("the posed twin loads")
}

/// Every frame the renderer draws, as `feature_matrix.rs` lists them, and whether rays find the raster's sun shadows.
const MODES: [(RasterPath, RenderMode, bool); 5] = [
    (RasterPath::Forward, RenderMode::Raster, false),
    (RasterPath::Deferred, RenderMode::Raster, false),
    (RasterPath::Deferred, RenderMode::Raster, true),
    (RasterPath::Forward, RenderMode::RayTraced, false),
    (RasterPath::Forward, RenderMode::PathTraced, false),
];

/// A renderer over `scene` with its traced copy built, without the passes that spread one pixel over others.
fn drawn_plainly(gpu: &GpuContext, scene: &CpuScene) -> ForwardRenderer {
    let mut renderer = ForwardRenderer::new(gpu, 160, 120);
    renderer.upload_scene(gpu, scene);
    renderer.bloom_strength = 0.0;
    renderer.ssao_strength = 0.0;
    renderer.set_trace_source(Arc::new(scene.clone()));
    renderer.trace_settings.samples_per_pixel = 2;
    renderer.trace_settings.max_bounces = 2;
    let built = renderer
        .tracer_mut()
        .finish_build(gpu, Duration::from_secs(120));
    assert!(built, "{:?}", renderer.trace_status());
    renderer
}

/// The radiance of one frame in `mode`, summed over the channels; a path-traced one starts its mean over, so equal
/// scenes trace equal samples. So do the traced shadows, after a frame without them.
fn radiance(
    gpu: &GpuContext,
    renderer: &mut ForwardRenderer,
    (path, mode, traced_shadows): (RasterPath, RenderMode, bool),
) -> Vec<f32> {
    renderer.raster_path = path;
    renderer.render_mode = mode;
    renderer.reset_accumulation();
    // Where the fixture's own camera stands.
    let camera = OrbitCamera {
        radius: 5.5,
        pitch_deg: 0.0,
        yaw_deg: 90.0,
        target: Vec3::new(0.0, 0.3, 0.0),
        ..OrbitCamera::default()
    };
    let picks = if traced_shadows {
        &[false, true][..]
    } else {
        &[false]
    };
    for &pick in picks {
        renderer.traced_occlusion.shadows = pick;
        renderer
            .render_to_pixels(gpu, 160, 120, &camera)
            .expect("renders");
    }
    assert_eq!(renderer.drawn_mode(), mode, "the frame drew another mode");
    assert_eq!(renderer.traced_shares().sun, traced_shadows);
    let hdr = renderer.read_hdr_target(gpu).expect("reads back");
    hdr.as_chunks::<4>()
        .0
        .iter()
        .map(|p| p[..3].iter().map(|&bits| half_to_f32(bits)).sum())
        .collect()
}

/// The share of pixels whose radiance is further apart than rounding a vertex moves it.
fn differing(a: &[f32], b: &[f32]) -> f64 {
    let off = |(x, y): &(&f32, &f32)| (*x - *y).abs() > 0.05 * x.max(**y).max(0.1);
    a.iter().zip(b).filter(off).count() as f64 / a.len() as f64
}

/// The still file is the control: every mode already draws it right. A clip must put each vertex, normal, light, shadow
/// and traced triangle where the loader does. BeschleunigerBallett's golden of the same name holds its engine to it.
#[test]
fn an_animated_scene_draws_as_the_file_stored_at_that_pose_in_every_mode() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let scene = load_gltf(asset("moving_parts.gltf")).expect("the fixture loads");
    let mut clip = drawn_plainly(&gpu, &scene);
    let mut stored = drawn_plainly(&gpu, &moving_parts_stored_posed());
    for mode in MODES {
        clip.set_animation_time(0.0);
        let start = radiance(&gpu, &mut clip, mode);
        clip.set_animation_time(1.0);
        let posed = radiance(&gpu, &mut clip, mode);
        let control = radiance(&gpu, &mut stored, mode);
        let (off, moved) = (differing(&posed, &control), differing(&start, &control));
        eprintln!(
            "{mode:?}: {off:.5} differ from the stored pose, {moved:.5} before the clip moves"
        );
        assert!(off < 0.004, "{mode:?} draws the pose unlike the stored one");
        assert!(moved > 0.05, "{mode:?} cannot tell the pose from the start");
    }
}

/// The instanced fixture, the same without the extension and its twin of copies. `solid` takes the glass out of each.
fn instanced_ignored_and_copied(gpu: &GpuContext, solid: bool) -> [ForwardRenderer; 3] {
    let read = |name: &str| {
        let text = std::fs::read_to_string(asset(name)).expect("the fixture reads");
        match solid {
            true => text.replace("\"BLEND\"", "\"OPAQUE\""),
            false => text,
        }
    };
    let instanced = read("instanced_props.gltf");
    let mut plain: serde_json::Value =
        serde_json::from_str(&instanced).expect("the fixture is JSON");
    for node in plain["nodes"].as_array_mut().expect("it has nodes") {
        if let Some(extensions) = node.get_mut("extensions").and_then(|e| e.as_object_mut()) {
            extensions.remove("EXT_mesh_gpu_instancing");
        }
    }
    [instanced, plain.to_string(), read("copied_props.gltf")].map(|text| {
        let scene = load_gltf_slice(text.as_bytes()).expect("the fixture loads");
        drawn_plainly(gpu, &scene)
    })
}

/// The twin draws every copy as a node and a mesh of its own. A loader without the extension draws one tree of six.
/// BeschleunigerBallett's golden of the same name holds its engine to it. The path tracer gets no glass: which rays pass
/// a pane hangs on its mesh's number, so the twins' noise differs there though their means agree.
#[test]
fn an_instanced_scene_draws_as_its_copies_in_every_mode() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    for solid in [false, true] {
        let [mut instanced, mut ignored, mut copied] = instanced_ignored_and_copied(&gpu, solid);
        let modes = MODES
            .iter()
            .filter(|(_, mode, _)| (*mode == RenderMode::PathTraced) == solid);
        for (&mode, time) in modes.flat_map(|mode| [(mode, 0.0), (mode, 1.0)]) {
            let at = |renderer: &mut ForwardRenderer| {
                renderer.set_animation_time(time);
                radiance(&gpu, renderer, mode)
            };
            let control = at(&mut copied);
            let off = differing(&at(&mut instanced), &control);
            let missing = differing(&at(&mut ignored), &control);
            eprintln!(
                "{mode:?} at {time} s: {off:.5} differ from the copies, {missing:.5} without them"
            );
            assert!(off < 0.002, "{mode:?} draws the instances unlike copies");
            assert!(missing > 0.02, "{mode:?} cannot tell one tree from six");
        }
    }
}

/// A cube mirrored through its middle is the same cube, so only a front face taken from the unmirrored winding shows.
#[test]
fn a_mesh_a_clip_mirrors_keeps_its_front_faces_in_every_mode() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let scene = load_gltf(asset("moving_parts.gltf")).expect("the fixture loads");
    let mut renderer = drawn_plainly(&gpu, &scene);
    renderer.set_active_animation(1);
    for mode in MODES {
        renderer.set_animation_time(0.25);
        let before = radiance(&gpu, &mut renderer, mode);
        renderer.set_animation_time(0.75);
        let after = radiance(&gpu, &mut renderer, mode);
        let off = differing(&before, &after);
        eprintln!("{mode:?}: {off:.5} change when the cube is mirrored");
        assert!(off < 0.002, "{mode:?} shows the mirrored cube's inside");
    }
}

/// The same for a skin of two cubes of which the clip mirrors one's joint: no winding holds for the whole mesh.
#[test]
fn a_joint_a_clip_mirrors_keeps_its_front_faces_in_every_mode() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut scene = load_gltf(asset("skinned_mirroring.gltf")).expect("the fixture loads");
    for double_sided in [false, true] {
        scene.primitives[0].material.double_sided = double_sided;
        let mut renderer = drawn_plainly(&gpu, &scene);
        for mode in MODES {
            renderer.set_animation_time(0.25);
            let before = radiance(&gpu, &mut renderer, mode);
            renderer.set_animation_time(0.75);
            let after = radiance(&gpu, &mut renderer, mode);
            let off = differing(&before, &after);
            eprintln!(
                "{mode:?}, double-sided {double_sided}: {off:.5} change when the joint mirrors"
            );
            assert!(off < 0.002, "{mode:?} shows the mirrored cube's inside");
        }
    }
}
