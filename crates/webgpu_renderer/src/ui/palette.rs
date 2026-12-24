//! The Studio Pro palette: the Kataglyphis brand's dark colours, the same bytes as BeschleunigerBallett's `KataglyphisImGuiStyle.ixx`.

use egui::Color32;

// The brand's roles (DocumANTation's `style/brand.json`); a test holds them to `web/brand.css`.
pub const BASE: Color32 = Color32::from_rgb(13, 20, 16);
pub const PANEL: Color32 = Color32::from_rgb(21, 29, 24);
pub const FRAME: Color32 = Color32::from_rgb(29, 45, 37);
pub const BORDER: Color32 = Color32::from_rgb(43, 59, 51);
pub const TEXT: Color32 = Color32::from_rgb(231, 239, 233);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(184, 203, 192);
/// Selection and live values only.
pub const ACCENT: Color32 = Color32::from_rgb(106, 240, 173);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(154, 246, 200);
pub const ACCENT_ACTIVE: Color32 = Color32::from_rgb(42, 212, 136);
pub const WARNING: Color32 = Color32::from_rgb(251, 191, 36);
pub const DANGER: Color32 = Color32::from_rgb(248, 113, 113);
pub const LINK: Color32 = Color32::from_rgb(34, 211, 238);

// The steps an editor needs between the roles, mixed from them so they move with the brand.
pub const POPUP: Color32 = mix(PANEL, FRAME, 50);
pub const BORDER_LIGHT: Color32 = mix(FRAME, BORDER, 40);
pub const FRAME_HOVER: Color32 = mix(FRAME, BORDER, 50);
pub const RAISED: Color32 = mix(FRAME, BORDER, 65);
pub const FRAME_ACTIVE: Color32 = BORDER;
pub const RAISED_HOVER: Color32 = mix(BORDER, TEXT_MUTED, 6);
pub const RAISED_ACTIVE: Color32 = mix(BORDER, TEXT_MUTED, 12);
pub const SWITCH_HOVER: Color32 = mix(BORDER, TEXT_MUTED, 20);
pub const GRAB: Color32 = mix(BORDER, TEXT_MUTED, 35);
pub const TEXT_DISABLED: Color32 = mix(BORDER, TEXT_MUTED, 65);
pub const SCROLLBAR: Color32 = mix(BORDER, TEXT_MUTED, 5);
pub const SCROLLBAR_HOVER: Color32 = mix(BORDER, TEXT_MUTED, 15);
pub const SCROLLBAR_ACTIVE: Color32 = mix(BORDER, TEXT_MUTED, 25);

pub const AXIS_X: Color32 = Color32::from_rgb(232, 92, 100);
pub const AXIS_Y: Color32 = Color32::from_rgb(138, 196, 88);
pub const AXIS_Z: Color32 = Color32::from_rgb(90, 148, 236);

/// `percent` of the way from one colour to the other, in whole bytes like the C++ `studioMix`.
const fn mix(from: Color32, to: Color32, percent: u32) -> Color32 {
    const fn step(from: u8, to: u8, percent: u32) -> u8 {
        ((from as u32 * (100 - percent) + to as u32 * percent + 50) / 100) as u8
    }
    Color32::from_rgb(
        step(from.r(), to.r(), percent),
        step(from.g(), to.g(), percent),
        step(from.b(), to.b(), percent),
    )
}

/// `color` at `alpha` in 0..=1, like the C++ `studioWithAlpha`.
pub fn with_alpha(color: Color32, alpha: f32) -> Color32 {
    let [r, g, b, _] = color.to_array();
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page's own copy of the family's sheet, which the shared-config gate holds to the hub's.
    const SHEET: &str = include_str!("../../web/brand.css");

    /// The dark half of `--<token>: light-dark(light, dark);`, or a plain token's value.
    fn brand(token: &str) -> [u8; 3] {
        let value = SHEET
            .split_once(&format!("--{token}: "))
            .and_then(|(_, rest)| rest.split_once(';'))
            .unwrap_or_else(|| panic!("brand.css has no --{token}"))
            .0;
        let hex = value.rsplit('#').next().expect("a hex colour");
        let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).expect("two hex digits");
        [byte(0), byte(2), byte(4)]
    }

    #[test]
    fn the_roles_are_the_brands() {
        for (token, color) in [
            ("kg-page", BASE),
            ("kg-panel", PANEL),
            ("kg-tint", FRAME),
            ("kg-line", BORDER),
            ("kg-text", TEXT),
            ("kg-text-muted", TEXT_MUTED),
            ("kg-accent", ACCENT),
            ("kg-accent-hover", ACCENT_HOVER),
            ("brand-accent-strong", ACCENT_ACTIVE),
            ("kg-warning", WARNING),
            ("kg-danger", DANGER),
            ("kg-link", LINK),
        ] {
            let [r, g, b] = brand(token);
            assert_eq!(color, Color32::from_rgb(r, g, b), "--{token}");
        }
    }

    #[test]
    fn the_steps_keep_the_cpp_bytes() {
        for (step, bytes) in [
            (POPUP, [25, 37, 31]),
            (BORDER_LIGHT, [35, 51, 43]),
            (FRAME_HOVER, [36, 52, 44]),
            (RAISED, [38, 54, 46]),
            (RAISED_HOVER, [51, 68, 59]),
            (RAISED_ACTIVE, [60, 76, 68]),
            (SWITCH_HOVER, [71, 88, 79]),
            (GRAB, [92, 109, 100]),
            (TEXT_DISABLED, [135, 153, 143]),
            (SCROLLBAR, [50, 66, 58]),
            (SCROLLBAR_HOVER, [64, 81, 72]),
            (SCROLLBAR_ACTIVE, [78, 95, 86]),
        ] {
            let [r, g, b, _] = step.to_array();
            assert_eq!([r, g, b], bytes);
        }
    }

    #[test]
    fn with_alpha_keeps_the_colour_and_sets_the_opacity() {
        assert_eq!(
            with_alpha(ACCENT, 0.35),
            Color32::from_rgba_unmultiplied(106, 240, 173, 89)
        );
        assert_eq!(with_alpha(TEXT, 2.0).a(), 255);
        assert_eq!(with_alpha(TEXT, -1.0).a(), 0);
    }
}
