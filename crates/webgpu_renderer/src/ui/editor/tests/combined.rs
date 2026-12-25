//! The rows the three renderer features share once merged: one Render menu, one Renderer and Sky tab, both eyes.

use egui::{vec2, MouseWheelSource, MouseWheelUnit, TouchPhase};
use kataglyphis_render_core::debug_lines::{LineSet, LineSets};
use kataglyphis_render_core::debug_view::DebugView;

use super::settings::switch_of;
use super::*;
use crate::render::forward::RasterPath;
use crate::render::gpu_timing::TimedPass;
use crate::render::tracer::RenderMode;

/// Where a pass paints `text`, and the clip rect it is painted inside.
fn text_and_clip(studio: &mut Harness, text: &str) -> Option<(Rect, Rect)> {
    let (_, full) = studio.painted_frame(Vec::new());
    let found = full.shapes.iter().find_map(|clipped| match &clipped.shape {
        egui::Shape::Text(shape) if shape.galley.text() == text => Some((
            shape.galley.rect.translate(shape.pos.to_vec2()),
            clipped.clip_rect,
        )),
        _ => None,
    });
    full.drop_without_applying_deltas();
    found
}

#[test]
fn the_render_menu_holds_the_raster_paths_and_the_frustum_culling_switch() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.frame(Vec::new());
    click_text(&mut studio, "Render");
    for item in ["Forward", "Deferred", "Frustum culling"] {
        assert!(
            studio.text_rect(item).is_some(),
            "the Render menu lacks {item}"
        );
    }
    click_text(&mut studio, "Frustum culling");
    assert!(
        !studio.settings.frustum_culling,
        "the menu's switch turns culling off"
    );
    if studio.text_rect("Deferred").is_none() {
        click_text(&mut studio, "Render");
    }
    click_text(&mut studio, "Deferred");
    assert_eq!(studio.settings.raster_path, RasterPath::Deferred);
    assert!(
        !studio.settings.frustum_culling,
        "the path left culling alone"
    );
}

#[test]
fn the_renderer_tab_switches_the_raster_path_and_frustum_culling_together() {
    // Tall enough for the culling sections below POST.
    let mut studio = Harness::new((1600.0, 2000.0), 1.0);
    studio.editor.select(SceneObject::Renderer);
    studio.frame(Vec::new());
    click_text(&mut studio, "Deferred");
    let knob = switch_of(&mut studio, "FRUSTUM CULLING");
    studio.frame(click(knob.x, knob.y));
    assert_eq!(studio.settings.raster_path, RasterPath::Deferred);
    assert!(!studio.settings.frustum_culling);
    assert!(
        studio.text_rect("OCCLUSION CULLING").is_some(),
        "the occlusion rows stay beside the switch"
    );
}

/// FXAA stays live under a traced frame: Always filters traced frames too.
#[test]
fn the_renderer_tab_picks_fxaa_in_every_mode() {
    use crate::render::fxaa::FxaaMode;
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.editor.select(SceneObject::Renderer);
    studio.stats.drawn_mode = RenderMode::PathTraced;
    studio.frame(Vec::new());
    assert_eq!(studio.settings.fxaa, FxaaMode::Always);
    click_text(&mut studio, "Deferred only");
    assert_eq!(studio.settings.fxaa, FxaaMode::Deferred);
    click_text(&mut studio, "Always");
    assert_eq!(studio.settings.fxaa, FxaaMode::Always);
}

/// The temporal mean runs in place of FXAA, whose row then rests, and rests itself while the path tracer averages.
#[test]
fn the_renderer_tab_switches_temporal_anti_aliasing_in_place_of_fxaa() {
    use crate::render::fxaa::FxaaMode;
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.editor.select(SceneObject::Renderer);
    studio.stats.drawn_mode = RenderMode::Raster;
    studio.frame(Vec::new());
    let knob = switch_of(&mut studio, "Temporal AA");
    for on in [true, false] {
        studio.frame(click(knob.x, knob.y));
        assert_eq!(studio.settings.temporal, on);
        click_text(&mut studio, "Deferred only");
        let picked = if on {
            FxaaMode::Always
        } else {
            FxaaMode::Deferred
        };
        assert_eq!(studio.settings.fxaa, picked, "temporal {on}");
    }
    studio.stats.drawn_mode = RenderMode::PathTraced;
    studio.frame(click(knob.x, knob.y));
    assert!(
        !studio.settings.temporal,
        "the path tracer averages by itself"
    );
}

