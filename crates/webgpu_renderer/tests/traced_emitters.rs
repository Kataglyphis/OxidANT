//! The path tracer's draws from the glowing triangles on a real adapter: the light of a lamp worked out by hand, the mean
//! the bounces alone find, and less noise on the way there.

use std::sync::Arc;

use glam::{DVec3, Mat4, Quat, Vec3, Vec4};
use kataglyphis_assets::edits::MaterialValues;
use kataglyphis_webgpu_renderer::render::tracer::{FurnaceSettings, RenderMode};
use kataglyphis_webgpu_renderer::scene::{
    AlphaMode, CpuLight, CpuLightKind, CpuMaterial, CpuPrimitive, CpuSampler, CpuTexture,
    CpuTextureRef, MaterialLayers,
};
use kataglyphis_webgpu_renderer::OrbitCamera;

mod common;
#[path = "common/direct.rs"]
mod direct;
#[path = "common/traced.rs"]
mod traced;

use traced::{
    assert_one_mean, card, head_on, layered_cards, mean, noise, quad, scene, white, Rig, SIZE,
};

/// Beside the camera's view of the card and a unit before it.
const ASIDE: Vec3 = Vec3::new(1.3, 0.1, 1.0);
const GLOW: [f32; 3] = [12.0, 6.0, 3.0];

/// A lamp of two triangles that looks at the card, `width` across and centred at the origin, with uv over its texture.
fn lamp(width: f32, emissive_factor: [f32; 3]) -> CpuPrimitive {
    let half = 0.5 * width;
    let corners = [(-half, -half), (-half, half), (half, half), (half, -half)];
    let material = CpuMaterial {
        emissive_factor,
        ..white(0.5)
    };
    let mut lamp = quad(corners.map(|(x, y)| Vec3::new(x, y, 0.0)), material);
    for (vertex, uv) in
        lamp.vertices
            .iter_mut()
            .zip([[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]])
    {
        vertex.uv = uv;
    }
    lamp
}

fn placed(mut lamp: CpuPrimitive, transform: Mat4) -> CpuPrimitive {
    lamp.transform = transform;
    lamp
}

/// A card and lamps before it, without any other light.
fn lit_card(material: CpuMaterial, lamps: Vec<CpuPrimitive>) -> Option<Rig> {
    let mut primitives = vec![card(material)];
    primitives.extend(lamps);
    let mut rig = head_on(primitives, Vec::new())?;
    rig.renderer.light_dir_ambient.w = 0.0;
    Some(rig)
}

/// The path-traced frame with the draws from the lamps, then without them.
fn with_and_without_draws(rig: &mut Rig, frames: u32) -> [Vec<Vec3>; 2] {
    [true, false].map(|sample_emitters| {
        rig.renderer.trace_settings.sample_emitters = sample_emitters;
        rig.radiance(RenderMode::PathTraced, frames)
    })
}

/// What a square lamp of `radiance` at `centre` sends off a white card at `p` to the eye, summed over a grid of the lamp.
fn lamp_on_card(p: DVec3, eye: DVec3, (centre, width): (DVec3, f64), radiance: f64) -> f64 {
    const CELLS: u32 = 12;
    let cell = width / f64::from(CELLS);
    let place = |i: u32| (f64::from(i) + 0.5) * cell - 0.5 * width;
    let mut sum = 0.0;
    for i in 0..CELLS * CELLS {
        let to_lamp = centre + DVec3::new(place(i % CELLS), place(i / CELLS), 0.0) - p;
        let (distance, l) = (to_lamp.length(), to_lamp.normalize());
        let arriving = radiance * l.z.abs() * cell * cell / (distance * distance);
        sum += direct::brdf_direct(DVec3::Z, (eye - p).normalize(), l, 1.0, 0.5, arriving);
    }
    sum
}

