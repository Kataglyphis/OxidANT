//! The names and stated factors that a glTF hands to the editing rules.

use kataglyphis_assets::edits::{EditableScene, MaterialValues, SceneEdits};
use kataglyphis_assets::flat::load_flat;
use kataglyphis_assets::{load_gltf, load_gltf_slice, LoadOptions};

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

/// The engine's flat model and the renderer's scene offer the same edits part by part.
#[test]
fn a_flat_model_offers_what_the_scene_does() {
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets");
    let dir = tempfile::tempdir().expect("a folder");
    let named = dir.path().join("named.gltf");
    std::fs::write(&named, SCENE).expect("it is written");
    let mut textured = 0;
    let files = [
        "cube_textured.gltf",
        "cube_alpha.gltf",
        "cube_normal_transform.gltf",
        "point_light.gltf",
    ];
    for path in files
        .map(|file| assets.join(file))
        .into_iter()
        .chain([named])
    {
        let mut scene = load_gltf(&path).expect("the scene loads");
        scene.take_sun();
        let scene = EditableScene::of(&scene);
        let flat = load_flat(&path, &LoadOptions::default()).expect("the model loads");
        assert_eq!(flat.editable.lights, scene.lights);
        assert_eq!(flat.editable.lights.len(), flat.lights.len());
        assert_eq!(flat.editable.materials.len(), flat.materials.len());
        for part in 0..flat.ranges.len() {
            let [ours, theirs] = [&flat.editable, &scene].map(|scene| {
                let material = scene.material_of(part).expect("every part has one");
                &scene.materials[material]
            });
            assert_eq!(ours, theirs, "part {part} of {}", path.display());
            textured += ours.textures.iter().flatten().count();
        }
        assert_eq!(flat.editable.material_of(flat.ranges.len()), None);
    }
    assert!(textured > 0, "a picture's size comes too");
}
