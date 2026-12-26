//! The picked part's material: its factors to edit, its alpha mode and its textures to read.

use egui::{vec2, Button, Ui};
use kataglyphis_assets::edits::{
    EditableMaterial, MaterialValues, IOR_RANGE, ROTATION_RANGE, TEXTURE_SLOTS, UNIT_RANGE,
};

use super::super::EditorContext;
use crate::scene::AlphaMode;
use crate::ui::widgets::{
    colour_field, enabled_ui, frame_height, muted_wrapped, property_row, section_header, FillSlider,
};

/// The section, or nothing for a scene without a part.
pub(super) fn show(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    let scene = cx.scene.editable;
    if scene.materials.is_empty() {
        return;
    }
    section_header(ui, "MATERIAL", None);
    let picked = cx.scene.picked.as_ref();
    let Some(index) = picked.and_then(|part| scene.material_of(part.index)) else {
        muted_wrapped(ui, "Click a part of the model to edit its material.");
        return;
    };
    let material = &scene.materials[index];
    let edits = &mut cx.settings.scene_edits;
    let before = *edits.material(index).unwrap_or(&material.file);
    let mut values = before;
    ui.push_id("material", |ui| {
        muted_wrapped(ui, title(material));
        surface(ui, material, &mut values);
        if !material.unlit {
            lit(ui, material, &mut values);
            layers(ui, material, &mut values);
            glass(ui, material, &mut values);
        }
        read_only(ui, material);
    });
    if values != before {
        edits.set_material(scene, index, &values);
    }
    if reset(ui, "Reset material", edits.material(index).is_some()) {
        edits.reset_material(index);
    }
}

/// A button across the dock; true for a click.
pub(super) fn reset(ui: &mut Ui, label: &str, edited: bool) -> bool {
    enabled_ui(ui, edited, |ui| {
        let size = vec2(ui.available_width(), frame_height(ui));
        ui.add_sized(size, Button::new(label)).clicked()
    })
    .inner
}

/// The file's name for it, and how far an edit reaches.
fn title(material: &EditableMaterial) -> String {
    let name = if material.name.is_empty() {
        "Without a name"
    } else {
        &material.name
    };
    match material.parts {
        1 => format!("{name}, on this part alone"),
        parts => format!("{name}, on {parts} parts"),
    }
}

/// A factor from 0 to 1.
fn factor(ui: &mut Ui, label: &str, tooltip: Option<&str>, value: &mut f32) {
    property_row(ui, label, tooltip, |ui| {
        ui.add(FillSlider::new(value, UNIT_RANGE).decimals(2))
    });
}

fn surface(ui: &mut Ui, material: &EditableMaterial, values: &mut MaterialValues) {
    let [r, g, b, alpha] = &mut values.base_color;
    let tooltip = "Linear; the texture and the vertices' colors multiply it";
    property_row(ui, "Base color", Some(tooltip), |ui| {
        let mut rgb = [*r, *g, *b];
        if colour_field(ui, &mut rgb).changed() {
            [*r, *g, *b] = rgb;
        }
    });
    enabled_ui(ui, material.alpha_mode != AlphaMode::Opaque, |ui| {
        let tooltip = "An opaque material ignores it";
        factor(ui, "Alpha", Some(tooltip), alpha);
    });
    if material.is_cut_out() {
        let tooltip = "What has less alpha than this is cut out";
        factor(ui, "Cutoff", Some(tooltip), &mut values.alpha_cutoff);
    }
}

fn lit(ui: &mut Ui, material: &EditableMaterial, values: &mut MaterialValues) {
    factor(ui, "Metallic", None, &mut values.metallic);
    factor(ui, "Roughness", None, &mut values.roughness);
    property_row(ui, "Emissive", Some("The color it glows in"), |ui| {
        colour_field(ui, &mut values.emissive)
    });
    let range = material.file.emissive_strength_range();
    property_row(ui, "Strength", Some("How bright it glows"), |ui| {
        ui.add(FillSlider::new(&mut values.emissive_strength, range).decimals(2))
    });
    if material.has_occlusion_map() {
        let tooltip = "How much of the occlusion texture's shade shows";
        let strength = &mut values.occlusion_strength;
        factor(ui, "Occlusion", Some(tooltip), strength);
    }
    if material.has_normal_map() {
        let range = material.file.normal_scale_range();
        let tooltip = "How far the normal texture bends the surface";
        property_row(ui, "Normal scale", Some(tooltip), |ui| {
            ui.add(FillSlider::new(&mut values.normal_scale, range).decimals(2))
        });
    }
    let tooltip = "Index of refraction: how much a surface that is no metal reflects head on";
    property_row(ui, "IOR", Some(tooltip), |ui| {
        ui.add(FillSlider::new(&mut values.ior, IOR_RANGE).decimals(2))
    });
    let tooltip = "How strong that reflection is; 0 takes it away";
    factor(ui, "Specular", Some(tooltip), &mut values.specular);
}

