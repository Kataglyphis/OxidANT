//! The app's scenes: the library, the load in flight, what is loaded, and the start view `FrameScene` returns to.

use std::sync::Arc;

use kataglyphis_render_core::load_notice;

use super::framing::{self, Framing};
use super::library::{ModelLibrary, SceneSource};
use super::loader::{LoadOutcome, LoadProgress, SceneLoader, SceneRequest};
use super::scene_meta::SceneMeta;
use super::tools::SceneTools;
use super::views::SceneViews;
use super::StudioApp;
use crate::scene::camera::OrbitCamera;
use crate::scene::controller::OrbitController;
use crate::scene::CpuScene;
use crate::ui::editor::{ModelSource, SceneStatus};

/// A line the status bar shows until the next load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// Something to do, such as fetching the scenes.
    Hint(String),
    /// A load that failed; the scene before it stays.
    Error(String),
}

/// What the app knows about scenes beyond the one uploaded.
pub(super) struct SceneState {
    library: ModelLibrary,
    /// The library row the renderer holds, which the library marks; `None` for a drop or the stand-in.
    loaded: Option<usize>,
    loader: SceneLoader,
    notice: Option<Notice>,
    meta: SceneMeta,
    /// The loaded scene's credit: its `asset.copyright`, else the `ATTRIBUTION.txt` beside its file.
    credit: Option<String>,
    /// The loaded scene's start view.
    framing: Option<Framing>,
    /// The shell's camera, whose direction and field of view a bounds fit keeps.
    base: OrbitCamera,
}

impl SceneState {
    pub(super) fn new(base: OrbitCamera) -> Self {
        Self {
            library: ModelLibrary::default(),
            loaded: None,
            loader: SceneLoader::default(),
            notice: None,
            meta: SceneMeta::default(),
            credit: None,
            framing: None,
            base,
        }
    }

    /// The editor's view of it for one pass.
    pub(super) fn status<'a>(&'a self, views: &'a SceneViews) -> SceneStatus<'a> {
        SceneStatus {
            library: &self.library,
            loaded: self.loaded,
            loading: self.loader.progress(),
            notice: self.notice.as_ref(),
            credit: self.credit.as_deref(),
            views: views.book.views(),
            flying: views.book.is_flying(),
            ..SceneStatus::empty()
        }
    }
}

impl StudioApp {
    pub fn library(&self) -> &ModelLibrary {
        &self.scene.library
    }

    /// Replaces the library; `loaded` is the row the scene on screen came from, if any.
    pub fn set_library(&mut self, library: ModelLibrary, loaded: Option<usize>) {
        self.scene.library = library;
        self.scene.loaded = loaded.filter(|&row| row < self.scene.library.entries().len());
    }

    /// The library row the renderer holds.
    pub fn loaded_entry(&self) -> Option<usize> {
        self.scene.loaded
    }

    pub fn notice(&self) -> Option<&Notice> {
        self.scene.notice.as_ref()
    }

    pub fn set_notice(&mut self, notice: Option<Notice>) {
        self.scene.notice = notice;
    }

    /// The loader options every later load parses with; a shell reads them at its start ([`load_options_from_env`]).
    ///
    /// [`load_options_from_env`]: super::loader::load_options_from_env
    pub fn set_load_options(&mut self, options: crate::asset::gltf_loader::LoadOptions) {
        self.scene.loader.set_options(options);
    }

    pub fn load_progress(&self) -> Option<&LoadProgress> {
        self.scene.loader.progress()
    }

    pub fn is_loading(&self) -> bool {
        self.scene.loader.is_busy()
    }

    /// The loaded scene's credit, which its licence asks to show: `asset.copyright`, else its folder's `ATTRIBUTION.txt`.
    pub fn scene_credit(&self) -> Option<&str> {
        self.scene.credit.as_deref()
    }

    /// The loaded scene's start view and fly speed.
    pub fn scene_framing(&self) -> Option<&Framing> {
        self.scene.framing.as_ref()
    }

    /// Starts loading library row `row`; the scene on screen stays until the new one is ready.
    pub fn open_entry(&mut self, row: usize) {
        let Some(entry) = self.scene.library.entry(row) else {
            return;
        };
        let request = match &entry.source {
            SceneSource::File(path) => SceneRequest::File(path.clone()),
            SceneSource::Embedded(bytes) => SceneRequest::Bytes(Arc::from(*bytes)),
            SceneSource::Url(url) => SceneRequest::Url(url.clone()),
        };
        let name = entry.leaf().to_owned();
        self.scene.notice = None;
        self.scene.loader.start(Some(row), &name, request);
    }