/// The POST rows pick the tonemapper by the C++ editor's names and switch the dither.
#[test]
fn the_renderer_tab_picks_the_tonemapper_and_switches_the_dither() {
    use crate::render::tonemap::Tonemapper;
    // Tall, so the POST rows below path tracing are on screen.
    let mut studio = Harness::new((1600.0, 2400.0), 1.0);
    studio.editor.select(SceneObject::Renderer);
    studio.frame(Vec::new());
    assert_eq!(studio.settings.tonemapper, Tonemapper::Aces);
    assert!(
        studio.settings.dither,
        "on by default, as in the C++ engine"
    );
    click_text(&mut studio, "AgX");
    assert_eq!(studio.settings.tonemapper, Tonemapper::Agx);
    click_text(&mut studio, "PBR Neutral");
    assert_eq!(studio.settings.tonemapper, Tonemapper::PbrNeutral);
    click_text(&mut studio, "ACES");
    assert_eq!(studio.settings.tonemapper, Tonemapper::Aces);
    let knob = super::settings::switch_of(&mut studio, "Dither");
    studio.frame(click(knob.x, knob.y));
    assert!(!studio.settings.dither, "the switch turns it off");
}

/// The HDR rows wait for a surface that offers it.
#[test]
fn the_renderer_tab_switches_hdr_where_the_surface_has_it() {
    let mut studio = Harness::new((1600.0, 2600.0), 1.0);
    studio.editor.select(SceneObject::Renderer);
    for offered in [false, true] {
        studio.device.hdr = offered;
        studio.frame(Vec::new());
        let knob = super::settings::switch_of(&mut studio, "HDR");
        studio.frame(click(knob.x, knob.y));
        assert_eq!(studio.settings.hdr.enabled, offered);
    }
    // Digits no other row shows.
    studio.settings.hdr.paper_white = 137.0;
    studio.frame(Vec::new());
    let middle = studio.text_rect("137").expect("the row stands").center();
    studio.frame(click(middle.x, middle.y));
    let white = studio.settings.hdr.paper_white;
    assert!((white - 290.0).abs() < 15.0, "{white}");
}

/// The Grade slider waits for a table; a click on its middle then takes half of the grade.
#[test]
fn the_renderer_tab_sets_how_much_a_loaded_table_grades() {
    let mut studio = Harness::new((1600.0, 2400.0), 1.0);
    studio.editor.select(SceneObject::Renderer);
    // Digits no other row shows.
    studio.settings.color_table_strength = 0.37;
    for (loaded, expected) in [(false, 0.37), (true, 0.5)] {
        studio.stats.color_table = loaded;
        studio.frame(Vec::new());
        let middle = studio.text_rect("0.37").expect("the row stands").center();
        studio.frame(click(middle.x, middle.y));
        let strength = studio.settings.color_table_strength;
        assert!((strength - expected).abs() < 0.03, "{loaded}: {strength}");
    }
}

#[test]
fn the_sky_tab_switches_the_skybox_and_the_clouds_apart() {
    // Tall enough for the clouds' rows: a scroll bar that comes in moves the switches.
    let mut studio = Harness::new((1600.0, 1400.0), 1.0);
    studio.editor.select(SceneObject::Skybox);
    studio.frame(Vec::new());
    for section in ["SKYBOX", "ENVIRONMENT", "CLOUDS"] {
        assert!(
            studio.text_rect(section).is_some(),
            "the Sky tab lacks {section}"
        );
    }
    let clouds = switch_of(&mut studio, "CLOUDS");
    studio.frame(click(clouds.x, clouds.y));
    assert!(studio.settings.clouds.enabled && studio.settings.skybox_enabled);
    let skybox = switch_of(&mut studio, "SKYBOX");
    studio.frame(click(skybox.x, skybox.y));
    assert!(studio.settings.clouds.enabled && !studio.settings.skybox_enabled);
}

