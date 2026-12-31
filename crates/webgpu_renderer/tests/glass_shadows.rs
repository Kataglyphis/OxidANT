//! What glass (`KHR_materials_transmission`) leaves of a light in its shadow, in both traced modes, against the numbers its
//! material asks for; and that the path tracer counts no light twice behind it.

use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use glam::{DVec3, Mat4, Quat, Vec3, Vec4};
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::EquirectImage;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{
    AlphaMode, CpuLight, CpuLightKind, CpuMaterial, CpuPrimitive, MaterialLayers,
};

mod common;
#[path = "common/traced.rs"]
mod traced;

use traced::{
    assert_one_mean, card, head_on, layered_cards, mean, noise, quad, scene, white, Rig, SIZE,
};

const TRACED: [RenderMode; 2] = [RenderMode::RayTraced, RenderMode::PathTraced];
/// Towards the light: slanted, so that a pane before it stands beside the camera's view.
const TO_LIGHT: Vec3 = Vec3::new(
    std::f32::consts::FRAC_1_SQRT_2,
    0.0,
    std::f32::consts::FRAC_1_SQRT_2,
);
const TINT: [f32; 3] = [0.9, 0.5, 0.2];
const WALL: MaterialLayers = MaterialLayers {
    transmission: 1.0,
    ..MaterialLayers::NONE
};

/// The light that a dielectric of index 1.5 lets through at a cosine of `mu`.
fn let_through(mu: f64, roughness: f64) -> f64 {
    // The renderers' least roughness.
    let energy = common::ggx_energy(mu, roughness.max(0.045));
    1.0 - common::specular_albedo(energy, 0.04)
}

fn glass([r, g, b]: [f32; 3], roughness: f32, layers: MaterialLayers) -> CpuMaterial {
    CpuMaterial {
        base_color: [r, g, b, 1.0],
        layers,
        ..white(roughness)
    }
}

/// A square between the light and the card, `away` from it and across the light, or turned out of it by `turn` degrees.
fn pane(material: CpuMaterial, away: f32, turn: f32) -> CpuPrimitive {
    let mut pane = card(material);
    let facing = Quat::from_rotation_y(std::f32::consts::FRAC_PI_4 + turn.to_radians());
    pane.transform = Mat4::from_translation(TO_LIGHT * away)
        * Mat4::from_quat(facing)
        * Mat4::from_scale(Vec3::new(0.45, 0.45, 1.0));
    pane
}

/// Two skins `thickness` apart, both turned outwards.
fn body(material: &CpuMaterial, away: f32, thickness: f32) -> Vec<CpuPrimitive> {
    vec![
        pane(material.clone(), away, 0.0),
        pane(material.clone(), away - thickness, 180.0),
    ]
}

