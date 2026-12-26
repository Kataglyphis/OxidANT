//! The Model tab's PARTICLES section: adding, choosing, changing and removing an emitter, and its clock's buttons.

use kataglyphis_render_core::particles::{Emitter, ParticleBlend, ParticleSettings, MAX_EMITTERS};

use super::settings::switch_of;
use super::*;
use crate::render::tracer::RenderMode;

fn studio() -> Harness {
    let mut studio = Harness::new((1600.0, 2400.0), 1.0);
    studio.editor.select(SceneObject::Model);
    studio.frame(Vec::new());
    studio
}

/// What the editor asks of its host when `text` is clicked.
fn asked(studio: &mut Harness, text: &str) -> Vec<EditorAction> {
    let middle = studio.text_rect(text).expect("the button stands").center();
    studio.frame(click(middle.x, middle.y)).actions
}

#[test]
fn a_scene_has_no_emitter_until_one_is_added_where_the_camera_looks() {
    let mut studio = studio();
    assert_eq!(studio.settings.particles, ParticleSettings::default());
    assert!(studio.text_rect("PARTICLES").is_some());
    assert!(studio.text_rect("Remove emitter").is_none());
    studio.camera.target = glam::Vec3::new(1.0, 2.0, 3.0);
    studio.camera.radius = 10.0;
    click_text(&mut studio, "Add sparks");
    let [sparks] = studio.settings.particles.emitters[..] else {
        panic!("one emitter");
    };
    assert_eq!(sparks.position, studio.camera.target);
    assert_eq!(sparks.blend, ParticleBlend::Additive);
    let sized = Emitter::sparks(sparks.position, 2.0);
    assert!(
        (sparks.speed - sized.speed).abs() < 1e-4,
        "a fifth of the way"
    );
    for _ in 0..MAX_EMITTERS {
        click_text(&mut studio, "Add smoke");
    }
    let emitters = &studio.settings.particles.emitters;
    assert_eq!(emitters.len(), MAX_EMITTERS, "and no more");
    assert_eq!(emitters[1].blend, ParticleBlend::Blended);
    let note = "Drawn over the traced picture: no ray meets them.";
    assert!(studio.text_rect(note).is_none());
    studio.settings.render_mode = RenderMode::RayTraced;
    studio.frame(Vec::new());
    assert!(studio.text_rect(note).is_some());
}

#[test]
fn the_chosen_emitters_rows_change_it_alone_and_remove_takes_it() {
    let mut studio = studio();
    click_text(&mut studio, "Add sparks");
    click_text(&mut studio, "Add smoke");
    let [sparks, smoke] = studio.settings.particles.emitters[..] else {
        panic!("two emitters");
    };
    let knob = switch_of(&mut studio, "Adds light");
    studio.frame(click(knob.x, knob.y));
    let added = Emitter {
        blend: ParticleBlend::Additive,
        ..smoke
    };
    assert_eq!(
        studio.settings.particles.emitters,
        [sparks, added],
        "the new one is chosen"
    );
    click_text(&mut studio, "Emitter 1");
    studio.settings.particles.emitters[0].budget = 16;
    studio.frame(Vec::new());
    let drawn = studio.settings.particles.emitters[0].drawn_rate();
    let note = format!("The budget has room for {drawn:.0} a second.");
    assert!(studio.text_rect(&note).is_some());
    click_text(&mut studio, "Remove emitter");
    assert_eq!(studio.settings.particles.emitters, [added]);
    click_text(&mut studio, "Remove emitter");
    assert!(studio.settings.particles.emitters.is_empty());
}

#[test]
fn restart_and_step_ask_the_host_and_step_only_while_paused() {
    let mut studio = studio();
    click_text(&mut studio, "Add sparks");
    assert_eq!(
        asked(&mut studio, "Restart particles"),
        [EditorAction::RestartParticles]
    );
    assert!(asked(&mut studio, "Step particles").is_empty());
    studio.settings.particles.playing = false;
    studio.frame(Vec::new());
    assert_eq!(
        asked(&mut studio, "Step particles"),
        [EditorAction::StepParticles]
    );
}