#[test]
fn the_outliner_shows_the_cascades_and_each_eye_switches_its_own_row() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.frame(Vec::new());
    let detail = studio
        .text_rect("3 cascades")
        .expect("the Sun row counts its cascades");
    // The eye's ink ends where a row's detail ends.
    let eye = |studio: &mut Harness, row: &str| {
        let row = studio
            .text_rect(row)
            .unwrap_or_else(|| panic!("the {row} row"));
        egui::pos2(detail.right() - 6.0, row.center().y)
    };
    let clouds = eye(&mut studio, "Clouds");
    studio.frame(click(clouds.x, clouds.y));
    assert!(studio.settings.clouds.enabled && studio.settings.skybox_enabled);
    let skybox = eye(&mut studio, "Skybox");
    studio.frame(click(skybox.x, skybox.y));
    assert!(studio.settings.clouds.enabled && !studio.settings.skybox_enabled);
    assert_eq!(
        studio.editor.selection(),
        SceneObject::Model,
        "an eye selects nothing"
    );
}

#[test]
fn the_profiler_scrolls_every_timed_pass_and_keeps_the_culling_counts() {
    let mut studio = Harness::new((1600.0, 700.0), 1.0);
    studio.stats.gpu_passes = TimedPass::ALL
        .iter()
        .map(|pass| (pass.label(), 0.5))
        .collect();
    studio.stats.primitives = (3, 7);
    studio.frame(Vec::new());
    let last = TimedPass::ALL[TimedPass::ALL.len() - 1].label();
    let (first, first_clip) =
        text_and_clip(&mut studio, "Shadow cascades").expect("the first pass");
    let (row, clip) = text_and_clip(&mut studio, last).expect("the last pass is laid out");
    assert!(first_clip.contains_rect(first), "the first pass shows");
    assert!(
        row.bottom() > clip.bottom(),
        "eleven passes fit the dock, so nothing scrolls: {row:?} in {clip:?}"
    );
    let wheel = Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -400.0),
        phase: TouchPhase::Move,
        source: MouseWheelSource::Unknown,
        modifiers: Modifiers::NONE,
    };
    studio.frame(vec![moved(first.center().x, first.center().y), wheel]);
    for _ in 0..30 {
        studio.frame(vec![moved(first.center().x, first.center().y)]);
    }
    let (row, clip) = text_and_clip(&mut studio, last).expect("the last pass");
    assert!(
        clip.contains_rect(row),
        "the wheel scrolled the last pass into view: {row:?} in {clip:?}"
    );
    studio.editor.profiler_tab = 1;
    studio.frame(Vec::new());
    assert!(
        studio.text_rect("Frustum culling").is_some(),
        "the Visibility tab keeps its switch"
    );
    assert!(
        studio
            .text_rect("Culled: 4 primitives (57.1 %), 4 shadow casters (44.4 %)")
            .is_some(),
        "the Visibility tab keeps the culled counts"
    );
}

/// A traced frame shades neither way, so the raster path's rows are off in the Renderer tab and the Render menu.
#[test]
fn a_traced_frame_disables_the_raster_path_rows() {
    let drawing = |drawn: RenderMode, object: SceneObject| {
        let mut studio = Harness::new((1600.0, 900.0), 1.0);
        studio.settings.render_mode = drawn;
        studio.stats.drawn_mode = drawn;
        studio.editor.select(object);
        studio.frame(Vec::new());
        studio
    };
    for drawn in [RenderMode::Raster, RenderMode::PathTraced] {
        let mut tab = drawing(drawn, SceneObject::Renderer);
        click_text(&mut tab, "Deferred");
        // The Model tab has no "Deferred" of its own, so the click lands on the menu's entry.
        let mut menu = drawing(drawn, SceneObject::Model);
        click_text(&mut menu, "Render");
        click_text(&mut menu, "Deferred");
        let expected = if drawn.is_traced() {
            RasterPath::Forward
        } else {
            RasterPath::Deferred
        };
        let picked = (tab.settings.raster_path, menu.settings.raster_path);
        assert_eq!(picked, (expected, expected), "drawing {drawn:?}");
    }
}

