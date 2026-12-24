//! The Camera tab's saved views and the flight through them.

use super::*;
use kataglyphis_render_core::views::{ViewCamera, ViewMode};

fn view(name: &str, mode: Option<ViewMode>) -> View {
    View {
        name: name.to_owned(),
        camera: ViewCamera::of_orbit(&OrbitCamera::default()),
        sun: None,
        mode,
        seconds: View::SECONDS,
    }
}

/// What a click on `text` asks of the host.
fn asked(harness: &mut Harness, text: &str) -> Vec<EditorAction> {
    let rect = harness.text_rect(text).expect("the text is drawn");
    let center = rect.center();
    harness.frame(click(center.x, center.y)).actions
}

#[test]
fn the_camera_tab_saves_shows_and_removes_views() {
    let mut harness = Harness::new((1600.0, 900.0), 1.0);
    harness.editor.select(SceneObject::Camera);
    harness.frame(Vec::new());
    assert_eq!(
        asked(&mut harness, "Save this view"),
        [EditorAction::SaveView]
    );
    assert_eq!(asked(&mut harness, "Fly through"), [], "no views yet");
    harness.views = vec![view("the gate", Some(ViewMode::Deferred))];
    harness.frame(Vec::new());
    assert_eq!(asked(&mut harness, "Fly through"), [], "one is no way");
    assert_eq!(
        asked(&mut harness, "the gate"),
        [EditorAction::ShowView(0)]
    );
    assert!(harness.text_rect("Deferred").is_some(), "its mode");
    assert_eq!(
        asked(&mut harness, "Remove"),
        [EditorAction::RemoveView(0)]
    );
    harness.views.push(view("above", None));
    harness.frame(Vec::new());
    assert_eq!(
        asked(&mut harness, "above"),
        [EditorAction::ShowView(1)]
    );
    assert_eq!(
        asked(&mut harness, "Fly through"),
        [EditorAction::ToggleFlight]
    );
    harness.flying = true;
    harness.frame(Vec::new());
    assert_eq!(
        asked(&mut harness, "Stop"),
        [EditorAction::ToggleFlight]
    );
}
