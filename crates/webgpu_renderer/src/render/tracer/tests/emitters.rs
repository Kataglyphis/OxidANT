//! Which triangles of a built scene glow, and how often `emitters.slang` draws each.

use std::sync::Arc;

use glam::{Mat4, Vec3};
use kataglyphis_assets::emitter_table::EmitterCell;

use super::scenes::{self, build, primitive, vertex};
use crate::render::tracer::emitters::gather_strongest;
use crate::render::tracer::limits::TraceBufferSizes;
use crate::render::tracer::scene::{GpuInstance, TraceScene};
use crate::scene::{CpuPrimitive, CpuSampler, CpuScene, CpuTexture, CpuTextureRef};

/// A `width` x 1 lamp of two triangles in the plane z = `z`, its uv over the whole texture.
fn lamp(width: f32, z: f32, emissive_factor: [f32; 3]) -> CpuPrimitive {
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .map(|(x, y)| vertex(Vec3::new(x * width, y, z), [x, y]));
    let mut lamp = primitive(corners.to_vec(), vec![0, 1, 2, 0, 2, 3], Mat4::IDENTITY);
    lamp.material.emissive_factor = emissive_factor;
    lamp
}

fn scene_of(primitives: Vec<CpuPrimitive>) -> TraceScene {
    build(CpuScene {
        primitives,
        ..CpuScene::default()
    })
}

/// Each glowing triangle's corner of the least x and y, and its share of all draws, by that corner's z and then the share.
fn draws(scene: &TraceScene) -> Vec<(f32, f32)> {
    let mut draws = Vec::new();
    for instance in &scene.instances {
        let [_, _, chance, head] = instance.emitter;
        let chance = f32::from_bits(chance);
        if chance <= 0.0 {
            continue;
        }
        let head = head as usize;
        let count = scene.emitters.cells[head].item as usize;
        for cell in &scene.emitters.cells[head + 1..=head + count] {
            let corner = scene.triangles[cell.item as usize][0] as usize;
            let place = Vec3::from_slice(&scene.positions[corner][..3]);
            let z = instance.object_to_world().transform_point3(place).z;
            draws.push((z, chance * cell.chance));
        }
    }
    draws.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    draws
}

fn assert_draws(scene: &TraceScene, expected: &[(f32, f32)]) {
    let found = draws(scene);
    assert_eq!(found.len(), expected.len(), "{found:?}");
    for (found, expected) in found.iter().zip(expected) {
        assert_eq!(found.0, expected.0, "{found:?}");
        assert!(
            (found.1 - expected.1).abs() < 1e-5,
            "{found:?}, not {expected:?}"
        );
    }
}

#[test]
fn a_triangle_is_drawn_by_its_area_and_what_it_sends() {
    // Green weighs 0.7152 and red 0.2126, a dark wall and an unlit sign nothing.
    let mut sign = lamp(5.0, 3.0, [9.0; 3]);
    sign.material.unlit = true;
    let scene = scene_of(vec![
        lamp(1.0, 0.0, [0.0, 1.0, 0.0]),
        lamp(4.0, 1.0, [2.0, 0.0, 0.0]),
        lamp(8.0, 2.0, [0.0; 3]),
        sign,
    ]);
    let (green, red) = (0.7152, 0.2126 * 8.0);
    let half = |light: f32| 0.5 * light / (green + red);
    let expected = [
        (0.0, half(green)),
        (0.0, half(green)),
        (1.0, half(red)),
        (1.0, half(red)),
    ];
    assert_draws(&scene, &expected);
    assert!(scene.glows());
    assert!(!scene_of(vec![lamp(8.0, 2.0, [0.0; 3])]).glows());
}

/// A texture of `side` squared whose left half is black and whose right half glows.
fn half_dark(side: u32) -> Arc<CpuTexture> {
    let texel = |i: u32| {
        if i % side < side / 2 {
            [0, 0, 0, 255]
        } else {
            [255; 4]
        }
    };
    Arc::new(CpuTexture {
        width: side,
        height: side,
        rgba8: (0..side * side).flat_map(texel).collect(),
        compressed: None,
    })
}

#[test]
fn a_texture_weighs_each_triangle_by_the_texels_on_it() {
    let mut screen = lamp(1.0, 0.0, [1.0; 3]);
    screen.material.emissive_texture = Some(CpuTextureRef {
        texture: half_dark(64),
        sampler: CpuSampler::default(),
        srgb: true,
    });
    // Three quarters of the lower triangle's area glow and a quarter of the upper one's.
    let found = draws(&scene_of(vec![screen]));
    assert!((found[0].1 - 0.25).abs() < 0.07, "{found:?}");
    assert!((found[1].1 - 0.75).abs() < 0.07, "{found:?}");
}

