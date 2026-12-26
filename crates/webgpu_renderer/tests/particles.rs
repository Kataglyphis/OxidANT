//! GPU particles on a real adapter: who lives, where they fly, and what they add to the picture, each against its closed
//! form.

#[allow(dead_code)]
#[path = "common/traced.rs"]
mod traced;

use glam::{Vec2, Vec3, Vec4};
use kataglyphis_render_core::debug_view::DebugView;
use kataglyphis_render_core::fog::FogSettings;
use kataglyphis_render_core::particles::{Emitter, ParticleBlend, ParticleSettings};
use kataglyphis_webgpu_renderer::render::forward::{RasterPath, ShaderSources};
use kataglyphis_webgpu_renderer::render::particles::Particle;
use kataglyphis_webgpu_renderer::render::render_scale::RenderScale;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use traced::{card, head_on, quad, white, Rig, SIZE};

/// The eye's distance from the origin, and half the picture's height a unit deep into the view.
const EYE: f32 = 2.0;
const HALF_VIEW: f32 = 0.414_213_57;
/// A blob's one birth is 1.5 of its 10 s old then: faded in, not yet out.
const SETTLED_S: f32 = 3.5;
/// The half floats' rounding, of the sprite and of the sum.
const ROUNDING: f32 = 2e-3;

/// One disk that stands still at `position`.
fn blob(position: Vec3, color: [f32; 3], blend: ParticleBlend) -> Emitter {
    Emitter {
        position,
        radius: 0.0,
        cone_deg: 0.0,
        rate: 0.5,
        life: 10.0,
        life_spread: 0.0,
        speed: 0.0,
        gravity: 0.0,
        drag: 0.0,
        size: [0.8; 2],
        color: [color; 2],
        brightness: 1.0,
        opacity: [0.75; 2],
        blend,
        lit: false,
        softness: 0.0,
        budget: 16,
        ..Emitter::sparks(position, 1.0)
    }
}

/// Everybody leaves along +x from one point at 3 a second and falls by 2 a second squared.
fn jet(drag: f32) -> Emitter {
    Emitter {
        position: Vec3::new(0.1, 0.2, 0.3),
        radius: 0.0,
        direction: Vec3::X,
        cone_deg: 0.0,
        rate: 40.0,
        life: 1.5,
        life_spread: 0.0,
        speed: 3.0,
        speed_spread: 0.0,
        gravity: 2.0,
        drag,
        budget: 100,
        ..Emitter::sparks(Vec3::ZERO, 1.0)
    }
}

/// The rig's card a unit behind the origin's plane.
fn walled() -> Option<Rig> {
    let mut wall = card(white(1.0));
    wall.transform = glam::Mat4::from_scale(Vec3::splat(2.0));
    head_on(vec![wall], Vec::new())
}

fn emit(rig: &mut Rig, emitters: &[Emitter]) {
    rig.renderer.particles = ParticleSettings {
        emitters: emitters.to_vec(),
        ..ParticleSettings::default()
    };
    rig.renderer.restart_particles();
}

/// The HDR picture with `emitters` grown up, after one frame.
fn settled(rig: &mut Rig, mode: RenderMode, emitters: &[Emitter]) -> Vec<Vec3> {
    emit(rig, emitters);
    rig.renderer.step_particles(SETTLED_S);
    rig.radiance(mode, 1)
}

/// The tonemapped bytes of one frame.
fn bytes(rig: &mut Rig, (width, height): (u32, u32)) -> Vec<u8> {
    rig.renderer
        .render_to_pixels(&rig.gpu, width, height, &rig.camera)
        .expect("renders")
}

fn slots(rig: &Rig) -> (Vec<Particle>, u32) {
    rig.renderer.read_particles(&rig.gpu).expect("reads back")
}

/// Pixel `index`'s way from the middle of a `side` wide picture, one unit deep into the view.
fn way_of(index: usize, side: usize) -> Vec2 {
    let at = Vec2::new((index % side) as f32, (index / side) as f32) + 0.5;
    (at / side as f32 * 2.0 - 1.0) * Vec2::new(HALF_VIEW, -HALF_VIEW)
}

