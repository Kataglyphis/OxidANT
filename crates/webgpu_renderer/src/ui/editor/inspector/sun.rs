//! The Sun tab: radiance, colour and the direction from the sun into the scene, then the C++ SHADOWS section.

use egui::Ui;
use glam::Vec3;
use kataglyphis_render_core::sun::{ANGULAR_SIZE_RANGE, DIRECTION_RANGE, RADIANCE_RANGE};

use super::super::{EditorContext, RendererSettings};
use super::traced_occlusion;
use crate::render::shadow_settings::{
    nearest_resolution, ShadowSettings, CASCADE_COUNT, CONTACT_RANGE, MAX_PCF_RADIUS,
    SHADOW_DISTANCE_RANGE, SHADOW_MAP_RESOLUTIONS, SPLIT_LAMBDA_RANGE, STRENGTH_RANGE,
};
use crate::ui::widgets::{
    colour_field, drag_axes, enabled_ui, muted_wrapped, property_row, section_header, toggle,
    FillSlider, Segmented,
};

/// The C++ segment labels: `kShadowMapResolutions`, then the digits of the cascade and radius rows.
const RESOLUTION_LABELS: [&str; 4] = ["512", "1024", "2048", "4096"];
const DIGITS: [&str; 6] = ["0", "1", "2", "3", "4", "5"];
/// What finds the sun's shadows.
const SOURCES: [&str; 2] = ["Maps", "Traced"];

pub(super) fn show(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    let settings = &mut *cx.settings;
    let tooltip = "Turns the sun's light off and on; its values stay";
    property_row(ui, "Shines", Some(tooltip), |ui| {
        let mut on = settings.scene_edits.sun_on();
        let response = toggle(ui, &mut on);
        settings.scene_edits.set_sun_on(on);
        response
    });
    property_row(ui, "Radiance", None, |ui| {
        ui.add(FillSlider::new(&mut settings.light_color_intensity.w, RADIANCE_RANGE).decimals(1))
    });
    property_row(ui, "Color", Some("Click the swatch for the picker"), |ui| {
        colour(ui, settings)
    });
    let tooltip = "Points from the sun into the scene; normalized before use";
    property_row(ui, "Direction", Some(tooltip), |ui| direction(ui, settings));
    let tooltip = "How wide the sun looks, in degrees; a shadow softens with the distance to what casts it, 0 keeps it hard";
    property_row(ui, "Size", Some(tooltip), |ui| {
        ui.add(FillSlider::new(&mut settings.sun_angular_size, ANGULAR_SIZE_RANGE).decimals(2))
    });
    shadows(ui, cx);
    section_header(ui, "LIGHT SHADOWS", Some(&mut cx.settings.shadows.punctual));
    muted_wrapped(
        ui,
        "A 512 px cube for each of the scene's first four point and spot lights, redrawn every frame.",
    );
}

/// The SHADOWS header's switch, then the grid it disables, and what keeps the rays from finding the shadows.
fn shadows(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    let note = traced_occlusion::note(cx.settings, cx.stats);
    let rays = traced_occlusion::hint(cx.settings, cx.stats).is_none();
    let settings = &mut *cx.settings;
    let (shadows, traced) = (
        &mut settings.shadows,
        &mut settings.traced_occlusion.shadows,
    );
    section_header(ui, "SHADOWS", Some(&mut shadows.enabled));
    enabled_ui(ui, shadows.enabled, |ui| {
        enabled_ui(ui, rays, |ui| {
            let tooltip = "The sun's, from the maps below or by rays to its disk; glass, fog and lamps keep their maps";
            property_row(ui, "Shadows", Some(tooltip), |ui| {
                traced_occlusion::pick(ui, &SOURCES, traced)
            });
        });
        maps(ui, shadows);
        filtering(ui, shadows);
        // Its casters are the ones the rays meet.
        enabled_ui(ui, !(rays && *traced), |ui| contact(ui, shadows));
        if let Some(note) = note {
            muted_wrapped(ui, note);
        }
    });
}

