//! `EXT_mesh_gpu_instancing` and meshes several nodes use, against a twin whose every copy is a node with its own mesh.

use std::path::{Path, PathBuf};

use glam::{Mat3, Mat4, Vec3, Vec4};
use gltf::json::Value;
use kataglyphis_assets::animator::Animator;
use kataglyphis_assets::flat::{load_flat, FlatModel, FlatRange};
use kataglyphis_assets::{load_gltf, load_gltf_slice, CpuScene, LoadOptions};

const EXTENSION: &str = "EXT_mesh_gpu_instancing";
/// `instanced_props.gltf`'s node with four still copies, and the one with two that a clip turns.
const GROVE: usize = 3;
const SWARM: usize = 7;

const SHARED: LoadOptions = LoadOptions {
    mikktspace_tangents: false,
    blocks: kataglyphis_assets::levels::BlockSupport {
        bc: false,
        etc2: false,
        astc: false,
        max_side: 0,
    },
    share_meshes: true,
    level_chains: false,
};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/assets")
        .join(name)
}

fn flat(name: &str, options: &LoadOptions) -> FlatModel {
    load_flat(fixture(name), options).expect("the fixture loads")
}

/// `instanced_props.gltf` as `edit` leaves its JSON.
fn edited(edit: impl FnOnce(&mut Value)) -> Vec<u8> {
    let bytes = std::fs::read(fixture("instanced_props.gltf")).unwrap();
    let mut gltf: Value = gltf::json::deserialize::from_slice(&bytes).unwrap();
    edit(&mut gltf);
    gltf.to_string().into_bytes()
}

fn attributes(gltf: &mut Value, node: usize) -> &mut Value {
    &mut gltf["nodes"][node]["extensions"][EXTENSION]["attributes"]
}

/// One corner as drawn: position, normal, tangent with its handedness, UV.
type Corner = [f32; 12];
/// A triangle's corners in their winding, and its material.
type Triangle = ([Corner; 3], u32);

/// A vertex a range stores, drawn at `at` by the rules every renderer has: a normal by the inverse transpose, a mirror
/// turns the handedness.
fn corner(at: Mat4, model: &FlatModel, index: u32) -> Corner {
    let v = &model.vertices[index as usize];
    let linear = Mat3::from_mat4(at);
    let p = at.transform_point3(Vec3::from_array(v.position));
    let n = (linear.inverse().transpose() * Vec3::from_array(v.normal)).normalize();
    let t = (linear * Vec3::from_slice(&v.tangent[..3])).normalize();
    let w = v.tangent[3] * linear.determinant().signum();
    let [u, v] = v.uv0;
    [p.x, p.y, p.z, n.x, n.y, n.z, t.x, t.y, t.z, w, u, v]
}

/// Everything `model` draws, each range at each of its places.
fn drawn(model: &FlatModel) -> Vec<Triangle> {
    let mut out = Vec::new();
    for range in &model.ranges {
        let places = match range.instance_count {
            0 => vec![Mat4::IDENTITY],
            count => model.instances[range.first_instance..][..count].to_vec(),
        };
        for at in places {
            for t in 0..range.tri_count {
                let [a, b, c] = [0, 1, 2]
                    .map(|k| corner(at, model, model.indices[range.index_start + 3 * t + k]));
                let mirrored = at.determinant() < 0.0;
                let corners = if mirrored { [a, c, b] } else { [a, b, c] };
                out.push((corners, model.material_index[range.tri_start + t]));
            }
        }
    }
    out
}

/// Whether both lists hold the same triangles, in whatever order.
fn assert_same_triangles(got: &[Triangle], mut want: Vec<Triangle>, what: &str) {
    assert_eq!(got.len(), want.len(), "{what}");
    let near = |a: &Triangle, b: &Triangle| {
        let (x, y) = (a.0.as_flattened(), b.0.as_flattened());
        a.1 == b.1 && x.iter().zip(y).all(|(x, y)| (x - y).abs() < 2e-4)
    };
    for triangle in got {
        let twin = want.iter().position(|other| near(triangle, other));
        let twin = twin.unwrap_or_else(|| panic!("{what}: nothing draws {triangle:?}"));
        want.swap_remove(twin);
    }
}

