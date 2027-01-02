use std::sync::Arc;

use super::*;
use crate::scene::{CpuPrimitive, CpuSampler, CpuTexture, SpecularFactors};

fn texture(size: (u32, u32)) -> Arc<CpuTexture> {
    Arc::new(CpuTexture {
        width: size.0,
        height: size.1,
        rgba8: Vec::new(),
        compressed: None,
    })
}

fn slot(texture: &Arc<CpuTexture>) -> Option<CpuTextureRef> {
    Some(CpuTextureRef {
        texture: Arc::clone(texture),
        sampler: CpuSampler::default(),
        srgb: true,
    })
}

fn part(material: CpuMaterial) -> CpuPrimitive {
    CpuPrimitive {
        vertices: Vec::new(),
        indices: Vec::new(),
        transform: glam::Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material,
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

fn scene_of(materials: impl IntoIterator<Item = CpuMaterial>) -> CpuScene {
    CpuScene {
        primitives: materials.into_iter().map(part).collect(),
        ..CpuScene::default()
    }
}

fn named(name: &str) -> CpuMaterial {
    CpuMaterial {
        name: name.into(),
        ..CpuMaterial::default()
    }
}

/// A brass-like material with every extension, whose folded factors its shown values miss by rounding.
fn layered() -> CpuMaterial {
    let specular = SpecularFactors {
        ior: 1.37,
        factor: 0.7,
        color: [0.9, 0.8, 0.3],
    };
    CpuMaterial {
        metallic_factor: 0.35,
        emissive_factor: [2.3, 0.7, 5.1],
        dielectric: specular.reflectance(),
        specular,
        layers: MaterialLayers {
            clearcoat: 0.5,
            clearcoat_roughness: 0.1,
            sheen_color: [0.2, 0.3, 0.4],
            sheen_roughness: 0.6,
            anisotropy: 0.8,
            anisotropy_rotation: 1.2,
            transmission: 0.4,
            thickness: 0.3,
            attenuation_color: [0.9, 0.7, 0.5],
            attenuation_distance: 1.5,
            dispersion: 0.3,
            iridescence: 0.45,
            iridescence_ior: 1.6,
            iridescence_thickness: 320.0,
        },
        ..named("brass")
    }
}

fn spot(angles: (f32, f32)) -> CpuLight {
    CpuLight {
        kind: CpuLightKind::Spot {
            cos_inner: angles.0.to_radians().cos(),
            cos_outer: angles.1.to_radians().cos(),
        },
        color: [1.0, 0.5, 0.25],
        intensity: 40.0,
        range: 0.0,
        position: [1.0, 2.0, 3.0],
        direction: [0.0, -1.0, 0.0],
        node: Some(4),
    }
}

fn lit(lights: Vec<CpuLight>, names: &[&str]) -> CpuScene {
    CpuScene {
        lights,
        light_names: names.iter().map(|&name| name.into()).collect(),
        ..CpuScene::default()
    }
}

#[test]
fn parts_of_one_material_are_one_and_any_difference_makes_another() {
    let (wood, bark) = (texture((8, 4)), texture((8, 4)));
    let clamped = CpuSampler {
        mag_nearest: true,
        ..CpuSampler::default()
    };
    let shown = CpuMaterial {
        base_color_texture: slot(&wood),
        ..named("wood")
    };
    let others = [
        named("wood"),
        CpuMaterial {
            name: "other wood".into(),
            ..shown.clone()
        },
        CpuMaterial {
            base_color_texture: slot(&bark),
            ..shown.clone()
        },
        CpuMaterial {
            base_color_texture: slot(&wood).map(|texture| CpuTextureRef {
                sampler: clamped,
                ..texture
            }),
            ..shown.clone()
        },
        CpuMaterial {
            roughness_factor: 0.5,
            ..shown.clone()
        },
        CpuMaterial {
            alpha_mode: AlphaMode::Mask(0.5),
            ..shown.clone()
        },
        CpuMaterial {
            alpha_mode: AlphaMode::Mask(0.25),
            ..shown.clone()
        },
        CpuMaterial {
            alpha_mode: AlphaMode::Blend,
            ..shown.clone()
        },
        CpuMaterial {
            double_sided: true,
            ..shown.clone()
        },
    ];
    let count = others.len();
    let parts = [shown.clone()].into_iter().chain(others).chain([shown]);
    let scene = EditableScene::of(&scene_of(parts));
    assert_eq!(scene.materials.len(), count + 1);
    assert_eq!(scene.material_of(0), Some(0));
    assert_eq!(scene.material_of(count + 1), Some(0));
    assert_eq!(scene.material_of(count + 2), None);
    assert_eq!(scene.parts_of(0).collect::<Vec<_>>(), [0, count + 1]);
    assert_eq!((scene.materials[0].parts, scene.materials[1].parts), (2, 1));
    assert_eq!(scene.materials[0].name, "wood");
    assert_eq!(scene.materials[0].textures[0], Some((8, 4)));
}

#[test]
fn a_material_as_loaded_has_the_files_own_factors_bit_for_bit() {
    let material = layered();
    let scene = EditableScene::of(&scene_of([material.clone()]));
    let file = scene.materials[0].file;
    assert_eq!((file.ior, file.specular), (1.37, 0.7));
    assert_eq!(file.emissive_strength, 5.1);
    assert_eq!(file.emissive[2], 1.0);
    let mut edits = SceneEdits::default();
    let loaded = edits.factors(&scene, 0).expect("it is there");
    assert_eq!(loaded.emissive, material.emissive_factor);
    assert_eq!(loaded.dielectric, material.dielectric);
    assert_eq!(loaded.layers, material.layers);
    let rough = MaterialValues {
        roughness: 0.25,
        ..file
    };
    edits.set_material(&scene, 0, &rough);
    let edited = edits.factors(&scene, 0).expect("it is there");
    let expected = MaterialFactors {
        roughness: 0.25,
        ..loaded
    };
    assert_eq!(edited, expected, "the rest stays the file's");
    assert_eq!(edits.factors(&scene, 1), None);
}

#[test]
fn emissive_light_and_reflectance_follow_their_edited_parts() {
    let scene = EditableScene::of(&scene_of([layered(), named("plain")]));
    let mut edits = SceneEdits::default();
    let glow = MaterialValues {
        emissive: [0.5, 0.25, 0.0],
        emissive_strength: 8.0,
        ior: 2.0,
        specular: 0.5,
        ..scene.materials[0].file
    };
    edits.set_material(&scene, 0, &glow);
    let factors = edits.factors(&scene, 0).expect("it is there");
    assert_eq!(factors.emissive, [4.0, 2.0, 0.0]);
    let tint = [0.9, 0.8, 0.3];
    assert_eq!(factors.dielectric, dielectric_reflectance(2.0, 0.5, tint));
    let plain = &scene.materials[1].file;
    assert_eq!((plain.emissive, plain.emissive_strength), ([0.0; 3], 1.0));
}

#[test]
fn values_stay_within_their_limits_unless_the_file_is_past_them() {
    let past = CpuMaterial {
        base_color: [1.5, 1.0, 1.0, 1.0],
        normal_scale: 3.0,
        emissive_factor: [50.0, 0.0, 0.0],
        specular: SpecularFactors {
            ior: 0.0,
            ..SpecularFactors::default()
        },
        ..CpuMaterial::default()
    };
    let scene = EditableScene::of(&scene_of([past]));
    let file = scene.materials[0].file;
    assert_eq!(file.normal_scale_range(), 0.0..=12.0);
    assert_eq!(file.emissive_strength_range(), 0.0..=200.0);
    let mut edits = SceneEdits::default();
    let wild = MaterialValues {
        base_color: [1.5, 1.5, -1.0, f32::NAN],
        metallic: 2.0,
        roughness: f32::INFINITY,
        emissive_strength: 1e9,
        normal_scale: -1.0,
        occlusion_strength: 7.0,
        layers: MaterialLayers {
            anisotropy_rotation: 100.0,
            transmission: 3.0,
            thickness: 50.0,
            attenuation_color: [2.0, 0.5, -1.0],
            attenuation_distance: -4.0,
            dispersion: 90.0,
            iridescence: -1.0,
            iridescence_ior: 9.0,
            iridescence_thickness: 1e6,
            ..file.layers
        },
        ..file
    };
    edits.set_material(&scene, 0, &wild);
    let held = *edits.material(0).expect("some of it is a change");
    assert_eq!(held.base_color, [1.5, 1.0, 0.0, 1.0]);
    assert_eq!((held.metallic, held.roughness), (1.0, file.roughness));
    assert_eq!((held.emissive_strength, held.normal_scale), (200.0, 0.0));
    assert_eq!(held.occlusion_strength, 1.0);
    assert_eq!(held.ior, 0.0, "only the file can say infinite");
    assert_eq!(held.layers.anisotropy_rotation, std::f32::consts::TAU);
    assert_eq!(
        (held.layers.transmission, held.layers.thickness),
        (1.0, 1.0)
    );
    assert_eq!(held.layers.attenuation_color, [1.0, 0.5, 0.0]);
    assert_eq!(held.layers.attenuation_distance, 0.0);
    assert_eq!(held.layers.dispersion, 1.0);
    assert_eq!(held.layers.film(), [0.0, 3.0, 1600.0, 0.0]);
    let glass = MaterialValues { ior: 0.5, ..file };
    edits.set_material(&scene, 0, &glass);
    assert_eq!(edits.material(0).map(|held| held.ior), Some(1.0));
}

#[test]
fn the_files_values_are_no_edit_and_a_reset_leaves_none() {
    let mut loaded = scene_of([named("a"), named("b")]);
    loaded.lights = vec![spot((10.0, 30.0))];
    let scene = EditableScene::of(&loaded);
    let (file, light) = (scene.materials[1].file, scene.lights[0].file);
    let before = SceneEdits::default();
    let mut edits = SceneEdits::default();
    let red = MaterialValues {
        base_color: [1.0, 0.0, 0.0, 1.0],
        ..file
    };
    edits.set_material(&scene, 1, &red);
    let first = edits.clone();
    edits.set_material(&scene, 0, &red);
    assert_eq!(edits.changed_materials(&first), [0]);
    assert_eq!(first.changed_materials(&edits), [0]);
    assert_eq!(edits.changed_materials(&before), [0, 1]);
    assert!(edits.same_lights(&before) && !edits.is_empty());
    let dim = LightValues {
        intensity: 1.0,
        ..light
    };
    edits.set_light(&scene, 0, &dim);
    assert_eq!(edits.light(0), Some(&dim));
    assert!(!edits.same_lights(&before));
    edits.set_material(&scene, 0, &file);
    edits.set_light(&scene, 0, &light);
    assert_eq!(edits, first, "going back by hand is a reset too");
    edits.set_light(&scene, 0, &dim);
    edits.reset_light(0);
    edits.reset_material(1);
    assert_eq!(edits, before);
    assert!(edits.is_empty());
    edits.set_material(&scene, 7, &red);
    edits.set_light(&scene, 7, &dim);
    assert_eq!(edits, before, "nothing there to change");
}

#[test]
fn a_light_takes_its_values_and_keeps_its_place_and_its_cone() {
    let file = spot((13.0, 37.0));
    let lamp = CpuLight {
        kind: CpuLightKind::Point,
        ..file
    };
    let scene = EditableScene::of(&lit(vec![lamp, file], &["lamp"]));
    let names = [&scene.lights[0].name, &scene.lights[1].name];
    assert_eq!(names, ["lamp", ""]);
    assert_eq!(scene.lights[0].file.outer_deg, 0.0);
    let shown = scene.lights[1].file;
    assert!((shown.inner_deg - 13.0).abs() < 1e-3 && (shown.outer_deg - 37.0).abs() < 1e-3);
    let mut edits = SceneEdits::default();
    let bright = LightValues {
        color: [0.0, 1.0, 0.0],
        intensity: 80.0,
        range: 9.0,
        ..shown
    };
    edits.set_light(&scene, 1, &bright);
    // A clip has carried it elsewhere since.
    let posed = CpuLight {
        position: [9.0, 9.0, 9.0],
        ..file
    };
    let mut lights = [lamp, posed];
    edits.apply_lights(&scene, &mut lights);
    assert_eq!(lights[0], lamp);
    let expected = CpuLight {
        color: [0.0, 1.0, 0.0],
        intensity: 80.0,
        range: 9.0,
        ..posed
    };
    assert_eq!(lights[1], expected, "the cone's cosines are the file's");
    let coned = LightValues {
        outer_deg: 5.0,
        ..scene.lights[0].file
    };
    edits.set_light(&scene, 0, &coned);
    assert_eq!(edits.light(0), None, "a point light has no cone");
    let narrow = LightValues {
        outer_deg: 5.0,
        ..shown
    };
    edits.set_light(&scene, 1, &narrow);
    let mut lights = [lamp, posed];
    edits.apply_lights(&scene, &mut lights);
    let cone = CpuLightKind::Spot {
        cos_inner: 4.9_f32.to_radians().cos(),
        cos_outer: 5.0_f32.to_radians().cos(),
    };
    assert_eq!(lights[1].kind, cone, "the inner cone gives way");
    edits.apply_lights(&scene, &mut lights[..1]);
    assert_eq!(lights[0], lamp, "a shorter list is no harm");
}

#[test]
fn a_lights_limits_reach_past_what_its_file_has() {
    let bright = CpuLight {
        intensity: 1000.0,
        range: 200.0,
        ..spot((95.0, 100.0))
    };
    let scene = EditableScene::of(&lit(vec![bright, spot((20.0, 10.0))], &[]));
    let file = scene.lights[0].file;
    assert_eq!(file.intensity_range(), 0.0..=4000.0);
    assert_eq!(file.range_range(), 0.0..=800.0);
    assert_eq!(scene.lights[1].file.intensity_range(), 0.0..=160.0);
    let mut edits = SceneEdits::default();
    let wild = LightValues {
        color: [2.0, -1.0, 0.5],
        intensity: 1e9,
        range: -3.0,
        inner_deg: -5.0,
        outer_deg: 170.0,
        on: true,
    };
    edits.set_light(&scene, 0, &wild);
    let held = LightValues {
        color: [1.0, 0.0, 0.5],
        intensity: 4000.0,
        range: 0.0,
        inner_deg: 0.0,
        outer_deg: 90.0,
        on: true,
    };
    assert_eq!(edits.light(0), Some(&held));
    // A file whose cones are the wrong way round is no edit of its own.
    let inverted = scene.lights[1].file;
    edits.set_light(&scene, 1, &inverted);
    assert_eq!(edits.light(1), None);
}

#[test]
fn a_material_says_which_of_its_rows_mean_something() {
    let plain = EditableScene::of(&scene_of([named("plain")]));
    let plain = &plain.materials[0];
    assert!(!plain.has_normal_map() && !plain.has_occlusion_map());
    assert!(!plain.has_clearcoat() && !plain.has_sheen() && !plain.has_anisotropy());
    assert!(!plain.has_transmission() && !plain.has_volume() && !plain.has_iridescence());
    let map = texture((2, 2));
    let mapped = CpuMaterial {
        normal_texture: slot(&map),
        occlusion_texture: slot(&map),
        ..layered()
    };
    let full = EditableScene::of(&scene_of([mapped]));
    let full = &full.materials[0];
    assert!(full.has_normal_map() && full.has_occlusion_map());
    assert!(full.has_clearcoat() && full.has_sheen() && full.has_anisotropy());
    assert!(full.has_transmission() && full.has_volume() && full.has_iridescence());
}

#[test]
fn a_cut_out_materials_cutoff_is_edited_and_no_other_mode_has_one() {
    let of_mode = |alpha_mode| CpuMaterial {
        alpha_mode,
        ..CpuMaterial::default()
    };
    let modes = [AlphaMode::Mask(0.25), AlphaMode::Opaque, AlphaMode::Blend];
    let scene = EditableScene::of(&scene_of(modes.map(of_mode)));
    let mut edits = SceneEdits::default();
    let cutoffs = |edits: &SceneEdits| {
        [0, 1, 2].map(|index| edits.factors(&scene, index).unwrap().alpha_cutoff)
    };
    assert_eq!(cutoffs(&edits), [0.25, 0.0, 0.0]);
    for index in 0..3 {
        let higher = MaterialValues {
            alpha_cutoff: 7.0,
            ..scene.materials[index].file
        };
        edits.set_material(&scene, index, &higher);
    }
    assert_eq!(cutoffs(&edits), [1.0, 0.0, 0.0]);
    assert_eq!(edits.changed_materials(&SceneEdits::default()), [0]);
}

#[test]
fn a_light_that_is_off_sends_nothing_and_keeps_its_values() {
    let lamp = spot((13.0, 37.0));
    let scene = EditableScene::of(&lit(vec![lamp], &[]));
    let mut edits = SceneEdits::default();
    let off = LightValues {
        intensity: 80.0,
        on: false,
        ..scene.lights[0].file
    };
    edits.set_light(&scene, 0, &off);
    let intensity = |edits: &SceneEdits| {
        let mut lights = [lamp];
        edits.apply_lights(&scene, &mut lights);
        lights[0].intensity
    };
    assert_eq!(edits.light(0), Some(&off));
    assert_eq!(intensity(&edits), 0.0);
    edits.set_light(&scene, 0, &LightValues { on: true, ..off });
    assert_eq!(intensity(&edits), 80.0);
    edits.set_light(&scene, 0, &scene.lights[0].file);
    assert!(edits.is_empty());
    assert!(edits.sun_on());
    edits.set_sun_on(false);
    assert!(!edits.sun_on() && !edits.is_empty());
    edits.set_sun_on(true);
    assert_eq!(edits, SceneEdits::default());
}
