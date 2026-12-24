//! The saved views of the scene on screen, kept where the program says, and the flight through them.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::flight::Flight;
use crate::views::{file_stem, View, ViewCamera, ViewFile, ViewMode, ViewSun};

/// Where a program keeps the view files, one a scene.
pub trait ViewStore {
    /// The text filed under `stem`, `None` before the first.
    fn read(&self, stem: &str) -> Result<Option<String>, String>;
    fn write(&self, stem: &str, text: &str) -> Result<(), String>;
    /// What a message calls the file.
    fn place(&self, stem: &str) -> String;
}

/// `<folder>/<stem>.json`; the folder is made with the first view.
impl ViewStore for PathBuf {
    fn read(&self, stem: &str) -> Result<Option<String>, String> {
        match std::fs::read_to_string(self.place(stem)) {
            Ok(text) => Ok(Some(text)),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.to_string()),
        }
    }

    fn write(&self, stem: &str, text: &str) -> Result<(), String> {
        // Beside the file and then over it, so a full disk leaves the views there were.
        let new = self.join(format!("{stem}.json.new"));
        std::fs::create_dir_all(Path::new(self))
            .and_then(|()| std::fs::write(&new, text))
            .and_then(|()| std::fs::rename(&new, self.place(stem)))
            .map_err(|err| err.to_string())
    }

    fn place(&self, stem: &str) -> String {
        self.join(format!("{stem}.json")).display().to_string()
    }
}

/// One scene's views; without a store, or a scene's name, they end with the program.
pub struct ViewBook {
    store: Option<Box<dyn ViewStore>>,
    file: ViewFile,
    /// The scene's file is there but does not read, so nothing is written over it.
    unreadable: bool,
    playing: Option<Playing>,
}

struct Playing {
    flight: Flight,
    /// The program's seconds at the first frame.
    started_s: Option<f64>,
    /// The camera as the last frame left it: any other means that someone moved it.
    placed: ViewCamera,
}

impl Default for ViewBook {
    fn default() -> Self {
        Self {
            store: None,
            file: ViewFile::new("", Vec::new()),
            unreadable: false,
            playing: None,
        }
    }
}

impl ViewBook {
    pub fn views(&self) -> &[View] {
        &self.file.views
    }

    pub fn is_flying(&self) -> bool {
        self.playing.is_some()
    }

    /// Keeps every scene's views in `store` from the next [`Self::open`] on.
    pub fn keep_in(&mut self, store: Box<dyn ViewStore>) {
        self.store = Some(store);
    }

    /// Takes up `scene`'s views; an error says why its file does not read, and the scene then has none.
    pub fn open(&mut self, scene: &str) -> Result<(), String> {
        self.playing = None;
        self.unreadable = false;
        self.file = ViewFile::new(scene, Vec::new());
        let Some((store, stem)) = self.kept() else {
            return Ok(());
        };
        let views = store.read(&stem).and_then(|text| match text {
            Some(text) => ViewFile::parse(&text).map(|file| file.views),
            None => Ok(Vec::new()),
        });
        match views {
            Ok(views) => {
                self.file.views = views;
                Ok(())
            }
            Err(problem) => {
                let place = store.place(&stem);
                self.unreadable = true;
                Err(format!("{place}: {problem}"))
            }
        }
    }

    fn kept(&self) -> Option<(&dyn ViewStore, String)> {
        let store = self.store.as_deref()?;
        (!self.file.scene.is_empty()).then(|| (store, file_stem(&self.file.scene)))
    }

    /// Adds what is on screen as another view; an error says why it is not saved, and it then lasts until the end.
    pub fn add(
        &mut self,
        camera: ViewCamera,
        toward_sun: [f32; 3],
        mode: ViewMode,
    ) -> Result<(), String> {
        self.playing = None;
        self.file.views.push(View {
            name: self.file.free_name("View"),
            camera,
            sun: Some(ViewSun { toward: toward_sun }),
            mode: Some(mode),
            seconds: View::SECONDS,
        });
        self.save()
    }

    /// Takes view `row` out; there may be none.
    pub fn remove(&mut self, row: usize) -> Result<(), String> {
        if row >= self.file.views.len() {
            return Ok(());
        }
        self.playing = None;
        self.file.views.remove(row);
        self.save()
    }

