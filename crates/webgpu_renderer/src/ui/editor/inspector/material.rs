//! The picked part's material: its factors to edit, its alpha mode and its textures to read.

use egui::{vec2, Button, Ui};
use kataglyphis_assets::edits::{Control, EditRow};

use super::super::EditorContext;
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
        muted_wrapped(ui, material.title());
        for row in material.rows() {
            edit_row(ui, &row, &mut values);
        }
        for note in material.notes() {
            muted_wrapped(ui, note);
        }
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

/// A row of the shared table over `values`.
pub(super) fn edit_row<V: Copy>(ui: &mut Ui, row: &EditRow<V>, values: &mut V) {
    let mut value = row.get(values);
    let changed = enabled_ui(ui, row.enabled, |ui| {
        property_row(ui, row.label, row.tooltip, |ui| match &row.control {
            Control::Color => colour_field(ui, &mut value),
            Control::Slider {
                range,
                decimals,
                suffix,
            } => {
                let slider = FillSlider::new(&mut value[0], range.clone());
                ui.add(slider.decimals(*decimals).suffix(suffix))
            }
        })
        .changed()
    });
    if changed.inner {
        row.set(values, value);
    }
}
