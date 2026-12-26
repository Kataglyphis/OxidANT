//! The scene's own lights: a list, and the chosen one's values to edit.

use egui::Ui;
use kataglyphis_assets::edits::{inner_cone_range, EditableLight, LightValues, OUTER_CONE_RANGE};

use super::super::EditorContext;
use super::material::reset;
use crate::render::forward::MAX_PUNCTUAL_LIGHTS;
use crate::scene::CpuLightKind;
use crate::ui::widgets::{
    colour_field, list_row, muted_wrapped, property_row, section_header, FillSlider, RowSpec,
    RowTrailing,
};

/// The section with row `chosen` open, or nothing for a scene without a light.
pub(super) fn show(ui: &mut Ui, cx: &mut EditorContext<'_>, chosen: &mut usize) {
    let scene = cx.scene.editable;
    if scene.lights.is_empty() {
        return;
    }
    section_header(ui, "LIGHTS", None);
    // Another scene may have fewer.
    *chosen = (*chosen).min(scene.lights.len() - 1);
    list(ui, cx, chosen);
    if scene.lights.len() > MAX_PUNCTUAL_LIGHTS {
        let note = format!("Only the first {MAX_PUNCTUAL_LIGHTS} shine.");
        muted_wrapped(ui, note);
    }
    let light = &scene.lights[*chosen];
    let edits = &mut cx.settings.scene_edits;
    let before = *edits.light(*chosen).unwrap_or(&light.file);
    let mut values = before;
    ui.push_id("light", |ui| rows(ui, light, &mut values));
    if values != before {
        edits.set_light(scene, *chosen, &values);
    }
    if reset(ui, "Reset light", edits.light(*chosen).is_some()) {
        edits.reset_light(*chosen);
    }
}

/// A row for each light, whose eye turns it off and on.
fn list(ui: &mut Ui, cx: &mut EditorContext<'_>, chosen: &mut usize) {
    let scene = cx.scene.editable;
    let edits = &mut cx.settings.scene_edits;
    for (index, light) in scene.lights.iter().enumerate() {
        let marked = index == *chosen;
        let mut values = *edits.light(index).unwrap_or(&light.file);
        let spec = RowSpec {
            name: &name(light, index),
            detail: kind(light),
            highlighted: marked,
            marked,
            trailing: RowTrailing::Eye {
                visible: values.on,
                tooltip: "Turn the light off or on",
                enabled: true,
            },
            ..RowSpec::default()
        };
        let row = ui.push_id(("light", index), |ui| list_row(ui, &spec)).inner;
        if row.trailing_clicked {
            values.on = !values.on;
            edits.set_light(scene, index, &values);
        } else if row.clicked {
            *chosen = index;
        }
    }
}

fn name(light: &EditableLight, index: usize) -> String {
    if light.name.is_empty() {
        format!("Light {}", index + 1)
    } else {
        light.name.clone()
    }
}

fn kind(light: &EditableLight) -> &'static str {
    match light.kind {
        CpuLightKind::Point => "Point",
        CpuLightKind::Spot { .. } => "Spot",
        CpuLightKind::Directional => "Directional",
    }
}

fn rows(ui: &mut Ui, light: &EditableLight, values: &mut LightValues) {
    property_row(ui, "Color", Some("Click the swatch for the picker"), |ui| {
        colour_field(ui, &mut values.color)
    });
    let range = light.file.intensity_range();
    let unit = if light.kind == CpuLightKind::Directional {
        "Lux"
    } else {
        "Candela"
    };
    property_row(ui, "Intensity", Some(unit), |ui| {
        ui.add(FillSlider::new(&mut values.intensity, range).decimals(1))
    });
    if light.kind == CpuLightKind::Directional {
        return;
    }
    let range = light.file.range_range();
    let tooltip = "How far it reaches, in scene units; 0 has no limit";
    property_row(ui, "Range", Some(tooltip), |ui| {
        ui.add(FillSlider::new(&mut values.range, range).decimals(1))
    });
    if !matches!(light.kind, CpuLightKind::Spot { .. }) {
        return;
    }
    let tooltip = "From the axis to where it begins to fade";
    let range = inner_cone_range(values.outer_deg);
    property_row(ui, "Inner cone", Some(tooltip), |ui| {
        let slider = FillSlider::new(&mut values.inner_deg, range);
        ui.add(slider.decimals(1).suffix("°"))
    });
    property_row(ui, "Outer cone", Some("From the axis to its edge"), |ui| {
        let slider = FillSlider::new(&mut values.outer_deg, OUTER_CONE_RANGE);
        ui.add(slider.decimals(1).suffix("°"))
    });
}