    fn save(&self) -> Result<(), String> {
        let Some((store, stem)) = self.kept() else {
            return Ok(());
        };
        let place = store.place(&stem);
        if self.unreadable {
            return Err(format!(
                "{place} holds something else, so the views are not saved"
            ));
        }
        self.file
            .to_json()
            .and_then(|text| store.write(&stem, &text))
            .map_err(|problem| format!("The views are not saved in {place}: {problem}"))
    }

    /// Starts the flight through the views from its first, or ends the one there is; `camera` is the one on screen.
    pub fn toggle_flight(&mut self, camera: ViewCamera) {
        if self.playing.take().is_none() {
            self.playing = Flight::new(&self.file.views).map(|flight| Playing {
                flight,
                started_s: None,
                placed: camera,
            });
        }
    }

    pub fn end_flight(&mut self) {
        self.playing = None;
    }

    /// Moves the camera on, which reads `camera` now; `place` puts it somewhere and returns what it reads then. The
    /// flight ends at its last view, or where anything else has moved the camera.
    pub fn fly(
        &mut self,
        now_s: f64,
        camera: &ViewCamera,
        place: impl FnOnce(&ViewCamera) -> ViewCamera,
    ) {
        let Some(mut playing) = self.playing.take() else {
            return;
        };
        // The clip planes keep themselves apart in an editor, which moves no camera.
        let look = |camera: &ViewCamera| {
            let angles = [camera.yaw_deg, camera.pitch_deg, camera.fov_y_deg];
            (camera.eye, angles)
        };
        if look(&playing.placed) != look(camera) {
            return;
        }
        let time = (now_s - *playing.started_s.get_or_insert(now_s)) as f32;
        playing.placed = place(&playing.flight.camera(time));
        if time < playing.flight.seconds() {
            self.playing = Some(playing);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::tests::view;

    /// An empty folder of this test's own, gone with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(test: &str) -> Self {
            let name = format!("kataglyphis-{test}-{}", std::process::id());
            let dir = std::env::temp_dir().join(name);
            let _ = std::fs::remove_dir_all(&dir);
            Self(dir)
        }

        fn book(&self, scene: &str) -> ViewBook {
            let mut book = ViewBook::default();
            book.keep_in(Box::new(self.0.clone()));
            book.open(scene).unwrap();
            book
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn camera(x: f32) -> ViewCamera {
        view("", [x, 1.0, 0.0], 30.0).camera
    }

    fn add(book: &mut ViewBook, x: f32) -> Result<(), String> {
        book.add(camera(x), [0.0, 1.0, 0.0], ViewMode::Deferred)
    }

    fn names(book: &ViewBook) -> Vec<&str> {
        book.views().iter().map(|view| view.name.as_str()).collect()
    }

    #[test]
    fn views_come_back_in_the_next_run_under_their_scenes_name() {
        let folder = Folder::new("view-book");
        let mut book = folder.book("The Arena.gltf");
        assert!(book.views().is_empty() && !folder.0.exists());
        for x in [1.0, 2.0, 3.0] {
            add(&mut book, x).unwrap();
        }
        book.remove(0).unwrap();
        book.remove(9).unwrap();
        assert!(folder.0.join("the-arena.json").is_file());
        let mut next = folder.book("The Arena.gltf");
        assert_eq!(next.views(), book.views());
        assert_eq!(names(&next), ["View 2", "View 3"]);
        assert_eq!(next.views()[0].camera, camera(2.0));
        assert_eq!(next.views()[0].mode, Some(ViewMode::Deferred));
        add(&mut next, 4.0).unwrap();
        assert_eq!(names(&next)[2], "View");
        assert!(folder.book("Another").views().is_empty());
    }

    #[test]
    fn a_file_that_does_not_read_is_reported_and_left_alone() {
        let folder = Folder::new("broken-view-book");
        let path = folder.0.join("cube.json");
        std::fs::create_dir_all(&folder.0).unwrap();
        std::fs::write(&path, r#"{"version": 9}"#).unwrap();
        let mut book = folder.book("");
        let problem = book.open("cube").unwrap_err();
        assert!(problem.contains("cube.json: version 9"), "{problem}");
        assert!(add(&mut book, 1.0).unwrap_err().contains("not saved"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), r#"{"version": 9}"#);
        // The next scene has a file of its own.
        book.open("sphere").unwrap();
        add(&mut book, 1.0).unwrap();
        // A folder where the file should be is an error too, not a scene without views.
        std::fs::create_dir(folder.0.join("dir.json")).unwrap();
        assert!(book.open("dir").is_err());
        let problem = folder.0.write("dir", "{}").unwrap_err();
        assert!(!problem.is_empty());
    }

    #[test]
    fn a_view_that_cannot_be_written_says_so_and_stays_for_the_run() {
        let folder = Folder::new("full-view-book");
        std::fs::write(&folder.0, "a file where the folder should be").unwrap();
        let mut book = ViewBook::default();
        book.keep_in(Box::new(folder.0.join("views")));
        let _ = book.open("cube");
        book.unreadable = false;
        let problem = add(&mut book, 1.0).unwrap_err();
        assert!(
            problem.starts_with("The views are not saved in"),
            "{problem}"
        );
        assert_eq!(names(&book), ["View"]);
        std::fs::remove_file(&folder.0).unwrap();
    }

    #[test]
    fn without_a_store_or_a_name_nothing_is_written() {
        let folder = Folder::new("nameless-view-book");
        for mut book in [folder.book(""), ViewBook::default()] {
            add(&mut book, 1.0).unwrap();
            assert_eq!(names(&book), ["View"]);
            book.open("").unwrap();
            assert!(book.views().is_empty(), "another scene");
        }
        assert!(!folder.0.exists());
    }

    /// The camera a flight moves, as a program holds it.
    fn fly(book: &mut ViewBook, now_s: f64, camera: &mut ViewCamera) {
        let read = *camera;
        book.fly(now_s, &read, |next| {
            *camera = *next;
            *next
        });
    }

    #[test]
    fn a_flight_runs_from_the_first_view_to_the_last_and_ends_there() {
        let mut book = ViewBook::default();
        let mut now = camera(7.0);
        book.toggle_flight(now);
        assert!(!book.is_flying(), "no views, no flight");
        for x in [1.0, 2.0] {
            add(&mut book, x).unwrap();
        }
        book.toggle_flight(now);
        // The clock starts with the first frame, however long the program ran before.
        fly(&mut book, 100.0, &mut now);
        assert_eq!(now.eye[0], 1.0);
        // The planes' sliders may keep them apart meanwhile.
        now.far *= 2.0;
        fly(&mut book, 101.5, &mut now);
        assert!(book.is_flying() && (now.eye[0] - 1.5).abs() < 1e-3);
        fly(&mut book, 103.0, &mut now);
        assert!(!book.is_flying() && (now.eye[0] - 2.0).abs() < 1e-3);
        let rest = now;
        fly(&mut book, 104.0, &mut now);
        assert_eq!(now, rest);
    }

    #[test]
    fn a_flight_ends_when_asked_and_when_the_camera_or_the_views_change() {
        let mut book = ViewBook::default();
        let mut now = camera(0.0);
        for x in [1.0, 2.0] {
            add(&mut book, x).unwrap();
        }
        let ways: [fn(&mut ViewBook, &mut ViewCamera); 6] = [
            |book, now| book.toggle_flight(*now),
            |book, _| book.end_flight(),
            |book, _| add(book, 3.0).unwrap(),
            |book, _| book.remove(0).unwrap(),
            |_, now| now.yaw_deg += 1.0,
            |_, now| now.eye[2] += 0.01,
        ];
        for (i, change) in ways.into_iter().enumerate() {
            book.toggle_flight(now);
            fly(&mut book, 1.0, &mut now);
            assert!(book.is_flying());
            change(&mut book, &mut now);
            let left = now;
            fly(&mut book, 2.0, &mut now);
            assert!(!book.is_flying(), "way {i}");
            assert_eq!(now, left, "way {i}: the camera stays");
        }
        book.toggle_flight(now);
        book.open("another scene").unwrap();
        assert!(!book.is_flying());
    }
}
