//! The scene tools in the app: the part a click picked, and the settings' steps back and forth.

use glam::Vec3;
use kataglyphis_assets::pick::{PickModel, Picked};
use kataglyphis_render_core::history::History;
use kataglyphis_render_core::ray::Ray;

use super::StudioApp;
use crate::render::forward::ForwardRenderer;
use crate::scene::CpuScene;
use crate::ui::editor::{PickedPart, RendererSettings};

/// What the tools know of the scene on screen.
#[derive(Default)]
pub(super) struct SceneTools {
    parts: PickModel,
    /// The part, and the model-space middle of its box when it was picked.
    picked: Option<(Picked, Vec3)>,
    pub(super) history: History<RendererSettings>,
}

impl SceneTools {
    /// `scene`'s parts, none of them picked, and nothing to undo.
    pub(super) fn of_scene(scene: &CpuScene) -> Self {
        Self {
            parts: PickModel::of_scene(scene),
            ..Self::default()
        }
    }

    /// Picks what `ray` meets first, or nothing.
    fn pick(&mut self, ray: &Ray, renderer: &ForwardRenderer) {
        self.picked = self
            .parts
            .nearest(ray, |part| renderer.pick_pose(part))
            .and_then(|picked| {
                let corners = self.corners(picked, renderer)?;
                let middle = 0.5 * (corners[0] + corners[7]);
                let root = renderer.placed_root().inverse();
                Some((picked, root.transform_point3(middle)))
            });
    }

    fn corners(&self, picked: Picked, renderer: &ForwardRenderer) -> Option<[Vec3; 8]> {
        let pose = renderer.pick_pose(picked.part);
        self.parts.corners(picked.part, picked.instance, &pose)
    }

    /// The picked part where the last frame drew it.
    pub(super) fn part(&self, renderer: &ForwardRenderer) -> Option<PickedPart> {
        let (picked, pivot) = self.picked?;
        Some(PickedPart {
            index: picked.part,
            corners: self.corners(picked, renderer)?,
            pivot,
        })
    }
}

impl StudioApp {
    /// The part of the model the last click picked.
    pub fn picked_part(&self) -> Option<PickedPart> {
        self.tools.part(&self.renderer)
    }

    pub(super) fn pick(&mut self, ray: &Ray) {
        self.tools.pick(ray, &self.renderer);
    }

    /// Takes the settings a step back, or forth again.
    pub(super) fn step_settings(&mut self, back: bool) {
        let history = &mut self.tools.history;
        let state = if back { history.undo() } else { history.redo() };
        if let Some(state) = state {
            let now = RendererSettings::of(&self.renderer, &self.gpu);
            let state = state.at_the_moment_of(&now);
            state.apply(&mut self.renderer, &mut self.gpu);
        }
    }
}