#[test]
fn a_shared_mesh_is_stored_once_and_drawn_where_its_copies_are() {
    let copies = flat("copied_props.gltf", &LoadOptions::default());
    let baked = flat("instanced_props.gltf", &LoadOptions::default());
    let shared = flat("instanced_props.gltf", &SHARED);
    assert_same_triangles(&drawn(&baked), drawn(&copies), "baked");
    assert_same_triangles(&drawn(&shared), drawn(&copies), "shared");

    // Still: the floor, two props and four trees of two primitives each, two panes. The clip: a prop and two trees.
    assert_eq!((baked.ranges.len(), baked.rig.parts.len()), (15 + 6, 6));
    assert!(baked.instances.is_empty());
    assert!(baked.ranges.iter().all(|range| range.instance_count == 0));
    assert_eq!((shared.ranges.len(), shared.rig.parts.len()), (6 + 6, 6));
    let runs = |ranges: &[FlatRange]| -> Vec<(usize, usize)> {
        ranges
            .iter()
            .map(|range| (range.first_instance, range.instance_count))
            .collect()
    };
    assert_eq!(
        runs(&shared.ranges[..6]),
        [(0, 0), (0, 2), (0, 2), (2, 4), (2, 4), (6, 2)],
        "the floor, then the prop's, the tree's and the pane's primitives"
    );
    assert_eq!(
        runs(&shared.ranges[6..]),
        [(0, 0); 6],
        "what the clip moves"
    );
    let mirrored = shared.instances.iter().filter(|at| at.determinant() < 0.0);
    assert_eq!((shared.instances.len(), mirrored.count()), (8, 2));
}

/// A mirrored copy shares the mesh's triangles as they are: only a baked one is wound the other way.
#[test]
fn a_shared_mesh_keeps_its_own_space_winding_and_handedness() {
    let shared = flat("instanced_props.gltf", &SHARED);
    let prop = shared.ranges[1];
    let ball = &shared.vertices[prop.vertex_base..][..prop.vertex_count];
    let centre = Vec3::new(0.0, 0.72, 0.0);
    for vertex in ball {
        let p = Vec3::from_array(vertex.position);
        assert!((p.distance(centre) - 0.45).abs() < 1e-5, "{p} is moved");
    }
    let corners = &shared.indices[prop.index_start..][..prop.index_count];
    for corners in corners.as_chunks::<3>().0 {
        let at = |i: usize| Vec3::from_array(shared.vertices[corners[i] as usize].position);
        let face = (at(1) - at(0)).cross(at(2) - at(0));
        assert!(face.dot(at(0) - centre) > 0.0, "the ball is inside out");
    }
}

/// Sharing changes nothing but what repeats: a file of single meshes keeps every array.
#[test]
fn a_file_without_a_repeated_mesh_loads_the_same_either_way() {
    for name in [
        "copied_props.gltf",
        "cube_animated.gltf",
        "cube_morph.gltf",
        "cube_on_plane.gltf",
        "skinned_bar.gltf",
        "skinned_mirrored.gltf",
    ] {
        let shared = flat(name, &SHARED);
        assert_eq!(shared, flat(name, &LoadOptions::default()), "{name}");
        assert!(shared.instances.is_empty(), "{name}");
    }
}

/// Every triangle of `scene` `time` seconds into its clip: positions only, which is what a transform can get wrong.
fn posed(scene: &CpuScene, time: f64) -> Vec<Triangle> {
    let mut animator = Animator::for_scene(scene);
    animator.pose(0, time);
    let mut out = Vec::new();
    for prim in &scene.primitives {
        let node = prim.node_index.map(|node| animator.world()[node]);
        let at = node.unwrap_or(prim.transform);
        let place = |index: u32| {
            let p = at.transform_point3(Vec3::from_array(prim.vertices[index as usize].position));
            let mut corner = [0.0; 12];
            corner[..3].copy_from_slice(&p.to_array());
            corner
        };
        let mirrored = at.determinant() < 0.0;
        for &[a, b, c] in prim.indices.as_chunks::<3>().0 {
            let corners = if mirrored { [a, c, b] } else { [a, b, c] };
            out.push((corners.map(place), 0));
        }
    }
    out
}

