//! The Sky tab: the C++ SKYBOX section, the image-based light the sky gives the scene, then the C++ FOG and CLOUDS sections.

use egui::Ui;
use kataglyphis_render_core::atmosphere::{AtmosphereSettings, DISTANCE_RANGE, HAZE_RANGE};
use kataglyphis_render_core::sun::AMBIENT_RANGE;

use super::super::EditorContext;
use super::{clouds, fog};
use crate::ui::widgets::{
    caption_line, enabled_ui, muted_wrapped, property_row, section_header, toggle, FillSlider,
    Segmented,
};

/// The Sky row's segments: the loaded cube map, or the sky computed from the Sun and the air.
const SKIES: [&str; 2] = ["Photo", "Atmosphere"];

pub(super) fn show(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    caption_line(ui, "SKYBOX", Some(&mut cx.settings.skybox_enabled));
    enabled_ui(ui, cx.settings.skybox_enabled, |ui| {
        sky(ui, &mut cx.settings.atmosphere)
    });
    if !cx.stats.cubemap && !cx.settings.atmosphere.enabled {
        muted_wrapped(ui, "No cube map loaded, so the procedural sky stands in.");
    }
    section_header(ui, "ENVIRONMENT", None);
    let ambient = &mut cx.settings.light_dir_ambient.w;
    property_row(
        ui,
        "Ambient",
        Some("How strongly the sky lights the scene"),
        |ui| ui.add(FillSlider::new(ambient, AMBIENT_RANGE).decimals(2)),
    );
    property_row(
        ui,
        "Occluded",
        Some("The sky lights a place only as far as the scene lets it see the sky; baked once per scene"),
        |ui| toggle(ui, &mut cx.settings.sky_visibility),
    );
    fog::show(ui, &mut cx.settings.fog);
    clouds::show(ui, &mut cx.settings.clouds);
}

fn sky(ui: &mut Ui, atmosphere: &mut AtmosphereSettings) {
    let tooltip = "Atmosphere computes the sky from the sun's height and the air; it dims and reddens a low sun";
    property_row(ui, "Sky", Some(tooltip), |ui| {
        let mut picked = usize::from(atmosphere.enabled);
        if Segmented::new(&SKIES).show(ui, &mut picked).changed() {
            atmosphere.enabled = picked == 1;
        }
    });
    let tooltip = "Dust and water in the air, as a multiple of a clear day's";
    enabled_ui(ui, atmosphere.enabled, |ui| {
        property_row(ui, "Haze", Some(tooltip), |ui| {
            ui.add(FillSlider::new(&mut atmosphere.haze, HAZE_RANGE).decimals(2))
        });
        let tooltip = "How many kilometres of air the scene's size stands for: it dims and blues what is far away";
        property_row(ui, "Distance", Some(tooltip), |ui| {
            ui.add(
                FillSlider::new(&mut atmosphere.distance, DISTANCE_RANGE)
                    .decimals(1)
                    .suffix(" km"),
            )
        });
    });
}