/// A lamp's light on a white card, which any wrong density or a share counted twice would move.
#[test]
fn a_lamp_lights_a_card_as_its_solid_angle_says() {
    let width = 0.5;
    let lamp = placed(lamp(width, GLOW), Mat4::from_translation(ASIDE));
    let Some(mut rig) = lit_card(white(0.5), vec![lamp]) else {
        return;
    };
    let frame = rig.radiance(RenderMode::PathTraced, 8);
    let eye = rig.camera.eye().as_dvec3();
    let reach = 2.0 * f64::from(rig.camera.fov_y_deg / 2.0).to_radians().tan();
    let at = |i: u32| ((f64::from(i) + 0.5) / f64::from(SIZE) * 2.0 - 1.0) * reach;
    let expected = mean((0..SIZE * SIZE).map(|i| {
        let p = DVec3::new(at(i % SIZE), -at(i / SIZE), 0.0);
        let shape = (ASIDE.as_dvec3(), f64::from(width));
        lamp_on_card(p, eye, shape, f64::from(GLOW[0])) as f32
    }));
    let traced = mean(frame.iter().map(|p| p.x));
    eprintln!("a lamp on a card: {traced} traced, {expected} by its solid angle");
    assert!(
        (traced / expected - 1.0).abs() < 0.01,
        "{traced} traced, {expected} by the lamp's solid angle"
    );
}

/// A lamp a tenth across: the draws find it in every sample, a bounce in few. A wide one tells whether the means agree.
#[test]
fn drawing_a_small_lamp_quiets_every_surface_and_keeps_its_mean() {
    let metal = CpuMaterial {
        metallic_factor: 1.0,
        ..white(0.4)
    };
    let mut cards = vec![("a white dielectric", white(0.5)), ("a metal", metal)];
    cards.extend(layered_cards());
    for (name, material) in cards {
        let place = Mat4::from_translation(ASIDE);
        let small = placed(lamp(0.1, GLOW.map(|c| 25.0 * c)), place);
        let Some(mut rig) = lit_card(material.clone(), vec![small]) else {
            return;
        };
        let frames = with_and_without_draws(&mut rig, 4);
        let [quiet, loud] = [noise(&frames[0]), noise(&frames[1])];
        eprintln!("{name}: a pixel strays {quiet} with the draws, {loud} without");
        assert!(
            quiet * 5.0 < loud,
            "{name}: a pixel strays {quiet} with the draws, {loud} without"
        );
        let Some(mut rig) = lit_card(material, vec![placed(lamp(0.8, GLOW), place)]) else {
            return;
        };
        assert_one_mean(name, &with_and_without_draws(&mut rig, 12), 0.03);
    }
}

/// `texel` over a 32 x 32 texture.
fn painted(texel: impl Fn(u32, u32) -> [u8; 4]) -> Option<CpuTextureRef> {
    const SIDE: u32 = 32;
    let texels = (0..SIDE * SIDE).flat_map(|i| texel(i % SIDE, i / SIDE));
    Some(CpuTextureRef {
        texture: Arc::new(CpuTexture {
            width: SIDE,
            height: SIDE,
            rgba8: texels.collect(),
            compressed: None,
        }),
        sampler: CpuSampler::default(),
        srgb: true,
    })
}

/// Lamps whose light depends on where the draw lands or from where it is seen.
fn odd_lamps() -> Vec<(&'static str, CpuPrimitive)> {
    let kind = |edit: &dyn Fn(&mut CpuMaterial)| {
        let mut lamp = lamp(1.2, GLOW);
        edit(&mut lamp.material);
        lamp
    };
    let striped = kind(&|m| {
        m.emissive_texture = painted(|x, _| {
            if x % 16 < 5 {
                [255; 4]
            } else {
                [40, 0, 0, 255]
            }
        });
    });
    // The holes, which let the light of a second lamp behind it through, glow in the texture too.
    let cut_out = kind(&|m| {
        m.alpha_mode = AlphaMode::Mask(0.5);
        m.base_color_texture = painted(|x, y| {
            [
                255,
                255,
                255,
                if (x / 8 + y / 8) % 2 == 0 { 0 } else { 255 },
            ]
        });
    });
    let coated = kind(&|m| {
        m.layers = MaterialLayers {
            clearcoat: 1.0,
            clearcoat_roughness: 0.2,
            ..MaterialLayers::NONE
        };
    });
    vec![
        ("a striped lamp", striped),
        ("a cut-out lamp", cut_out),
        ("a coated lamp", coated),
    ]
}