/// The share of `emitter`'s blob that pixel `index` shows where nothing hides it.
fn opacity_at(emitter: &Emitter, index: usize, side: usize) -> f32 {
    let across = way_of(index, side) * (EYE - emitter.position.z);
    let at = (across - emitter.position.truncate()) / (0.5 * emitter.size[0]);
    let inside = (1.0 - at.length_squared()).max(0.0);
    inside * inside * emitter.opacity[0]
}

/// `behind` under `emitter`'s blob.
fn under(behind: Vec3, emitter: &Emitter, opacity: f32) -> Vec3 {
    let light = Vec3::from_array(emitter.color[0]) * emitter.brightness * opacity;
    match emitter.blend {
        ParticleBlend::Additive => behind + light,
        ParticleBlend::Blended => behind * (1.0 - opacity) + light,
    }
}

/// `picture` is `behind` under the blobs, farthest first.
fn assert_under(name: &str, (picture, behind): (&[Vec3], &[Vec3]), blobs: &[Emitter]) {
    let side = picture.len().isqrt();
    for (index, (seen, &bare)) in picture.iter().zip(behind).enumerate() {
        let expected = blobs.iter().fold(bare, |light, blob| {
            under(light, blob, opacity_at(blob, index, side))
        });
        let off = (*seen - expected).abs().max_element();
        assert!(
            off <= ROUNDING * expected.max_element().max(1.0),
            "{name}: pixel {index} is {seen}, not {expected} over {bare}"
        );
    }
}

#[test]
fn a_scene_without_an_emitter_has_no_buffer_and_the_same_bytes() {
    let Some(mut rig) = walled() else {
        return;
    };
    let size = (SIZE, SIZE);
    let bare = bytes(&mut rig, size);
    assert_eq!(rig.renderer.particle_buffer_bytes(), 0);
    let glow = blob(Vec3::Z, [1.0; 3], ParticleBlend::Additive);
    emit(&mut rig, &[glow]);
    rig.renderer.step_particles(SETTLED_S);
    assert_ne!(bytes(&mut rig, size), bare, "the blob shows");
    assert!(rig.renderer.particle_buffer_bytes() > 0);
    rig.renderer.debug_view = DebugView::BaseColor;
    let view = bytes(&mut rig, size);
    rig.renderer.particles.emitters.clear();
    assert_eq!(bytes(&mut rig, size), view, "a debug view shows none");
    rig.renderer.debug_view = DebugView::Off;
    assert_eq!(bytes(&mut rig, size), bare);
    assert_eq!(rig.renderer.particle_buffer_bytes(), 0);
}

/// The living and the dead are all slots, the living are the births of the last life, and as many are drawn.
#[test]
fn nobody_is_lost_and_nobody_is_drawn_twice() {
    let Some(mut rig) = walled() else {
        return;
    };
    // The second one's budget holds its rate to 20 a second.
    let crowd = Emitter {
        rate: 5000.0,
        life: 0.8,
        budget: 16,
        ..jet(0.0)
    };
    emit(&mut rig, &[jet(0.0), crowd]);
    let mut now = 0.0_f64;
    for step in [0.01, 0.51, 0.0, 0.3, 0.007, 1.13, 0.25, 40.0, 0.11] {
        rig.renderer.step_particles(step);
        now += f64::from(step);
        bytes(&mut rig, (SIZE, SIZE));
        let (all, drawn) = slots(&rig);
        assert_eq!(all.len(), 116, "both budgets");
        let born_in =
            |rate: f64, life: f64| (now * rate).floor() - ((now - life).max(0.0) * rate).floor();
        let alive = |slots: &[Particle]| slots.iter().filter(|p| p.is_alive()).count();
        let counts = [alive(&all[..100]), alive(&all[100..])];
        let expected = [born_in(40.0, 1.5), born_in(20.0, 0.8)];
        for (count, expected) in counts.iter().zip(expected) {
            // A birth or a death within the rounding of the clock.
            let off = (*count as f64 - expected).abs();
            assert!(off <= 1.0, "{count} live after {now} s, not {expected}");
        }
        let dead = all.iter().filter(|p| !p.is_alive()).count();
        assert_eq!(counts[0] + counts[1] + dead, 116);
        assert_eq!(drawn as usize, counts[0] + counts[1]);
    }
}

