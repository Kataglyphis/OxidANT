//! Levels of detail on the render path: every test asserts the index count the draw loop uses, or the picture.

use std::f32::consts::PI;

use glam::{Mat4, Vec3};
use kataglyphis_render_core::lod::{LodView, ERROR_LIMIT_PX};
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::scene::{MaterialLayers, Vertex};
use kataglyphis_webgpu_renderer::{
    load_gltf, CpuMaterial, CpuPrimitive, CpuScene, ForwardRenderer, GpuContext, OrbitCamera,
};

const SIZE: u32 = 256;
/// Cells along each side of the sheet.
const SIDE: u32 = 48;

/// A sheet two units wide, facing +Z, that waves both ways so that each level strays further than the last.
fn sheet() -> CpuPrimitive {
    let row = SIDE + 1;
    let place = |i: u32| 2.0 * i as f32 / SIDE as f32 - 1.0;
    let vertices = (0..row * row)
        .map(|i| [place(i % row), place(i / row)])
        .map(|[x, y]| {
            let height = 0.1 * (4.0 * x).sin() * (3.0 * y).cos();
            let along_x = 0.4 * (4.0 * x).cos() * (3.0 * y).cos();
            let along_y = -0.3 * (4.0 * x).sin() * (3.0 * y).sin();
            Vertex {
                position: [x, y, height],
                normal: Vec3::new(-along_x, -along_y, 1.0).normalize().to_array(),
                uv: [x, y],
                tangent: [1.0, 0.0, 0.0, 1.0],
                joints: [0.0; 4],
                weights: [0.0; 4],
                color: [1.0; 4],
                uv1: [x, y],
            }
        })
        .collect();
    let indices = (0..SIDE * SIDE)
        .map(|cell| cell / SIDE * row + cell % SIDE)
        .flat_map(|i| [i, i + 1, i + row + 1, i, i + row + 1, i + row])
        .collect();
    CpuPrimitive {
        vertices,
        indices,
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material: CpuMaterial {
            double_sided: true,
            ..CpuMaterial::default()
        },
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

fn renderer_with(gpu: &GpuContext, enabled: bool, primitive: CpuPrimitive) -> ForwardRenderer {
    let mut renderer = ForwardRenderer::new(gpu, SIZE, SIZE);
    renderer.lod_enabled = enabled;
    let scene = CpuScene {
        primitives: vec![primitive],
        ..CpuScene::default()
    };
    renderer.upload_scene(gpu, &scene);
    renderer
}

/// Before the sheet's middle, `distance` from its nearest point, for a unit of one pixel at a distance of 500.
fn view(distance: f32) -> LodView {
    LodView {
        eye: Vec3::new(0.0, 0.0, 0.1 + distance),
        focal_px: 500.0,
    }
}

fn level_counts(renderer: &ForwardRenderer) -> Vec<u32> {
    (0..renderer.lod_level_count(0))
        .map(|level| renderer.lod_level_index_count(0, level).expect("a level"))
        .collect()
}

#[test]
fn the_levels_exist_after_the_upload_each_coarser_than_the_last() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let renderer = renderer_with(&gpu, true, sheet());
    let counts = level_counts(&renderer);
    assert_eq!(counts.len(), 4);
    let mut finer = SIDE * SIDE * 6;
    for (level, count) in counts.into_iter().enumerate() {
        assert!(
            count < finer && count % 3 == 0,
            "level {level}: {count} of {finer}"
        );
        finer = count;
    }
}

/// Each level takes over where its error is a pixel, and not before.
#[test]
fn a_mesh_is_drawn_at_the_coarsest_level_within_a_pixel() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let renderer = renderer_with(&gpu, true, sheet());
    let mut drawn_before = SIDE * SIDE * 6;
    for (level, count) in level_counts(&renderer).into_iter().enumerate() {
        let error = renderer.lod_level_error(0, level).expect("a level");
        let limit = error * 500.0 / ERROR_LIMIT_PX;
        let at = |distance: f32| renderer.selected_index_count(0, &view(distance));
        assert_eq!(at(limit * 0.99), Some(drawn_before), "before level {level}");
        assert_eq!(at(limit * 1.01), Some(count), "from level {level} on");
        drawn_before = count;
    }
}

/// Twice as large, a sheet strays twice as far, so its levels start at twice the distance.
#[test]
fn an_enlarged_mesh_and_an_enlarged_instance_ask_for_more_detail() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let plain = renderer_with(&gpu, true, sheet());
    let mut large = sheet();
    large.transform = Mat4::from_scale(Vec3::splat(2.0));
    let large = renderer_with(&gpu, true, large);
    let mut placed = renderer_with(&gpu, true, sheet());
    let places = [Mat4::from_scale(Vec3::splat(2.0)), Mat4::IDENTITY];
    placed.set_instances(&gpu, 0, &places);
    let error = plain.lod_level_error(0, 0).expect("a level");
    let distance = 1.1 * 2.0 * error * 500.0;
    let drawn = |renderer: &ForwardRenderer| {
        // From the front of the larger sheet, so that each is at the distance or nearer.
        let mut view = view(distance);
        view.eye.z += 0.1;
        renderer.selected_index_count(0, &view)
    };
    assert_eq!(drawn(&plain), plain.lod_level_index_count(0, 2));
    assert_eq!(drawn(&large), plain.lod_level_index_count(0, 0));
    assert_eq!(drawn(&placed), plain.lod_level_index_count(0, 0));
}

