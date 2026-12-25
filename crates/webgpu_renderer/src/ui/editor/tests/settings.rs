//! The C++ rows the renderer now backs: the Sun's shadows, the skybox switch, the model transform, frustum culling
//! and VSync.

use egui::Pos2;
use glam::Vec3;
use kataglyphis_render_core::atmosphere::AtmosphereSettings;
use kataglyphis_render_core::fog::FogSettings;

use super::*;
use crate::render::model_transform::ModelTransform;

/// The knob of the switch at the right end of `caption`'s line.
pub(super) fn switch_of(studio: &mut Harness, caption: &str) -> Pos2 {
    let line = studio
        .text_rect(caption)
        .unwrap_or_else(|| panic!("{caption} is painted"));
    let (_, full) = studio.painted_frame(Vec::new());
    let mut knobs = Vec::new();
    for clipped in &full.shapes {
        collect_squares(&clipped.shape, &mut knobs);
    }
    full.drop_without_applying_deltas();
    knobs
        .into_iter()
        .rfind(|knob| (knob.y - line.center().y).abs() < 4.0 && knob.x > line.right())
        .unwrap_or_else(|| panic!("no switch on the {caption} line"))
}

fn collect_squares(shape: &egui::Shape, knobs: &mut Vec<Pos2>) {
    match shape {
        egui::Shape::Rect(knob) if (knob.rect.width() - knob.rect.height()).abs() < 0.01 => {
            knobs.push(knob.rect.center());
        }
        egui::Shape::Vec(shapes) => shapes
            .iter()
            .for_each(|shape| collect_squares(shape, knobs)),
        _ => {}
    }
}

/// Showing the tab leaves an unlisted resolution alone; the renderer draws its nearest listed size, 512.
#[test]
fn the_sun_tab_does_not_rewrite_an_unlisted_shadow_resolution() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.settings.shadows.resolution = 600;
    studio.editor.select(SceneObject::Sun);
    studio.frame(Vec::new());
    studio.frame(Vec::new());
    assert_eq!(studio.settings.shadows.resolution, 600);
    click_text(&mut studio, "1024");
    assert_eq!(studio.settings.shadows.resolution, 1024);
}

/// The digits stand in the slider's middle, so a click on them takes half the range.
#[test]
fn the_suns_size_slides_between_a_hard_sun_and_ten_degrees() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.editor.select(SceneObject::Sun);
    studio.frame(Vec::new());
    assert!(studio.text_rect("Size").is_some());
    let digits = studio.text_rect("0.53").expect("the real sun's size");
    studio.frame(click(digits.center().x, digits.center().y));
    let size = studio.settings.sun_angular_size;
    assert!((size - 5.0).abs() < 0.1, "{size}");
    let far_left = Pos2::new(digits.center().x - 400.0, digits.center().y);
    drag(&mut studio, digits.center(), far_left);
    assert_eq!(studio.settings.sun_angular_size, 0.0);
    assert!(studio.text_rect("0.00").is_some());
}

#[test]
fn the_shadows_section_writes_every_cpp_control_and_its_switch_disables_them() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.editor.select(SceneObject::Sun);
    studio.frame(Vec::new());
    assert!(
        studio.text_rect("3 cascades").is_some(),
        "the outliner names them"
    );
    click_text(&mut studio, "4096");
    // The cascade row paints its 1 before the radius row does.
    click_text(&mut studio, "1");
    click_text(&mut studio, "5");
    let shadows = studio.settings.shadows;
    assert_eq!(
        (
            shadows.resolution,
            shadows.cascade_count,
            shadows.pcf_radius
        ),
        (4096, 1, 5)
    );
    let knob = switch_of(&mut studio, "Soft edges");
    studio.frame(click(knob.x, knob.y));
    assert!(!studio.settings.shadows.soft_edges);
    assert!(studio.text_rect("1 cascades").is_some());
    let knob = switch_of(&mut studio, "SHADOWS");
    studio.frame(click(knob.x, knob.y));
    assert!(!studio.settings.shadows.enabled);
    click_text(&mut studio, "512");
    assert_eq!(
        studio.settings.shadows.resolution, 4096,
        "the grid is disabled"
    );
    assert!(studio.text_rect("no shadows").is_some());
}

