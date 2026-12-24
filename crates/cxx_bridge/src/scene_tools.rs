//! Picking and the handles over the scene, in the C++ namespace `kataglyphis::oxidant::scene_tools`: all
//! `kataglyphis_render_core::scene_tools`', which `gltf`'s `ScenePicker` tells what a click met.

use glam::{Vec2, Vec3};
use kataglyphis_render_core::model_transform::ModelTransform;
use kataglyphis_render_core::scene_tools as core;
use kataglyphis_render_core::screen_view::ScreenView;

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::scene_tools")]
pub mod ffi {
    /// The camera, and the rect the scene shows in, which the pointer and the lines count from.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ToolView {
        eye: [f32; 3],
        forward: [f32; 3],
        fov_y_deg: f32,
        size: [f32; 2],
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ToolPointer {
        /// False before it first moved.
        known: bool,
        at: [f32; 2],
        /// It is over the scene, and no window or menu lies between.
        over_scene: bool,
        /// The main button went down this frame.
        pressed: bool,
        down: bool,
        /// It went up this frame where it went down, without a drag.
        clicked: bool,
    }

    /// The part a click picked, unless there is none: `gltf`'s `Pick` and `box_corners`.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct ToolPart {
        picked: bool,
        part: u32,
        corners: [f32; 24],
        pivot: [f32; 3],
    }

    /// Where the whole model stands.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ToolTransform {
        position: [f32; 3],
        rotation_deg: [f32; 3],
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    enum ToolLineKind {
        /// An edge of the picked part's box.
        #[default]
        Edge,
        AxisX,
        AxisY,
        AxisZ,
        /// The handle held or under the pointer.
        Hot,
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ToolLine {
        from: [f32; 2],
        to: [f32; 2],
        kind: ToolLineKind,
    }

    #[derive(Clone, Debug, Default, PartialEq)]
    struct ToolOutcome {
        /// A handle dragged the model to `transform`.
        moved: bool,
        transform: ToolTransform,
        /// Pick what the ray meets first, or nothing.
        picks: bool,
        ray_origin: [f32; 3],
        ray_toward: [f32; 3],
        /// A handle holds the pointer, so the camera lets go of it.
        holds_pointer: bool,
        lines: Vec<ToolLine>,
    }

    extern "Rust" {
        type SceneTools;

        fn new_scene_tools() -> Box<SceneTools>;
        /// One frame of the tools, with the model at `transform`.
        fn frame(
            self: &mut SceneTools,
            view: &ToolView,
            pointer: &ToolPointer,
            part: &ToolPart,
            transform: &ToolTransform,
        ) -> ToolOutcome;
        /// Ends a drag, as when the editor is hidden under it.
        fn let_go(self: &mut SceneTools);
    }
}

/// `render_core`'s tools, held by the C++ editor.
#[derive(Default)]
pub struct SceneTools(core::SceneTools);

pub fn new_scene_tools() -> Box<SceneTools> {
    guarded(Box::<SceneTools>::default, nothing)
}

impl SceneTools {
    pub fn frame(
        &mut self,
        view: &ffi::ToolView,
        pointer: &ffi::ToolPointer,
        part: &ffi::ToolPart,
        transform: &ffi::ToolTransform,
    ) -> ffi::ToolOutcome {
        guarded(
            || {
                let view = ScreenView::new(
                    Vec3::from(view.eye),
                    Vec3::from(view.forward),
                    view.fov_y_deg,
                    Vec2::from(view.size),
                );
                let part = part.picked.then(|| picked(part));
                let transform = ModelTransform {
                    position: transform.position.into(),
                    rotation_deg: transform.rotation_deg.into(),
                };
                let pointer = core::Pointer {
                    at: pointer.known.then(|| pointer.at.into()),
                    over_scene: pointer.over_scene,
                    pressed: pointer.pressed,
                    down: pointer.down,
                    clicked: pointer.clicked,
                };
                bridged(
                    self.0
                        .frame(view.as_ref(), pointer, part.as_ref(), transform),
                )
            },
            nothing,
        )
    }

    pub fn let_go(&mut self) {
        guarded(|| self.0.let_go(), nothing)
    }
}

fn picked(part: &ffi::ToolPart) -> core::PickedPart {
    let corner = |i: usize| Vec3::from_slice(&part.corners[3 * i..3 * i + 3]);
    core::PickedPart {
        index: part.part as usize,
        corners: std::array::from_fn(corner),
        pivot: part.pivot.into(),
    }
}