/// The three lights that no bounce finds, each along TO_LIGHT.
fn lights() -> [(&'static str, Option<CpuLight>); 3] {
    let far = TO_LIGHT * 3.0;
    let light = |kind| CpuLight {
        kind,
        color: [1.0; 3],
        intensity: 30.0,
        range: 0.0,
        position: far.to_array(),
        direction: (-TO_LIGHT).to_array(),
        node: None,
    };
    let spot = CpuLightKind::Spot {
        cos_inner: 0.9,
        cos_outer: 0.8,
    };
    [
        ("the sun", None),
        ("a point light", Some(light(CpuLightKind::Point))),
        ("a spot light", Some(light(spot))),
    ]
}

/// A white card without any other light than the one along TO_LIGHT.
struct Stage {
    rig: Rig,
}

impl Stage {
    fn new() -> Option<Self> {
        let mut rig = head_on(vec![card(white(0.8))], Vec::new())?;
        rig.renderer.light_dir_ambient = TO_LIGHT.extend(0.0);
        rig.renderer.skybox_enabled = false;
        rig.renderer.shadows.strength = 1.0;
        rig.renderer.raster_path = RasterPath::Deferred;
        rig.renderer.traced_occlusion.shadows = true;
        Some(Self { rig })
    }

    /// The light in the middle of the card behind `between`.
    fn lit(
        &mut self,
        mode: RenderMode,
        light: Option<&CpuLight>,
        between: Vec<CpuPrimitive>,
    ) -> DVec3 {
        let mut primitives = vec![card(white(0.8))];
        primitives.extend(between);
        let scene = scene(primitives, light.cloned().into_iter().collect());
        let Rig { gpu, renderer, .. } = &mut self.rig;
        renderer.light_color_intensity =
            Vec4::new(1.0, 1.0, 1.0, if light.is_some() { 0.0 } else { 3.0 });
        renderer.upload_scene(gpu, &scene);
        renderer.set_trace_source(Arc::new(scene));
        let built = renderer
            .tracer_mut()
            .finish_build(gpu, Duration::from_secs(120));
        assert!(built, "{:?}", renderer.trace_status());
        renderer.reset_accumulation();
        middle(&self.rig.radiance(mode, 2))
    }

    /// What of each colour of the light is left behind `between`.
    fn left(
        &mut self,
        mode: RenderMode,
        light: Option<&CpuLight>,
        between: Vec<CpuPrimitive>,
    ) -> DVec3 {
        let open = self.lit(mode, light, Vec::new());
        assert!(open.min_element() > 0.05, "{mode:?}: no light: {open}");
        self.lit(mode, light, between) / open
    }
}

fn middle(frame: &[Vec3]) -> DVec3 {
    let inside = |at: u32| (SIZE / 2 - 4..SIZE / 2 + 4).contains(&at);
    let patch = |c: usize| {
        let texels = (0..SIZE * SIZE).filter(|i| inside(i % SIZE) && inside(i / SIZE));
        f64::from(mean(texels.map(|i| frame[i as usize][c])))
    };
    DVec3::new(patch(0), patch(1), patch(2))
}

/// Every pane between a card and a light, with what it leaves of each colour.
fn panes() -> Vec<(&'static str, Vec<CpuPrimitive>, DVec3)> {
    let head_on = let_through(1.0, 0.0);
    let tint = Vec3::from(TINT).as_dvec3();
    let clear = |color| glass(color, 0.0, WALL);
    let stack = |count: u16| {
        let at = |i: u16| 1.0 + 0.05 * f32::from(i);
        (0..count)
            .map(|i| pane(clear([1.0; 3]), at(i), 0.0))
            .collect()
    };
    let volume = MaterialLayers {
        thickness: 0.25,
        attenuation_color: [0.8, 0.4, 0.1],
        attenuation_distance: 0.25,
        ..WALL
    };
    let half = MaterialLayers {
        transmission: 0.5,
        ..WALL
    };
    let gilded = CpuMaterial {
        metallic_factor: 1.0,
        ..clear([1.0; 3])
    };
    // Alpha has the say on a BLEND material, even where an edited one lets light through as well.
    let blended = |layers| {
        let mut material = glass(TINT, 0.0, layers);
        material.base_color[3] = 0.3;
        material.alpha_mode = AlphaMode::Blend;
        material.double_sided = true;
        vec![pane(material, 1.4, 0.0)]
    };
    let one = |material| vec![pane(material, 1.4, 0.0)];
    let both = |a, b| vec![pane(a, 1.4, 0.0), pane(b, 1.2, 0.0)];
    let absorbed = DVec3::new(0.8, 0.4, 0.1) * head_on.powi(2);
    vec![
        ("a coloured pane", one(clear(TINT)), tint * head_on),
        ("clear glass", one(clear([1.0; 3])), DVec3::splat(head_on)),
        (
            "two panes",
            both(clear(TINT), clear([0.5, 0.8, 1.0])),
            tint * DVec3::new(0.5, 0.8, 1.0) * head_on.powi(2),
        ),
        (
            "a pane at 60 degrees",
            vec![pane(clear(TINT), 1.4, 60.0)],
            tint * let_through(0.5, 0.0),
        ),
        (
            "half a pane",
            one(glass([1.0; 3], 0.0, half)),
            DVec3::splat(0.5 * head_on),
        ),
        (
            "a body",
            body(&glass([1.0; 3], 0.0, volume), 1.4, 0.25),
            absorbed,
        ),
        ("eight panes", stack(8), DVec3::splat(head_on.powi(8))),
        ("nine panes", stack(9), DVec3::ZERO),
        (
            "a solid card behind a pane",
            both(clear(TINT), white(0.5)),
            DVec3::ZERO,
        ),
        ("a metal", one(gilded), DVec3::ZERO),
        ("a BLEND card", blended(MaterialLayers::NONE), DVec3::ZERO),
        ("a BLEND card of glass", blended(WALL), DVec3::ZERO),
    ]
}

/// The sun, a point and a spot light behind clear glass: the tint, the mirrored share and the way inside, and no more.
#[test]
fn clear_glass_tints_the_shadow_it_casts() {
    let Some(mut stage) = Stage::new() else {
        return;
    };
    let mut off = Vec::new();
    for (light_name, light) in lights() {
        for mode in TRACED {
            for (name, between, expected) in panes() {
                let left = stage.left(mode, light.as_ref(), between);
                let line =
                    format!("{light_name} behind {name}, {mode:?}: {left:.4}, not {expected:.4}");
                eprintln!("{line}");
                // A bounce of the path tracer's sees the lit pane beside the card, less than a hundredth of the light.
                if (left - expected).abs().max_element() >= 0.015 {
                    off.push(line);
                }
            }
        }
    }
    assert!(off.is_empty(), "shadows off their glass: {off:#?}");
}

/// Raster keeps the whole shadow of glass, and so do the shadows that the deferred path traces for it.
#[test]
fn raster_keeps_the_whole_shadow_of_glass() {
    let Some(mut stage) = Stage::new() else {
        return;
    };
    let between = vec![pane(glass([1.0; 3], 0.0, WALL), 1.4, 0.0)];
    let left = stage.left(RenderMode::Raster, None, between);
    eprintln!("the deferred path's traced shadow leaves {left:.4}");
    assert!(left.max_element() < 0.01, "{left}");
}

/// The light of a sun along `l` that a wide pane of `alpha` sends down to a card, over the open sun's: the lobe towards the
/// sun, GGX over the normals each way up sees and folded down, summed over the card's half of the sky.
fn lobe_under_pane(l: DVec3, roughness: f64) -> f64 {
    const RINGS: u32 = 200;
    const SPOKES: u32 = 200;
    let a2 = roughness.powi(4);
    let density = |seen_from: DVec3, l: DVec3| {
        let h = (seen_from + l).normalize();
        let d = h.z * h.z * a2 + h.x * h.x + h.y * h.y;
        let cosine = seen_from.z;
        let masked = 2.0 / (cosine + (a2 + (1.0 - a2) * cosine * cosine).sqrt());
        if h.z > 0.0 {
            a2 * masked / (4.0 * PI * d * d)
        } else {
            0.0
        }
    };
    let mut sum = 0.0;
    for ring in 0..RINGS {
        let cosine = (f64::from(ring) + 0.5) / f64::from(RINGS);
        let across = (1.0 - cosine * cosine).sqrt();
        for spoke in 0..SPOKES {
            let (y, x) = ((f64::from(spoke) + 0.5) / f64::from(SPOKES) * 2.0 * PI).sin_cos();
            let seen_from = DVec3::new(across * x, across * y, cosine);
            let both = density(seen_from, l) + density(seen_from, l * DVec3::new(1.0, 1.0, -1.0));
            sum += both * let_through(cosine, roughness) * cosine;
        }
    }
    sum * 2.0 * PI / f64::from(RINGS * SPOKES) / l.z
}

/// Frosted glass sends the path tracer's sun by its lobe alone, found by a bounce, and the ray tracer's straight on. A
/// shadow ray through it would bring the path tracer the same light a second time.
#[test]
fn a_wide_frosted_pane_lights_a_card_once() {
    let Some(mut stage) = Stage::new() else {
        return;
    };
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let wide = corners.map(|(x, y)| Vec3::new(30.0 * x, 30.0 * y, 1.0));
    let frosted = quad(wide, glass(TINT, 0.6, WALL));
    let to_sun = Vec3::new(0.2, 0.1, 1.0).normalize();
    // Under the pane, so that no eye looks through it.
    stage.rig.camera.radius = 0.8;
    stage.rig.renderer.light_dir_ambient = to_sun.extend(0.0);
    stage.rig.renderer.trace_settings.samples_per_pixel = 64;
    let l = to_sun.as_dvec3();
    let shares = [let_through(l.z, 0.6), lobe_under_pane(l, 0.6)];
    for (mode, share) in TRACED.into_iter().zip(shares) {
        let left = stage.left(mode, None, vec![frosted.clone()]);
        let expected = Vec3::from(TINT).as_dvec3() * share;
        eprintln!("under a frosted pane, {mode:?}: {left:.4}, not {expected:.4}");
        let apart = (left / expected - 1.0).abs().max_element();
        assert!(apart < 0.04, "{mode:?}: {left}, not {expected}");
    }
}

/// The glass that a card is lit through, wide enough that every way to the light leads through it.
fn covers() -> Vec<(&'static str, Vec<CpuPrimitive>, bool)> {
    let sheet = |material: &CpuMaterial, z: f32, turned: bool| {
        let mut corners = [(-9.0, -9.0), (9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)];
        if turned {
            corners.reverse();
        }
        quad(corners.map(|(x, y)| Vec3::new(x, y, z)), material.clone())
    };
    let volume = MaterialLayers {
        thickness: 0.2,
        attenuation_color: [0.9, 0.6, 0.4],
        attenuation_distance: 0.5,
        ..WALL
    };
    let clear = glass([0.9, 0.8, 0.6], 0.0, WALL);
    let frosted = glass([0.9, 0.8, 0.6], 0.5, WALL);
    let block = glass([1.0; 3], 0.0, volume);
    vec![
        ("a clear pane", vec![sheet(&clear, 0.5, false)], true),
        (
            "two clear panes",
            vec![sheet(&clear, 0.4, false), sheet(&clear, 0.6, true)],
            true,
        ),
        ("a frosted pane", vec![sheet(&frosted, 0.5, false)], false),
        (
            "a clear pane under a frosted one",
            vec![sheet(&clear, 0.4, false), sheet(&frosted, 0.6, false)],
            false,
        ),
        (
            "a clear body",
            vec![sheet(&block, 0.6, false), sheet(&block, 0.4, true)],
            false,
        ),
    ]
}

/// A card of `material` under `others`, seen from below them, with nothing else lit.
fn covered(material: CpuMaterial, others: [Vec<CpuPrimitive>; 2], max_bounces: u32) -> Option<Rig> {
    let mut primitives = vec![card(material)];
    primitives.extend(others.into_iter().flatten());
    let mut rig = head_on(primitives, Vec::new())?;
    rig.renderer.skybox_enabled = false;
    rig.renderer.light_dir_ambient.w = 0.0;
    // Below the glass, so that every bit of it is a shadow's.
    rig.camera.radius = 0.35;
    rig.renderer.trace_settings.max_bounces = max_bounces;
    Some(rig)
}

fn lamp(width: f32, glow: f32) -> CpuPrimitive {
    let half = 0.5 * width;
    let corners = [(-half, -half), (-half, half), (half, half), (half, -half)];
    let material = CpuMaterial {
        emissive_factor: [glow, 0.5 * glow, 0.25 * glow],
        ..white(0.5)
    };
    quad(corners.map(|(x, y)| Vec3::new(x + 0.4, y, 1.2)), material)
}

/// A lamp and the sky behind glass: the draws that pass it and the bounces that go through it share one light, whatever the
/// number of bounces a path has left, and frosted glass and a body's bent light stay the bounces' own.
#[test]
fn a_draw_through_glass_brings_no_light_that_a_bounce_brings() {
    for (name, cover, quieter) in covers() {
        // A path from the card needs a bounce for each surface on the way and one more to meet the lamp.
        let surfaces = cover.len() as u32;
        for max_bounces in [surfaces + 1, surfaces + 2, 6] {
            let lamps = vec![lamp(1.0, 12.0)];
            let Some(mut rig) = covered(white(0.8), [cover.clone(), lamps], max_bounces) else {
                return;
            };
            let frames = [true, false].map(|sample_emitters| {
                rig.renderer.trace_settings.sample_emitters = sample_emitters;
                rig.radiance(RenderMode::PathTraced, 12)
            });
            if max_bounces == surfaces + 1 {
                let dark = frames.iter().flatten().all(|&p| p == Vec3::ZERO);
                assert!(dark, "{name}: a path that ends before the lamp found it");
                continue;
            }
            assert_one_mean(
                &format!("a lamp over {name}, {max_bounces} bounces"),
                &frames,
                0.05,
            );
        }
        if quieter {
            let small = vec![lamp(0.1, 1200.0)];
            let Some(mut rig) = covered(white(0.8), [cover.clone(), small], 6) else {
                return;
            };
            let [quiet, loud] = [true, false].map(|sample_emitters| {
                rig.renderer.trace_settings.sample_emitters = sample_emitters;
                noise(&rig.radiance(RenderMode::PathTraced, 4))
            });
            eprintln!(
                "a small lamp over {name}: a pixel strays {quiet} with the draws, {loud} without"
            );
            assert!(quiet * 5.0 < loud, "{name}: {quiet}, {loud}");
        }
        let Some(mut rig) = covered(white(0.8), [cover, Vec::new()], 6) else {
            return;
        };
        rig.renderer.light_dir_ambient.w = 1.0;
        let sky = sky_with_a_patch();
        rig.renderer.set_environment(&rig.gpu, &sky);
        let frames = [true, false].map(|sample_sky| {
            rig.renderer.trace_settings.sample_sky = sample_sky;
            rig.radiance(RenderMode::PathTraced, 12)
        });
        assert_one_mean(&format!("the sky over {name}"), &frames, 0.05);
    }
}

/// The lobes of a layered card share a lamp behind a pane as they share one in the open.
#[test]
fn a_layered_card_finds_a_lamp_behind_a_pane_once() {
    for (name, material) in layered_cards() {
        let (_, pane, _) = covers().swap_remove(0);
        let Some(mut rig) = covered(material, [pane, vec![lamp(1.0, 12.0)]], 4) else {
            return;
        };
        let frames = [true, false].map(|sample_emitters| {
            rig.renderer.trace_settings.sample_emitters = sample_emitters;
            rig.radiance(RenderMode::PathTraced, 12)
        });
        assert_one_mean(name, &frames, 0.05);
    }
}

/// A dim sky that is bright around +Z, where the glass is.
fn sky_with_a_patch() -> EquirectImage {
    let (width, height) = (256, 128);
    let mut sky = EquirectImage::constant(width, height, [0.05; 3]);
    for (i, texel) in sky.rgba32f.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i as u32 % width, i as u32 / width);
        let longitude = ((x as f32 + 0.5) / width as f32 - 0.5) * std::f32::consts::TAU;
        let latitude = (0.5 - (y as f32 + 0.5) / height as f32) * std::f32::consts::PI;
        if latitude.cos() * longitude.sin() > 0.95 {
            *texel = [8.0, 4.0, 1.0, 1.0];
        }
    }
    sky
}
