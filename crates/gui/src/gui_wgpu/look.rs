//! The overlay in the Kataglyphis look: the brand's dark colours and square corners.

use egui::style::Selection;
use egui::{Color32, Context, CornerRadius, Stroke, Theme, ThemePreference, Visuals};

const PANEL: Color32 = Color32::from_rgb(21, 29, 24);
const FRAME: Color32 = Color32::from_rgb(29, 45, 37);
pub(crate) const BORDER: Color32 = Color32::from_rgb(43, 59, 51);
const TEXT: Color32 = Color32::from_rgb(231, 239, 233);
pub(crate) const ACCENT: Color32 = Color32::from_rgb(106, 240, 173);

/// Pins the dark theme, so an OS in light mode cannot swap the look out.
pub(crate) fn install(ctx: &Context) {
    ctx.set_theme(ThemePreference::Dark);
    ctx.set_visuals_of(Theme::Dark, visuals());
}

fn visuals() -> Visuals {
    let mut visuals = Visuals::dark();
    visuals.window_fill = PANEL;
    visuals.panel_fill = PANEL;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;
    visuals.selection = Selection {
        bg_fill: ACCENT.gamma_multiply(0.35),
        stroke: Stroke::new(1.0, TEXT),
    };
    let widgets = &mut visuals.widgets;
    for (widget, fill) in [
        (&mut widgets.noninteractive, PANEL),
        (&mut widgets.inactive, FRAME),
        (&mut widgets.hovered, BORDER),
        (&mut widgets.active, BORDER),
        (&mut widgets.open, FRAME),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(1.0, BORDER);
        widget.fg_stroke = Stroke::new(1.0, TEXT);
        widget.corner_radius = CornerRadius::ZERO;
    }
    // The pointer's answer, as the brand's buttons give it.
    visuals.widgets.hovered.bg_stroke.color = ACCENT;
    visuals
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The family's sheet, which the shared-config gate holds to the hub's.
    const SHEET: &str = include_str!("../../../webgpu_renderer/web/brand.css");

    #[test]
    fn the_colours_are_the_brands_dark_ones() {
        for (role, color) in [
            ("panel", PANEL),
            ("tint", FRAME),
            ("line", BORDER),
            ("text", TEXT),
            ("accent", ACCENT),
        ] {
            let [r, g, b, _] = color.to_array();
            let dark = format!(", #{r:02x}{g:02x}{b:02x});");
            let token = format!("--kg-{role}: light-dark(");
            let line = SHEET.lines().find(|line| line.contains(&token));
            let line = line.unwrap_or_else(|| panic!("brand.css has no {token}"));
            assert!(line.ends_with(&dark), "{line} is not {dark}");
        }
    }

    #[test]
    fn the_overlay_stays_dark_and_square() {
        let ctx = Context::default();
        install(&ctx);
        assert_eq!(ctx.options(|o| o.theme_preference), ThemePreference::Dark);
        let visuals = ctx.style_of(Theme::Dark).visuals.clone();
        assert_eq!(visuals.window_fill, PANEL);
        assert_eq!(visuals.selection.bg_fill, ACCENT.gamma_multiply(0.35));
        let widgets = &visuals.widgets;
        for corner in [
            visuals.window_corner_radius,
            visuals.menu_corner_radius,
            widgets.noninteractive.corner_radius,
            widgets.inactive.corner_radius,
            widgets.hovered.corner_radius,
            widgets.active.corner_radius,
            widgets.open.corner_radius,
        ] {
            assert_eq!(corner, CornerRadius::ZERO);
        }
    }
}