#[test]
fn a_lamp_of_any_material_sends_what_a_bounce_finds_on_it() {
    let turned = Quat::from_rotation_y(-0.9) * Quat::from_rotation_z(0.4);
    let place = Mat4::from_rotation_translation(turned, ASIDE);
    for (name, lamp) in odd_lamps() {
        let behind = Mat4::from_translation(ASIDE + Vec3::new(0.3, 0.0, 0.4));
        let lamps = vec![placed(lamp, place), placed(self::lamp(0.4, GLOW), behind)];
        let Some(mut rig) = lit_card(white(0.5), lamps) else {
            return;
        };
        let frames = with_and_without_draws(&mut rig, 24);
        assert_one_mean(name, &frames, 0.03);
        let [quiet, loud] = [noise(&frames[0]), noise(&frames[1])];
        eprintln!("{name}: a pixel strays {quiet} with the draws, {loud} without");
        assert!(
            quiet * 1.5 < loud,
            "{name}: a pixel strays {quiet} with the draws, {loud} without"
        );
    }
}

/// Lamps that share a mesh: grown, mirrored and stretched ones, then others in their place and one more of them.
#[test]
fn lamps_of_one_mesh_are_drawn_where_and_as_large_as_they_are() {
    let at = |x: f32, y: f32, scale: Vec3| {
        let turned = Quat::from_rotation_y(0.5);
        Mat4::from_scale_rotation_translation(scale, turned, Vec3::new(x, y, 1.0))
    };
    let lamps = [
        at(1.3, 0.3, Vec3::ONE),
        at(-1.4, 0.0, Vec3::new(-2.0, 1.0, 1.0)),
        at(1.4, -0.7, Vec3::new(0.5, 3.0, 1.0)),
    ];
    let lamps = lamps.map(|transform| placed(lamp(0.3, GLOW), transform));
    let Some(mut rig) = lit_card(white(0.5), lamps.to_vec()) else {
        return;
    };
    let scene = rig.renderer.tracer().cpu_scene().expect("built");
    assert_eq!(scene.instances.len(), 4, "the card and three lamps");
    let before = with_and_without_draws(&mut rig, 16);
    assert_one_mean("three lamps", &before, 0.03);

    let moved = [
        Mat4::from_translation(Vec3::new(0.0, 0.5, 0.0)),
        Mat4::from_translation(Vec3::new(0.0, -0.6, 0.3)),
    ];
    rig.renderer.set_instances(&rig.gpu, 2, &moved);
    let after = with_and_without_draws(&mut rig, 16);
    let scene = rig.renderer.tracer().cpu_scene().expect("built");
    assert_eq!(scene.instances.len(), 5, "the card and four lamps");
    let [level, other] = [&before, &after].map(|frames| mean(frames[1].iter().map(|p| p.x)));
    assert!(
        other > level * 1.1,
        "{other} after a lamp more, {level} before"
    );
    assert_one_mean("four lamps", &after, 0.03);
    // Without their cells the bounces alone would find the same light, in more noise.
    let [quiet, loud] = [noise(&after[0]), noise(&after[1])];
    eprintln!("four lamps: a pixel strays {quiet} with the draws, {loud} without");
    assert!(
        quiet * 1.5 < loud,
        "four lamps: a pixel strays {quiet} with the draws, {loud} without"
    );
}

/// A ray meets one of two surfaces in one place and a draw would count both, so neither is drawn.
#[test]
fn a_lamp_with_a_doubled_back_is_as_bright_as_a_bounce_finds_it() {
    let place = Mat4::from_translation(ASIDE);
    let front = placed(lamp(0.8, GLOW), place);
    let mut back = front.clone();
    back.indices.reverse();
    let single = placed(
        lamp(0.2, GLOW),
        Mat4::from_translation(Vec3::new(-1.3, 0.0, 1.0)),
    );
    let Some(mut rig) = lit_card(white(0.5), vec![front, back, single]) else {
        return;
    };
    let frames = with_and_without_draws(&mut rig, 16);
    assert_one_mean("a doubled lamp beside a single one", &frames, 0.03);
}

/// `material` as glass that covers `alpha` of what lies behind it.
fn glass(material: CpuMaterial, alpha: f32) -> CpuMaterial {
    CpuMaterial {
        base_color: [1.0, 1.0, 1.0, alpha],
        alpha_mode: AlphaMode::Blend,
        ..material
    }
}

/// A shadow ray must pass glass as often as a bounce does, or one half of the estimate is missing behind it.
#[test]
fn a_lamp_behind_glass_sends_what_a_bounce_finds() {
    let pane = [(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)];
    let material = CpuMaterial {
        double_sided: true,
        ..glass(white(0.5), 0.5)
    };
    let pane = quad(pane.map(|(x, y)| Vec3::new(x, y, 0.5)), material);
    let lamp = placed(lamp(1.2, GLOW), Mat4::from_translation(ASIDE));
    let Some(mut rig) = lit_card(white(0.5), vec![pane, lamp]) else {
        return;
    };
    let frames = with_and_without_draws(&mut rig, 32);
    assert_one_mean("a lamp behind glass", &frames, 0.03);
}