    /// Starts loading a file, a command-line argument or a drop, which joins the library unless a row reads it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_path(&mut self, path: &std::path::Path) {
        let cwd = std::env::current_dir().unwrap_or_default();
        let row = self.scene.library.file_row(path, &cwd);
        self.open_entry(row);
    }

    /// Starts loading a whole .gltf or .glb from memory, a browser drop, which no library row holds.
    pub fn open_bytes(&mut self, name: &str, bytes: Vec<u8>) {
        self.scene.notice = None;
        self.scene
            .loader
            .start(None, name, SceneRequest::Bytes(bytes.into()));
    }

    /// Finishes the load in flight now, for snapshots and tests; false when it is still running at `timeout`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn finish_loading(&mut self, timeout: std::time::Duration) -> bool {
        if let Some(outcome) = self.scene.loader.wait(timeout) {
            self.adopt(outcome);
        }
        !self.is_loading()
    }

    /// Shows the C++ cube map from `dir`; when its faces do not load, the procedural sky stays and the log says why.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_skybox(&mut self, dir: &std::path::Path) -> bool {
        match crate::asset::skybox::CubemapFaces::load_dir(dir) {
            Ok(faces) => {
                self.set_skybox_faces(&faces);
                true
            }
            Err(error) => {
                log::warn!("Keeping the procedural sky: {error:#}");
                false
            }
        }
    }

    /// Grades the picture with the `.cube` file at `path`; one that does not load grades nothing, and the log says why.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_color_table(&mut self, path: &std::path::Path) -> bool {
        match kataglyphis_assets::color_lut::ColorLut::load(path) {
            Ok(table) => {
                self.renderer.set_color_table(&self.gpu, Some(&table));
                true
            }
            Err(error) => {
                log::warn!("Showing the picture ungraded: {error:#}");
                false
            }
        }
    }

    /// Shows `faces` as the skybox from the next frame on; the browser's fetch lands here, the native folder too.
    /// Also lights the scene with the cube: reflections, diffuse ambient and the path tracer's misses, as C++ does.
    pub fn set_skybox_faces(&mut self, faces: &crate::asset::skybox::CubemapFaces) {
        self.renderer.set_skybox(&self.gpu, faces);
        let panorama = crate::render::ibl::EquirectImage::from_cubemap(faces, 256, 128);
        self.renderer.set_environment(&self.gpu, &panorama);
    }

    /// Swaps in `scene` at once, framed and lit as a load would be; no library row holds it.
    pub fn load_scene(&mut self, scene: CpuScene) {
        self.upload_loaded(scene, SceneMeta::default(), None);
        self.scene.loaded = None;
        let forgotten = self.views.book.open("");
        self.report(forgotten);
    }

    /// Back to the loaded scene's start view, which the user asked for, so the idle spin stays off.
    pub fn frame_scene(&mut self) {
        self.apply_framing();
        self.controller.auto_orbit = false;
    }

    /// Takes a finished load once per frame, before the editor pass reads the state.
    pub(super) fn poll_scene(&mut self) {
        if let Some(outcome) = self.scene.loader.poll() {
            self.adopt(outcome);
        }
    }

    fn adopt(&mut self, outcome: LoadOutcome) {
        let loaded = match outcome.result {
            Ok(loaded) => loaded,
            Err(error) => {
                log::error!("Failed to load {}: {error}", outcome.name);
                self.scene.notice = Some(Notice::Error(load_notice::failed_text(
                    &outcome.name,
                    &error,
                )));
                self.show_pending_view(false);
                return;
            }
        };
        if let Some(row) = outcome.entry {
            self.scene.library.set_credit(row, loaded.credit.clone());
        }
        let entry = outcome.entry.and_then(|row| self.scene.library.entry(row));
        self.model = Some(match entry {
            Some(entry) => ModelSource {
                name: entry.display.clone(),
                path: entry.location.clone(),
            },
            None => ModelSource {
                name: outcome.name.clone(),
                path: outcome.name.clone(),
            },
        });
        self.upload_loaded(loaded.scene, loaded.meta, loaded.credit);
        self.scene.loaded = outcome.entry;
        self.open_views();
        self.show_pending_view(true);
    }

    /// A loaded scene's first directional light becomes the Sun, then the scene uploads without it.
    fn upload_loaded(&mut self, mut scene: CpuScene, meta: SceneMeta, credit: Option<String>) {
        if let Some(sun) = scene.take_sun() {
            self.renderer.adopt_sun(&sun);
        }
        self.upload(&scene, meta);
        self.scene.credit = credit;
        self.trace_from(Arc::new(scene));
    }

    /// The scene the renderer keeps for what it builds from it later: the tracer's hierarchies, the sky visibility.
    /// The tools take what a click needs of it.
    pub(super) fn trace_from(&mut self, scene: Arc<CpuScene>) {
        self.tools = SceneTools::of_scene(&scene);
        self.renderer.set_sky_visibility_source(Arc::clone(&scene));
        self.renderer.set_trace_source(scene);
    }

    /// The renderer takes `scene`; the camera starts at its framing, the idle spin and the wind over.
    pub(super) fn upload(&mut self, scene: &CpuScene, meta: SceneMeta) {
        self.renderer.upload_scene(&self.gpu, scene);
        let framing = framing::frame(scene, &meta, self.renderer.scene_bounds(), &self.scene.base);
        log::info!(
            "Uploaded {} primitives, {} triangles; start view from {:?}",
            scene.primitives.len(),
            scene.triangle_count(),
            framing.source
        );
        let auto_orbit = framing.auto_orbit();
        self.renderer.shadows.distance = framing.shadow_distance;
        self.scene.meta = meta;
        self.scene.framing = Some(framing);
        self.controller = OrbitController::default();
        self.apply_framing();
        self.controller.auto_orbit = auto_orbit;
        self.epoch_s = None;
    }

    fn apply_framing(&mut self) {
        let Some(framing) = &self.scene.framing else {
            return;
        };
        self.home = framing.camera.clone();
        self.camera = OrbitCamera {
            viewport: self.camera.viewport,
            ..framing.camera.clone()
        };
        self.fly.speed = framing.fly_speed;
        self.controller.radius_range = framing.radius_range;
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use glam::Vec3;

    use super::*;
    use crate::app::library::LibraryEntry;
    use crate::app::HostCaps;
    use crate::ui::editor::EditorAction;
    use crate::{load_gltf, GpuContext};

    fn asset(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/tests/assets")
            .join(name)
    }

    fn studio() -> Option<StudioApp> {
        let gpu = GpuContext::headless_or_skip()?;
        let scene = load_gltf(asset("cube_on_plane.gltf")).expect("the test scene loads");
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let home = OrbitCamera::default();
        Some(StudioApp::headless(
            gpu,
            &scene,
            home,
            HostCaps::default(),
            format,
        ))
    }

    #[test]
    fn a_library_row_loads_off_the_frame_at_its_camera_and_frame_scene_returns_there() {
        let Some(mut app) = studio() else {
            return;
        };
        assert!(
            app.scene_framing().is_some_and(Framing::auto_orbit),
            "the cube is fitted to its bounds"
        );
        let entries = ["cube_textured.gltf", "cube_animated.gltf"]
            .map(|name| LibraryEntry::file(&asset(name), name.to_owned()));
        app.set_library(ModelLibrary::new(entries.to_vec()), None);
        assert!(app.act(vec![EditorAction::LoadModel(1)]).is_empty());
        assert!(app.is_loading(), "the load runs off the frame");
        assert!(app.finish_loading(Duration::from_secs(60)));
        assert_eq!(app.loaded_entry(), Some(1));
        let name = app.model.as_ref().map(|model| model.name.as_str());
        assert_eq!(name, Some("assets/cube_animated"));
        let start = app.camera.eye();
        assert!(
            start.abs_diff_eq(Vec3::new(0.0, 1.0, 5.0), 1e-3),
            "its camera: {start}"
        );
        assert!(
            !app.controller.auto_orbit,
            "an authored camera does not spin"
        );
        app.camera.yaw_deg += 90.0;
        assert!(app.act(vec![EditorAction::FrameScene]).is_empty());
        assert!(app.camera.eye().abs_diff_eq(start, 1e-3));
    }

    #[test]
    fn a_failed_load_keeps_the_scene_and_says_why() {
        let Some(mut app) = studio() else {
            return;
        };
        let before = app.model.clone();
        app.open_path(Path::new("/nonexistent/broken.gltf"));
        assert!(app.finish_loading(Duration::from_secs(60)));
        assert_eq!(app.model, before);
        assert_eq!(
            app.loaded_entry(),
            None,
            "the row joined the library, nothing is marked loaded"
        );
        match app.notice() {
            Some(Notice::Error(text)) => assert!(text.contains("broken"), "{text}"),
            other => panic!("expected an error notice, got {other:?}"),
        }
    }
}
