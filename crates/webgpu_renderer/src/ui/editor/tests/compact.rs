//! The phone's editor: one menu, the docks as a sheet over the scene, finger-sized rows.

use super::*;
use crate::ui::theme::TOUCH_TARGET;

const PHONE: HostCaps = HostCaps {
    quit: false,
    screenshot: false,
    hot_reload: false,
    relaunch: false,
    vsync: false,
    touch: true,
};

/// A phone held upright: 390 x 800 CSS pixels below the page's header, three pixels each.
fn phone() -> Harness {
    let mut studio = Harness::new((390.0, 800.0), 3.0);
    studio.caps = PHONE;
    studio.frame(Vec::new());
    studio
}

/// The bar is a touch frame and its margin, the status bar a touch frame.
const BAR: f32 = TOUCH_TARGET + 6.0;

#[test]
fn a_phone_folds_the_bar_into_one_menu_and_gives_the_scene_the_whole_room() {
    let mut studio = phone();
    let viewport = studio.frame(Vec::new()).viewport;
    assert!(studio.editor.is_compact() && studio.editor.is_touch_sized());
    // Laid out, not the style's number: a later style install that shrinks the rows shows here.
    assert!(
        studio.editor.menu_height() >= TOUCH_TARGET,
        "the Menu button is {} points high",
        studio.editor.menu_height()
    );
    let expected = Rect::from_min_max(pos2(0.0, BAR), pos2(390.0, 800.0 - TOUCH_TARGET));
    assert_near(studio.scene_rect(viewport), expected);
    let texts = painted_texts(&mut studio);
    let shows = |label: &str| texts.iter().any(|(text, _)| text == label);
    assert!(shows("Menu"));
    for hidden in ["File", "View", "SCENE", "LIBRARY"] {
        assert!(!shows(hidden), "{hidden} shows before the menu opens it");
    }
    assert_eq!(
        studio
            .ctx
            .style_of(egui::Theme::Dark)
            .spacing
            .interact_size
            .y,
        TOUCH_TARGET
    );
}

#[test]
fn the_menu_opens_a_sheet_over_the_scene_and_its_close_button_shuts_it() {
    let mut studio = phone();
    let before = studio.frame(Vec::new()).viewport;
    click_text(&mut studio, "Menu");
    assert!(egui::Popup::is_any_open(&studio.ctx), "the menu opens");
    click_text(&mut studio, "Inspector");
    assert_eq!(studio.editor.sheet(), Some(Sheet::Inspector));
    assert!(
        !egui::Popup::is_any_open(&studio.ctx),
        "a pick closes the menu"
    );
    let after = studio.frame(Vec::new()).viewport;
    assert_eq!(
        before, after,
        "a sheet lies over the scene, it takes no room"
    );
    assert!(studio.text_rect("Inspector").is_some(), "the sheet's title");
    // The close button: a touch square at the sheet's top right, inside the window padding.
    let (x, y) = (
        390.0 - 12.0 - TOUCH_TARGET * 0.5,
        BAR + 10.0 + TOUCH_TARGET * 0.5,
    );
    studio.frame(click(x, y));
    assert_eq!(studio.editor.sheet(), None);
}

#[test]
fn a_row_picked_on_the_scene_sheet_opens_its_inspector_sheet() {
    let mut studio = phone();
    studio.editor.open_sheet(Some(Sheet::Scene));
    studio.frame(Vec::new());
    click_text(&mut studio, "Sun");
    assert_eq!(studio.editor.selection(), SceneObject::Sun);
    assert_eq!(studio.editor.sheet(), Some(Sheet::Inspector));
}

#[test]
fn a_finger_on_the_sheet_is_the_editors_and_on_the_scene_the_cameras() {
    let mut studio = phone();
    studio.editor.open_sheet(Some(Sheet::Profiler));
    studio.frame(Vec::new());
    studio.frame(vec![moved(200.0, 300.0)]);
    assert!(
        studio.ctx.is_pointer_over_egui(),
        "the sheet covers the scene's width"
    );
    studio.editor.open_sheet(None);
    studio.frame(Vec::new());
    studio.frame(vec![moved(200.0, 300.0)]);
    assert!(!studio.ctx.is_pointer_over_egui());
}

#[test]
fn a_phone_held_sideways_is_compact_and_a_mouse_in_that_window_is_not() {
    let mut sideways = Harness::new((844.0, 340.0), 3.0);
    sideways.caps = PHONE;
    sideways.frame(Vec::new());
    let viewport = sideways.frame(Vec::new()).viewport;
    assert!(sideways.editor.is_compact());
    assert_eq!((viewport.x0, viewport.x1), (0.0, 1.0));
    let mut mouse = Harness::new((844.0, 340.0), 1.0);
    mouse.frame(Vec::new());
    mouse.frame(Vec::new());
    assert!(!mouse.editor.is_compact() && !mouse.editor.is_touch_sized());
    assert_eq!(
        mouse
            .ctx
            .style_of(egui::Theme::Dark)
            .spacing
            .interact_size
            .y,
        crate::ui::theme::FRAME_HEIGHT
    );
}

#[test]
fn turning_a_phone_back_to_a_wide_window_restores_the_docks() {
    let mut studio = phone();
    studio.editor.open_sheet(Some(Sheet::Inspector));
    studio.size = (1600.0, 900.0);
    studio.frame(Vec::new());
    let viewport = studio.frame(Vec::new()).viewport;
    assert!(!studio.editor.is_compact());
    assert!(viewport.x0 > 0.0, "the scene dock is back: {viewport:?}");
}
