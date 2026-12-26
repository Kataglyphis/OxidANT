//! The pointer over the scene: a click picks, the handles move the model, and the panels keep their clicks.

use super::*;
use crate::ui::palette as pal;
use egui::Shape;
use glam::Vec3;
use kataglyphis_render_core::model_transform::ModelTransform;

/// The unit cube around `pivot` under the default camera's eye.
fn part(pivot: Vec3) -> PickedPart {
    let side = |corner: usize, bit: usize| (corner >> bit & 1) as f32 - 0.5;
    let corner = |i| pivot + Vec3::new(side(i, 0), side(i, 1), side(i, 2));
    PickedPart {
        index: 3,
        corners: std::array::from_fn(corner),
        pivot,
    }
}

/// A docked editor whose camera looks at the middle of the free rect, and that middle.
fn over_the_scene() -> (Harness, Pos2) {
    let mut harness = Harness::new((1600.0, 900.0), 1.0);
    let viewport = harness.frame(Vec::new()).viewport;
    let middle = pos2(
        800.0 * (viewport.x0 + viewport.x1),
        450.0 * (viewport.y0 + viewport.y1),
    );
    (harness, middle)
}

fn primary(at: Pos2, pressed: bool) -> Event {
    button(at.x, at.y, PointerButton::Primary, pressed)
}

/// The strokes a pass paints in `colour`.
fn strokes(harness: &mut Harness, colour: egui::Color32) -> Vec<[Pos2; 2]> {
    let (_, full) = harness.painted_frame(Vec::new());
    let lines = full
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::LineSegment { points, stroke } if stroke.color == colour => Some(*points),
            _ => None,
        });
    let lines = lines.collect();
    full.drop_without_applying_deltas();
    lines
}

#[test]
fn a_click_on_the_scene_picks_along_the_pointer_and_one_on_a_panel_does_not() {
    let (mut harness, middle) = over_the_scene();
    harness.editor.select(SceneObject::Sun);
    let actions = harness.frame(click(middle.x, middle.y)).actions;
    let [EditorAction::Pick(ray)] = actions[..] else {
        panic!("{actions:?} is no pick");
    };
    let forward = (harness.camera.target - harness.camera.eye()).normalize();
    assert!(ray.origin.abs_diff_eq(harness.camera.eye(), 1e-4));
    assert!(ray.toward.abs_diff_eq(forward, 5e-3), "{ray:?}");
    assert_eq!(harness.editor.selection(), SceneObject::Model);
    let on_a_panel = harness.frame(click(1500.0, 700.0)).actions;
    assert!(!on_a_panel
        .iter()
        .any(|a| matches!(a, EditorAction::Pick(_))));
}

#[test]
fn an_orbiting_drag_picks_nothing() {
    let (mut harness, middle) = over_the_scene();
    harness.frame(vec![moved(middle.x, middle.y), primary(middle, true)]);
    let output = harness.frame(vec![moved(middle.x + 80.0, middle.y)]);
    assert!(!output.holds_pointer, "the camera keeps it");
    let released = harness.frame(vec![primary(middle + egui::vec2(80.0, 0.0), false)]);
    assert_eq!(released.actions, []);
}

#[test]
fn a_picked_part_has_handles_that_move_the_model_and_no_box() {
    let (mut harness, _) = over_the_scene();
    assert_eq!(strokes(&mut harness, pal::AXIS_X), Vec::<[Pos2; 2]>::new());
    harness.picked = Some(part(harness.camera.target));
    let edges = strokes(&mut harness, pal::with_alpha(pal::ACCENT, 0.8));
    assert!(edges.is_empty(), "the outline shows the part, not a box");
    // The shaft of the y arrow is the longest stroke of its colour.
    let shaft = strokes(&mut harness, pal::AXIS_Y)
        .into_iter()
        .max_by(|a, b| a[0].distance(a[1]).total_cmp(&b[0].distance(b[1])))
        .expect("the arrow is drawn");
    let (grip, along) = (shaft[0].lerp(shaft[1], 0.6), shaft[1] - shaft[0]);
    let held = harness.frame(vec![moved(grip.x, grip.y), primary(grip, true)]);
    assert!(held.holds_pointer);
    let to = grip + along;
    let held = harness.frame(vec![moved(to.x, to.y)]);
    assert!(held.holds_pointer);
    let ModelTransform {
        position,
        rotation_deg,
    } = harness.settings.model_transform;
    assert!(position.y > 0.1, "{position}");
    assert!(position.x.abs() + position.z.abs() < 1e-4, "{position}");
    assert_eq!(rotation_deg, Vec3::ZERO);
    let released = harness.frame(vec![primary(to, false)]);
    assert!(!released.holds_pointer);
    assert_eq!(released.actions, [], "the end of a drag is no click");
    assert_eq!(harness.settings.model_transform.position, position);
}

#[test]
fn undo_and_redo_answer_their_keys_and_only_when_there_is_a_step() {
    let mut harness = Harness::new((1600.0, 900.0), 1.0);
    let press = |key, modifiers| {
        vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]
    };
    let both = Modifiers::COMMAND | Modifiers::SHIFT;
    for (key, modifiers, action) in [
        (Key::Z, Modifiers::COMMAND, EditorAction::Undo),
        (Key::Y, Modifiers::COMMAND, EditorAction::Redo),
        (Key::Z, both, EditorAction::Redo),
    ] {
        assert_eq!(harness.frame(press(key, modifiers)).actions, [action]);
    }
    assert_eq!(harness.frame(press(Key::Z, Modifiers::NONE)).actions, []);
    for can_undo in [false, true] {
        harness.can_undo = can_undo;
        let edit = harness
            .text_rect("Edit")
            .expect("the menu is there")
            .center();
        harness.frame(click(edit.x, edit.y));
        harness.frame(Vec::new());
        let undo = harness
            .text_rect("Undo")
            .expect("the row is there")
            .center();
        let expected: &[EditorAction] = if can_undo { &[EditorAction::Undo] } else { &[] };
        assert_eq!(harness.frame(click(undo.x, undo.y)).actions, expected);
        harness.frame(press(Key::Escape, Modifiers::NONE));
        harness.frame(Vec::new());
    }
}
