//! The Model tab's MATERIAL and LIGHTS sections: which rows a material and a light have, what they change, and Reset.

use glam::Vec3;
use kataglyphis_assets::edits::{LightValues, MaterialValues};

use super::settings::switch_of;
use super::*;
use crate::scene::{AlphaMode, CpuLight, CpuLightKind, CpuScene, MaterialLayers};

/// Digits no other row shows.
const ROUGHNESS: f32 = 0.37;

fn painted(name: &str) -> CpuMaterial {
    CpuMaterial {
        name: name.into(),
        roughness_factor: ROUGHNESS,
        ..CpuMaterial::default()
    }
}

fn light(kind: CpuLightKind, intensity: f32) -> CpuLight {
    CpuLight {
        kind,
        color: [1.0; 3],
        intensity,
        range: 0.0,
        position: [0.0; 3],
        direction: [0.0, -1.0, 0.0],
        node: None,
    }
}

/// Two parts of `gold`, one of `other`, a nameless bulb and a spot called `stage`.
fn studio_with(other: CpuMaterial) -> Harness {
    let gold = painted("gold");
    let spot = CpuLightKind::Spot {
        cos_inner: 20.0_f32.to_radians().cos(),
        cos_outer: 40.0_f32.to_radians().cos(),
    };
    let scene = CpuScene {
        primitives: [gold.clone(), other, gold].map(part_of).to_vec(),
        lights: vec![light(CpuLightKind::Point, 3.0), light(spot, 17.0)],
        light_names: ["", "stage"].map(Into::into).to_vec(),
        ..CpuScene::default()
    };
    // Tall enough for every row: a scroll bar that comes in moves them.
    let mut studio = Harness::new((1600.0, 2000.0), 1.0);
    studio.editable = EditableScene::of(&scene);
    studio.editor.select(SceneObject::Model);
    studio.frame(Vec::new());
    studio
}

fn pick(studio: &mut Harness, index: usize) {
    studio.picked = Some(PickedPart {
        index,
        corners: [Vec3::ZERO; 8],
        pivot: Vec3::ZERO,
    });
    studio.frame(Vec::new());
}

/// The slider that shows `digits` in its middle, set to the middle of its range.
fn halve(studio: &mut Harness, digits: &str) {
    let middle = studio.text_rect(digits).expect("the row stands").center();
    studio.frame(click(middle.x, middle.y));
}

fn material(studio: &Harness, index: usize) -> Option<MaterialValues> {
    studio.settings.scene_edits.material(index).copied()
}

fn lit_by(studio: &Harness, index: usize) -> Option<LightValues> {
    studio.settings.scene_edits.light(index).copied()
}

#[test]
fn a_scene_without_parts_or_lights_has_neither_section() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.editor.select(SceneObject::Model);
    studio.frame(Vec::new());
    for caption in ["MATERIAL", "LIGHTS"] {
        assert_eq!(studio.text_rect(caption), None);
    }
    let mut studio = studio_with(painted("tin"));
    for caption in ["MATERIAL", "LIGHTS"] {
        assert!(studio.text_rect(caption).is_some(), "{caption}");
    }
    let hint = "Click a part of the model to edit its material.";
    assert!(studio.text_rect(hint).is_some());
    pick(&mut studio, 0);
    assert_eq!(studio.text_rect(hint), None);
}

#[test]
fn a_picked_parts_material_is_edited_by_itself_and_reset() {
    let mut studio = studio_with(painted("tin"));
    pick(&mut studio, 2);
    assert!(studio.text_rect("gold, on 2 parts").is_some());
    click_text(&mut studio, "Reset material");
    assert!(studio.settings.scene_edits.is_empty(), "nothing to reset");
    halve(&mut studio, "0.37");
    let edited = material(&studio, 0).expect("the gold is edited");
    assert!((edited.roughness - 0.5).abs() < 0.03, "{edited:?}");
    let expected = MaterialValues {
        roughness: edited.roughness,
        ..studio.editable.materials[0].file
    };
    assert_eq!(edited, expected);
    pick(&mut studio, 1);
    assert!(studio.text_rect("tin, on this part alone").is_some());
    assert!(studio.text_rect("0.37").is_some(), "the tin is as it was");
    assert_eq!(material(&studio, 1), None, "looking at it is no edit");
    pick(&mut studio, 0);
    click_text(&mut studio, "Reset material");
    assert!(studio.settings.scene_edits.is_empty());
    assert!(studio.text_rect("0.37").is_some());
}

