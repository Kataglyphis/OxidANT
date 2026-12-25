//! The picks of what finds the sun's shadows and the ambient occlusion, their rays, and why they are greyed.

use super::settings::switch_of;
use super::*;
use crate::render::forward::RasterPath;
use crate::render::tracer::{RenderMode, TraceStatus};

fn deferred(object: SceneObject) -> Harness {
    let mut studio = Harness::new((1600.0, 1400.0), 1.0);
    studio.settings.raster_path = RasterPath::Deferred;
    studio.editor.select(object);
    studio.frame(Vec::new());
    studio
}

/// Whether a text painted in the frame begins with `start`.
fn reads(studio: &mut Harness, start: &str) -> bool {
    painted_texts(studio)
        .iter()
        .any(|(text, _)| text.starts_with(start))
}

#[test]
fn the_sun_tab_picks_what_finds_its_shadows() {
    let mut studio = deferred(SceneObject::Sun);
    click_text(&mut studio, "Traced");
    let picks = studio.settings.traced_occlusion;
    assert!(picks.shadows && !picks.ambient, "{picks:?}");
    let contact = studio.settings.shadows.contact;
    let row = studio.text_rect("Contact").expect("the row stays");
    let slider = studio.text_rect("Maps").expect("the pick's first choice");
    studio.frame(click(slider.center().x, row.center().y));
    assert_eq!(
        studio.settings.shadows.contact, contact,
        "the rays meet the contacts' casters"
    );
    click_text(&mut studio, "Maps");
    assert!(!studio.settings.traced_occlusion.shadows);
    studio.frame(click(slider.center().x, row.center().y));
    assert_ne!(studio.settings.shadows.contact, contact);
}

#[test]
fn the_renderer_tab_picks_what_finds_the_occlusion_and_its_rays() {
    let mut studio = deferred(SceneObject::Renderer);
    // The digits stand in the slider's middle, so a click on them takes about half the range.
    let rays = studio.text_rect("Rays").expect("the rays' row").center();
    let middle = |studio: &mut Harness| {
        let pick = studio.text_rect("GTAO").expect("the pick");
        studio.frame(click(pick.right() + 8.0, rays.y));
        studio.settings.traced_occlusion.rays_per_pixel
    };
    assert_eq!(middle(&mut studio), 1, "no pick casts any");
    click_text(&mut studio, "Traced");
    let picks = studio.settings.traced_occlusion;
    assert!(picks.ambient && !picks.shadows, "{picks:?}");
    let more = middle(&mut studio);
    assert!((2..8).contains(&more), "{more}");
    studio.settings.ssao_strength = 0.0;
    studio.frame(Vec::new());
    click_text(&mut studio, "GTAO");
    assert!(
        studio.settings.traced_occlusion.ambient,
        "nothing to pick for at strength 0"
    );
}

/// The words of the C++ editor.
#[test]
fn a_pick_that_cannot_draw_is_greyed_and_says_why() {
    let picked = |studio: &mut Harness| {
        click_text(studio, "Traced");
        studio.settings.traced_occlusion.is_on()
    };
    let mut forward = deferred(SceneObject::Sun);
    forward.settings.raster_path = RasterPath::Forward;
    forward.frame(Vec::new());
    let why = "Traced shadows and AO need the deferred raster path.";
    assert!(reads(&mut forward, why) && !picked(&mut forward));
    let mut traced = deferred(SceneObject::Sun);
    traced.stats.drawn_mode = RenderMode::RayTraced;
    traced.frame(Vec::new());
    let why = "Ray and path tracing find their shadows by rays already.";
    assert!(reads(&mut traced, why) && !picked(&mut traced));
    let mut failed = deferred(SceneObject::Sun);
    failed.stats.trace = TraceStatus::Failed("no memory".to_owned());
    failed.frame(Vec::new());
    assert!(reads(&mut failed, "Tracer unavailable") && !picked(&mut failed));
}

#[test]
fn a_pick_whose_scene_is_still_built_says_how_far_it_is() {
    for object in [SceneObject::Sun, SceneObject::Renderer] {
        let mut studio = deferred(object);
        studio.stats.traced_shares_wait = Some("Building the tracer".to_owned());
        studio.frame(Vec::new());
        assert!(reads(&mut studio, "Building the tracer"));
        click_text(&mut studio, "Traced");
        assert!(studio.settings.traced_occlusion.is_on(), "it can be picked");
    }
}

#[test]
fn bent_normals_are_greyed_while_rays_find_the_occlusion() {
    let mut studio = deferred(SceneObject::Renderer);
    let mut clicked = |ambient| {
        studio.settings.bent_normals = false;
        studio.settings.traced_occlusion.ambient = ambient;
        studio.frame(Vec::new());
        let knob = switch_of(&mut studio, "Bent normals");
        studio.frame(click(knob.x, knob.y));
        studio.settings.bent_normals
    };
    assert!(clicked(false), "GTAO tells the way");
    assert!(!clicked(true), "rays do not");
}