fn bridged(outcome: core::Outcome) -> ffi::ToolOutcome {
    let transform = outcome.moved.unwrap_or_default();
    let ray = outcome.pick.unwrap_or_default();
    ffi::ToolOutcome {
        moved: outcome.moved.is_some(),
        transform: ffi::ToolTransform {
            position: transform.position.into(),
            rotation_deg: transform.rotation_deg.into(),
        },
        picks: outcome.pick.is_some(),
        ray_origin: ray.origin.into(),
        ray_toward: ray.toward.into(),
        holds_pointer: outcome.holds_pointer,
        lines: outcome.lines.iter().map(line).collect(),
    }
}

fn line(line: &core::Line) -> ffi::ToolLine {
    ffi::ToolLine {
        from: line.from.into(),
        to: line.to.into(),
        kind: match line.kind {
            core::LineKind::Edge => ffi::ToolLineKind::Edge,
            core::LineKind::Axis(0) => ffi::ToolLineKind::AxisX,
            core::LineKind::Axis(1) => ffi::ToolLineKind::AxisY,
            core::LineKind::Axis(_) => ffi::ToolLineKind::AxisZ,
            core::LineKind::Hot => ffi::ToolLineKind::Hot,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: ffi::ToolView = ffi::ToolView {
        eye: [0.0, 0.0, 10.0],
        forward: [0.0, 0.0, -1.0],
        fov_y_deg: 45.0,
        size: [800.0, 600.0],
    };

    fn press(at: [f32; 2]) -> ffi::ToolPointer {
        ffi::ToolPointer {
            known: true,
            at,
            over_scene: true,
            pressed: true,
            down: true,
            clicked: false,
        }
    }

    fn cube() -> ffi::ToolPart {
        let side = |i: usize| ((i / 3) >> (i % 3) & 1) as f32 - 0.5;
        ffi::ToolPart {
            picked: true,
            part: 1,
            corners: std::array::from_fn(side),
            pivot: [0.0; 3],
        }
    }

    #[test]
    fn a_click_comes_back_as_a_ray_and_draws_nothing() {
        let mut tools = new_scene_tools();
        let click = ffi::ToolPointer {
            pressed: false,
            down: false,
            clicked: true,
            ..press([400.0, 300.0])
        };
        let (none, still) = (ffi::ToolPart::default(), ffi::ToolTransform::default());
        let outcome = tools.frame(&VIEW, &click, &none, &still);
        assert!(outcome.picks && !outcome.moved && outcome.lines.is_empty());
        assert_eq!(outcome.ray_origin, VIEW.eye);
        assert!(Vec3::from(outcome.ray_toward).abs_diff_eq(Vec3::NEG_Z, 1e-5));
        let unknown = ffi::ToolPointer {
            known: false,
            ..click
        };
        assert!(!tools.frame(&VIEW, &unknown, &none, &still).picks);
        let nowhere = ffi::ToolView::default();
        let outcome = tools.frame(&nowhere, &click, &none, &still);
        assert_eq!(outcome, ffi::ToolOutcome::default());
    }

    #[test]
    fn a_handle_drags_the_model_and_every_line_has_its_kind() {
        let mut tools = new_scene_tools();
        let still = ffi::ToolTransform {
            position: [0.0; 3],
            rotation_deg: [0.0, 30.0, 0.0],
        };
        let aside = ffi::ToolPointer::default();
        // From above and beside, so all three arrows show.
        let eye = Vec3::new(4.0, 4.0, 8.0);
        let view = ffi::ToolView {
            eye: eye.into(),
            forward: (-eye).into(),
            ..VIEW
        };
        let shown = tools.frame(&view, &aside, &cube(), &still);
        for kind in [
            ffi::ToolLineKind::AxisX,
            ffi::ToolLineKind::AxisY,
            ffi::ToolLineKind::AxisZ,
        ] {
            assert!(shown.lines.iter().any(|line| line.kind == kind), "{kind:?}");
        }
        let edge = |line: &&ffi::ToolLine| line.kind == ffi::ToolLineKind::Edge;
        assert_eq!(shown.lines.iter().filter(edge).count(), 12);
        let held = tools.frame(&VIEW, &press([400.0, 240.0]), &cube(), &still);
        assert!(held.holds_pointer);
        let hot = |line: &ffi::ToolLine| line.kind == ffi::ToolLineKind::Hot;
        assert!(held.lines.iter().any(hot));
        let going = ffi::ToolPointer {
            pressed: false,
            ..press([400.0, 200.0])
        };
        let moved = tools.frame(&VIEW, &going, &cube(), &still);
        assert!(moved.moved && moved.transform.position[1] > 0.1);
        assert_eq!(moved.transform.rotation_deg, still.rotation_deg);
        tools.let_go();
        assert!(!tools.frame(&VIEW, &going, &cube(), &still).holds_pointer);
    }
}