/// Too many views for a switch: the DEBUG row drops them down, and says what the chosen one leaves out.
#[test]
fn the_renderer_tab_picks_a_debug_view_and_the_chip_names_it() {
    // Tall enough for the section below culling, with the list under it.
    let mut studio = Harness::new((1600.0, 2400.0), 1.0);
    studio.editor.select(SceneObject::Renderer);
    studio.frame(Vec::new());
    assert_eq!(studio.settings.debug_view, DebugView::Off);
    let without =
        "Without light, sky, clouds, fog, bloom, exposure, tonemapper and temporal AA or FXAA.";
    assert!(studio.text_rect(without).is_none());
    // FXAA has an "Off" too, so the row's control is found by its line.
    let row = studio.text_rect("Debug view").expect("the row");
    let list = row.center() + vec2(150.0, 0.0);
    studio.frame(click(list.x, list.y));
    // A new popup lays out in an invisible sizing pass first.
    studio.frame(Vec::new());
    for view in DebugView::ALL.into_iter().filter(|view| view.is_on()) {
        assert!(studio.text_rect(view.label()).is_some(), "{view:?}");
    }
    click_text(&mut studio, "Shadow cascades");
    assert_eq!(studio.settings.debug_view, DebugView::ShadowCascades);
    studio.frame(Vec::new());
    assert!(studio.text_rect(without).is_some());
    assert!(studio
        .text_rect("Raster  ·  Forward  ·  Shadow cascades")
        .is_some());
}

/// Each kind of line has its own switch below the debug view, and a traced frame says that no culling changes it.
#[test]
fn the_renderer_tab_switches_each_kind_of_debug_line_by_itself() {
    let mut studio = Harness::new((1600.0, 2400.0), 1.0);
    studio.editor.select(SceneObject::Renderer);
    studio.frame(Vec::new());
    assert_eq!(studio.settings.debug_lines, LineSets::NONE);
    let mut expected = LineSets::NONE;
    let press = |studio: &mut Harness, set: LineSet| {
        let knob = switch_of(studio, set.label());
        studio.frame(click(knob.x, knob.y));
    };
    for set in LineSet::ALL {
        press(&mut studio, set);
        expected = expected.with(set, true);
        assert_eq!(studio.settings.debug_lines, expected, "{set:?}");
    }
    let none = "The traced modes cull nothing, so nothing is left out.";
    studio.frame(Vec::new());
    assert!(studio.text_rect(none).is_none(), "raster culls");
    studio.stats.drawn_mode = RenderMode::RayTraced;
    studio.frame(Vec::new());
    assert!(studio.text_rect(none).is_some());
    for set in LineSet::ALL {
        press(&mut studio, set);
        expected = expected.with(set, false);
        assert_eq!(studio.settings.debug_lines, expected, "{set:?}");
    }
    studio.frame(Vec::new());
    assert!(studio.text_rect(none).is_none(), "no view is held");
}

/// The Memory tab shows the report's bytes, or says that there is none, and the host reads it only while it is open.
#[test]
fn the_memory_tab_shows_the_report_or_that_there_is_none() {
    use crate::render::gpu_memory::GpuMemory;
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    assert!(!studio.editor.shows_memory(), "Performance is open");
    studio.stats.pass_targets = 3 << 20;
    studio.frame(Vec::new());
    click_text(&mut studio, "Memory");
    assert!(studio.editor.shows_memory());
    for text in [
        "wgpu reports no memory on Vulkan",
        "Pass targets",
        "3.0 MiB",
    ] {
        assert!(studio.text_rect(text).is_some(), "{text}");
    }
    studio.stats.memory = Some(GpuMemory {
        allocated: 40 << 20,
        reserved: 64 << 20,
        allocations: 12,
        blocks: 2,
        largest: vec![("vertices".to_owned(), 25 << 20)],
    });
    for text in ["40.0 MiB", "64.0 MiB", "vertices", "25.0 MiB"] {
        assert!(studio.text_rect(text).is_some(), "{text}");
    }
    studio.editor.prefs.show_profiler = false;
    assert!(!studio.editor.shows_memory(), "the dock is closed");
    studio.editor.prefs.show_profiler = true;
    studio.editor.set_visible(false);
    assert!(!studio.editor.shows_memory(), "the editor is hidden");
}