/// Where a particle of [`jet`] is `age` after its birth, and its velocity, in f64.
fn flown(drag: f64, age: f64) -> ([f64; 2], [f64; 2]) {
    let (speed, fall) = (3.0, -2.0);
    if drag == 0.0 {
        let place = [0.1 + speed * age, 0.2 + 0.5 * fall * age * age];
        return (place, [speed, fall * age]);
    }
    let left = (-drag * age).exp();
    let run = (1.0 - left) / drag;
    let drop = fall / drag * (age - run);
    ([0.1 + speed * run, 0.2 + drop], [speed * left, fall * run])
}

#[test]
fn particles_fly_their_analytic_paths_whatever_the_steps() {
    let Some(mut rig) = walled() else {
        return;
    };
    for drag in [0.0_f32, 0.05, 1.5, 9.0] {
        for steps in [1_u16, 7, 90] {
            emit(&mut rig, &[jet(drag)]);
            let total = 1.21_f32;
            for _ in 0..steps {
                rig.renderer.step_particles(total / f32::from(steps));
                bytes(&mut rig, (8, 8));
            }
            let (all, _) = slots(&rig);
            let alive: Vec<_> = all.iter().filter(|p| p.is_alive()).collect();
            assert_eq!(alive.len(), 48, "40 a second for {total} s");
            for (number, particle) in alive.iter().enumerate() {
                let age = f64::from(total) - (number as f64 + 1.0) / 40.0;
                assert!((f64::from(particle.age) - age).abs() < 2e-5, "{number}");
                let (place, pace) = flown(f64::from(drag), age);
                let [x, y, z] = particle.position.map(f64::from);
                let [u, v, w] = particle.velocity.map(f64::from);
                let off = [x - place[0], y - place[1], u - pace[0], v - pace[1]];
                assert!(
                    off.iter().all(|off| off.abs() < 1e-4),
                    "drag {drag}, {steps} steps, birth {number}: {off:?}"
                );
                assert!((z - 0.3).abs() < 1e-6 && w.abs() < 1e-5, "{z} {w}");
            }
        }
    }
}

#[test]
fn an_additive_and_a_blended_blob_meet_the_picture_by_their_formulas() {
    let Some(mut rig) = walled() else {
        return;
    };
    let place = Vec3::new(0.1, -0.05, 0.9);
    for path in RasterPath::ALL {
        rig.renderer.raster_path = path;
        let bare = settled(&mut rig, RenderMode::Raster, &[]);
        for blend in [ParticleBlend::Additive, ParticleBlend::Blended] {
            let blob = blob(place, [0.9, 0.5, 0.1], blend);
            let picture = settled(&mut rig, RenderMode::Raster, &[blob]);
            assert_ne!(picture, bare);
            assert_under(&format!("{path:?} {blend:?}"), (&picture, &bare), &[blob]);
        }
    }
}

/// The farther one is drawn first whichever emitter it is of, and an additive one between two others keeps its place.
#[test]
fn sprites_are_drawn_from_the_back_whatever_their_emitter() {
    use ParticleBlend::{Additive, Blended};
    let Some(mut rig) = walled() else {
        return;
    };
    let bare = settled(&mut rig, RenderMode::Raster, &[]);
    let far = blob(Vec3::new(0.0, 0.0, 0.2), [0.9, 0.0, 0.0], Blended);
    let between = Emitter {
        brightness: 2.0,
        ..blob(Vec3::new(0.05, 0.0, 0.5), [0.0, 0.0, 1.0], Additive)
    };
    let near = blob(Vec3::new(0.0, 0.05, 0.8), [0.0, 0.9, 0.0], Blended);
    for order in [
        [far, between, near],
        [near, between, far],
        [between, near, far],
    ] {
        let picture = settled(&mut rig, RenderMode::Raster, &order);
        assert_under("in order", (&picture, &bare), &[far, between, near]);
    }
}