/// A bounce meets a lamp of glass by its alpha, a mirrored one too, and never the back of one with one side.
#[test]
fn a_lamp_of_glass_sends_what_a_bounce_finds() {
    let of_glass = |glow: f32, transform: Mat4| {
        let mut lamp = placed(lamp(0.9, GLOW.map(|c| c * glow)), transform);
        lamp.material = glass(lamp.material, 0.4);
        lamp
    };
    let at = |x: f32, y: f32| Mat4::from_translation(Vec3::new(x, y, 1.0));
    let lamps = vec![
        of_glass(1.0, at(1.3, 0.1)),
        of_glass(
            1.0,
            at(-1.3, 0.1) * Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)),
        ),
        of_glass(
            2.0,
            at(0.0, 1.4) * Mat4::from_rotation_y(std::f32::consts::PI),
        ),
    ];
    let Some(mut rig) = lit_card(white(0.5), lamps) else {
        return;
    };
    let frames = with_and_without_draws(&mut rig, 32);
    assert_one_mean("lamps of glass", &frames, 0.03);
}

/// A path that goes on through glass finds a lamp there by its next bounce, and a draw must find the same: dimmed by the
/// body around it, once from the skin before it, and never past a skin that lies between.
#[test]
fn a_lamp_in_or_behind_a_glass_body_sends_what_a_bounce_finds() {
    let glass = |roughness: f32, thickness: f32| CpuMaterial {
        layers: MaterialLayers {
            transmission: 1.0,
            thickness,
            attenuation_color: [0.9, 0.5, 0.2],
            attenuation_distance: 0.5,
            ..MaterialLayers::NONE
        },
        ..white(roughness)
    };
    let towards_eye = Mat4::from_rotation_y(std::f32::consts::PI);
    let far_side = |material: CpuMaterial| {
        let corners = [(-2.0, -2.0), (-2.0, 2.0), (2.0, 2.0), (2.0, -2.0)];
        quad(corners.map(|(x, y)| Vec3::new(x, y, -0.6)), material)
    };
    let cases = [
        ("behind a frosted pane", glass(0.6, 0.0), false, true),
        ("behind a clear pane", glass(0.0, 0.0), false, false),
        ("inside a frosted body", glass(0.7, 0.6), false, false),
        ("behind a frosted body", glass(0.7, 0.6), true, false),
    ];
    for (name, material, closed, quieter) in cases {
        let z = if closed { -1.0 } else { -0.4 };
        let place = Mat4::from_translation(Vec3::new(0.2, 0.1, z)) * towards_eye;
        let frames = |width: f32, glow: [f32; 3], count: u32| {
            let mut others = vec![placed(lamp(width, glow), place)];
            others.extend(closed.then(|| far_side(material.clone())));
            let mut rig = lit_card(material.clone(), others)?;
            // Clear glass would show the drawn sky beside the lamp.
            rig.renderer.skybox_enabled = false;
            rig.renderer.trace_settings.max_bounces = 5;
            Some(with_and_without_draws(&mut rig, count))
        };
        let Some(wide) = frames(0.3, GLOW, 32) else {
            return;
        };
        assert_one_mean(name, &wide, 0.03);
        if !quieter {
            continue;
        }
        // Wide lamps need no draws, and a body's narrow lobe shows a small one as a spot, whose edge passes for noise.
        let Some(small) = frames(0.05, GLOW.map(|c| 36.0 * c), 4) else {
            return;
        };
        let [quiet, loud] = [noise(&small[0]), noise(&small[1])];
        eprintln!("a small lamp {name}: a pixel strays {quiet} with the draws, {loud} without");
        assert!(quiet * 5.0 < loud, "{name}: {quiet}, {loud}");
    }
}

