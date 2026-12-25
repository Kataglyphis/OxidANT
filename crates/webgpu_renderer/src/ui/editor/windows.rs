//! The floating windows: the About modal, egui's style editor and its inspection window.

use egui::{vec2, Button, Color32, Context, Frame, Id, Modal, RichText, Theme, Ui, Window};

use super::status_bar::BUILD;
use super::{Editor, EditorContext, BRAND};
use crate::ui::fonts;
use crate::ui::icons::{self, StudioIcon};
use crate::ui::palette as pal;
use crate::ui::widgets::{frame_height, line_height, muted};

/// The egui this crate builds against; a test holds it to the manifest.
pub(super) const EGUI_VERSION: &str = "0.38";
const REPOSITORY: &str = "https://github.com/Kataglyphis/BeschleunigerBallett";
/// The C++ ModalWindowDimBg, black at 55 %.
const MODAL_DIM: Color32 = Color32::from_black_alpha(140);

pub(super) fn show(ctx: &Context, editor: &mut Editor, cx: &EditorContext<'_>) {
    let font = line_height_of(ctx);
    // The C++ WindowBg; without it egui gives a window the menus' fill.
    let frame = Frame::window(&ctx.style_of(Theme::Dark)).fill(pal::PANEL);
    Window::new("Style editor")
        .frame(frame)
        .open(&mut editor.windows.style)
        .default_size(vec2(font * 30.0, font * 40.0))
        .show(ctx, |ui| ctx.style_ui(ui, Theme::Dark));
    Window::new("egui inspection")
        .frame(frame)
        .open(&mut editor.windows.inspection)
        .show(ctx, |ui| ctx.inspection_ui(ui));
    if editor.windows.about {
        let id = Id::unique("studio_about");
        // ImGui shows a modal at once; egui would fade it in over a few frames.
        let modal = Modal::new(id)
            .area(Modal::default_area(id).fade_in(false))
            .backdrop_color(MODAL_DIM)
            .show(ctx, |ui| about(ui, cx));
        if modal.inner || modal.should_close() {
            editor.windows.about = false;
        }
    }
}

fn line_height_of(ctx: &Context) -> f32 {
    ctx.fonts_mut(|f| f.row_height(&fonts::body_font()))
}

/// The C++ About: accent cube, name and line, the facts, the link, Close; true when Close was clicked.
fn about(ui: &mut Ui, cx: &EditorContext<'_>) -> bool {
    let font = line_height(ui);
    ui.horizontal(|ui| {
        icons::icon_text(ui, StudioIcon::Cube, font * 2.4, pal::ACCENT);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(BRAND)
                    .font(fonts::title_font())
                    .color(pal::TEXT),
            );
            muted(ui, "A WebGPU graphics engine playground");
        });
    });
    ui.add_space(ui.spacing().item_spacing.y);
    facts(ui, cx, font);
    if let Some(credit) = cx.scene.credit {
        scene_credit(ui, credit, font);
    }
    ui.add_space(ui.spacing().item_spacing.y);
    ui.hyperlink_to("github.com/Kataglyphis/BeschleunigerBallett", REPOSITORY);
    ui.add_space(ui.spacing().item_spacing.y);
    ui.add_sized(vec2(font * 8.0, frame_height(ui)), Button::new("Close"))
        .clicked()
}

/// The loaded scene's credit under the facts, wrapped at the value column, as CC BY asks.
fn scene_credit(ui: &mut Ui, credit: &str, font: f32) {
    ui.add_space(ui.spacing().item_spacing.y);
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(font * 6.5, font), egui::Sense::hover());
        let body = egui::TextStyle::Body.resolve(ui.style());
        let anchor = egui::Align2::LEFT_CENTER;
        ui.painter()
            .text(rect.left_center(), anchor, "Scene", body, pal::TEXT_MUTED);
        ui.vertical(|ui| {
            ui.set_max_width(font * 22.0);
            ui.add(egui::Label::new(RichText::new(credit).color(pal::TEXT)).wrap());
        });
    });
}

/// The C++ About rows: a muted name in a 6.5-line column, then the value, one text line each.
fn facts(ui: &mut Ui, cx: &EditorContext<'_>, font: f32) {
    // OxidANT's version: the C++ About's Version row is BeschleunigerBallett's, which this build does not have.
    let rows = [
        ("OxidANT", env!("CARGO_PKG_VERSION").to_owned()),
        ("Build", BUILD.to_owned()),
        ("GPU", cx.device.name.clone()),
        ("API", cx.device.api.clone()),
        ("egui", EGUI_VERSION.to_owned()),
        (
            "Fonts",
            "Roboto Medium (Apache-2.0), Cousine (OFL-1.1)".to_owned(),
        ),
    ];
    let body = egui::TextStyle::Body.resolve(ui.style());
    ui.scope(|ui| {
        // Text rows, not frames: the C++ rows are a line apart.
        ui.spacing_mut().interact_size.y = font;
        for (name, value) in rows {
            ui.horizontal(|ui| {
                let (rect, _) =
                    ui.allocate_exact_size(vec2(font * 6.5, font), egui::Sense::hover());
                let anchor = egui::Align2::LEFT_CENTER;
                ui.painter().text(
                    rect.left_center(),
                    anchor,
                    name,
                    body.clone(),
                    pal::TEXT_MUTED,
                );
                ui.label(RichText::new(value).color(pal::TEXT));
            });
        }
    });
}
