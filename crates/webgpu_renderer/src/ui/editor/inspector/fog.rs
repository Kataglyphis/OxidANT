//! The Sky tab's FOG section, with the C++ editor's rows.

use egui::Ui;
use kataglyphis_render_core::fog::{FogSettings, DENSITY_RANGE, GLOW_RANGE, HEIGHT_RANGE};

use crate::ui::widgets::{enabled_ui, property_row, section_header, FillSlider};

pub(super) fn show(ui: &mut Ui, fog: &mut FogSettings) {
    section_header(ui, "FOG", Some(&mut fog.enabled));
    let enabled = fog.enabled;
    enabled_ui(ui, enabled, |ui| {
        let tooltip = "The share of what stands as far away as the scene is large that the fog hides at the ground";
        property_row(ui, "Density", Some(tooltip), |ui| {
            ui.add(FillSlider::new(&mut fog.density, DENSITY_RANGE).decimals(2))
        });
        let tooltip = "How high the fog reaches before it thins out, in sizes of the scene";
        property_row(ui, "Height", Some(tooltip), |ui| {
            ui.add(FillSlider::new(&mut fog.height, HEIGHT_RANGE).decimals(2))
        });
        let tooltip = "How much brighter the fog is towards the sun than away from it";
        property_row(ui, "Glow", Some(tooltip), |ui| {
            ui.add(FillSlider::new(&mut fog.glow, GLOW_RANGE).decimals(2))
        });
    });
}