#[test]
fn a_dark_corner_of_a_texture_has_no_cell() {
    let mut screen = lamp(1.0, 0.0, [1.0; 3]);
    screen.material.emissive_texture = Some(CpuTextureRef {
        texture: half_dark(64),
        sampler: CpuSampler::default(),
        srgb: true,
    });
    for corner in &mut screen.vertices {
        corner.uv[0] *= 0.25;
    }
    let scene = scene_of(vec![screen]);
    assert!(scene.emitters.cells.is_empty() && !scene.glows());
}

#[test]
fn repeated_lamps_are_drawn_by_their_size_and_follow_a_move() {
    let mut twice = lamp(1.0, 0.0, [1.0; 3]);
    twice.transform = Mat4::from_translation(Vec3::Z) * Mat4::from_scale(Vec3::splat(2.0));
    let mut scene = scene_of(vec![lamp(1.0, 0.0, [1.0; 3]), twice]);
    assert_eq!(scene.instances.len(), 2, "one mesh, twice");
    assert_draws(&scene, &[(0.0, 0.1), (0.0, 0.1), (1.0, 0.4), (1.0, 0.4)]);
    let hidden = Mat4::from_scale(Vec3::ZERO);
    scene.set_primitive_transforms(&[Mat4::from_translation(Vec3::new(0.0, 0.0, 5.0)), hidden]);
    assert_draws(&scene, &[(5.0, 0.5), (5.0, 0.5)]);
    scene.set_primitive_transforms(&[hidden, hidden]);
    assert!(!scene.glows());
}

#[test]
fn a_lamps_doubled_back_is_left_to_the_bounces() {
    let front = lamp(1.0, 0.0, [1.0; 3]);
    // The same corners, wound the other way.
    let mut back = lamp(1.0, 0.0, [0.0; 3]);
    back.indices.reverse();
    let single = lamp(1.0, 2.0, [1.0; 3]);
    let scene = scene_of(vec![front.clone(), back.clone(), single]);
    assert_draws(&scene, &[(2.0, 0.5), (2.0, 0.5)]);
    let glowing_back = CpuPrimitive {
        material: front.material.clone(),
        ..back
    };
    assert!(!scene_of(vec![front, glowing_back]).glows());
}

#[test]
fn past_the_most_cells_the_strongest_triangles_keep_theirs() {
    let lamps = [1.0, 7.0, 3.0, 5.0].iter().enumerate();
    let primitives = lamps
        .map(|(z, &width)| lamp(width, z as f32, [1.0; 3]))
        .collect();
    let mut scene = scene_of(primitives);
    assert_eq!(draws(&scene).len(), 8);
    scene.emitters = gather_strongest(&scene, 4);
    scene.rebuild_tlas();
    assert_draws(
        &scene,
        &[
            (1.0, 7.0 / 24.0),
            (1.0, 7.0 / 24.0),
            (3.0, 5.0 / 24.0),
            (3.0, 5.0 / 24.0),
        ],
    );
    let items: Vec<u32> = scene.emitters.cells[1..]
        .iter()
        .map(|cell| cell.item)
        .collect();
    assert!(items.is_sorted(), "the shader halves them: {items:?}");
}

#[test]
fn the_cells_lie_behind_the_materials_and_count_in_the_buffers_size() {
    let mut cube = scenes::cube_primitive(Mat4::IDENTITY);
    cube.material.emissive_factor = [1.0; 3];
    let scene = scene_of(vec![cube]);
    let layout = scene.layout();
    assert_eq!(
        scene.emitters.cells.len(),
        13,
        "a head and twelve triangles"
    );
    assert_eq!(layout.records - layout.emitter_base, 13);
    assert_eq!(
        TraceBufferSizes::of(&scene).records,
        u64::from(layout.records) * 16
    );
    assert_eq!(scene.stats.emitter_cells, 13);
    // `load_instance_emitter` reads an instance's last record.
    let offset = std::mem::offset_of!(GpuInstance, emitter);
    assert_eq!(offset / 16, GpuInstance::RECORDS - 1);
    let whole = EmitterCell {
        keep: 1.0,
        other: 0,
        chance: 1.0,
        item: 0,
    };
    assert_eq!(scene.instances[0].emitter, whole.words());
}
