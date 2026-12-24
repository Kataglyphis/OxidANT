//! What the pointer does over the scene besides the camera: a click picks a part of the model, and handles on that part
//! move and turn the model. The editor of either renderer says where the pointer is and draws the lines.

use glam::{Mat4, Vec2, Vec3};

use crate::gizmo::{Gizmo, Handle, Placed};
use crate::model_transform::ModelTransform;
use crate::ray::Ray;
use crate::screen_view::ScreenView;

/// The mouse or finger this frame, in the view's points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pointer {
    /// None before it first moved.
    pub at: Option<Vec2>,
    /// It is over the scene, and no window or menu lies between.
    pub over_scene: bool,
    /// The main button went down this frame.
    pub pressed: bool,
    pub down: bool,
    /// It went up this frame where it went down, without a drag.
    pub clicked: bool,
}

/// The part of the model a click picked, as the last frame drew it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PickedPart {
    /// Its place among the scene's parts.
    pub index: usize,
    /// Its box in the world, x turning fastest.
    pub corners: [Vec3; 8],
    /// Where the handles sit, in the model's own space.
    pub pivot: Vec3,
}

impl PickedPart {
    /// Where the handles of a part with these `corners` sit while `root` places the model.
    pub fn pivot_of(corners: &[Vec3; 8], root: Mat4) -> Vec3 {
        let middle = 0.5 * (corners[0] + corners[7]);
        root.inverse().transform_point3(middle)
    }
}

/// What a line shows, from which an editor takes its colour and width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// An edge of the picked part's box.
    Edge,
    /// A handle along or about the world axis with that number.
    Axis(usize),
    /// The handle held or under the pointer.
    Hot,
}

/// A line over the scene, in the view's points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub from: Vec2,
    pub to: Vec2,
    pub kind: LineKind,
}

/// What came of one frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// Where a handle dragged the model.
    pub moved: Option<ModelTransform>,
    /// Pick what this meets first, or nothing.
    pub pick: Option<Ray>,
    /// A handle holds the pointer, so the camera lets go of it.
    pub holds_pointer: bool,
    pub lines: Vec<Line>,
}

/// The tools between two frames.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SceneTools {
    gizmo: Gizmo,
}

impl SceneTools {
    /// One frame of `view`, `None` for one that shows nothing, with the model at `transform`.
    pub fn frame(
        &mut self,
        view: Option<&ScreenView>,
        pointer: Pointer,
        part: Option<&PickedPart>,
        transform: ModelTransform,
    ) -> Outcome {
        let Some(view) = view else {
            self.let_go();
            return Outcome::default();
        };
        let free = pointer.at.filter(|_| pointer.over_scene);
        // Asked first: the frame a drag ends in is no click.
        let mut grabbed = self.gizmo.is_held();
        let mut outcome = Outcome::default();
        if let Some(part) = part {
            let mut placed = Placed {
                transform,
                pivot: part.pivot,
            };
            if let Some(at) = free.filter(|_| pointer.pressed) {
                grabbed |= self.gizmo.press(view, &placed, at);
            }
            outcome.moved = pointer.at.and_then(|at| self.gizmo.drag(view, at));
            placed.transform = outcome.moved.unwrap_or(transform);
            if !pointer.down {
                self.let_go();
            }
            let edges = view.box_lines(&part.corners).into_iter();
            outcome.lines = edges
                .map(|[from, to]| Line {
                    from,
                    to,
                    kind: LineKind::Edge,
                })
                .collect();
            let handles = self.gizmo.strokes(view, &placed, free).into_iter();
            outcome.lines.extend(handles.map(|stroke| {
                let (Handle::Move(axis) | Handle::Turn(axis)) = stroke.handle;
                Line {
                    from: stroke.from,
                    to: stroke.to,
                    kind: if stroke.hot {
                        LineKind::Hot
                    } else {
                        LineKind::Axis(axis)
                    },
                }
            }));
        } else {
            self.let_go();
        }
        let click = free.filter(|_| pointer.clicked && !grabbed);
        outcome.pick = click.map(|at| view.ray(at));
        outcome.holds_pointer = self.gizmo.is_held();
        outcome
    }

