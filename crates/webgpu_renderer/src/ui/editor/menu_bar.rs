//! The C++ main menu bar: brand, File/Edit/View/Render/Help, a centred renderer switch and the frame rate.

use egui::containers::menu::{menu_style, MenuConfig};
use egui::{
    pos2, vec2, Align2, Button, Checkbox, Margin, MenuBar, Rect, Style, TextStyle, Ui, UiBuilder,
};

use super::docks::{self, Side};
use super::render_mode::mode_switch;
use super::{Editor, EditorAction, EditorContext, SceneObject, BRAND, FRAME_RATE_WINDOW};
use crate::render::forward::RasterPath;
use crate::render::tracer::RenderMode;
use crate::ui::icons::{self, StudioIcon};
use crate::ui::palette as pal;
use crate::ui::theme;
use crate::ui::widgets::{frame_height, galley, line_height, Segmented};

/// The C++ bar is three points taller than a frame above and below, so the switch sits in it with a margin.
const BAR_EXTRA: f32 = 3.0;
/// The C++ View › UI scale steps.
pub(super) const UI_SCALES: [(f32, &str); 5] = [
    (0.85, "85 %"),
    (1.0, "100 %"),
    (1.15, "115 %"),
    (1.3, "130 %"),
    (1.5, "150 %"),
];
/// [`RenderMode::ALL`]'s labels; the traced modes run as a compute-shader BVH tracer, so WebGPU has all three.
pub(super) const RENDER_MODES: [&str; 3] = ["Raster", "Ray traced", "Path traced"];

pub(super) fn bar_height(ui: &Ui) -> f32 {
    frame_height(ui) + 2.0 * BAR_EXTRA
}

pub(super) fn show(ui: &mut Ui, editor: &mut Editor, cx: &mut EditorContext<'_>) {
    let margin = Margin::symmetric(theme::WINDOW_PADDING.x as i8, 0);
    docks::panel(ui, "studio_menu", Side::Top, bar_height(ui), margin, |ui| {
        let bar = ui.max_rect();
        let menus_right = ui
            .horizontal_centered(|ui| {
                brand(ui);
                // The bar claims the whole width, so the last menu's edge is where the menus end.
                bar_of_menus().ui(ui, |ui| menus(ui, editor, cx)).inner
            })
            .inner;
        let switch_right = renderer_switch(ui, bar, menus_right, cx);
        frame_rate(ui, bar, switch_right.unwrap_or(menus_right), cx);
    });
}

/// A menu bar whose titles and entries wear the C++ colours.
pub(super) fn bar_of_menus() -> MenuBar {
    MenuBar::new()
        .style(bar_style)
        .config(MenuConfig::new().style(entry_style))
}

/// egui's menu style in the C++ Header colours, a shortcut in the disabled text's.
fn entry_style(style: &mut Style) {
    menu_style(style);
    style.visuals.weak_text_color = Some(pal::TEXT_DISABLED);
    style.visuals.widgets.hovered.weak_bg_fill = pal::RAISED_HOVER;
    style.visuals.widgets.active.weak_bg_fill = pal::RAISED_ACTIVE;
}

/// The C++ spacing of the bar: labels 16 points apart.
fn bar_style(style: &mut Style) {
    entry_style(style);
    style.spacing.button_padding = vec2(4.0, 0.0);
    style.spacing.item_spacing.x = 8.0;
}

/// The neutral brand mark, the name and a divider; mint is for selection and live values.
fn brand(ui: &mut Ui) {
    let size = line_height(ui);
    icons::icon_text(ui, StudioIcon::Cube, size, pal::TEXT_MUTED);
    ui.label(egui::RichText::new(BRAND).color(pal::TEXT));
    let (rect, _) = ui.allocate_exact_size(vec2(theme::hairline(ui), size), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, pal::BORDER);
}

/// File, Edit, View, Render and Help; returns the right edge of the last.
fn menus(ui: &mut Ui, editor: &mut Editor, cx: &mut EditorContext<'_>) -> f32 {
    ui.menu_button("File", |ui| file_menu(ui, cx, &mut editor.actions));
    ui.menu_button("Edit", |ui| edit_menu(ui, cx, &mut editor.actions));
    ui.menu_button("View", |ui| view_menu(ui, editor));
    ui.menu_button("Render", |ui| render_menu(ui, cx));
    let help = ui.menu_button("Help", |ui| help_menu(ui, editor));
    help.response.rect.right()
}

pub(super) fn help_menu(ui: &mut Ui, editor: &mut Editor) {
    if ui.button("Key bindings").clicked() {
        editor.select(SceneObject::Camera);
    }
    if ui.button("About").clicked() {
        editor.show_about();
    }
}

pub(super) fn file_menu(ui: &mut Ui, cx: &EditorContext<'_>, actions: &mut Vec<EditorAction>) {
    let reload = ui
        .add_enabled(
            cx.caps.hot_reload,
            Button::new("Reload shaders").shortcut_text("F5"),
        )
        .on_disabled_hover_text("Needs the native viewer");
    if reload.clicked() {
        actions.push(EditorAction::ReloadShaders);
    }
    ui.separator();
    let quit = ui
        .add_enabled(cx.caps.quit, Button::new("Quit").shortcut_text("Esc"))
        .on_disabled_hover_text("A browser tab cannot quit");
    if quit.clicked() {
        actions.push(EditorAction::Quit);
    }
}

