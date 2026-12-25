//! The levels of detail the C++ engine gets beside a flat model's full meshes.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use kataglyphis_assets::flat::{load_flat, FlatModel, FlatRange};
use kataglyphis_assets::mesh_levels::{FlatLevel, FlatLevels};
use kataglyphis_assets::obj::load_obj_flat;
use kataglyphis_assets::LoadOptions;

const SIDE: usize = 12;
const TRIANGLES: usize = SIDE * SIDE * 2;

fn options(level_chains: bool) -> LoadOptions {
    LoadOptions {
        share_meshes: true,
        level_chains,
        ..LoadOptions::default()
    }
}

/// The corners of a rolling sheet one unit wide, row by row.
fn corners() -> impl Iterator<Item = [f32; 3]> {
    let place = |i: usize| i as f32 / SIDE as f32;
    (0..=SIDE)
        .flat_map(move |y| (0..=SIDE).map(move |x| [place(x), place(y)]))
        .map(|[x, y]| [x, y, 0.1 * (7.0 * x).sin() * (5.0 * y).cos()])
}

fn triangles() -> impl Iterator<Item = [usize; 3]> {
    let row = SIDE + 1;
    (0..SIDE * SIDE)
        .map(move |cell| cell / SIDE * row + cell % SIDE)
        .flat_map(move |i| [[i, i + 1, i + row + 1], [i, i + row + 1, i + row]])
}

/// Two nodes with the sheet, one of which is enlarged `scale` times, and a third one that a clip moves.
fn write_gltf(dir: &Path, scale: u32) -> PathBuf {
    let mut bytes: Vec<u8> = corners().flatten().flat_map(f32::to_le_bytes).collect();
    let indices_at = bytes.len();
    let indices = triangles().flatten().map(|i| i as u32);
    bytes.extend(indices.flat_map(u32::to_le_bytes));
    let clip_at = bytes.len();
    let clip = [0.0f32, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    bytes.extend(clip.into_iter().flat_map(f32::to_le_bytes));
    std::fs::write(dir.join("sheet.bin"), &bytes).unwrap();
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0,1,2]}}],
"nodes":[{{"mesh":0}},{{"mesh":0,"translation":[3,0,0],"scale":[{scale},{scale},{scale}]}},{{"mesh":0,"translation":[0,0,9]}}],
"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}},"indices":1}}]}}],
"buffers":[{{"uri":"sheet.bin","byteLength":{total}}}],
"bufferViews":[{{"buffer":0,"byteLength":{indices_at}}},
{{"buffer":0,"byteOffset":{indices_at},"byteLength":{index_bytes}}},
{{"buffer":0,"byteOffset":{clip_at},"byteLength":32}}],
"accessors":[{{"bufferView":0,"componentType":5126,"count":{corner_count},"type":"VEC3","min":[0,0,-0.1],"max":[1,1,0.1]}},
{{"bufferView":1,"componentType":5125,"count":{index_count},"type":"SCALAR"}},
{{"bufferView":2,"componentType":5126,"count":2,"type":"SCALAR","min":[0],"max":[1]}},
{{"bufferView":2,"byteOffset":8,"componentType":5126,"count":2,"type":"VEC3"}}],
"animations":[{{"channels":[{{"sampler":0,"target":{{"node":2,"path":"translation"}}}}],"samplers":[{{"input":2,"output":3}}]}}]}}"#,
        total = bytes.len(),
        index_bytes = clip_at - indices_at,
        corner_count = (SIDE + 1) * (SIDE + 1),
        index_count = TRIANGLES * 3,
    );
    let path = dir.join("sheet.gltf");
    std::fs::write(&path, json).unwrap();
    path
}

fn levels_of<'a>(model: &'a FlatModel, range: &FlatRange) -> &'a [FlatLevel] {
    &model.levels.levels[range.first_level..range.first_level + range.level_count]
}

/// Every level is whole, coarser than the one before it, strays no less, and has its mesh's one material.
fn assert_sound(model: &FlatModel, range: &FlatRange) {
    let all = &model.levels;
    let material = model.material_index[range.tri_start];
    let mut finer = (range.tri_count, 0.0);
    for level in levels_of(model, range) {
        assert_eq!(level.index_count, level.tri_count * 3);
        assert!(level.tri_count < finer.0 && level.error >= finer.1);
        assert!(level.error > 0.0 && level.error.is_finite());
        let own = &all.indices[level.index_start..level.index_start + level.index_count];
        assert_eq!(own.iter().max(), Some(&(level.vertex_count as u32 - 1)));
        assert!(level.vertex_base + level.vertex_count <= all.vertices.len());
        let ids = &all.material_index[level.tri_start..level.tri_start + level.tri_count];
        assert!(ids.iter().all(|id| *id == material));
        finer = (level.tri_count, level.error);
    }
}

#[test]
fn a_gltfs_still_meshes_get_levels_and_what_a_clip_moves_keeps_its_one_mesh() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_gltf(dir.path(), 2);
    let mut model = load_flat(&path, &options(true)).expect("the model loads");
    let [shared, moved] = model.ranges[..] else {
        panic!("one shared mesh and one that moves: {:?}", model.ranges);
    };
    assert_eq!((shared.instance_count, model.rig.parts.len()), (2, 1));
    assert_eq!((shared.tri_count, shared.level_count), (TRIANGLES, 4));
    assert_eq!(moved.level_count, 0);
    assert_sound(&model, &shared);

    // The full meshes are the ones a load without levels gives.
    model.levels = FlatLevels::default();
    for range in &mut model.ranges {
        (range.first_level, range.level_count) = (0, 0);
    }
    let plain = load_flat(&path, &options(false)).expect("the model loads");
    assert!(model == plain);
}

#[test]
fn an_error_is_in_the_meshs_own_units_whatever_its_nodes_do() {
    let dir = tempfile::tempdir().unwrap();
    let errors = [1, 50].map(|scale| {
        let path = write_gltf(dir.path(), scale);
        let model = load_flat(&path, &options(true)).expect("the model loads");
        levels_of(&model, &model.ranges[0])
            .iter()
            .map(|level| level.error)
            .collect::<Vec<_>>()
    });
    assert_eq!(errors[0].len(), 4);
    assert_eq!(errors[0], errors[1]);
}

#[test]
fn each_material_of_an_obj_gets_its_own_levels() {
    let mut obj = "mtllib model.mtl\n".to_owned();
    for [x, y, z] in corners() {
        writeln!(obj, "v {x} {y} {z}").unwrap();
    }
    obj += "vt 0 0\nvn 0 0 1\n";
    for (index, [a, b, c]) in triangles().enumerate() {
        if index % (TRIANGLES / 2) == 0 {
            writeln!(obj, "usemtl half{}", index / (TRIANGLES / 2)).unwrap();
        }
        writeln!(obj, "f {}/1/1 {}/1/1 {}/1/1", a + 1, b + 1, c + 1).unwrap();
    }
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("model.mtl"), "newmtl half0\nnewmtl half1\n").unwrap();
    let path = dir.path().join("model.obj");
    std::fs::write(&path, obj).unwrap();
    let model = load_obj_flat(&path, &options(true)).expect("the OBJ loads");
    assert_eq!(model.ranges.len(), 2);
    for range in &model.ranges {
        assert!(range.level_count > 0);
        assert_sound(&model, range);
    }
    let [first, second] = [0, 1].map(|k: usize| model.material_index[model.ranges[k].tri_start]);
    assert_ne!(first, second);
    let plain = load_obj_flat(&path, &options(false)).expect("the OBJ loads");
    assert_eq!(plain.levels, FlatLevels::default());
}