    /// Ends a drag, as when the editor is hidden under it.
    pub fn let_go(&mut self) {
        self.gizmo.release();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen_view::tests::{front, SIZE};

    const MIDDLE: Vec2 = Vec2::new(0.5 * SIZE.x, 0.5 * SIZE.y);

    fn part() -> PickedPart {
        let side = |corner: usize, bit: usize| (corner >> bit & 1) as f32 - 0.5;
        PickedPart {
            index: 2,
            corners: std::array::from_fn(|i| Vec3::new(side(i, 0), side(i, 1), side(i, 2))),
            pivot: Vec3::ZERO,
        }
    }

    fn press(at: Vec2) -> Pointer {
        Pointer {
            at: Some(at),
            over_scene: true,
            pressed: true,
            down: true,
            clicked: false,
        }
    }

    fn release(at: Vec2) -> Pointer {
        Pointer {
            pressed: false,
            down: false,
            clicked: true,
            ..press(at)
        }
    }

    #[test]
    fn a_click_over_the_scene_picks_and_one_over_a_window_does_not() {
        let mut tools = SceneTools::default();
        let view = front();
        let mut frame = |pointer| {
            let outcome = tools.frame(Some(&view), pointer, None, ModelTransform::default());
            assert!(!outcome.holds_pointer && outcome.lines.is_empty());
            assert_eq!(outcome.moved, None);
            outcome.pick
        };
        assert_eq!(frame(Pointer::default()), None);
        assert_eq!(frame(press(MIDDLE)), None, "not before it is let go");
        assert_eq!(frame(release(MIDDLE)), Some(view.ray(MIDDLE)));
        let covered = Pointer {
            over_scene: false,
            ..release(MIDDLE)
        };
        assert_eq!(frame(covered), None);
    }

    #[test]
    fn a_handle_moves_the_model_until_it_is_let_go_and_picks_nothing() {
        let mut tools = SceneTools::default();
        let (view, part) = (front(), part());
        let still = ModelTransform::default();
        let shown = tools.frame(Some(&view), Pointer::default(), Some(&part), still);
        let edges = shown.lines.iter().filter(|l| l.kind == LineKind::Edge);
        assert_eq!(edges.count(), 12);
        assert!(shown.lines.iter().any(|l| l.kind == LineKind::Axis(1)));
        assert!(shown.lines.iter().all(|l| l.kind != LineKind::Hot));
        // Up the screen from the middle runs the y arrow.
        let grip = MIDDLE - Vec2::new(0.0, 60.0);
        let held = tools.frame(Some(&view), press(grip), Some(&part), still);
        assert!(held.holds_pointer);
        assert!(held.lines.iter().any(|l| l.kind == LineKind::Hot));
        let to = grip - Vec2::new(0.0, 40.0);
        let last = tools.frame(Some(&view), release(to), Some(&part), still);
        let moved = last.moved.expect("the last step counts too");
        assert!(moved.position.y > 0.0 && moved.position.x.abs() < 1e-5);
        assert_eq!((last.pick, last.holds_pointer), (None, false));
    }

    #[test]
    fn the_handles_sit_in_the_middle_of_the_box_wherever_the_model_stands() {
        let root = Mat4::from_rotation_y(0.7) * Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));
        let middle = Vec3::new(-2.0, 0.5, 4.0);
        let corners = part().corners.map(|c| root.transform_point3(c + middle));
        let pivot = PickedPart::pivot_of(&corners, root);
        assert!(pivot.abs_diff_eq(middle, 1e-5), "{pivot}");
    }

    #[test]
    fn a_drag_ends_when_its_part_its_view_or_the_editor_is_gone() {
        let (view, part) = (front(), part());
        let still = ModelTransform::default();
        let grip = MIDDLE - Vec2::new(0.0, 60.0);
        let going = Pointer {
            pressed: false,
            ..press(grip)
        };
        for end in [
            |tools: &mut SceneTools, view: &ScreenView, going, _: &PickedPart| {
                tools.frame(Some(view), going, None, ModelTransform::default());
            },
            |tools, _, going, part| {
                tools.frame(None, going, Some(part), ModelTransform::default());
            },
            |tools, _, _, _| tools.let_go(),
        ] {
            let mut tools = SceneTools::default();
            assert!(tools.frame(Some(&view), press(grip), Some(&part), still).holds_pointer);
            end(&mut tools, &view, going, &part);
            let after = tools.frame(Some(&view), going, Some(&part), still);
            assert_eq!((after.moved, after.holds_pointer), (None, false));
        }
    }
}