#[test]
fn the_light_shadows_switch_is_its_own_and_outlives_the_suns() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.editor.select(SceneObject::Sun);
    studio.frame(Vec::new());
    let knob = switch_of(&mut studio, "SHADOWS");
    studio.frame(click(knob.x, knob.y));
    assert!(!studio.settings.shadows.enabled);
    assert!(
        studio.settings.shadows.punctual,
        "the sun's switch leaves the lights' alone"
    );
    let knob = switch_of(&mut studio, "LIGHT SHADOWS");
    studio.frame(click(knob.x, knob.y));
    assert!(!studio.settings.shadows.punctual);
}

#[test]
fn the_skybox_eye_and_the_sky_tab_switch_both_toggle_the_skybox() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.frame(Vec::new());
    let row = studio.text_rect("Skybox").expect("the outliner row");
    // The eye's ink ends where a detail ends, such as the Sun row's.
    let detail = studio
        .text_rect("3 cascades")
        .expect("the Sun row's detail");
    studio.frame(click(detail.right() - 6.0, row.center().y));
    assert!(!studio.settings.skybox_enabled);
    assert_eq!(
        studio.editor.selection(),
        SceneObject::Model,
        "the eye selects nothing"
    );
    studio.editor.select(SceneObject::Skybox);
    studio.frame(Vec::new());
    assert!(
        studio.text_rect("Procedural").is_some(),
        "no cube map is loaded"
    );
    let knob = switch_of(&mut studio, "SKYBOX");
    studio.frame(click(knob.x, knob.y));
    assert!(studio.settings.skybox_enabled);
    studio.stats.cubemap = true;
    studio.frame(Vec::new());
    assert!(studio.text_rect("Cube map").is_some());
}

/// The digits stand in the slider's middle, so a click on them takes half the range.
#[test]
fn the_sky_tab_picks_the_computed_sky_its_haze_and_its_distance() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.editor.select(SceneObject::Skybox);
    studio.frame(Vec::new());
    let digits = studio.text_rect("1.00").expect("a clear day's haze");
    let middle = digits.center();
    studio.frame(click(middle.x, middle.y));
    assert_eq!(
        studio.settings.atmosphere,
        AtmosphereSettings::default(),
        "the photo has no haze to set"
    );
    click_text(&mut studio, "Atmosphere");
    assert!(studio.settings.atmosphere.enabled);
    let note = "No cube map loaded, so the procedural sky stands in.";
    assert!(studio.text_rect(note).is_none(), "no photo is missed");
    studio.frame(click(middle.x, middle.y));
    let haze = studio.settings.atmosphere.haze;
    assert!((haze - 5.0).abs() < 0.1, "{haze}");
    let digits = studio.text_rect("0.0 km").expect("no air before a room");
    let middle = digits.center();
    studio.frame(click(middle.x, middle.y));
    let distance = studio.settings.atmosphere.distance;
    assert!((distance - 25.0).abs() < 0.5, "{distance}");
    click_text(&mut studio, "Photo");
    assert!(!studio.settings.atmosphere.enabled);
}

/// The digits stand in the slider's middle, so a click on them takes half the range.
#[test]
fn the_sky_tab_switches_the_fog_and_sets_its_three_rows() {
    let mut studio = Harness::new((1600.0, 1300.0), 1.0);
    studio.editor.select(SceneObject::Skybox);
    studio.frame(Vec::new());
    let digits = ["0.40", "0.20", "0.60"].map(|shown| {
        let rect = studio.text_rect(shown);
        rect.unwrap_or_else(|| panic!("no row shows {shown}"))
            .center()
    });
    studio.frame(click(digits[0].x, digits[0].y));
    assert_eq!(
        studio.settings.fog,
        FogSettings::default(),
        "no fog to set yet"
    );
    let knob = switch_of(&mut studio, "FOG");
    studio.frame(click(knob.x, knob.y));
    assert!(studio.settings.fog.enabled);
    for digits in digits {
        studio.frame(click(digits.x, digits.y));
    }
    let fog = studio.settings.fog;
    let halves = [(fog.density, 0.475), (fog.height, 1.01), (fog.glow, 0.45)];
    for (value, half) in halves {
        assert!((value - half).abs() < 0.02, "{fog:?}");
    }
}

#[test]
fn reset_transform_zeroes_what_the_model_tab_shows() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.settings.model_transform = ModelTransform {
        position: Vec3::new(1.5, 0.0, 0.0),
        rotation_deg: Vec3::new(0.0, 30.0, 0.0),
    };
    studio.editor.select(SceneObject::Model);
    studio.frame(Vec::new());
    assert!(studio.text_rect("1.50").is_some(), "the position shows");
    // egui paints a drag field's suffix apart from its digits.
    assert!(studio.text_rect("30.0").is_some(), "the rotation shows");
    click_text(&mut studio, "Reset transform");
    assert_eq!(studio.settings.model_transform, ModelTransform::default());
}

