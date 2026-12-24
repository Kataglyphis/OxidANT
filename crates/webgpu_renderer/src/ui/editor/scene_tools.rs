//! What the pointer does over the scene besides the camera: a click picks a part, and its handles move the model.

use egui::{Color32, Order, Pos2, Rect, Stroke, Ui};
use glam::{Vec2, Vec3};
use kataglyphis_render_core::gizmo::{Handle, Placed};
use kataglyphis_render_core::screen_view::ScreenView;

use super::{Editor, EditorAction, EditorContext, SceneObject};
use crate::ui::palette as pal;

/// The part of the model a click picked, as the host last drew it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PickedPart {
    /// Its place among the scene's primitives.
    pub index: usize,
    /// Its box in the world, x turning fastest.
    pub corners: [Vec3; 8],
    /// Where the handles sit, in the model's own space.
    pub pivot: Vec3,
}

/// Draws the tools over `scene` and acts on the pointer there; true while a handle holds it, so the camera stays.
pub(super) fn show(
    ui: &Ui,
    editor: &mut Editor,
    cx: &mut EditorContext<'_>,
    scene: Rect,
) -> bool {
    let size = Vec2::new(scene.width(), scene.height());
    let eye = cx.camera.eye();
    let forward = cx.camera.target - eye;
    let Some(view) = ScreenView::new(eye, forward, cx.camera.fov_y_deg, size) else {
        editor.gizmo.release();
        return false;
    };
    let within = |at: Pos2| Vec2::new(at.x - scene.left(), at.y - scene.top());
    let (at, pressed, down, clicked) = ui.input(|input| {
        let pointer = &input.pointer;
        (
            pointer.interact_pos(),
            pointer.primary_pressed(),
            pointer.primary_down(),
            pointer.primary_clicked(),
        )
    });
    let free = at
        .filter(|&at| scene.contains(at) && over_the_scene(ui, at))
        .map(within);
    let held_before = editor.gizmo.is_held();
    if let Some(part) = cx.scene.picked {
        let model = &mut cx.settings.model_transform;
        let mut placed = Placed {
            transform: *model,
            pivot: part.pivot,
        };
        if let Some(pointer) = free.filter(|_| pressed) {
            editor.gizmo.press(&view, &placed, pointer);
        }
        if !down {
            editor.gizmo.release();
        }
        if let Some(moved) = at.and_then(|at| editor.gizmo.drag(&view, within(at))) {
            (*model, placed.transform) = (moved, moved);
        }
        paint(ui, scene, &view, &part, |view| {
            editor.gizmo.strokes(view, &placed, free)
        });
    } else {
        editor.gizmo.release();
    }
    let held = editor.gizmo.is_held();
    if let Some(pointer) = free.filter(|_| clicked && !held_before && !held) {
        editor.selection = SceneObject::Model;
        editor
            .actions
            .push(EditorAction::Pick(view.ray(pointer)));
    }
    held
}

/// No window, menu or splitter lies over the scene at `at`.
fn over_the_scene(ui: &Ui, at: Pos2) -> bool {
    let layer = ui.ctx().layer_id_at(at);
    layer.is_none_or(|layer| layer.order == Order::Background)
}

fn paint(
    ui: &Ui,
    scene: Rect,
    view: &ScreenView,
    part: &PickedPart,
    strokes: impl FnOnce(&ScreenView) -> Vec<kataglyphis_render_core::gizmo::Stroke>,
) {
    let painter = ui.painter().with_clip_rect(scene);
    let place = |at: Vec2| scene.min + egui::vec2(at.x, at.y);
    let line = |[from, to]: [Vec2; 2], width: f32, colour: Color32| {
        painter.line_segment([place(from), place(to)], Stroke::new(width, colour));
    };
    for edge in view.box_lines(&part.corners) {
        line(edge, 1.0, pal::with_alpha(pal::ACCENT, 0.8));
    }
    for stroke in strokes(view) {
        let (Handle::Move(axis) | Handle::Turn(axis)) = stroke.handle;
        let colour = [pal::AXIS_X, pal::AXIS_Y, pal::AXIS_Z][axis];
        let (width, colour) = if stroke.hot {
            (3.5, pal::TEXT)
        } else {
            (2.0, colour)
        };
        line([stroke.from, stroke.to], width, colour);
    }
}
