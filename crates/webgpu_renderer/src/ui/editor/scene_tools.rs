//! The scene tools in egui: where the pointer is over the scene, and their lines.

use egui::{Order, Pos2, Rect, Stroke, Ui};
use glam::Vec2;
use kataglyphis_render_core::scene_tools::{Line, LineKind, Pointer};
use kataglyphis_render_core::screen_view::ScreenView;

use super::layout::SPLITTER_THICKNESS;
use super::{Editor, EditorAction, EditorContext, SceneObject};
use crate::ui::palette as pal;

/// Draws the tools over `scene` and acts on the pointer there; true while a handle holds it, so the camera stays.
pub(super) fn show(ui: &Ui, editor: &mut Editor, cx: &mut EditorContext<'_>, scene: Rect) -> bool {
    let size = Vec2::new(scene.width(), scene.height());
    let eye = cx.camera.eye();
    let view = ScreenView::new(eye, cx.camera.target - eye, cx.camera.fov_y_deg, size);
    let transform = &mut cx.settings.model_transform;
    let part = cx.scene.picked.as_ref();
    let outcome = editor
        .tools
        .frame(view.as_ref(), pointer(ui, scene), part, *transform);
    if let Some(moved) = outcome.moved {
        *transform = moved;
    }
    if let Some(ray) = outcome.pick {
        editor.selection = SceneObject::Model;
        editor.actions.push(EditorAction::Pick(ray));
    }
    paint(ui, scene, &outcome.lines);
    outcome.holds_pointer
}

fn pointer(ui: &Ui, scene: Rect) -> Pointer {
    // The splitters lie on the scene's edges.
    let free = scene.shrink(SPLITTER_THICKNESS);
    let (at, pressed, down, clicked) = ui.input(|input| {
        let pointer = &input.pointer;
        (
            pointer.interact_pos(),
            pointer.primary_pressed(),
            pointer.primary_down(),
            pointer.primary_clicked(),
        )
    });
    Pointer {
        at: at.map(|at| Vec2::new(at.x - scene.left(), at.y - scene.top())),
        over_scene: at.is_some_and(|at| free.contains(at) && uncovered(ui, at)),
        pressed,
        down,
        clicked,
    }
}

/// No window or menu lies over the scene at `at`.
fn uncovered(ui: &Ui, at: Pos2) -> bool {
    let layer = ui.ctx().layer_id_at(at);
    layer.is_none_or(|layer| layer.order == Order::Background)
}

fn paint(ui: &Ui, scene: Rect, lines: &[Line]) {
    let painter = ui.painter().with_clip_rect(scene);
    let place = |at: Vec2| scene.min + egui::vec2(at.x, at.y);
    for line in lines {
        let (width, colour) = match line.kind {
            // The C++ editor's box; here the outline shows the part.
            LineKind::Edge => continue,
            LineKind::Axis(axis) => (2.0, [pal::AXIS_X, pal::AXIS_Y, pal::AXIS_Z][axis]),
            LineKind::Hot => (3.5, pal::TEXT),
        };
        painter.line_segment(
            [place(line.from), place(line.to)],
            Stroke::new(width, colour),
        );
    }
}
