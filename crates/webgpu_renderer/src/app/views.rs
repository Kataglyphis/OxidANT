//! The loaded scene's saved views in the app: the shared [`ViewBook`] over the renderer's camera, sun and mode.

use glam::Vec3;
use kataglyphis_render_core::framing;
use kataglyphis_render_core::view_book::{ViewBook, ViewStore};
use kataglyphis_render_core::views::{View, ViewCamera, ViewMode};

use super::{Notice, StudioApp};
use crate::render::forward::{ForwardRenderer, RasterPath};
use crate::render::tracer::RenderMode;
use crate::scene::camera::OrbitCamera;
use crate::scene::controller::OrbitController;

/// The page's local storage, under `kataglyphis/views/<stem>.json`.
#[cfg(target_arch = "wasm32")]
pub struct BrowserStore;

#[cfg(target_arch = "wasm32")]
impl BrowserStore {
    /// A page may be refused its storage, in a private window for one.
    fn storage() -> Result<web_sys::Storage, String> {
        let window = web_sys::window().ok_or("there is no page")?;
        match window.local_storage() {
            Ok(storage) => storage.ok_or_else(|| "this page has no storage".to_owned()),
            Err(err) => Err(format!("{err:?}")),
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl ViewStore for BrowserStore {
    fn read(&self, stem: &str) -> Result<Option<String>, String> {
        let read = Self::storage()?.get_item(&self.place(stem));
        read.map_err(|err| format!("{err:?}"))
    }

    fn write(&self, stem: &str, text: &str) -> Result<(), String> {
        let written = Self::storage()?.set_item(&self.place(stem), text);
        written.map_err(|err| format!("{err:?}"))
    }

    fn place(&self, stem: &str) -> String {
        format!("kataglyphis/views/{stem}.json")
    }
}

/// The scene's views, and the one the command line asked for while its scene still loads.
#[derive(Default)]
pub(super) struct SceneViews {
    pub(super) book: ViewBook,
    pending: Option<View>,
}

impl StudioApp {
    /// Keeps the views of every scene in `store` from now on, and takes up the ones it holds for the scene on screen.
    pub fn set_view_store(&mut self, store: Box<dyn ViewStore>) {
        self.views.book.keep_in(store);
        self.open_views();
    }

    /// The saved views of the scene on screen.
    pub fn saved_views(&self) -> &[View] {
        self.views.book.views()
    }

    /// Takes up the views of the scene on screen, which goes by its model's name.
    pub(super) fn open_views(&mut self) {
        let scene = self.model.as_ref().map(|model| model.name.clone());
        let opened = self.views.book.open(&scene.unwrap_or_default());
        self.report(opened);
    }

    /// Shows `view` now, or once the scene in flight is loaded.
    pub fn start_at_view(&mut self, view: View) {
        if self.is_loading() {
            self.views.pending = Some(view);
        } else {
            self.show_view(&view);
        }
    }

    /// A load is over: the view that waited for it shows, unless the scene did not come.
    pub(super) fn show_pending_view(&mut self, loaded: bool) {
        if let Some(view) = self.views.pending.take().filter(|_| loaded) {
            self.show_view(&view);
        }
    }

    /// The camera, and the sun and the mode where the view names them.
    pub fn show_view(&mut self, view: &View) {
        self.views.book.end_flight();
        self.controller.auto_orbit = false;
        let bounds = self.renderer.scene_bounds();
        place(&mut self.camera, &mut self.controller, &view.camera, bounds);
        if let Some(sun) = view.sun {
            let ambient = self.renderer.light_dir_ambient.w;
            self.renderer.light_dir_ambient = Vec3::from(sun.toward).extend(ambient);
        }
        if let Some(mode) = view.mode {
            set_mode(&mut self.renderer, mode);
        }
    }

    pub(super) fn show_saved_view(&mut self, row: usize) {
        if let Some(view) = self.saved_views().get(row).cloned() {
            self.show_view(&view);
        }
    }

    /// Saves what is on screen: the camera, the sun and the mode.
    pub(super) fn save_view(&mut self) {
        let saved = self.views.book.add(
            ViewCamera::of_orbit(&self.camera),
            self.renderer.light_dir_ambient.truncate().to_array(),
            mode_of(&self.renderer),
        );
        self.report(saved);
    }

    pub(super) fn remove_view(&mut self, row: usize) {
        let saved = self.views.book.remove(row);
        self.report(saved);
    }

    pub(super) fn report(&mut self, outcome: Result<(), String>) {
        if let Err(problem) = outcome {
            log::error!("{problem}");
            self.set_notice(Some(Notice::Error(problem)));
        }
    }

    /// Starts the flight through the saved views, or ends the one there is.
    pub(super) fn toggle_flight(&mut self) {
        let camera = ViewCamera::of_orbit(&self.camera);
        self.views.book.toggle_flight(camera);
        self.controller.auto_orbit &= !self.views.book.is_flying();
    }

    /// Moves the camera on along the flight; keys held for the fly camera end it before they move anything.
    pub(super) fn advance_flight(&mut self, now_s: f64) {
        if self.fly.is_engaged() {
            self.views.book.end_flight();
        }
        let bounds = self.renderer.scene_bounds();
        let (camera, controller) = (&mut self.camera, &mut self.controller);
        let now = ViewCamera::of_orbit(camera);
        self.views.book.fly(now_s, &now, |next| {
            place(camera, controller, next, bounds);
            ViewCamera::of_orbit(camera)
        });
    }
}

/// Puts the orbit where `view` is; it goes on around what the camera then looks at.
fn place(
    camera: &mut OrbitCamera,
    controller: &mut OrbitController,
    view: &ViewCamera,
    bounds: Option<(Vec3, Vec3)>,
) {
    let planes = (view.near, view.far);
    let reach = framing::orbit_reach(view.eye.into(), view.front(), planes, bounds);
    *camera = view.orbit(reach.radius, camera);
    controller.radius_range = reach.radius_range;
}

fn mode_of(renderer: &ForwardRenderer) -> ViewMode {
    match (renderer.render_mode, renderer.raster_path) {
        (RenderMode::RayTraced, _) => ViewMode::RayTraced,
        (RenderMode::PathTraced, _) => ViewMode::PathTraced,
        (RenderMode::Raster, RasterPath::Forward) => ViewMode::Forward,
        (RenderMode::Raster, RasterPath::Deferred) => ViewMode::Deferred,
    }
}

/// A traced mode leaves the raster path alone, which draws until the traced scene is built.
pub fn set_mode(renderer: &mut ForwardRenderer, mode: ViewMode) {
    (renderer.render_mode, renderer.raster_path) = match mode {
        ViewMode::Forward => (RenderMode::Raster, RasterPath::Forward),
        ViewMode::Deferred => (RenderMode::Raster, RasterPath::Deferred),
        ViewMode::RayTraced => (RenderMode::RayTraced, renderer.raster_path),
        ViewMode::PathTraced => (RenderMode::PathTraced, renderer.raster_path),
    };
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use glam::Vec4;

    use super::*;
    use crate::app::frame::tests::studio;
    use crate::ui::editor::{EditorAction, ModelSource};

    /// An empty folder of this test's own, gone with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(test: &str) -> Self {
            let name = format!("kataglyphis-{test}-{}", std::process::id());
            let dir = std::env::temp_dir().join(name);
            let _ = std::fs::remove_dir_all(&dir);
            Self(dir)
        }

        fn store(&self) -> Box<dyn ViewStore> {
            Box::new(self.0.clone())
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn named(name: &str) -> Option<StudioApp> {
        let mut app = studio()?;
        app.model = Some(ModelSource {
            name: name.to_owned(),
            path: String::new(),
        });
        Some(app)
    }

    fn act(app: &mut StudioApp, action: EditorAction) {
        assert!(app.act(vec![action]).is_empty(), "nothing for the shell");
    }

    #[test]
    fn a_saved_view_comes_back_in_the_next_run_with_its_camera_sun_and_mode() {
        let folder = Folder::new("saved-view");
        let Some(mut app) = named("The Arena.gltf") else {
            return;
        };
        app.set_view_store(folder.store());
        assert!(app.saved_views().is_empty() && !folder.0.exists());
        app.camera.yaw_deg = 10.0;
        app.camera.fov_y_deg = 33.0;
        app.renderer.light_dir_ambient = Vec4::new(1.0, 2.0, 3.0, 0.25);
        app.renderer.raster_path = RasterPath::Deferred;
        let (eye, whole) = (app.camera.eye(), app.camera.view_projection(1.5));
        act(&mut app, EditorAction::SaveView);
        app.camera.radius *= 2.0;
        set_mode(&mut app.renderer, ViewMode::PathTraced);
        act(&mut app, EditorAction::SaveView);
        assert_eq!(app.notice(), None);

        let mut next = named("The Arena.gltf").expect("the first one had a GPU");
        next.set_view_store(folder.store());
        let names: Vec<&str> = next.saved_views().iter().map(|v| v.name.as_str()).collect();
        assert_eq!(names, ["View", "View 2"]);
        next.renderer.light_dir_ambient = Vec4::new(0.0, 1.0, 0.0, 0.5);
        act(&mut next, EditorAction::ShowView(1));
        assert_eq!(next.renderer.render_mode, RenderMode::PathTraced);
        act(&mut next, EditorAction::ShowView(0));
        assert!(next.camera.eye().abs_diff_eq(eye, 1e-3));
        assert!(next.camera.view_projection(1.5).abs_diff_eq(whole, 1e-2));
        assert_eq!(mode_of(&next.renderer), ViewMode::Deferred);
        assert_eq!(
            next.renderer.light_dir_ambient,
            Vec4::new(1.0, 2.0, 3.0, 0.5),
            "the ambient light is no part of a view"
        );
        assert!(!next.controller.auto_orbit);

        act(&mut next, EditorAction::RemoveView(0));
        act(&mut next, EditorAction::RemoveView(7));
        act(&mut next, EditorAction::ShowView(7));
        app.set_view_store(folder.store());
        assert_eq!(app.saved_views(), next.saved_views());
        assert_eq!(app.saved_views()[0].name, "View 2");
    }

    #[test]
    fn views_that_do_not_read_are_reported_and_another_scene_has_none() {
        let folder = Folder::new("unread-views");
        let Some(mut app) = named("cube") else {
            return;
        };
        std::fs::create_dir_all(&folder.0).unwrap();
        std::fs::write(folder.0.join("cube.json"), "{}").unwrap();
        app.set_view_store(folder.store());
        match app.notice() {
            Some(Notice::Error(text)) => assert!(text.contains("cube.json"), "{text}"),
            other => panic!("expected an error, got {other:?}"),
        }
        act(&mut app, EditorAction::SaveView);
        assert_eq!(app.saved_views().len(), 1);
        app.load_scene(crate::scene::CpuScene::default());
        assert!(app.saved_views().is_empty());
    }

    #[test]
    fn a_flight_runs_from_the_first_view_to_the_last_and_ends_there() {
        let Some(mut app) = studio() else {
            return;
        };
        act(&mut app, EditorAction::ToggleFlight);
        assert!(!app.views.book.is_flying(), "no views, no flight");
        act(&mut app, EditorAction::SaveView);
        let from = app.camera.eye();
        app.camera.yaw_deg += 90.0;
        app.camera.radius *= 3.0;
        act(&mut app, EditorAction::SaveView);
        let to = app.camera.eye();
        app.camera.pitch_deg = 60.0;

        act(&mut app, EditorAction::ToggleFlight);
        // The clock starts with the first frame, however long the shell ran before.
        app.advance(100.0);
        assert!(app.camera.eye().abs_diff_eq(from, 1e-3));
        app.advance(101.5);
        let middle = app.camera.eye();
        assert!(
            app.views.book.is_flying() && middle.distance(from) > 0.1 && middle.distance(to) > 0.1
        );
        // The docks may open meanwhile.
        app.camera.viewport.x0 = 0.25;
        app.advance(102.0);
        assert!(app.views.book.is_flying());
        app.advance(103.5);
        assert!(!app.views.book.is_flying() && app.camera.eye().abs_diff_eq(to, 1e-3));
        app.advance(104.0);
        assert!(app.camera.eye().abs_diff_eq(to, 1e-3), "no idle spin after");
    }

    #[test]
    fn a_flight_ends_when_asked_or_when_the_camera_is_moved() {
        let Some(mut app) = studio() else {
            return;
        };
        act(&mut app, EditorAction::SaveView);
        app.camera.radius *= 3.0;
        act(&mut app, EditorAction::SaveView);
        act(&mut app, EditorAction::ToggleFlight);
        app.advance(0.0);
        act(&mut app, EditorAction::ToggleFlight);
        assert!(!app.views.book.is_flying(), "asked to stop");

        act(&mut app, EditorAction::ToggleFlight);
        app.advance(1.0);
        app.camera.yaw_deg += 5.0;
        let dragged = app.camera.clone();
        app.advance(2.0);
        assert!(!app.views.book.is_flying());
        assert_eq!(app.camera, dragged, "the drag wins");
    }

    #[test]
    fn a_view_asked_for_at_the_start_waits_for_its_scene() {
        let Some(mut app) = studio() else {
            return;
        };
        let view = View {
            name: "start".to_owned(),
            camera: ViewCamera {
                eye: [9.0, 8.0, 7.0],
                yaw_deg: 20.0,
                pitch_deg: -5.0,
                fov_y_deg: 40.0,
                near: 0.1,
                far: 100.0,
            },
            sun: None,
            mode: None,
            seconds: View::SECONDS,
        };
        let eye = Vec3::from(view.camera.eye);
        let at_view = |app: &StudioApp| app.camera.eye().abs_diff_eq(eye, 1e-3);
        app.open_path(Path::new("/nonexistent/broken.gltf"));
        app.start_at_view(view.clone());
        assert!(app.finish_loading(Duration::from_secs(60)));
        assert!(!at_view(&app), "its scene did not come");
        let cube =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/tests/assets/cube_animated.gltf");
        app.open_path(&cube);
        app.start_at_view(view.clone());
        assert!(!at_view(&app));
        assert!(app.finish_loading(Duration::from_secs(60)));
        assert!(at_view(&app));
        app.frame_scene();
        app.open_path(&cube);
        assert!(app.finish_loading(Duration::from_secs(60)));
        assert!(!at_view(&app), "once only");
        app.start_at_view(view);
        assert!(at_view(&app), "no load to wait for");
    }

    #[test]
    fn every_mode_of_a_view_is_the_renderers_and_back() {
        let Some(mut app) = studio() else {
            return;
        };
        for mode in ViewMode::ALL {
            set_mode(&mut app.renderer, mode);
            assert_eq!(mode_of(&app.renderer), mode);
        }
    }
}