#[test]
fn switched_off_every_mesh_is_drawn_in_full_at_once() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let full = Some(SIDE * SIDE * 6);
    let without = renderer_with(&gpu, false, sheet());
    assert_eq!(without.lod_level_count(0), 0, "levels nobody asked for");
    assert_eq!(without.selected_index_count(0, &view(1.0e6)), full);

    let mut with = renderer_with(&gpu, true, sheet());
    assert_ne!(with.selected_index_count(0, &view(1.0e6)), full);
    with.lod_enabled = false;
    assert_eq!(with.selected_index_count(0, &view(1.0e6)), full);
}

fn head_on(radius: f32) -> OrbitCamera {
    OrbitCamera {
        target: Vec3::ZERO,
        radius,
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    }
}

fn frame(gpu: &GpuContext, renderer: &mut ForwardRenderer, camera: &OrbitCamera) -> Vec<u8> {
    renderer
        .render_to_pixels(gpu, SIZE, SIZE, camera)
        .expect("a frame renders")
}

/// The pixels where two pictures differ by more than `limit` in a channel.
fn apart(a: &[u8], b: &[u8], limit: u8) -> Vec<bool> {
    let (a, b) = (a.as_chunks::<4>().0, b.as_chunks::<4>().0);
    a.iter()
        .zip(b)
        .map(|(a, b)| a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > limit))
        .collect()
}

fn count(pixels: &[bool]) -> usize {
    pixels.iter().filter(|pixel| **pixel).count()
}

/// The camera's indices of the sheet's one draw, as the GPU got them.
fn drawn_indices(gpu: &GpuContext, renderer: &ForwardRenderer) -> u32 {
    let args = renderer.read_draw_args(gpu, 0).expect("args readback");
    args[renderer.draw_slots_of(0)][0].index_count
}

/// Up close the picture is the full mesh's to the byte; far off fewer triangles draw one that hardly differs.
#[test]
fn a_level_changes_the_near_picture_not_at_all_and_the_far_one_by_little() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let full = SIDE * SIDE * 6;
    for path in RasterPath::ALL {
        let [mut with, mut without] = [true, false].map(|enabled| {
            let mut renderer = renderer_with(&gpu, enabled, sheet());
            renderer.raster_path = path;
            renderer
        });
        let near = head_on(1.2);
        assert!(frame(&gpu, &mut with, &near) == frame(&gpu, &mut without, &near));
        assert_eq!(drawn_indices(&gpu, &with), full, "{path:?} up close");

        let far = head_on(12.0);
        let (level, reference) = (
            frame(&gpu, &mut with, &far),
            frame(&gpu, &mut without, &far),
        );
        assert!(drawn_indices(&gpu, &with) < full / 3, "{path:?} far off");
        assert_eq!(drawn_indices(&gpu, &without), full);
        let changed = count(&apart(&level, &reference, 16));
        // The sheet covers some 40 pixels a side; its rim may lie a pixel off.
        assert!(changed < 4 * 40, "{path:?}: {changed} pixels are off");
        assert_eq!(count(&apart(&level, &reference, 40)), 0, "{path:?}");
        assert!(level != reference, "{path:?}: the level is the full mesh");
    }
}

/// The sheet rolled up into a ball of radius 1, whose shadow is round.
fn ball() -> CpuPrimitive {
    let mut ball = sheet();
    for vertex in &mut ball.vertices {
        let [x, y, _] = vertex.position;
        let (turn, tilt) = (x * PI, 0.5 * y * PI);
        let place = Vec3::new(tilt.cos() * turn.cos(), tilt.sin(), tilt.cos() * turn.sin());
        (vertex.position, vertex.normal) = (place.to_array(), place.to_array());
    }
    ball
}

/// The sheet's four corners, flat, which leaves a level nothing to take away.
fn card() -> CpuPrimitive {
    let mut card = sheet();
    let last = (card.vertices.len() - 1) as u32;
    card.vertices = [0, SIDE, last, last - SIDE]
        .map(|i| Vertex {
            position: [
                card.vertices[i as usize].uv[0],
                card.vertices[i as usize].uv[1],
                0.0,
            ],
            normal: [0.0, 0.0, 1.0],
            ..card.vertices[i as usize]
        })
        .to_vec();
    card.indices = vec![0, 1, 2, 0, 2, 3];
    card
}

