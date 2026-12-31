//! The scene's saved views and the flight through them, in the C++ namespace `kataglyphis::oxidant::views`: all
//! `kataglyphis_render_core::view_book`'s, whose files either renderer opens.

use std::path::PathBuf;

use kataglyphis_render_core::view_book;
use kataglyphis_render_core::views::{self, View};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::views")]
pub mod ffi {
    /// The four ways either renderer draws a scene.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    enum ViewMode {
        #[default]
        Forward,
        Deferred,
        RayTraced,
        PathTraced,
    }

    /// A free camera, its angles as the C++ camera counts them; `near` and `far` are Windows macros.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct ViewCamera {
        eye: [f32; 3],
        yaw_deg: f32,
        pitch_deg: f32,
        fov_y_deg: f32,
        near_plane: f32,
        far_plane: f32,
    }

    /// A view as its file holds it: without `has_sun` or `has_mode` it leaves that as it is.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct SavedView {
        name: String,
        camera: ViewCamera,
        has_sun: bool,
        toward_sun: [f32; 3],
        has_mode: bool,
        mode: ViewMode,
    }

    /// `problem` is empty when `view` was read.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct LoadedView {
        view: SavedView,
        problem: String,
    }

    /// Where a flight puts the camera this frame, unless it is over.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct FlightStep {
        moves: bool,
        camera: ViewCamera,
    }

    extern "Rust" {
        type ViewBook;

        /// The view at a UTF-8 `file#name`, the file's first without a name.
        fn load_view(address: &[u8]) -> LoadedView;
        /// What the model file at this UTF-8 path goes by, in the editor's title and for its views.
        fn scene_name(path: &[u8]) -> String;
        /// Views kept as one file a scene in this UTF-8 folder; an empty one keeps them for the run only.
        fn new_view_book(folder: &[u8]) -> Box<ViewBook>;
        /// Takes up the views of the scene of this name. Empty when that worked, else why not.
        fn open_scene(self: &mut ViewBook, scene: &[u8]) -> String;
        fn saved_views(self: &ViewBook) -> Vec<SavedView>;
        /// Saves what is on screen as another view. Empty when that worked, else why not.
        fn add_view(
            self: &mut ViewBook,
            camera: ViewCamera,
            toward_sun: [f32; 3],
            mode: ViewMode,
        ) -> String;
        /// Takes one row of `saved_views` out. Empty when that worked, else why not.
        fn remove_view(self: &mut ViewBook, row: usize) -> String;
        /// Starts the flight through the views, or ends the one there is.
        fn toggle_flight(self: &mut ViewBook, camera: ViewCamera);
        fn end_flight(self: &mut ViewBook);
        fn is_flying(self: &ViewBook) -> bool;
        /// One frame of the flight from where the camera is. It ends where anything else moved the camera, so the caller
        /// takes the step's numbers over exactly.
        fn fly(self: &mut ViewBook, now_s: f64, camera: ViewCamera) -> FlightStep;
    }
}

/// `render_core`'s book, held by the C++ app.
#[derive(Default)]
pub struct ViewBook(view_book::ViewBook);

pub fn load_view(address: &[u8]) -> ffi::LoadedView {
    guarded(
        || {
            let read = text(address).and_then(|address| View::load(&address));
            match read {
                Ok(view) => ffi::LoadedView {
                    view: bridged(&view),
                    problem: String::new(),
                },
                Err(problem) => unread(problem),
            }
        },
        unread,
    )
}

/// `load_view`'s answer without a view.
fn unread(problem: String) -> ffi::LoadedView {
    ffi::LoadedView {
        problem,
        ..ffi::LoadedView::default()
    }
}

/// A path that is no UTF-8 names nothing.
pub fn scene_name(path: &[u8]) -> String {
    guarded(
        || views::scene_name(&text(path).unwrap_or_default()),
        nothing,
    )
}

pub fn new_view_book(folder: &[u8]) -> Box<ViewBook> {
    guarded(
        || {
            let mut book = view_book::ViewBook::default();
            if let Some(folder) = text(folder).ok().filter(|folder| !folder.is_empty()) {
                book.keep_in(Box::new(PathBuf::from(folder)));
            }
            Box::new(ViewBook(book))
        },
        nothing,
    )
}