pub(super) fn edit_menu(ui: &mut Ui, cx: &EditorContext<'_>, actions: &mut Vec<EditorAction>) {
    let steps = [
        ("Undo", "Ctrl+Z", cx.scene.can_undo, EditorAction::Undo),
        ("Redo", "Ctrl+Y", cx.scene.can_redo, EditorAction::Redo),
    ];
    for (name, keys, there, action) in steps {
        let row = Button::new(name).shortcut_text(keys);
        if ui.add_enabled(there, row).clicked() {
            actions.push(action);
        }
    }
}

pub(super) fn view_menu(ui: &mut Ui, editor: &mut Editor) {
    ui.checkbox(&mut editor.prefs.show_scene, "Scene");
    ui.checkbox(&mut editor.prefs.show_inspector, "Inspector");
    ui.checkbox(&mut editor.prefs.show_profiler, "Profiler");
    if ui
        .add(Button::new("Hide editor").shortcut_text("F1"))
        .clicked()
    {
        editor.visible = false;
    }
    ui.separator();
    ui.menu_button("UI scale", |ui| {
        let zoom = ui.ctx().zoom_factor();
        for (scale, label) in UI_SCALES {
            if option(ui, true, (zoom - scale).abs() < 0.01, label) {
                ui.ctx().set_zoom_factor(scale);
            }
        }
    });
    if ui.button("Reset layout").clicked() {
        editor.reset_layout(ui.ctx());
    }
    if ui
        .button("Save as my defaults")
        .on_hover_text("The next start takes every setting and the layout as they are now")
        .clicked()
    {
        editor.actions.push(EditorAction::SavePreferences);
    }
    if ui
        .button("Forget my defaults")
        .on_hover_text("The next start takes the program's own settings again")
        .clicked()
    {
        editor.actions.push(EditorAction::ForgetPreferences);
    }
    if ui
        .button("Frame scene")
        .on_hover_text("Back to the scene's start view: its active camera, else its bounds")
        .clicked()
    {
        editor.actions.push(EditorAction::FrameScene);
    }
    ui.separator();
    ui.checkbox(&mut editor.windows.style, "Style editor");
    ui.checkbox(&mut editor.windows.inspection, "egui inspection");
}

/// One of several options, ticked like the C++ entry, true when clicked; egui's own radio button is round.
fn option(ui: &mut Ui, enabled: bool, mut current: bool, label: &str) -> bool {
    ui.add_enabled(enabled, Checkbox::new(&mut current, label))
        .clicked()
}

/// The C++ Render menu, its tick on the drawn mode; the raster path applies while the frame rasters.
pub(super) fn render_menu(ui: &mut Ui, cx: &mut EditorContext<'_>) {
    for (mode, label) in RenderMode::ALL.into_iter().zip(RENDER_MODES) {
        if option(ui, true, cx.stats.drawn_mode == mode, label) {
            cx.settings.render_mode = mode;
        }
    }
    ui.separator();
    let rasters = cx.stats.drawn_mode == RenderMode::Raster;
    let settings = &mut *cx.settings;
    for path in RasterPath::ALL {
        if option(ui, rasters, settings.raster_path == path, path.label()) {
            settings.raster_path = path;
        }
    }
    ui.separator();
    ui.checkbox(&mut settings.frustum_culling, "Frustum culling");
    ui.add_enabled(cx.caps.vsync, Checkbox::new(&mut settings.vsync, "VSync"))
        .on_disabled_hover_text("A browser presents in step with the display");
}

/// The centred mode switch, dropped when it would touch the menus; returns its right edge.
fn renderer_switch(
    ui: &mut Ui,
    bar: Rect,
    menus_right: f32,
    cx: &mut EditorContext<'_>,
) -> Option<f32> {
    let segmented = Segmented::new(&RENDER_MODES);
    let font = TextStyle::Body.resolve(ui.style());
    let widest = RENDER_MODES
        .iter()
        .map(|label| galley(ui, *label, font.clone(), pal::TEXT).size().x)
        .fold(0.0, f32::max);
    let width = ((widest + theme::FRAME_PADDING.x * 3.0) * RENDER_MODES.len() as f32).round();
    let left = (bar.center().x - width * 0.5).round();
    if left <= menus_right + ui.spacing().item_spacing.x {
        return None;
    }
    let height = frame_height(ui);
    let rect = Rect::from_min_size(
        pos2(left, (bar.center().y - height * 0.5).round()),
        vec2(width, height),
    );
    let mut slot = ui.new_child(UiBuilder::new().max_rect(rect).id_salt("renderer_switch"));
    mode_switch(&mut slot, segmented.width(width), cx);
    Some(rect.right())
}

/// `N FPS · x ms`, muted and right-aligned, when it fits beside whatever is left of it.
pub(super) fn frame_rate(ui: &Ui, bar: Rect, occupied_right: f32, cx: &EditorContext<'_>) {
    let Some(frame_ms) = cx.frames.mean_ms(FRAME_RATE_WINDOW) else {
        return;
    };
    let fps = if frame_ms > 0.0 {
        1000.0 / frame_ms
    } else {
        0.0
    };
    let text = format!("{fps:.0} FPS  ·  {frame_ms:.2} ms");
    let font = TextStyle::Body.resolve(ui.style());
    let width = galley(ui, &text, font.clone(), pal::TEXT_MUTED).size().x;
    let right = bar.right();
    if right - width > occupied_right + ui.spacing().item_spacing.x {
        let pos = pos2(right, bar.center().y);
        ui.painter()
            .text(pos, Align2::RIGHT_CENTER, text, font, pal::TEXT_MUTED);
    }
}
