//! The names and stated factors that a glTF hands to the editing rules.

use kataglyphis_assets::edits::{EditableScene, MaterialValues, SceneEdits};
use kataglyphis_assets::load_gltf_slice;

/// Two parts of one brass, one of its nameless twin, and three lights: named, named by its node, and not at all.
const SCENE: &str = r#"{"asset":{"version":"2.0"},
    "extensionsUsed":["KHR_lights_punctual","KHR_materials_ior","KHR_materials_specular"],
    "extensions":{"KHR_lights_punctual":{"lights":[{"type":"point","name":"bulb"},{"type":"directional"},{"type":"point"}]}},
    "buffers":[{"byteLength":36,"uri":"data:application/octet-stream;base64,AAAAAAAAAAAAAAAAAACAPwAAAAAAAAAAAAAAAAAAgD8AAAAA"}],
    "bufferViews":[{"buffer":0,"byteLength":36}],
    "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],
    "materials":[
        {"name":"brass","extensions":{"KHR_materials_ior":{"ior":2.0},"KHR_materials_specular":{"specularFactor":0.5}}},
        {"extensions":{"KHR_materials_ior":{"ior":2.0},"KHR_materials_specular":{"specularFactor":0.5}}}],
    "meshes":[{"primitives":[
        {"attributes":{"POSITION":0},"material":0},
        {"attributes":{"POSITION":0},"material":1},
        {"attributes":{"POSITION":0},"material":0}]}],
    "nodes":[{"mesh":0},
        {"name":"desk","extensions":{"KHR_lights_punctual":{"light":0}}},
        {"name":"noon","extensions":{"KHR_lights_punctual":{"light":1}}},
        {"name":"door","extensions":{"KHR_lights_punctual":{"light":2}}},
        {"extensions":{"KHR_lights_punctual":{"light":2}}}],
    "scenes":[{"nodes":[0,1,2,3,4]}],"scene":0}"#;

#[test]
fn a_files_materials_and_lights_come_with_their_names_and_stated_factors() {
    let mut scene = load_gltf_slice(SCENE.as_bytes()).expect("the file loads");
    // As every renderer does before it uploads the scene.
    assert!(scene.take_sun().is_some());
    let editable = EditableScene::of(&scene);
    let names: Vec<&str> = editable.materials.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(
        names,
        ["brass", ""],
        "the nameless twin is a material of its own"
    );
    assert_eq!(editable.parts_of(0).collect::<Vec<_>>(), [0, 2]);
    let brass = &editable.materials[0].file;
    assert_eq!((brass.ior, brass.specular), (2.0, 0.5));
    let lights: Vec<&str> = editable.lights.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(lights, ["bulb", "door", ""]);
    let mut edits = SceneEdits::default();
    let glassy = MaterialValues { ior: 1.5, ..*brass };
    edits.set_material(&editable, 0, &glassy);
    let factors = edits.factors(&editable, 0).expect("it is there");
    let expected = [0.02, 0.02, 0.02, 0.5];
    let near = factors.dielectric.iter().zip(expected);
    assert!(
        near.into_iter()
            .all(|(got, want)| (got - want).abs() < 1e-6),
        "{factors:?}"
    );
}