#[test]
fn the_scene_has_a_primitive_per_instance_and_a_clip_moves_them_as_it_moves_copies() {
    let scene = load_gltf(fixture("instanced_props.gltf")).unwrap();
    let copies = load_gltf(fixture("copied_props.gltf")).unwrap();
    assert_eq!(scene.primitives.len(), copies.primitives.len());
    let start = posed(&scene, 0.0);
    for time in [0.0, 0.6, 1.0] {
        assert_same_triangles(&posed(&scene, time), posed(&copies, time), "posed");
    }
    assert!(start != posed(&scene, 1.0), "the clip moves nothing");
}

/// gltfpack writes rotations as normalized shorts, a unit quaternion only to their precision.
#[test]
fn an_integer_rotation_turns_without_scaling() {
    let scene = load_gltf_slice(&edited(|gltf| {
        gltf.as_object_mut().unwrap().remove("animations");
        gltf["nodes"][SWARM]
            .as_object_mut()
            .unwrap()
            .remove("scale");
        attributes(gltf, SWARM)
            .as_object_mut()
            .unwrap()
            .remove("SCALE");
    }))
    .unwrap();
    let placed: Vec<Mat4> = scene.primitives.iter().map(|p| p.transform).collect();
    let swarm = &placed[placed.len() - 4..];
    for at in swarm {
        for axis in [at.x_axis, at.y_axis, at.z_axis] {
            assert!((axis.length() - 1.0).abs() < 1e-6, "{at}");
        }
    }
    assert!(swarm[0].x_axis.abs_diff_eq(
        Vec4::new(
            20f32.to_radians().cos(),
            0.0,
            -20f32.to_radians().sin(),
            0.0
        ),
        1e-4
    ));
}

/// What gltf's reader would panic on or read as something else is an error with a reason, in both loaders.
#[test]
fn a_malformed_instance_attribute_fails_the_load() {
    type Edit = fn(&mut Value);
    let cases: [(&str, Edit); 8] = [
        ("does not exist", |gltf| {
            attributes(gltf, GROVE)["SCALE"] = 999.into()
        }),
        ("does not exist", |gltf| {
            attributes(gltf, GROVE)["SCALE"] = "x".into()
        }),
        ("cannot be", |gltf| {
            let rotation = attributes(gltf, GROVE)["ROTATION"].clone();
            attributes(gltf, GROVE)["SCALE"] = rotation;
        }),
        ("not normalized", |gltf| {
            let rotation = attributes(gltf, SWARM)["ROTATION"].as_u64().unwrap() as usize;
            gltf["accessors"][rotation]["normalized"] = false.into();
        }),
        ("differ in length", |gltf| {
            let other = attributes(gltf, SWARM)["TRANSLATION"].clone();
            attributes(gltf, GROVE)["TRANSLATION"] = other;
        }),
        ("no buffer view", |gltf| {
            let scale = attributes(gltf, GROVE)["SCALE"].as_u64().unwrap() as usize;
            let accessor = gltf["accessors"][scale].as_object_mut().unwrap();
            let view = accessor.remove("bufferView").unwrap();
            accessor.insert("count".to_owned(), u32::MAX.into());
            // glTF lets a sparse accessor leave its view out.
            let sparse = format!(
                r#"{{"count":1,"indices":{{"bufferView":{view},"componentType":5123}},"values":{{"bufferView":{view}}}}}"#
            );
            let sparse = gltf::json::deserialize::from_slice(sparse.as_bytes()).unwrap();
            accessor.insert("sparse".to_owned(), sparse);
        }),
        ("overrun", |gltf| {
            let scale = attributes(gltf, GROVE)["SCALE"].as_u64().unwrap() as usize;
            gltf["accessors"][scale]["count"] = 4000.into();
        }),
        ("not finite", |gltf| {
            // 48 bytes of f32 NaN.
            let nan = "AADAfwAAwH8AAMB/".repeat(4);
            let uri = format!("data:application/octet-stream;base64,{nan}");
            let scale = attributes(gltf, GROVE)["SCALE"].as_u64().unwrap() as usize;
            let view = gltf["accessors"][scale]["bufferView"].as_u64().unwrap() as usize;
            let buffer: Value = [("byteLength", Value::from(48)), ("uri", uri.into())]
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect();
            gltf["buffers"].as_array_mut().unwrap().push(buffer);
            gltf["bufferViews"][view]["buffer"] = 1.into();
            gltf["bufferViews"][view]["byteOffset"] = 0.into();
        }),
    ];
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("case.gltf");
    for (reason, edit) in cases {
        let bytes = edited(edit);
        std::fs::write(&path, &bytes).unwrap();
        let errors = [
            load_flat(&path, &SHARED).expect_err(reason),
            load_flat(&path, &LoadOptions::default()).expect_err(reason),
            load_gltf_slice(&bytes).expect_err(reason),
        ];
        for error in errors.map(|error| format!("{error:#}")) {
            assert!(error.contains(reason), "{reason}: {error}");
            assert!(error.contains(EXTENSION), "{reason}: {error}");
        }
    }
}

