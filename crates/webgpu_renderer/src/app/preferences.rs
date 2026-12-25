//! The user's own defaults in the app: every setting that is no scene's and the editor's layout, kept when they ask and
//! taken up at the next start. Only the two viewers hand it a store; whatever else draws with this app starts as shipped.

use kataglyphis_render_core::preferences::Preferences;
use kataglyphis_render_core::text_store::TextStore;

use super::{Notice, StudioApp};
use crate::ui::editor::RendererSettings;

impl StudioApp {
    /// Keeps the user's defaults in `store` from now on, and with `take_up` starts from the ones it holds. A shell calls
    /// it after its own settings, which they go over, and after it asked for a scene, whose load clears the notice.
    pub fn set_preference_store(&mut self, store: Box<dyn TextStore>, take_up: bool) {
        self.preferences.keep_in(store);
        match self.preferences.open() {
            Ok(Some(kept)) if take_up => self.take_preferences(&kept),
            Ok(_) => {}
            Err(problem) => self.report(Err(problem)),
        }
    }

    fn take_preferences(&mut self, kept: &Preferences) {
        let mut settings = RendererSettings::of(&self.renderer, &self.gpu);
        settings.take_preferences(kept);
        settings.apply(&mut self.renderer, &mut self.gpu);
        self.editor
            .restore_layout(&kept.layout, self.overlay.context());
    }

    pub(super) fn save_preferences(&mut self) {
        let layout = self.editor.layout(self.overlay.context());
        let settings = RendererSettings::of(&self.renderer, &self.gpu);
        let wanted = settings.preferences(self.preferences.kept(), layout);
        let saved = self.preferences.save(&wanted);
        self.tell(saved);
    }

    pub(super) fn forget_preferences(&mut self) {
        let forgotten = self.preferences.forget();
        self.tell(forgotten);
    }

    /// Either way the status bar says it: nothing else on screen changes.
    fn tell(&mut self, answer: Result<String, String>) {
        match answer {
            Ok(done) => self.set_notice(Some(Notice::Hint(done))),
            Err(problem) => self.report(Err(problem)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::app::frame::tests::studio;
    use crate::app::OffscreenFrame;
    use crate::render::forward::RasterPath;
    use crate::render::tonemap::Tonemapper;
    use crate::ui::editor::EditorAction;

    /// An empty folder of this test's own, gone with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(test: &str) -> Self {
            let name = format!("kataglyphis-{test}-{}", std::process::id());
            let dir = std::env::temp_dir().join(name);
            let _ = std::fs::remove_dir_all(&dir);
            Self(dir)
        }

        fn store(&self) -> Box<dyn TextStore> {
            Box::new(self.0.clone())
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn act(app: &mut StudioApp, action: EditorAction) {
        assert!(app.act(vec![action]).is_empty(), "nothing for the shell");
    }

    fn now(app: &StudioApp) -> Preferences {
        let layout = app.editor.layout(app.overlay.context());
        RendererSettings::of(&app.renderer, &app.gpu).preferences(app.preferences.kept(), layout)
    }

    /// egui takes a new UI scale up with a later pass.
    fn pass(app: &mut StudioApp) {
        let frame = OffscreenFrame {
            size_px: [1600, 900],
            pixels_per_point: 1.0,
            now_s: 0.0,
            events: Vec::new(),
        };
        for _ in 0..2 {
            app.render_offscreen(&frame).expect("a frame");
        }
    }

    #[test]
    fn what_the_user_saves_is_the_next_runs_start_until_they_forget_it() {
        let folder = Folder::new("app-preferences");
        let Some(mut app) = studio() else {
            return;
        };
        let shipped = now(&app);
        app.set_preference_store(folder.store(), true);
        assert_eq!(now(&app), shipped, "nothing kept, nothing changed");
        app.renderer.raster_path = RasterPath::Deferred;
        app.renderer.tonemapper = Tonemapper::Agx;
        app.gpu.set_vsync(false);
        app.editor.prefs.show_profiler = false;
        app.overlay.context().set_zoom_factor(1.3);
        pass(&mut app);
        assert!(!folder.0.exists(), "nothing is saved before they ask");
        act(&mut app, EditorAction::SavePreferences);
        match app.notice() {
            Some(Notice::Hint(text)) => assert!(text.contains("preferences.json"), "{text}"),
            other => panic!("expected a hint, got {other:?}"),
        }
        let saved = now(&app);

        let mut next = studio().expect("the first one had a GPU");
        let distance = next.renderer.shadows.distance;
        next.set_preference_store(folder.store(), true);
        pass(&mut next);
        assert_eq!(now(&next), saved);
        assert_eq!(next.renderer.raster_path, RasterPath::Deferred);
        assert!(!next.gpu.vsync() && !next.editor.prefs.show_profiler);
        assert_eq!(next.overlay.context().zoom_factor(), 1.3);
        assert_eq!(next.renderer.shadows.distance, distance, "the scene's");

        let mut without = studio().expect("the first one had a GPU");
        without.set_preference_store(folder.store(), false);
        assert_eq!(now(&without), shipped, "asked to start as shipped");
        act(&mut without, EditorAction::ForgetPreferences);
        assert!(matches!(without.notice(), Some(Notice::Hint(_))));
        assert!(!folder.0.join("preferences.json").exists());
    }

    #[test]
    fn a_file_that_does_not_read_is_reported_and_changes_nothing() {
        let folder = Folder::new("unread-app-preferences");
        let Some(mut app) = studio() else {
            return;
        };
        let shipped = now(&app);
        std::fs::create_dir_all(&folder.0).unwrap();
        let file = folder.0.join("preferences.json");
        std::fs::write(&file, "my notes").unwrap();
        app.set_preference_store(folder.store(), true);
        match app.notice() {
            Some(Notice::Error(text)) => assert!(text.contains("preferences.json"), "{text}"),
            other => panic!("expected an error, got {other:?}"),
        }
        assert_eq!(now(&app), shipped);
        act(&mut app, EditorAction::SavePreferences);
        assert!(matches!(app.notice(), Some(Notice::Error(_))));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "my notes");
        act(&mut app, EditorAction::SavePreferences);
        assert!(matches!(app.notice(), Some(Notice::Hint(_))));
    }

    #[test]
    fn without_a_store_saving_says_so() {
        let Some(mut app) = studio() else {
            return;
        };
        act(&mut app, EditorAction::SavePreferences);
        assert!(matches!(app.notice(), Some(Notice::Error(_))));
    }
}
