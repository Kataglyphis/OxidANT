//! The phone's editor: one menu in the bar, and the docks as a sheet over the scene that the menu opens.

use egui::{vec2, Area, Frame, Id, Margin, MenuBar, Order, Rect, RichText, ScrollArea, Ui};

use super::docks::{self, Side};
use super::layout;
use super::menu_bar::{self, bar_height};
use super::{inspector, outliner, profiler, Editor, EditorContext};
use crate::ui::icons::{self, StudioIcon};
use crate::ui::palette as pal;
use crate::ui::theme;
use crate::ui::widgets::line_height;

/// The dock a compact editor shows over the scene; the scene itself keeps the whole room between the bars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    /// The outliner and the library.
    Scene,
    Inspector,
    Profiler,
}

impl Sheet {
    /// The menu's order, the docks' C++ order.
    pub const ALL: [Self; 3] = [Self::Scene, Self::Inspector, Self::Profiler];

    pub fn label(self) -> &'static str {
        match self {
            Self::Scene => "Scene",
            Self::Inspector => "Inspector",
            Self::Profiler => "Profiler",
        }
    }
}

/// The bar: a menu icon and one Menu holding the sheets and the four C++ menus, the frame rate where it fits.
pub(super) fn menu_bar(ui: &mut Ui, editor: &mut Editor, cx: &mut EditorContext<'_>) {
    let margin = Margin::symmetric(theme::WINDOW_PADDING.x as i8, 0);
    docks::panel(ui, "studio_menu", Side::Top, bar_height(ui), margin, |ui| {
        let bar = ui.max_rect();
        let right = ui
            .horizontal_centered(|ui| {
                icons::icon_text(ui, StudioIcon::Menu, line_height(ui), pal::TEXT_MUTED);
                MenuBar::new()
                    .style(menu_bar::bar_style)
                    .ui(ui, |ui| {
                        let menu = ui.menu_button("Menu", |ui| menu(ui, editor, cx));
                        editor.menu_height = menu.response.rect.height();
                        menu.response.rect.right()
                    })
                    .inner
            })
            .inner;
        menu_bar::frame_rate(ui, bar, right, cx);
    });
}

fn menu(ui: &mut Ui, editor: &mut Editor, cx: &mut EditorContext<'_>) {
    for sheet in Sheet::ALL {
        let open = editor.sheet == Some(sheet);
        if ui.selectable_label(open, sheet.label()).clicked() {
            editor.sheet = (!open).then_some(sheet);
            ui.close();
        }
    }
    ui.separator();
    ui.menu_button("File", |ui| {
        menu_bar::file_menu(ui, cx, &mut editor.actions)
    });
    ui.menu_button("Edit", |ui| {
        menu_bar::edit_menu(ui, cx, &mut editor.actions)
    });
    ui.menu_button("View", |ui| menu_bar::view_menu(ui, editor));
    ui.menu_button("Render", |ui| menu_bar::render_menu(ui, cx));
    ui.menu_button("Help", |ui| menu_bar::help_menu(ui, editor));
}

/// The open sheet over the scene's left part, on an area of its own so a finger on it never turns the camera.
pub(super) fn sheet(ui: &Ui, editor: &mut Editor, cx: &mut EditorContext<'_>, scene: Rect) {
    let Some(sheet) = editor.sheet else {
        return;
    };
    let rect = layout::sheet_rect(scene, ui.ctx().pixels_per_point());
    let padding = theme::WINDOW_PADDING;
    let inner = rect.shrink2(padding).size().max(vec2(0.0, 0.0));
    Area::new(Id::unique("studio_sheet"))
        .order(Order::Middle)
        .fixed_pos(rect.min)
        .constrain(false)
        // At once, as a dock shows; a fade let the scene through for its first frames.
        .fade_in(false)
        .show(ui.ctx(), |ui| {
            ui.set_clip_rect(rect);
            Frame::NONE
                .fill(pal::PANEL)
                .inner_margin(Margin::symmetric(padding.x as i8, padding.y as i8))
                .show(ui, |ui| {
                    ui.set_min_size(inner);
                    ui.set_max_size(inner);
                    header(ui, editor, sheet);
                    match sheet {
                        Sheet::Scene => {
                            ScrollArea::vertical()
                                .id_salt("sheet_scene")
                                .show(ui, |ui| outliner::show(ui, editor, cx));
                        }
                        Sheet::Inspector => inspector::show(ui, editor, cx),
                        Sheet::Profiler => profiler::show(ui, editor, cx),
                    }
                });
            let edge = Rect::from_min_max(
                egui::pos2(rect.right() - theme::hairline(ui), rect.top()),
                rect.max,
            );
            ui.painter().rect_filled(edge, 0.0, pal::BORDER);
        });
}

/// The sheet's title and the button that closes it.
fn header(ui: &mut Ui, editor: &mut Editor, sheet: Sheet) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(sheet.label()).color(pal::TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icons::icon_button(ui, StudioIcon::Close, "Close").clicked() {
                editor.sheet = None;
            }
        });
    });
}