/// A ball far above the camera is drawn with few triangles, and its shadow right before the camera with all of them.
#[test]
fn a_shadow_is_the_full_meshs_whatever_level_the_mesh_is_drawn_at() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let ground = Vec3::new(0.0, -1.0, -2.5);
    let sun = Vec3::new(0.2, 1.0, 0.1);
    let mut below = card();
    // Dark enough that the lit ground is not white, where a shadow would hardly show.
    below.material.base_color = [0.3, 0.3, 0.3, 1.0];
    below.material.metallic_factor = 0.0;
    below.transform = Mat4::from_translation(ground)
        * Mat4::from_rotation_x(-0.5 * PI)
        * Mat4::from_scale(Vec3::splat(5.0));
    let mut above = ball();
    above.transform = Mat4::from_translation(ground + 45.0 * sun.normalize());
    let camera = OrbitCamera {
        target: ground,
        radius: 3.5,
        yaw_deg: 90.0,
        pitch_deg: 20.0,
        ..OrbitCamera::default()
    };
    for path in RasterPath::ALL {
        let draw = |levels: bool, shadows: bool| {
            let mut renderer = ForwardRenderer::new(&gpu, SIZE, SIZE);
            renderer.lod_enabled = levels;
            let scene = CpuScene {
                primitives: vec![below.clone(), above.clone()],
                ..CpuScene::default()
            };
            renderer.upload_scene(&gpu, &scene);
            renderer.raster_path = path;
            renderer.light_dir_ambient = sun.extend(0.15);
            renderer.shadows.enabled = shadows;
            let eye = LodView::new(Vec3::ZERO, 2.4, SIZE);
            let ball = renderer.selected_index_count(1, &eye);
            assert_eq!(ball != Some(SIDE * SIDE * 6), levels, "{path:?}: {ball:?}");
            frame(&gpu, &mut renderer, &camera)
        };
        let with = draw(true, true);
        assert!(
            with == draw(false, true),
            "{path:?}: the shadow is a level's"
        );
        let lit = draw(true, false);
        let shade = count(&apart(&with, &lit, 40));
        assert!(shade > 1000, "{path:?}: a shadow of {shade} pixels");
    }
}

/// The G-buffer holds no sheen, so deferred draws such a mesh again, against the depth of the level it drew before.
#[test]
fn deferred_draws_a_far_meshs_sheen_over_the_same_level() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let draw = |path: RasterPath, sheen: f32| {
        let mut cloth = ball();
        cloth.material.base_color = [0.0, 0.0, 0.0, 1.0];
        cloth.material.metallic_factor = 0.0;
        cloth.material.layers = MaterialLayers {
            sheen_color: [sheen; 3],
            sheen_roughness: 0.8,
            ..MaterialLayers::NONE
        };
        let mut renderer = renderer_with(&gpu, true, cloth);
        renderer.raster_path = path;
        let pixels = frame(&gpu, &mut renderer, &head_on(8.0));
        let drawn = drawn_indices(&gpu, &renderer);
        assert!(drawn < SIDE * SIDE * 6, "{path:?} drew the full mesh");
        pixels
    };
    let [forward, deferred] = [RasterPath::Forward, RasterPath::Deferred]
        .map(|path| apart(&draw(path, 1.0), &draw(path, 0.0), 4));
    // Forward smooths the rim over four samples and deferred does not, so only pixels within it compare.
    let row = SIZE as usize;
    let inside: Vec<usize> = (row + 1..forward.len() - row - 1)
        .filter(|at| (0..9).all(|n| forward[at + n / 3 * row + n % 3 - row - 1]))
        .collect();
    let shown = inside.len();
    assert!(shown > 1000, "the sheen shows at {shown} pixels only");
    let lost = inside.iter().filter(|at| !deferred[**at]).count();
    assert_eq!(lost, 0, "of {shown} pixels lose it");
}

#[test]
fn morphed_primitives_are_excluded_from_lod() {
    // Only the full-res buffer is re-blended, so an LOD level would pop to the rest pose.
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let morph_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../assets/tests/assets/cube_morph.gltf");
    let cube = load_gltf(&morph_path).expect("cube_morph.gltf must load");
    let mut target = cube.primitives[0].morph_targets[0].clone();
    let mut morphed = sheet();
    for deltas in [&mut target.position_deltas, &mut target.normal_deltas] {
        deltas.resize(morphed.vertices.len(), Vec3::ZERO);
    }
    target.tangent_deltas.clear();
    morphed.morph_targets = vec![target];
    morphed.morph_weights = vec![0.0];
    let renderer = renderer_with(&gpu, true, morphed);
    assert_eq!(renderer.lod_level_count(0), 0);
    assert_eq!(
        renderer.selected_index_count(0, &view(1.0e6)),
        Some(SIDE * SIDE * 6)
    );
}

/// The world box drives the level, so a no-op animation must not move it.
#[test]
fn the_level_is_stable_across_a_no_op_animation_update() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut renderer = renderer_with(&gpu, true, sheet());
    let picks = |renderer: &ForwardRenderer| {
        [0.5, 2.0, 8.0, 32.0].map(|distance| renderer.selected_index_count(0, &view(distance)))
    };
    let before = picks(&renderer);
    // Advancing to t=0 changes no pose whatsoever.
    renderer.set_animation_time(0.0);
    assert_eq!(before, picks(&renderer));
}