#[test]
fn a_material_shows_the_rows_that_mean_something_for_it() {
    let layers = MaterialLayers {
        clearcoat: 0.61,
        clearcoat_roughness: 0.62,
        sheen_color: [0.5; 3],
        sheen_roughness: 0.63,
        anisotropy: 0.64,
        anisotropy_rotation: 1.0,
        transmission: 0.65,
        thickness: 0.66,
        attenuation_color: [0.5; 3],
        attenuation_distance: 0.67,
        dispersion: 0.71,
        iridescence: 0.68,
        iridescence_ior: 1.69,
        iridescence_thickness: 700.0,
    };
    let coated = CpuMaterial {
        layers,
        alpha_mode: AlphaMode::Mask(0.25),
        ..painted("coated")
    };
    let mut studio = studio_with(coated);
    let rows = [
        "Cutoff",
        "Clearcoat",
        "Sheen",
        "Anisotropy",
        "Brushing",
        "Transmission",
        "Thickness",
        "Attenuation",
        "Att. distance",
        "Dispersion",
        "Iridescence",
        "Film IOR",
        "Film",
    ];
    pick(&mut studio, 0);
    for row in rows {
        assert_eq!(studio.text_rect(row), None, "{row} on plain gold");
    }
    for row in ["Normal scale", "Occlusion"] {
        assert_eq!(studio.text_rect(row), None, "{row} without its texture");
    }
    assert!(studio.text_rect("Opaque").is_some() && studio.text_rect("No textures").is_some());
    pick(&mut studio, 1);
    for row in rows {
        assert!(studio.text_rect(row).is_some(), "{row}");
    }
    assert!(studio.text_rect("Cut out by its alpha").is_some());
    for digits in [
        "0.25", "0.61", "0.62", "0.63", "0.64", "57°", "0.65", "0.66", "0.67", "0.71", "0.68",
        "1.69", "700 nm",
    ] {
        halve(&mut studio, digits);
    }
    let edited = material(&studio, 1).expect("it is edited");
    let (cutoff, edited) = (edited.alpha_cutoff, edited.layers);
    let halves = [
        cutoff,
        edited.clearcoat,
        edited.clearcoat_roughness,
        edited.sheen_roughness,
        edited.anisotropy,
        edited.anisotropy_rotation / std::f32::consts::TAU,
        edited.transmission,
        // Their rows go to four times what the file has.
        edited.thickness / (4.0 * layers.thickness),
        edited.attenuation_distance / (4.0 * layers.attenuation_distance),
        edited.dispersion / (4.0 * layers.dispersion),
        edited.iridescence,
        (edited.iridescence_ior - 1.0) / 2.0,
        edited.iridescence_thickness / (4.0 * layers.iridescence_thickness),
    ];
    assert!(halves.iter().all(|v| (v - 0.5).abs() < 0.03), "{edited:?}");
}

#[test]
fn an_opaque_materials_alpha_is_held_and_an_unlit_one_has_its_color_alone() {
    let see_through = |alpha_mode| CpuMaterial {
        base_color: [1.0, 1.0, 1.0, 0.73],
        alpha_mode,
        ..painted("pane")
    };
    for (mode, edited) in [(AlphaMode::Opaque, false), (AlphaMode::Blend, true)] {
        let mut studio = studio_with(see_through(mode));
        pick(&mut studio, 1);
        halve(&mut studio, "0.73");
        assert_eq!(material(&studio, 1).is_some(), edited, "{mode:?}");
    }
    let mut studio = studio_with(CpuMaterial {
        unlit: true,
        ..painted("sign")
    });
    pick(&mut studio, 1);
    assert_eq!(studio.text_rect("Roughness"), None);
    assert!(studio.text_rect("Base color").is_some());
}

#[test]
fn a_light_is_chosen_from_the_list_edited_and_reset() {
    let mut studio = studio_with(painted("tin"));
    assert!(studio.text_rect("Light 1").is_some());
    assert_eq!(studio.text_rect("Outer cone"), None, "a point has no cone");
    click_text(&mut studio, "stage");
    assert!(studio.text_rect("Outer cone").is_some());
    halve(&mut studio, "17.0");
    let edited = lit_by(&studio, 1).expect("the spot is edited");
    // Its slider ends at 100.
    assert!((edited.intensity - 50.0).abs() < 2.0, "{edited:?}");
    assert_eq!(lit_by(&studio, 0), None);
    halve(&mut studio, "40.0°");
    let edited = lit_by(&studio, 1).expect("the spot is edited");
    assert!((edited.outer_deg - 45.0).abs() < 2.0, "{edited:?}");
    click_text(&mut studio, "Reset light");
    assert!(studio.settings.scene_edits.is_empty());
    assert!(studio.text_rect("17.0").is_some());
}

/// The eye is not the row: the open light stays open.
#[test]
fn a_lights_eye_turns_it_off_and_on_and_keeps_its_values() {
    let mut studio = studio_with(painted("tin"));
    let row = studio.text_rect("stage").expect("the spot has a row");
    let on = studio.text_rect("Spot").expect("and says what it is");
    // The section's reset button spans the dock, so its middle gives the dock's right end.
    let reset = studio.text_rect("Reset light").expect("the button stands");
    let right = 2.0 * reset.center().x - row.left();
    let eye = (right - 6.0, on.center().y);
    studio.frame(click(eye.0, eye.1));
    let off = lit_by(&studio, 1).expect("the spot is edited");
    assert_eq!((off.on, off.intensity), (false, 17.0));
    assert_eq!(studio.text_rect("Outer cone"), None, "the bulb is open");
    studio.frame(click(eye.0, eye.1));
    assert!(studio.settings.scene_edits.is_empty());
}

#[test]
fn the_suns_switch_turns_it_off_and_leaves_its_values() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.editor.select(SceneObject::Sun);
    studio.frame(Vec::new());
    let before = studio.settings.light_color_intensity;
    let knob = switch_of(&mut studio, "Shines");
    studio.frame(click(knob.x, knob.y));
    assert!(!studio.settings.scene_edits.sun_on());
    assert_eq!(studio.settings.light_color_intensity, before);
    studio.frame(click(knob.x, knob.y));
    assert!(studio.settings.scene_edits.sun_on());
}

/// A scene with fewer lights than the open row's place shows its last one.
#[test]
fn the_open_light_stays_within_a_new_scenes_list() {
    let mut studio = studio_with(painted("tin"));
    click_text(&mut studio, "stage");
    let bulb = CpuScene {
        lights: vec![light(CpuLightKind::Directional, 9.0)],
        ..CpuScene::default()
    };
    studio.editable = EditableScene::of(&bulb);
    studio.frame(Vec::new());
    assert!(studio.text_rect("9.0").is_some());
    assert_eq!(studio.text_rect("Range"), None, "it shines everywhere");
}