impl ViewBook {
    pub fn open_scene(&mut self, scene: &[u8]) -> String {
        guarded(
            || problem(text(scene).and_then(|scene| self.0.open(&scene))),
            |reason| reason,
        )
    }

    pub fn saved_views(&self) -> Vec<ffi::SavedView> {
        guarded(|| self.0.views().iter().map(bridged).collect(), nothing)
    }

    pub fn add_view(
        &mut self,
        camera: ffi::ViewCamera,
        toward_sun: [f32; 3],
        mode: ffi::ViewMode,
    ) -> String {
        guarded(
            || problem(self.0.add(core_camera(camera), toward_sun, core_mode(mode))),
            |reason| reason,
        )
    }

    pub fn remove_view(&mut self, row: usize) -> String {
        guarded(|| problem(self.0.remove(row)), |reason| reason)
    }

    pub fn toggle_flight(&mut self, camera: ffi::ViewCamera) {
        guarded(|| self.0.toggle_flight(core_camera(camera)), nothing)
    }

    pub fn end_flight(&mut self) {
        guarded(|| self.0.end_flight(), nothing)
    }

    pub fn is_flying(&self) -> bool {
        guarded(|| self.0.is_flying(), nothing)
    }

    pub fn fly(&mut self, now_s: f64, camera: ffi::ViewCamera) -> ffi::FlightStep {
        guarded(
            || {
                let mut step = ffi::FlightStep::default();
                self.0.fly(now_s, &core_camera(camera), |next| {
                    step.moves = true;
                    step.camera = bridged_camera(next);
                    *next
                });
                step
            },
            nothing,
        )
    }
}

fn text(bytes: &[u8]) -> Result<String, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    Ok(text.to_owned())
}

fn problem(outcome: Result<(), String>) -> String {
    outcome.err().unwrap_or_default()
}

fn bridged(view: &View) -> ffi::SavedView {
    ffi::SavedView {
        name: view.name.clone(),
        camera: bridged_camera(&view.camera),
        has_sun: view.sun.is_some(),
        toward_sun: view.sun.map(|sun| sun.toward).unwrap_or_default(),
        has_mode: view.mode.is_some(),
        mode: bridged_mode(view.mode.unwrap_or_default()),
    }
}

fn bridged_camera(camera: &views::ViewCamera) -> ffi::ViewCamera {
    ffi::ViewCamera {
        eye: camera.eye,
        yaw_deg: camera.yaw_deg,
        pitch_deg: camera.pitch_deg,
        fov_y_deg: camera.fov_y_deg,
        near_plane: camera.near,
        far_plane: camera.far,
    }
}

fn core_camera(camera: ffi::ViewCamera) -> views::ViewCamera {
    views::ViewCamera {
        eye: camera.eye,
        yaw_deg: camera.yaw_deg,
        pitch_deg: camera.pitch_deg,
        fov_y_deg: camera.fov_y_deg,
        near: camera.near_plane,
        far: camera.far_plane,
    }
}

fn bridged_mode(mode: views::ViewMode) -> ffi::ViewMode {
    match mode {
        views::ViewMode::Forward => ffi::ViewMode::Forward,
        views::ViewMode::Deferred => ffi::ViewMode::Deferred,
        views::ViewMode::RayTraced => ffi::ViewMode::RayTraced,
        views::ViewMode::PathTraced => ffi::ViewMode::PathTraced,
    }
}