/// Copies without a transform of their own would all lie on the first, so the mesh draws once, at its node.
#[test]
fn custom_attributes_alone_draw_the_mesh_once() {
    let scene = load_gltf_slice(&edited(|gltf| {
        let translation = attributes(gltf, GROVE)["TRANSLATION"].clone();
        *attributes(gltf, GROVE) = [("_ID".to_owned(), translation)].into_iter().collect();
    }))
    .unwrap();
    let on_grove = scene
        .primitives
        .iter()
        .filter(|p| p.node_index == Some(GROVE));
    assert_eq!(on_grove.count(), 2, "the tree's two primitives");
}

/// A million copies are a run of transforms when the mesh is shared, and an error, not an abort, when each is baked.
#[test]
fn a_million_instances_load_shared_and_are_refused_as_copies() {
    const COUNT: usize = 1 << 20;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("many.gltf");
    std::fs::write(dir.path().join("zeros.bin"), vec![0u8; COUNT * 12]).unwrap();
    let bytes = edited(|gltf| {
        // The prop, whose ball alone has 117 vertices, in place of the tree.
        gltf["nodes"][GROVE]["mesh"] = 1.into();
        let translation = attributes(gltf, GROVE)["TRANSLATION"].clone();
        let accessor = translation.as_u64().unwrap() as usize;
        *attributes(gltf, GROVE) = [("TRANSLATION".to_owned(), translation)]
            .into_iter()
            .collect();
        let view = gltf["accessors"][accessor]["bufferView"].as_u64().unwrap() as usize;
        gltf["accessors"][accessor]["count"] = COUNT.into();
        let buffer: Value = [
            ("byteLength", Value::from(COUNT * 12)),
            ("uri", "zeros.bin".into()),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
        gltf["buffers"].as_array_mut().unwrap().push(buffer);
        gltf["bufferViews"][view] = [("buffer", 1), ("byteOffset", 0), ("byteLength", COUNT * 12)]
            .into_iter()
            .map(|(key, value)| (key.to_owned(), Value::from(value)))
            .collect();
    });
    std::fs::write(&path, bytes).unwrap();
    let shared = load_flat(&path, &SHARED).unwrap();
    assert_eq!(
        shared.ranges[1].instance_count,
        COUNT + 2,
        "with the two props"
    );
    for error in [
        load_flat(&path, &LoadOptions::default()).expect_err("copies"),
        load_gltf(&path).expect_err("copies"),
    ] {
        assert!(
            format!("{error:#}").contains("vertices of one mesh"),
            "{error:#}"
        );
    }
}