#[test]
fn a_blob_fades_into_the_wall_and_none_shows_behind_it() {
    let Some(mut rig) = walled() else {
        return;
    };
    let bare = settled(&mut rig, RenderMode::Raster, &[]);
    for (before_wall, softness, left) in [
        (0.25, 0.0, 1.0),
        (0.25, 0.2, 1.0),
        (0.25, 0.5, 0.5),
        (0.25, 1.0, 0.25),
        (-0.01, 0.0, 0.0),
        (-0.01, 1.0, 0.0),
    ] {
        let glow = blob(Vec3::Z * before_wall, [1.0; 3], ParticleBlend::Additive);
        let picture = settled(
            &mut rig,
            RenderMode::Raster,
            &[Emitter { softness, ..glow }],
        );
        let faded = Emitter {
            opacity: [0.75 * left; 2],
            ..glow
        };
        let name = format!("{before_wall} before the wall, softness {softness}");
        assert_under(&name, (&picture, &bare), &[faded]);
    }
}

/// A screen before the left half hides the blob there, at half the picture's size and under a jittered depth too.
#[test]
fn the_scenes_depth_hides_a_blob_at_every_scale() {
    let hides = quad(
        [
            Vec3::new(-2.0, -2.0, 1.0),
            Vec3::new(0.0, -2.0, 1.0),
            Vec3::new(0.0, 2.0, 1.0),
            Vec3::new(-2.0, 2.0, 1.0),
        ],
        white(1.0),
    );
    let Some(mut rig) = head_on(vec![card(white(1.0)), hides], Vec::new()) else {
        return;
    };
    let glow = blob(Vec3::Z * 0.5, [1.0; 3], ParticleBlend::Additive);
    for (scale, temporal) in [(1.0, false), (0.5, false), (1.0, true), (0.5, true)] {
        rig.renderer.render_scale = RenderScale {
            scale,
            ..RenderScale::default()
        };
        rig.renderer.temporal = false;
        settled(&mut rig, RenderMode::Raster, &[]);
        let name = format!("scale {scale}, temporal {temporal}");
        let mut frames = Vec::new();
        for emitters in [&[][..], &[glow]] {
            // Off for a frame, so that both means begin alike.
            rig.renderer.temporal = false;
            settled(&mut rig, RenderMode::Raster, emitters);
            rig.renderer.temporal = temporal;
            frames.push(rig.radiance(RenderMode::Raster, 5));
        }
        let side = frames[0].len().isqrt();
        for index in 0..side * side {
            let column = (index % side) as f32 + 0.5 - 0.5 * side as f32;
            // The screen's edge spreads over the depth's texels.
            if column.abs() < 3.0 {
                continue;
            }
            let shown = if column > 0.0 {
                opacity_at(&glow, index, side)
            } else {
                0.0
            };
            let added = frames[1][index] - frames[0][index];
            let off = (added - Vec3::splat(shown)).abs().max_element();
            assert!(
                off < 2.0 * ROUNDING,
                "{name}, pixel {index}: {added}, not {shown}"
            );
        }
    }
}