/// The cascades' size and number, and the filter over them.
fn maps(ui: &mut Ui, shadows: &mut ShadowSettings) {
    let tooltip = "Texels per side of each cascade's map";
    property_row(ui, "Resolution", Some(tooltip), |ui| {
        // The size the renderer draws; an unlisted value is written over only by a click.
        let drawn = nearest_resolution(shadows.resolution);
        let mut index = SHADOW_MAP_RESOLUTIONS
            .iter()
            .position(|texels| *texels == drawn)
            .unwrap_or(2);
        let response = Segmented::new(&RESOLUTION_LABELS).show(ui, &mut index);
        if response.changed() {
            shadows.resolution = SHADOW_MAP_RESOLUTIONS[index];
        }
        response
    });
    let tooltip = "Shadow maps along the view; more keep near shadows sharp";
    property_row(ui, "Cascades", Some(tooltip), |ui| {
        let mut index = (shadows.cascade_count as usize).clamp(1, CASCADE_COUNT) - 1;
        let response = Segmented::new(&DIGITS[1..=CASCADE_COUNT]).show(ui, &mut index);
        shadows.cascade_count = index as u32 + 1;
        response
    });
    let tooltip = "Filter taps on each side: the least an edge is softened; the sun's size softens it further";
    property_row(ui, "PCF radius", Some(tooltip), |ui| {
        let mut index = shadows.pcf_radius.min(MAX_PCF_RADIUS) as usize;
        let labels = &DIGITS[..=MAX_PCF_RADIUS as usize];
        let response = Segmented::new(labels).show(ui, &mut index);
        shadows.pcf_radius = index as u32;
        response
    });
    let tooltip = "Widens an edge with the distance to what casts it, by the sun's size; off, the PCF radius alone softens it";
    property_row(ui, "Soft edges", Some(tooltip), |ui| {
        toggle(ui, &mut shadows.soft_edges)
    });
}

/// Strength, the logarithmic distance and the split lambda, the C++ sliders.
fn filtering(ui: &mut Ui, shadows: &mut ShadowSettings) {
    let tooltip = "How dark shadowed areas get: 0 leaves them lit, 1 makes them black";
    property_row(ui, "Strength", Some(tooltip), |ui| {
        ui.add(FillSlider::new(&mut shadows.strength, STRENGTH_RANGE).decimals(2))
    });
    let tooltip = "How far from the camera the cascades reach";
    property_row(ui, "Distance", Some(tooltip), |ui| {
        let slider = FillSlider::new(&mut shadows.distance, SHADOW_DISTANCE_RANGE)
            .logarithmic(true)
            .decimals(0);
        ui.add(slider)
    });
    let tooltip = "0 splits the cascades evenly, 1 logarithmically";
    property_row(ui, "Split lambda", Some(tooltip), |ui| {
        ui.add(FillSlider::new(&mut shadows.split_lambda, SPLIT_LAMBDA_RANGE).decimals(2))
    });
}

fn contact(ui: &mut Ui, shadows: &mut ShadowSettings) {
    let tooltip = "Shadows where things touch, from the depth: how far off a caster may stand, in scene units; 0 draws none";
    property_row(ui, "Contact", Some(tooltip), |ui| {
        ui.add(FillSlider::new(&mut shadows.contact, CONTACT_RANGE).decimals(2))
    });
}

fn colour(ui: &mut Ui, settings: &mut RendererSettings) -> egui::Response {
    let mut rgb = settings.light_color_intensity.truncate().to_array();
    let response = colour_field(ui, &mut rgb);
    if response.changed() {
        let w = settings.light_color_intensity.w;
        settings.light_color_intensity = Vec3::from_array(rgb).extend(w);
    }
    response
}

/// The renderer stores the way towards the light; the C++ field shows the way the light travels.
fn direction(ui: &mut Ui, settings: &mut RendererSettings) -> egui::Response {
    let towards = settings.light_dir_ambient.truncate();
    let mut from_sun = (-towards).to_array();
    let response = drag_axes(ui, &mut from_sun, 0.005, DIRECTION_RANGE, 2, "");
    if response.changed() {
        let travel = Vec3::from_array(from_sun);
        // A zero vector has no direction; the C++ engine falls back to straight down.
        let travel = if travel.length_squared() < 1e-12 {
            Vec3::NEG_Y
        } else {
            travel
        };
        settings.light_dir_ambient = (-travel).extend(settings.light_dir_ambient.w);
    }
    response
}