/// A number no mode has, which C++ could cast, is forward.
fn core_mode(mode: ffi::ViewMode) -> views::ViewMode {
    views::ViewMode::ALL
        .into_iter()
        .find(|&core| bridged_mode(core) == mode)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(x: f32) -> ffi::ViewCamera {
        ffi::ViewCamera {
            eye: [x, 1.0, 2.0],
            yaw_deg: -90.0,
            pitch_deg: 5.0,
            fov_y_deg: 45.0,
            near_plane: 0.1,
            far_plane: 100.0,
        }
    }

    #[test]
    fn a_view_saved_through_the_bridge_is_read_back_by_its_address() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("ansichten ä");
        let folder = folder.to_str().unwrap();
        let mut book = new_view_book(folder.as_bytes());
        assert_eq!(book.open_scene(b"Arena"), "");
        assert_eq!(
            book.add_view(camera(3.0), [0.0, 1.0, 0.5], ffi::ViewMode::RayTraced),
            ""
        );
        assert_eq!(
            book.add_view(camera(4.0), [0.0, 1.0, 0.0], ffi::ViewMode { repr: 9 }),
            ""
        );
        let views = book.saved_views();
        assert_eq!(views.len(), 2);
        assert_eq!(views[1].mode, ffi::ViewMode::Forward, "no mode has the 9");
        let loaded = load_view(format!("{folder}/arena.json#View").as_bytes());
        assert_eq!(loaded.problem, "");
        assert_eq!(loaded.view, views[0]);
        assert_eq!(
            loaded.view,
            ffi::SavedView {
                name: "View".to_owned(),
                camera: camera(3.0),
                has_sun: true,
                toward_sun: [0.0, 1.0, 0.5],
                has_mode: true,
                mode: ffi::ViewMode::RayTraced,
            }
        );
        assert_eq!(book.remove_view(0), "");
        assert_eq!(book.saved_views(), views[1..]);
    }

    #[test]
    fn a_scene_is_named_as_the_rust_app_names_it() {
        assert_eq!(scene_name(b"Models/plane.obj"), "Models/plane");
        assert_eq!(scene_name("Models/A/Bäume/c.gltf".as_bytes()), "Bäume/c");
        assert_eq!(scene_name(b"/tmp/scenes/arena.glb"), "scenes/arena");
        assert_eq!(scene_name(b"\xff"), "");
    }

    #[test]
    fn what_fails_says_why() {
        assert!(load_view(b"/nonexistent/a.json").problem.contains("a.json"));
        assert!(!load_view(b"\xff").problem.is_empty());
        let mut book = new_view_book(b"");
        assert!(!book.open_scene(b"\xff").is_empty());
        assert_eq!(book.open_scene(b"kept for the run"), "");
        let broken = ffi::ViewCamera {
            far_plane: f32::NAN,
            ..camera(1.0)
        };
        let dir = tempfile::tempdir().unwrap();
        let mut kept = new_view_book(dir.path().to_str().unwrap().as_bytes());
        assert_eq!(kept.open_scene(b"a"), "");
        let problem = kept.add_view(broken, [0.0, 1.0, 0.0], ffi::ViewMode::Forward);
        assert!(problem.contains("camera.far"), "{problem}");
    }

    #[test]
    fn a_flight_moves_the_camera_until_it_is_over() {
        let mut book = ViewBook::default();
        for x in [1.0, 2.0] {
            book.add_view(camera(x), [0.0, 1.0, 0.0], ffi::ViewMode::Forward);
        }
        assert_eq!(book.fly(0.0, camera(0.0)), ffi::FlightStep::default());
        book.toggle_flight(camera(0.0));
        assert!(book.is_flying());
        let first = book.fly(5.0, camera(0.0));
        assert!(first.moves && first.camera.eye == [1.0, 1.0, 2.0]);
        let last = book.fly(60.0, first.camera);
        assert!(last.moves && (last.camera.eye[0] - 2.0).abs() < 1e-3);
        assert!(!book.is_flying());
        book.toggle_flight(last.camera);
        book.end_flight();
        assert!(!book.is_flying());
    }

    #[test]
    fn every_mode_crosses_and_comes_back() {
        for mode in views::ViewMode::ALL {
            assert_eq!(core_mode(bridged_mode(mode)), mode);
        }
        let plain = View {
            name: "plain".to_owned(),
            camera: core_camera(camera(0.0)),
            sun: None,
            mode: None,
            seconds: View::SECONDS,
        };
        assert!(!bridged(&plain).has_sun && !bridged(&plain).has_mode);
    }
}