#[test]
fn the_model_tab_steers_the_scenes_clips_and_hides_for_a_still_one() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.editor.select(SceneObject::Model);
    studio.frame(Vec::new());
    assert!(studio.text_rect("ANIMATION").is_none(), "no clip to play");

    studio.stats.clips = vec![("Survey".to_owned(), 3.0), ("Run".to_owned(), 1.25)];
    studio.settings.playback.time_s = 0.5;
    studio.frame(Vec::new());
    assert!(studio.text_rect("0.50 s").is_some(), "the clock shows");
    assert!(studio.text_rect("1.25 s").is_some(), "each clip's length");
    assert!(studio.text_rect("1.00×").is_some(), "the speed shows");
    click_text(&mut studio, "Run");
    let playback = studio.settings.playback;
    assert_eq!(
        (playback.clip, playback.time_s, playback.playing),
        (1, 0.0, true),
        "a picked clip plays from its start"
    );
    studio.settings.playback.time_s = 0.75;
    click_text(&mut studio, "Run");
    assert_eq!(
        studio.settings.playback.time_s, 0.75,
        "the clip that plays keeps its place"
    );
    let knob = switch_of(&mut studio, "ANIMATION");
    studio.frame(click(knob.x, knob.y));
    assert!(!studio.settings.playback.playing);
}

#[test]
fn frustum_culling_is_one_switch_in_the_renderer_tab_and_the_visibility_tab() {
    // Tall enough for the culling sections below POST.
    let mut studio = Harness::new((1600.0, 2400.0), 1.0);
    studio.stats.primitives = (3, 7);
    studio.editor.select(SceneObject::Renderer);
    studio.frame(Vec::new());
    let knob = switch_of(&mut studio, "FRUSTUM CULLING");
    studio.frame(click(knob.x, knob.y));
    assert!(!studio.settings.frustum_culling);
    studio.editor.profiler_tab = 1;
    studio.frame(Vec::new());
    assert!(
        studio
            .text_rect("Culled: 4 primitives (57.1 %), 4 shadow casters (44.4 %)")
            .is_some(),
        "the Visibility tab counts what the camera pass and the cascades culled"
    );
    let knob = switch_of(&mut studio, "Frustum culling");
    studio.frame(click(knob.x, knob.y));
    assert!(studio.settings.frustum_culling);
}

#[test]
fn the_levels_of_detail_are_one_switch_below_the_culling_rows() {
    let mut studio = Harness::new((1600.0, 2400.0), 1.0);
    studio.editor.select(SceneObject::Renderer);
    studio.frame(Vec::new());
    assert!(!studio.settings.lod_enabled, "off by default");
    let knob = switch_of(&mut studio, kataglyphis_render_core::lod::LABEL);
    studio.frame(click(knob.x, knob.y));
    assert!(studio.settings.lod_enabled);
}

#[test]
fn the_display_section_switches_vsync_natively_and_not_in_a_browser() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.editor.select(SceneObject::Renderer);
    studio.frame(Vec::new());
    assert!(studio.settings.vsync, "on by default, as in the C++ engine");
    assert!(studio.text_rect("DISPLAY").is_some());
    let knob = switch_of(&mut studio, "VSync");
    studio.frame(click(knob.x, knob.y));
    assert!(!studio.settings.vsync, "the switch turns it off");
    studio.frame(click(knob.x, knob.y));
    assert!(studio.settings.vsync);
    studio.caps = HostCaps::default();
    studio.frame(click(knob.x, knob.y));
    assert!(studio.settings.vsync, "a browser canvas keeps Fifo");
}

#[test]
fn the_render_menu_switches_vsync_natively_and_not_in_a_browser() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.frame(Vec::new());
    click_text(&mut studio, "Render");
    click_text(&mut studio, "VSync");
    assert!(!studio.settings.vsync, "the menu's box turns it off");
    studio.caps = HostCaps::default();
    studio.settings.vsync = true;
    studio.frame(tap(egui::Key::Escape));
    click_text(&mut studio, "Render");
    click_text(&mut studio, "VSync");
    assert!(studio.settings.vsync, "a browser canvas keeps Fifo");
}