/// The rows of the layers the file lays on the material.
fn layers(ui: &mut Ui, material: &EditableMaterial, values: &mut MaterialValues) {
    let layers = &mut values.layers;
    if material.has_clearcoat() {
        factor(ui, "Clearcoat", None, &mut layers.clearcoat);
        factor(ui, "Coat rough.", None, &mut layers.clearcoat_roughness);
    }
    if material.has_sheen() {
        property_row(ui, "Sheen", Some("The color of a cloth's fibers"), |ui| {
            colour_field(ui, &mut layers.sheen_color)
        });
        factor(ui, "Sheen rough.", None, &mut layers.sheen_roughness);
    }
    if material.has_anisotropy() {
        let tooltip = "How far highlights stretch along the brushing";
        factor(ui, "Anisotropy", Some(tooltip), &mut layers.anisotropy);
        let mut degrees = layers.anisotropy_rotation.to_degrees();
        let range = 0.0..=ROTATION_RANGE.end().to_degrees();
        let row = property_row(ui, "Brushing", Some("Which way they stretch"), |ui| {
            ui.add(FillSlider::new(&mut degrees, range).decimals(0).suffix("°"))
        });
        if row.changed() {
            layers.anisotropy_rotation = degrees.to_radians();
        }
    }
    if material.has_iridescence() {
        let tooltip = "How much of a thin film's colors the highlight shows";
        factor(ui, "Iridescence", Some(tooltip), &mut layers.iridescence);
        let tooltip = "The film's index of refraction";
        property_row(ui, "Film IOR", Some(tooltip), |ui| {
            ui.add(FillSlider::new(&mut layers.iridescence_ior, IOR_RANGE).decimals(2))
        });
        let tooltip = "How thick the film is, which sets its colors";
        property_row(ui, "Film", Some(tooltip), |ui| {
            let range = material.file.iridescence_thickness_range();
            let thickness = &mut layers.iridescence_thickness;
            ui.add(FillSlider::new(thickness, range).decimals(0).suffix(" nm"))
        });
    }
}

/// The rows of a material that light goes through.
fn glass(ui: &mut Ui, material: &EditableMaterial, values: &mut MaterialValues) {
    let layers = &mut values.layers;
    if material.has_transmission() {
        let tooltip = "How much of the light that would scatter goes through instead";
        factor(ui, "Transmission", Some(tooltip), &mut layers.transmission);
    }
    if material.has_volume() {
        let tooltip =
            "How thick the raster modes take the body for; at 0 it is a thin wall in every mode";
        property_row(ui, "Thickness", Some(tooltip), |ui| {
            let range = material.file.thickness_range();
            ui.add(FillSlider::new(&mut layers.thickness, range).decimals(2))
        });
        let tooltip = "What is left of white light after the distance below";
        property_row(ui, "Attenuation", Some(tooltip), |ui| {
            colour_field(ui, &mut layers.attenuation_color)
        });
        let tooltip = "How far into the body that is; at 0 nothing is lost";
        property_row(ui, "Att. distance", Some(tooltip), |ui| {
            let range = material.file.attenuation_distance_range();
            ui.add(FillSlider::new(&mut layers.attenuation_distance, range).decimals(2))
        });
    }
}

/// What an edit cannot change.
fn read_only(ui: &mut Ui, material: &EditableMaterial) {
    let mut kind = match material.alpha_mode {
        AlphaMode::Opaque => "Opaque".to_owned(),
        AlphaMode::Mask(_) => "Cut out by its alpha".to_owned(),
        AlphaMode::Blend => "Blended by its alpha".to_owned(),
    };
    if material.double_sided {
        kind += ", double-sided";
    }
    if material.unlit {
        kind += ", unlit";
    }
    muted_wrapped(ui, kind);
    let textures = TEXTURE_SLOTS.iter().zip(&material.textures);
    let textures: Vec<String> = textures
        .filter_map(|(slot, size)| size.map(|(w, h)| format!("{slot} {w} × {h}")))
        .collect();
    muted_wrapped(
        ui,
        if textures.is_empty() {
            "No textures".to_owned()
        } else {
            textures.join(", ")
        },
    );
}