#[test]
fn the_same_seed_and_steps_give_the_same_bytes_and_another_seed_does_not() {
    let steps = [0.4, 0.016, 0.3, 0.1];
    let mut pictures = Vec::new();
    for seed in [1, 1, 5] {
        let Some(mut rig) = walled() else {
            return;
        };
        let at = Vec3::new(0.0, -0.3, 0.5);
        let sparks = Emitter {
            seed,
            ..Emitter::sparks(at, 0.4)
        };
        emit(&mut rig, &[sparks, Emitter::smoke(at, 0.3)]);
        for step in steps {
            rig.renderer.advance_particles(step);
            bytes(&mut rig, (SIZE, SIZE));
        }
        pictures.push(bytes(&mut rig, (SIZE, SIZE)));
    }
    assert_eq!(pictures[0], pictures[1]);
    assert_ne!(pictures[0], pictures[2]);
}

#[test]
fn a_paused_clock_holds_the_picture_and_a_step_and_play_move_it() {
    let Some(mut rig) = walled() else {
        return;
    };
    let size = (SIZE, SIZE);
    emit(&mut rig, &[Emitter::sparks(Vec3::Z * 0.5, 0.4)]);
    rig.renderer.advance_particles(0.5);
    let shown = bytes(&mut rig, size);
    let held = slots(&rig);
    rig.renderer.particles.playing = false;
    for _ in 0..3 {
        rig.renderer.advance_particles(0.5);
        assert_eq!(bytes(&mut rig, size), shown);
    }
    assert_eq!(slots(&rig), held, "not a bit moved");
    // New shaders draw the same particles.
    let reloaded = rig
        .renderer
        .reload_shaders(&rig.gpu, &ShaderSources::shipped());
    reloaded.expect("the shipped shaders load");
    assert_eq!(bytes(&mut rig, size), shown);
    rig.renderer.step_particles(1.0 / 60.0);
    let stepped = bytes(&mut rig, size);
    assert_ne!(stepped, shown, "a step moves a paused clock");
    rig.renderer.particles.playing = true;
    rig.renderer.advance_particles(0.1);
    assert_ne!(bytes(&mut rig, size), stepped);
}

#[test]
fn a_restart_and_a_resize_leave_the_same_picture_as_a_fresh_start() {
    let Some(mut rig) = walled() else {
        return;
    };
    let (small, large) = ((SIZE, SIZE), (90, 70));
    let play = |rig: &mut Rig, sizes: [(u32, u32); 3]| {
        for size in sizes {
            rig.renderer.advance_particles(0.21);
            bytes(rig, size);
        }
        bytes(rig, large)
    };
    let sparks = Emitter::sparks(Vec3::Z * 0.5, 0.4);
    emit(&mut rig, &[sparks]);
    let first = play(&mut rig, [large; 3]);
    let on = play(&mut rig, [large; 3]);
    assert_ne!(on, first, "it goes on");
    rig.renderer.restart_particles();
    assert_eq!(play(&mut rig, [large; 3]), first);
    rig.renderer.restart_particles();
    assert_eq!(
        play(&mut rig, [small, large, small]),
        first,
        "resized twice"
    );
    let card = card(white(1.0));
    rig.renderer
        .upload_scene(&rig.gpu, &traced::scene(vec![card], Vec::new()));
    assert!(rig.renderer.particles.emitters.is_empty(), "a load");
}

/// The mean never sees a particle: a standing one is not averaged, and one that is gone has left no trail.
#[test]
fn temporal_anti_aliasing_keeps_no_trail() {
    let Some(mut rig) = walled() else {
        return;
    };
    rig.renderer.temporal = true;
    let glow = Emitter {
        brightness: 3.0,
        ..blob(Vec3::Z * 0.9, [1.0; 3], ParticleBlend::Additive)
    };
    let sparks = Emitter::sparks(Vec3::Z * 0.5, 0.4);
    let mut runs = Vec::new();
    for emitters in [&[][..], &[glow], &[sparks]] {
        // A frame without the mean, so that every run's begins anew.
        rig.renderer.temporal = false;
        settled(&mut rig, RenderMode::Raster, emitters);
        rig.renderer.temporal = true;
        let shown: Vec<_> = (0..12)
            .map(|_| {
                if emitters == [sparks] {
                    rig.renderer.advance_particles(0.05);
                }
                rig.radiance(RenderMode::Raster, 1)
            })
            .collect();
        rig.renderer.particles.emitters.clear();
        runs.push((shown, rig.radiance(RenderMode::Raster, 1)));
    }
    for frame in 0..12 {
        let pictures = (&runs[1].0[frame][..], &runs[0].0[frame][..]);
        assert_under(&format!("frame {frame}"), pictures, &[glow]);
    }
    assert_ne!(runs[2].0[11], runs[0].0[11], "the sparks show");
    assert_eq!(runs[1].1, runs[0].1, "after the blob");
    assert_eq!(runs[2].1, runs[0].1, "after the sparks");
}

