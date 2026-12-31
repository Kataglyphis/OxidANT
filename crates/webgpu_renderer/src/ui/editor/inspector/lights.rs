//! The scene's own lights: a list, and the chosen one's values to edit.

use super::super::EditorContext;
use super::material::{edit_row, reset};
use crate::render::forward::MAX_PUNCTUAL_LIGHTS;
use crate::ui::widgets::{list_row, muted_wrapped, section_header, RowSpec, RowTrailing};
use egui::Ui;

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
    ui.push_id("light", |ui| {
        for row in light.rows(&before) {
            edit_row(ui, &row, &mut values);
        }
    });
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
            name: &light.title(index),
            detail: light.kind_name(),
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
