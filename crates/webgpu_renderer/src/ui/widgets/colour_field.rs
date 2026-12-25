//! A linear colour: its hex in a field, and the swatch that opens egui's picker.

use egui::{pos2, vec2, Align2, Response, Sense, TextStyle, Ui};

use super::{frame_fill, frame_height};
use crate::ui::palette as pal;
use crate::ui::theme;

/// `rgb` across the value column; changed by the swatch alone.
pub fn colour_field(ui: &mut Ui, rgb: &mut [f32; 3]) -> Response {
    let side = frame_height(ui);
    let field = vec2(
        (ui.available_width() - side - ui.spacing().item_spacing.x).max(0.0),
        side,
    );
    let (rect, _) = ui.allocate_exact_size(field, Sense::hover());
    ui.painter().rect_filled(rect, 0.0, frame_fill(ui));
    let [r, g, b] = rgb.map(byte);
    let text_pos = pos2(rect.left() + theme::FRAME_PADDING.x, rect.center().y);
    let font = TextStyle::Body.resolve(ui.style());
    let hex = format!("#{r:02X}{g:02X}{b:02X}");
    ui.painter()
        .text(text_pos, Align2::LEFT_CENTER, hex, font, pal::TEXT);
    ui.spacing_mut().interact_size = vec2(side, side);
    egui::color_picker::color_edit_button_rgb(ui, rgb)
}

/// ImGui's hex: the float scaled to a byte, no transfer curve.
fn byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}