/// The traced modes draw them over their picture, against the depth of what the camera's rays met.
#[test]
fn the_traced_modes_show_them_over_their_picture_and_their_mean_goes_on() {
    let Some(mut rig) = walled() else {
        return;
    };
    let glow = blob(Vec3::Z * 0.9, [1.0; 3], ParticleBlend::Additive);
    let behind = blob(Vec3::Z * -0.2, [1.0; 3], ParticleBlend::Additive);
    for mode in [RenderMode::RayTraced, RenderMode::PathTraced] {
        let mut pictures = Vec::new();
        for emitters in [&[][..], &[glow, behind]] {
            emit(&mut rig, emitters);
            rig.renderer.step_particles(SETTLED_S);
            rig.renderer.reset_accumulation();
            pictures.push(rig.radiance(mode, 3));
            assert_eq!(rig.renderer.drawn_mode(), mode);
        }
        assert_under(&format!("{mode:?}"), (&pictures[1], &pictures[0]), &[glow]);
    }
}

#[test]
fn fog_dims_a_glowing_blob_by_the_air_before_it() {
    let Some(mut rig) = walled() else {
        return;
    };
    rig.renderer.fog = FogSettings {
        enabled: true,
        density: 0.8,
        height: 0.5,
        glow: 0.0,
    };
    let bare = settled(&mut rig, RenderMode::Raster, &[]);
    let glow = blob(Vec3::Z * 0.5, [1.0; 3], ParticleBlend::Additive);
    let picture = settled(&mut rig, RenderMode::Raster, &[glow]);
    // The wall is four wide and high, and the way to the blob level, two over its bottom.
    let size = 32.0_f32.sqrt();
    let depth = -(1.0_f32 - 0.8).ln() / size * (EYE - 0.5) * (-2.0 / (0.5 * size)).exp();
    let dimmed = Emitter {
        color: [[(-depth).exp(); 3]; 2],
        ..glow
    };
    assert!((-depth).exp() < 0.9, "there is fog to speak of");
    assert_under("in fog", (&picture, &bare), &[dimmed]);
}

#[test]
fn a_lit_blob_takes_the_suns_light_from_every_side_alike() {
    let Some(mut rig) = walled() else {
        return;
    };
    rig.renderer.light_dir_ambient = Vec4::new(0.0, 1.0, 0.0, 0.0);
    rig.renderer.light_color_intensity = Vec4::ZERO;
    let smoke = Emitter {
        lit: true,
        ..blob(Vec3::Z * 0.5, [0.5; 3], ParticleBlend::Blended)
    };
    let shaded = settled(&mut rig, RenderMode::Raster, &[smoke]);
    let middle = shaded[shaded.len() / 2 + SIZE as usize / 2];
    assert!(middle.min_element() > 0.0, "the sky lights it: {middle}");
    // The wall is edge-on to this sun, so only the smoke gains.
    rig.renderer.light_color_intensity = Vec4::new(1.0, 0.5, 0.25, 4.0 * std::f32::consts::PI);
    let picture = settled(&mut rig, RenderMode::Raster, &[smoke]);
    let gained = Emitter {
        color: [[0.5, 0.25, 0.125]; 2],
        blend: ParticleBlend::Additive,
        ..smoke
    };
    assert_under("in the sun", (&picture, &shaded), &[gained]);
}
