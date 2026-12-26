//! The Model tab's PARTICLES section: the scene's emitters, the chosen one's values, and their clock.

use std::ops::RangeInclusive;

use egui::{vec2, Button, DragValue, Ui};
use kataglyphis_render_core::particles::{
    Emitter, ParticleBlend, BRIGHTNESS_RANGE, BUDGET_RANGE, CLOCK_RANGE, CONE_RANGE, DRAG_RANGE,
    GRAVITY_RANGE, LIFE_RANGE, LIFE_SPREAD_RANGE, MAX_EMITTERS, OPACITY_RANGE, POSITION_RANGE,
    RADIUS_RANGE, RATE_RANGE, SIZE_RANGE, SOFTNESS_RANGE, SPEED_RANGE, SPEED_SPREAD_RANGE,
};

use super::super::{EditorAction, EditorContext};
use crate::ui::widgets::{
    colour_field, drag_axes, enabled_ui, frame_height, list_row, muted_wrapped, property_row,
    section_header, toggle, FillSlider, RowSpec,
};

/// How large a new emitter's fountain is, in shares of the way to what the camera looks at.
const NEW_SIZE: f32 = 0.2;

/// `chosen` is the emitter whose values are open.
pub(super) fn show(
    ui: &mut Ui,
    cx: &mut EditorContext<'_>,
    chosen: &mut usize,
    actions: &mut Vec<EditorAction>,
) {
    let traced = cx.settings.render_mode.is_traced();
    let settings = &mut cx.settings.particles;
    let switch = (!settings.emitters.is_empty()).then_some(&mut settings.playing);
    if let Some(switch) = section_header(ui, "PARTICLES", switch) {
        switch.on_hover_text("Off holds every particle where it is");
    }
    let (target, eye) = (cx.camera.target, cx.camera.eye());
    if let Some(preset) = add_buttons(ui, settings.emitters.len()) {
        let size = NEW_SIZE * (target - eye).length();
        *chosen = settings.emitters.len();
        settings.emitters.push(preset(target, size));
    }
    if settings.emitters.is_empty() {
        muted_wrapped(ui, "A new emitter stands where the camera looks.");
        return;
    }
    if traced {
        muted_wrapped(ui, "Drawn over the traced picture: no ray meets them.");
    }
    // An undo or another scene may have taken some.
    *chosen = (*chosen).min(settings.emitters.len() - 1);
    list(ui, &settings.emitters, chosen);
    let emitter = &mut settings.emitters[*chosen];
    ui.push_id(("emitter", *chosen), |ui| {
        birth_rows(ui, emitter);
        motion_rows(ui, emitter);
        look_rows(ui, emitter);
    });
    if button(ui, "Remove emitter", true) {
        settings.emitters.remove(*chosen);
        return;
    }
    let tooltip = "Particle seconds per second";
    slider(ui, ("Clock", tooltip), &mut settings.speed, CLOCK_RANGE, 2);
    if button(ui, "Restart particles", true) {
        actions.push(EditorAction::RestartParticles);
    }
    if button(ui, "Step particles", !settings.playing) {
        actions.push(EditorAction::StepParticles);
    }
}

/// A preset by its place and size.
type Preset = fn(glam::Vec3, f32) -> Emitter;

fn add_buttons(ui: &mut Ui, count: usize) -> Option<Preset> {
    let presets: [(&str, Preset); 2] = [
        ("Add sparks", Emitter::sparks),
        ("Add smoke", Emitter::smoke),
    ];
    let mut added = None;
    for (label, preset) in presets {
        if button(ui, label, count < MAX_EMITTERS) {
            added = Some(preset);
        }
    }
    added
}

fn button(ui: &mut Ui, label: &str, enabled: bool) -> bool {
    enabled_ui(ui, enabled, |ui| {
        let size = vec2(ui.available_width(), frame_height(ui));
        ui.add_sized(size, Button::new(label)).clicked()
    })
    .inner
}

fn list(ui: &mut Ui, emitters: &[Emitter], chosen: &mut usize) {
    for (index, emitter) in emitters.iter().enumerate() {
        let marked = index == *chosen;
        let spec = RowSpec {
            name: &format!("Emitter {}", index + 1),
            detail: match emitter.blend {
                ParticleBlend::Additive => "Additive",
                ParticleBlend::Blended => "Blended",
            },
            highlighted: marked,
            marked,
            ..RowSpec::default()
        };
        let row = ui.push_id(("emitter_row", index), |ui| list_row(ui, &spec));
        if row.inner.clicked {
            *chosen = index;
        }
    }
}

/// One slider with its tooltip.
fn slider(
    ui: &mut Ui,
    (label, tooltip): (&str, &str),
    value: &mut f32,
    range: RangeInclusive<f32>,
    decimals: usize,
) {
    property_row(ui, label, Some(tooltip), |ui| {
        ui.add(FillSlider::new(value, range).decimals(decimals))
    });
}

