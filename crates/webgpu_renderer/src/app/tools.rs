//! The scene tools in the app: the part a click picked, and the settings' steps back and forth.

use glam::Vec3;
use kataglyphis_assets::pick::{PickModel, Picked};
use kataglyphis_render_core::history::History;
use kataglyphis_render_core::outline;
use kataglyphis_render_core::ray::Ray;
use kataglyphis_render_core::scene_tools::PickedPart;

use super::StudioApp;
use crate::render::forward::{ForwardRenderer, OutlinedPart};
use crate::scene::CpuScene;
use crate::ui::editor::RendererSettings;
use crate::ui::palette as pal;

/// What the tools know of the scene on screen.
#[derive(Default)]
pub(super) struct SceneTools {
    parts: PickModel,
    /// The part, and where its handles sit.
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
                let pivot = PickedPart::pivot_of(&corners, renderer.placed_root());
                Some((picked, pivot))
            });
    }

    fn corners(&self, picked: Picked, renderer: &ForwardRenderer) -> Option<[Vec3; 8]> {
        let pose = renderer.pick_pose(picked.part);
        self.parts.corners(picked.part, picked.instance, &pose)
    }

    /// The line round the picked part, for a picture of `format` at `pixels_per_point`.
    pub(super) fn outlined(
        &self,
        format: wgpu::TextureFormat,
        pixels_per_point: f32,
    ) -> Option<OutlinedPart> {
        let (picked, _) = self.picked?;
        Some(OutlinedPart {
            part: picked.part,
            instance: picked.instance,
            width: outline::width(pixels_per_point),
            color: if format.is_srgb() {
                egui::Rgba::from(pal::ACCENT).to_array()
            } else {
                pal::ACCENT.to_normalized_gamma_f32()
            },
        })
    }

    fn part(&self) -> Option<PickedPart> {
        let (picked, pivot) = self.picked?;
        Some(PickedPart {
            index: picked.part,
            pivot,
        })
    }
}

impl StudioApp {
    /// The part of the model the last click picked.
    pub fn picked_part(&self) -> Option<PickedPart> {
        self.tools.part()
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
        let corners = |app: &StudioApp| {
            let (picked, _) = app.tools.picked?;
            app.tools.corners(picked, &app.renderer)
        };
        let [low, .., high] = corners(&app).expect("it has a box");
        assert!((0.5 * (low + high) - part.pivot).length() < 1e-4);
        let away = Vec3::new(0.0, 2.0, 0.0);
        app.renderer.model_transform.position = away;
        app.render_offscreen(&frame(0.1, Vec::new()))
            .expect("renders");
        let moved = app.picked_part().expect("it is still picked");
        let [there, ..] = corners(&app).expect("it has a box");
        assert!((there - low - away).length() < 1e-4);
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
    /// The pixels that `a` and `b` have apart.
    fn apart(a: &[u8], b: &[u8]) -> usize {
        let pairs = a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0);
        pairs.filter(|(a, b)| a != b).count()
    }

    #[test]
    fn the_editor_shows_the_picked_parts_outline_and_no_shot_does() {
        let Some(mut app) = studio() else {
            return;
        };
        // The profiler prints new times each frame.
        app.editor_mut().set_visible(false);
        // Its bake ends on a thread of its own, in whichever frame that is.
        app.renderer.sky_visibility = false;
        let still = frame(0.0, Vec::new());
        let screen = |app: &mut StudioApp| {
            let (pixels, _) = app.render_offscreen(&still).expect("renders");
            pixels
        };
        let shot = |app: &mut StudioApp| {
            let camera = app.camera.clone();
            app.renderer
                .render_shot(&app.gpu, (200, 120), &camera)
                .expect("renders")
        };
        screen(&mut app);
        let plain = (screen(&mut app), shot(&mut app));
        let ray = ray(&app, Vec2::ZERO);
        app.act(vec![EditorAction::Pick(ray)]);
        let picked = (screen(&mut app), shot(&mut app));
        assert_eq!(apart(&plain.1, &picked.1), 0, "F12's picture");
        assert_eq!(apart(&plain.0, &picked.0), 0, "F1 hides it");
        // Within the part of the picture that the docks leave free.
        let accent = |app: &mut StudioApp| {
            let accent = pal::ACCENT.to_array();
            let pixels = screen(app);
            let rows = pixels.as_chunks::<4>().0.chunks(800).take(255).skip(29);
            let scene = rows.flat_map(|row| &row[..480]);
            scene
                .filter(|p| p.iter().zip(accent).all(|(&a, b)| a.abs_diff(b) <= 1))
                .count()
        };
        app.editor_mut().set_visible(true);
        let with = accent(&mut app);
        let away = Ray {
            origin: ray.origin,
            toward: -ray.toward,
        };
        app.act(vec![EditorAction::Pick(away)]);
        let without = accent(&mut app);
        assert!(with > without + 60, "{with} pixels, {without} without");
    }

    #[test]
    fn an_inspectors_edit_is_taken_back_and_made_again_and_a_load_drops_both() {
        let Some(mut app) = studio() else {
            return;
        };
        let seen = |app: &mut StudioApp| {
            let settings = RendererSettings::of(&app.renderer, &app.gpu);
            app.tools.history.observe(&settings.lasting(), false);
        };
        seen(&mut app);
        let scene = app.renderer.editable_scene().clone();
        let mut values = scene.materials[0].file;
        values.metallic = 1.0 - values.metallic;
        app.renderer.scene_edits.set_material(&scene, 0, &values);
        let edited = app.renderer.scene_edits.clone();
        assert!(!edited.is_empty());
        seen(&mut app);
        app.act(vec![EditorAction::Undo]);
        assert!(app.renderer.scene_edits.is_empty());
        seen(&mut app);
        app.act(vec![EditorAction::Redo]);
        assert_eq!(app.renderer.scene_edits, edited);
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let path = path.join("../assets/tests/assets/cube_on_plane.gltf");
        app.load_scene(crate::load_gltf(&path).expect("the test scene loads"));
        assert!(app.renderer.scene_edits.is_empty());
        assert!(!app.tools.history.can_undo() && !app.tools.history.can_redo());
    }
}
