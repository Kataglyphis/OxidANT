//! The scene tools in the app: the part a click picked, and the settings' steps back and forth.

use glam::Vec3;
use kataglyphis_assets::pick::{PickModel, Picked};
use kataglyphis_render_core::history::History;
use kataglyphis_render_core::ray::Ray;
use kataglyphis_render_core::scene_tools::PickedPart;

use super::StudioApp;
use crate::render::forward::ForwardRenderer;
use crate::scene::CpuScene;
use crate::ui::editor::RendererSettings;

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

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec2};
    use kataglyphis_render_core::screen_view::ScreenView;

    use super::*;
    use crate::app::frame::tests::{frame, studio};
    use crate::ui::editor::EditorAction;

    /// The ray through the middle of the picture, `aside` of it in shares of its height.
    fn ray(app: &StudioApp, aside: Vec2) -> Ray {
        let camera = &app.camera;
        let forward = camera.target - camera.eye();
        let view = ScreenView::new(camera.eye(), forward, camera.fov_y_deg, Vec2::ONE);
        view.expect("it shows").ray(Vec2::splat(0.5) + aside)
    }

    #[test]
    fn a_pick_finds_the_part_in_sight_and_its_box_moves_with_the_model() {
        let Some(mut app) = studio() else {
            return;
        };
        assert_eq!(app.picked_part(), None);
        let ray = ray(&app, Vec2::ZERO);
        app.act(vec![EditorAction::Pick(ray)]);
        let part = app.picked_part().expect("the scene fills the middle");
        let (low, high) = (part.corners[0], part.corners[7]);
        assert!((0.5 * (low + high) - part.pivot).length() < 1e-4);
        let away = Vec3::new(0.0, 2.0, 0.0);
        app.renderer.model_transform.position = away;
        app.render_offscreen(&frame(0.1, Vec::new())).expect("renders");
        let moved = app.picked_part().expect("it is still picked");
        assert!((moved.corners[0] - low - away).length() < 1e-4);
        assert_eq!(moved.pivot, part.pivot, "in the model's own space");
        let nothing = Ray {
            origin: ray.origin,
            toward: -ray.toward,
        };
        app.act(vec![EditorAction::Pick(nothing)]);
        assert_eq!(app.picked_part(), None);
    }

    #[test]
    fn a_change_is_taken_back_and_made_again_and_a_playing_clip_is_none() {
        let Some(mut app) = studio() else {
            return;
        };
        let seen = |app: &mut StudioApp| {
            let settings = RendererSettings::of(&app.renderer, &app.gpu);
            app.tools.history.observe(&settings.lasting(), false);
        };
        seen(&mut app);
        app.renderer.playback.time_s = 1.5;
        seen(&mut app);
        assert!(!app.tools.history.can_undo(), "time goes on by itself");
        let before = app.renderer.bloom_strength;
        app.renderer.bloom_strength = 1.25;
        app.renderer.model_transform.position.x = 3.0;
        seen(&mut app);
        app.renderer.playback.time_s = 1.75;
        app.act(vec![EditorAction::Undo]);
        assert_eq!(app.renderer.bloom_strength, before);
        assert_eq!(app.renderer.model_transform.matrix(), Mat4::IDENTITY);
        assert_eq!(app.renderer.playback.time_s, 1.75, "the clip plays on");
        seen(&mut app);
        app.act(vec![EditorAction::Redo]);
        assert_eq!(app.renderer.bloom_strength, 1.25);
        app.act(vec![EditorAction::Redo]);
        assert_eq!(app.renderer.model_transform.position.x, 3.0);
    }
}