/// The same as a drag field, for a range that spans a table and a town: a pixel is a hundredth of the value.
fn wide_field(
    ui: &mut Ui,
    (label, tooltip): (&str, &str),
    value: &mut f32,
    range: RangeInclusive<f32>,
) {
    property_row(ui, label, Some(tooltip), |ui| {
        let size = vec2(ui.available_width(), frame_height(ui));
        let speed = 0.01 * value.abs().max(0.1);
        let field = DragValue::new(value).speed(speed).range(range);
        ui.add_sized(size, field.max_decimals(3))
    });
}

fn birth_rows(ui: &mut Ui, emitter: &mut Emitter) {
    let tooltip = "The middle of the ball particles are born in";
    property_row(ui, "Position", Some(tooltip), |ui| {
        let mut position = emitter.position.to_array();
        let response = drag_axes(ui, &mut position, 0.05, POSITION_RANGE, 2, "");
        emitter.position = position.into();
        response
    });
    let row = ("Radius", "The ball's, in scene units");
    wide_field(ui, row, &mut emitter.radius, RADIUS_RANGE);
    let tooltip = "Births a second";
    wide_field(ui, ("Rate", tooltip), &mut emitter.rate, RATE_RANGE);
    let drawn = emitter.sanitized().drawn_rate();
    if drawn < emitter.rate {
        let note = format!("The budget has room for {drawn:.0} a second.");
        muted_wrapped(ui, note);
    }
    let row = ("Life", "Seconds from birth to death");
    slider(ui, row, &mut emitter.life, LIFE_RANGE, 2);
    let row = ("Life spread", "The share a life may be shorter or longer");
    slider(ui, row, &mut emitter.life_spread, LIFE_SPREAD_RANGE, 2);
    let tooltip = "The most that live at once; another one starts all particles over";
    property_row(ui, "Budget", Some(tooltip), |ui| {
        ui.add(FillSlider::new(&mut emitter.budget, BUDGET_RANGE).logarithmic(true))
    });
    let tooltip = "Another one draws other random numbers";
    property_row(ui, "Seed", Some(tooltip), |ui| {
        ui.add(FillSlider::new(&mut emitter.seed, 0..=999))
    });
}

fn motion_rows(ui: &mut Ui, emitter: &mut Emitter) {
    let tooltip = "The axis of the cone they leave in";
    property_row(ui, "Direction", Some(tooltip), |ui| {
        let mut direction = emitter.direction.to_array();
        let response = drag_axes(ui, &mut direction, 0.01, -1.0..=1.0, 2, "");
        emitter.direction = direction.into();
        response
    });
    let row = (
        "Cone",
        "Degrees from the axis to its edge; 180 is every direction",
    );
    slider(ui, row, &mut emitter.cone_deg, CONE_RANGE, 0);
    let row = ("Speed", "At birth, in scene units a second");
    wide_field(ui, row, &mut emitter.speed, SPEED_RANGE);
    let row = ("Speed spread", "The share a speed may be lower or higher");
    slider(ui, row, &mut emitter.speed_spread, SPEED_SPREAD_RANGE, 2);
    let row = ("Gravity", "Downwards; a negative one lifts");
    wide_field(ui, row, &mut emitter.gravity, GRAVITY_RANGE);
    let row = ("Drag", "The share of its speed the air takes a second");
    slider(ui, row, &mut emitter.drag, DRAG_RANGE, 2);
}

fn look_rows(ui: &mut Ui, emitter: &mut Emitter) {
    let [size_start, size_end] = &mut emitter.size;
    wide_field(ui, ("Start size", "At birth"), size_start, SIZE_RANGE);
    wide_field(ui, ("End size", "At death"), size_end, SIZE_RANGE);
    let [color_start, color_end] = &mut emitter.color;
    property_row(ui, "Start color", None, |ui| colour_field(ui, color_start));
    property_row(ui, "End color", None, |ui| colour_field(ui, color_end));
    let row = ("Brightness", "Multiplies both colors");
    slider(ui, row, &mut emitter.brightness, BRIGHTNESS_RANGE, 1);
    let [opacity_start, opacity_end] = &mut emitter.opacity;
    let row = ("Start opacity", "At birth, after a short fade in");
    slider(ui, row, opacity_start, OPACITY_RANGE, 2);
    let row = ("End opacity", "At death, before the last fade out");
    slider(ui, row, opacity_end, OPACITY_RANGE, 2);
    let tooltip = "As fire does; off covers what is behind, as smoke does";
    property_row(ui, "Adds light", Some(tooltip), |ui| {
        let mut additive = emitter.blend == ParticleBlend::Additive;
        let response = toggle(ui, &mut additive);
        if response.changed() {
            emitter.blend = if additive {
                ParticleBlend::Additive
            } else {
                ParticleBlend::Blended
            };
        }
        response
    });
    let tooltip = "The Sun and the sky light it; no shadow falls on it";
    property_row(ui, "Lit", Some(tooltip), |ui| toggle(ui, &mut emitter.lit));
    let row = ("Softness", "How far before a surface it begins to fade");
    wide_field(ui, row, &mut emitter.softness, SOFTNESS_RANGE);
}
