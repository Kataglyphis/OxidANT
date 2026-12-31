//! The View menu's rows for the user's own defaults, and the layout they bring back.

use super::*;

#[test]
fn the_view_menu_saves_and_forgets_the_users_defaults() {
    for (row, action) in [
        ("Save as my defaults", EditorAction::SavePreferences),
        ("Forget my defaults", EditorAction::ForgetPreferences),
    ] {
        let mut studio = Harness::new((1600.0, 900.0), 1.0);
        studio.frame(Vec::new());
        click_text(&mut studio, "View");
        let rect = studio.text_rect(row).expect("the row shows");
        let center = rect.center();
        let output = studio.frame(click(center.x, center.y));
        assert_eq!(output.actions, [action]);
    }
}

#[test]
fn a_kept_layout_comes_back_and_reset_layout_still_gives_the_programs_own() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.editor.set_layout(DockPrefs::web());
    let kept = LayoutSettings {
        scene_width: 300.0,
        inspector_width: 280.0,
        profiler_height: 200.0,
        show_scene: true,
        show_inspector: false,
        show_profiler: true,
        ui_scale: 1.15,
    };
    studio.editor.restore_layout(&kept, &studio.ctx);
    // egui takes the scale up with a later pass.
    studio.frame(Vec::new());
    studio.frame(Vec::new());
    assert_eq!(studio.editor.layout(&studio.ctx), kept);
    let web = DockPrefs::web();
    assert_eq!(studio.editor.prefs.drop_order, web.drop_order);
    studio.editor.reset_layout(&studio.ctx);
    studio.frame(Vec::new());
    studio.frame(Vec::new());
    assert_eq!(studio.editor.prefs, web);
    assert_eq!(studio.ctx.zoom_factor(), 1.0);
}