/// The draws keep the shares of the file's light, so an edited lamp must not hang on them, nor one that did not glow.
#[test]
fn lamps_changed_in_the_editor_send_what_a_bounce_finds() {
    let place = |x: f32| Mat4::from_translation(Vec3::new(x, 0.1, 1.0));
    let mut dark = placed(lamp(0.8, [0.0; 3]), place(-1.3));
    // Else it would share the card's material.
    dark.material.roughness_factor = 0.6;
    let lamps = vec![placed(lamp(0.8, GLOW), place(1.3)), dark];
    let Some(mut rig) = lit_card(white(0.5), lamps) else {
        return;
    };
    let as_loaded = rig.radiance(RenderMode::PathTraced, 8);
    let scene = rig.renderer.editable_scene().clone();
    for (material, emissive, emissive_strength) in
        [(1, [0.25, 0.5, 1.0], 6.0), (2, [1.0, 0.5, 0.25], 12.0)]
    {
        let values = MaterialValues {
            emissive,
            emissive_strength,
            ..scene.materials[material].file
        };
        let edits = &mut rig.renderer.scene_edits;
        edits.set_material(&scene, material, &values);
    }
    let edited = with_and_without_draws(&mut rig, 24);
    assert_one_mean("edited lamps", &edited, 0.03);
    let [before, after] = [&as_loaded, &edited[0]].map(|frame| mean(frame.iter().map(|p| p.z)));
    // Blue was 3 from one lamp and is 6 from it and 3 from the other.
    assert!((after / before - 3.0).abs() < 0.1, "{before}, then {after}");
}

/// A lamp under a sky with a table of its own over surfaces that light each other: every way to find light at once.
#[test]
fn the_draws_keep_the_mean_over_several_bounces() {
    let ground = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    let wall = |y: f32, z: f32| Vec3::new(-2.0, y, z);
    let floor = [
        ground(-2.0, -2.0),
        ground(-2.0, 2.0),
        ground(2.0, 2.0),
        ground(2.0, -2.0),
    ];
    let wall = [
        wall(0.0, 2.0),
        wall(0.0, -2.0),
        wall(3.0, -2.0),
        wall(3.0, 2.0),
    ];
    let above =
        Mat4::from_rotation_translation(Quat::from_rotation_x(1.3), Vec3::new(-0.8, 1.6, 0.0));
    let primitives = vec![
        quad(floor, white(1.0)),
        quad(wall, white(0.4)),
        placed(lamp(0.6, GLOW), above),
    ];
    let camera = OrbitCamera {
        radius: 5.0,
        yaw_deg: 20.0,
        pitch_deg: 25.0,
        ..OrbitCamera::default()
    };
    let Some(mut rig) = Rig::new(&scene(primitives, Vec::new()), camera) else {
        return;
    };
    rig.renderer.trace_settings.max_bounces = 5;
    rig.renderer.light_dir_ambient = Vec4::new(0.8, 0.1, 0.4, 1.0);
    rig.renderer.light_color_intensity.w = 3.0;
    rig.renderer.atmosphere.enabled = true;
    let frames = with_and_without_draws(&mut rig, 8);
    assert_one_mean("a lamp, a sky and a low Sun", &frames, 0.03);
}

/// One segment has no bounce to share a lamp with, the furnace no lamps, and an unlit sign sends no light.
#[test]
fn nothing_changes_where_the_draws_have_no_part() {
    let assert_unmoved = |rig: &mut Rig, name: &str| {
        let [with, without] = with_and_without_draws(rig, 1);
        assert!(mean(with.iter().map(|p| p.x)) > 0.01, "{name}: black");
        assert!(with == without, "{name}: the draws change the picture");
    };
    let light = CpuLight {
        kind: CpuLightKind::Point,
        color: [1.0; 3],
        intensity: 5.0,
        range: 0.0,
        position: [0.3, 0.4, 1.5],
        direction: [0.0, -1.0, 0.0],
        node: None,
    };
    let place = Mat4::from_translation(ASIDE);
    let mut sign = placed(lamp(0.8, GLOW), place);
    sign.material.unlit = true;
    let Some(mut rig) = head_on(vec![card(white(0.5)), sign], vec![light]) else {
        return;
    };
    assert_unmoved(&mut rig, "an unlit sign");
    let lamp = placed(lamp(0.8, GLOW), place);
    let Some(mut rig) = head_on(vec![card(white(0.5)), lamp], vec![light]) else {
        return;
    };
    let [with, without] = with_and_without_draws(&mut rig, 1);
    assert!(with != without, "the draws change nothing at all");
    rig.renderer.trace_settings.max_bounces = 1;
    assert_unmoved(&mut rig, "one segment");
    rig.renderer.trace_settings.max_bounces = 3;
    rig.renderer.trace_settings.furnace = Some(FurnaceSettings::default());
    assert_unmoved(&mut rig, "the furnace");
}
