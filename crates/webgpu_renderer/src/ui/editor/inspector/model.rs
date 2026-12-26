//! The Model tab: the C++ transform rows over the loaded scene, the picked part's material, its lights, clips and source.

use egui::{vec2, Button, Label, RichText, Ui};
use glam::Vec3;

use super::super::{EditorAction, EditorContext};
use super::{lights, material, particles};
use crate::render::model_transform::ModelTransform;
use crate::render::playback::SPEED_RANGE;
use crate::ui::palette as pal;
use crate::ui::widgets::{
    drag_axes, enabled_ui, frame_height, list_row, muted_wrapped, property_row, section_header,
    FillSlider, RowSpec,
};

/// `light` and `emitter` are the rows of the two lists that are open.
pub(super) fn show(
    ui: &mut Ui,
    cx: &mut EditorContext<'_>,
    (light, emitter): (&mut usize, &mut usize),
    actions: &mut Vec<EditorAction>,
) {
    let transform = &mut cx.settings.model_transform;
    enabled_ui(ui, cx.model.is_some(), |ui| {
        let unbounded = f32::NEG_INFINITY..=f32::INFINITY;
        let mut position = transform.position.to_array();
        property_row(ui, "Position", None, |ui| {
            drag_axes(ui, &mut position, 0.1, unbounded.clone(), 2, "")
        });
        transform.position = Vec3::from_array(position);
        let mut rotation = transform.rotation_deg.to_array();
        property_row(ui, "Rotation", Some("Degrees about X, Y and Z"), |ui| {
            drag_axes(ui, &mut rotation, 0.5, unbounded, 1, "°")
        });
        transform.rotation_deg = Vec3::from_array(rotation);
        let size = vec2(ui.available_width(), frame_height(ui));
        if ui.add_sized(size, Button::new("Reset transform")).clicked() {
            *transform = ModelTransform::default();
        }
    });
    material::show(ui, cx);
    lights::show(ui, cx, light);
    animation(ui, cx);
    particles::show(ui, cx, emitter, actions);
    section_header(ui, "SOURCE", None);
    match cx.model {
        Some(model) => {
            let path = RichText::new(&model.path)
                .monospace()
                .color(pal::TEXT_MUTED);
            ui.add(Label::new(path).wrap());
            if let Some(credit) = cx.scene.credit {
                muted_wrapped(ui, credit);
            }
        }
        None => {
            muted_wrapped(ui, "Pick a model in the scene library.");
        }
    }
}

/// The scene's clips with the one that plays marked, and the clock it plays by; nothing for a scene without one.
fn animation(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    let playback = &mut cx.settings.playback;
    let clips = &cx.stats.clips;
    if clips.is_empty() {
        return;
    }
    if let Some(switch) = section_header(ui, "ANIMATION", Some(&mut playback.playing)) {
        switch.on_hover_text("Off holds the pose, so the path tracer's image can settle");
    }
    for (index, (name, duration)) in clips.iter().enumerate() {
        let playing = index == playback.clip;
        let spec = RowSpec {
            name,
            detail: &format!("{duration:.2} s"),
            highlighted: playing,
            marked: playing,
            ..RowSpec::default()
        };
        let row = ui.push_id(("clip", index), |ui| list_row(ui, &spec)).inner;
        if row.clicked && !playing {
            (playback.clip, playback.time_s) = (index, 0.0);
        }
    }
    let duration = clips.get(playback.clip).map_or(0.0, |(_, length)| *length);
    property_row(ui, "Time", Some("Seconds into the clip"), |ui| {
        let slider = FillSlider::new(&mut playback.time_s, 0.0..=duration);
        ui.add(slider.decimals(2).suffix(" s"))
    });
    property_row(ui, "Speed", Some("Clip seconds per second"), |ui| {
        let slider = FillSlider::new(&mut playback.speed, SPEED_RANGE);
        ui.add(slider.decimals(2).suffix("×"))
    });
}
