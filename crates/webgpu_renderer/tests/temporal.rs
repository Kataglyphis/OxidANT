//! Temporal anti-aliasing against the share of each pixel a card covers, which the frames' means must reach: standing
//! still, under a moving camera and after what they show has changed.

use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec2, Vec3};
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::fxaa::FxaaMode;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{
    CpuMaterial, CpuPrimitive, CpuSampler, CpuScene, CpuTexture, CpuTextureRef, Vertex,
};
use kataglyphis_webgpu_renderer::{ForwardRenderer, GpuContext, OrbitCamera};

const W: u32 = 160;
const H: u32 = 120;
/// The near card's radiance and the far one's.
type Shades = [[f32; 3]; 2];
const SHADES: Shades = [[0.9, 0.45, 0.2], [0.1, 0.25, 0.5]];
/// Fifteen times as bright as what lies behind it: a mean that blends radiance lets it grow.
const STARK: Shades = [[0.9, 0.7, 0.3], [0.02, 0.05, 0.1]];
/// The near card: its top right corner in the picture's middle and its sides, both about six degrees off the pixels' grid.
const CORNER: Vec3 = Vec3::new(0.15, 0.4, 0.0);
const ACROSS: Vec3 = Vec3::new(9.0, -0.9, 0.0);
const UP: Vec3 = Vec3::new(0.5, 5.0, 0.0);
const MODES: [(RasterPath, RenderMode); 3] = [
    (RasterPath::Forward, RenderMode::Raster),
    (RasterPath::Deferred, RenderMode::Raster),
    (RasterPath::Forward, RenderMode::RayTraced),
];

fn near_card() -> [Vec3; 4] {
    [CORNER - ACROSS - UP, CORNER - UP, CORNER, CORNER - ACROSS]
}

fn card(corners: [Vec3; 4], shade: [f32; 3]) -> CpuPrimitive {
    let vertices = corners.map(|position| Vertex {
        position: position.to_array(),
        normal: [0.0, 0.0, 1.0],
        uv: [0.0; 2],
        tangent: [1.0, 0.0, 0.0, 1.0],
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0; 4],
        uv1: [0.0; 2],
    });
    CpuPrimitive {
        vertices: vertices.to_vec(),
        indices: vec![0, 1, 2, 0, 2, 3],
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material: CpuMaterial {
            base_color: [shade[0], shade[1], shade[2], 1.0],
            unlit: true,
            double_sided: true,
            ..CpuMaterial::default()
        },
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// The near card before one that fills the picture, both unlit, so every pixel's radiance is known.
fn two_cards([near, far]: Shades) -> CpuScene {
    let back = [(-20.0, -20.0), (20.0, -20.0), (20.0, 20.0), (-20.0, 20.0)];
    CpuScene {
        primitives: vec![
            card(near_card(), near),
            card(back.map(|(x, y)| Vec3::new(x, y, -3.0)), far),
        ],
        ..CpuScene::default()
    }
}

/// From +z, head on, `pan` pixels to the right and up at the near card's distance.
fn head_on(pan: Vec2) -> OrbitCamera {
    let camera = OrbitCamera {
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    };
    let pixel = 2.0 * camera.radius * (camera.fov_y_deg.to_radians() * 0.5).tan() / H as f32;
    OrbitCamera {
        target: camera.target + pan.extend(0.0) * pixel,
        ..camera
    }
}

fn renderer_of(
    gpu: &GpuContext,
    scene: CpuScene,
    mode: (RasterPath, RenderMode),
) -> ForwardRenderer {
    let mut renderer = ForwardRenderer::new(gpu, W, H);
    renderer.upload_scene(gpu, &scene);
    if !scene.primitives.is_empty() {
        // An instance of its own from the start: the traced scene merges what has none, and it could not move then.
        renderer.set_instances(gpu, 0, &[Mat4::IDENTITY]);
    }
    renderer.temporal = true;
    renderer.bloom_strength = 0.0;
    renderer.dither = false;
    (renderer.raster_path, renderer.render_mode) = mode;
    renderer.set_trace_source(Arc::new(scene));
    if mode.1.is_traced() {
        let built = renderer
            .tracer_mut()
            .finish_build(gpu, Duration::from_secs(120));
        assert!(built, "{:?}", renderer.trace_status());
    }
    renderer
}

/// `count` frames from `camera`, and the last one's display bytes.
fn frames(
    gpu: &GpuContext,
    renderer: &mut ForwardRenderer,
    camera: &OrbitCamera,
    count: u32,
) -> Vec<u8> {
    let mut pixels = Vec::new();
    for _ in 0..count {
        pixels = renderer
            .render_to_pixels(gpu, W, H, camera)
            .expect("the frame reads back");
    }
    pixels
}

/// The last frame's HDR picture; in the fourth channel the frames each pixel's mean spans.
fn picture(gpu: &GpuContext, renderer: &ForwardRenderer) -> Vec<[f32; 4]> {
    let halves = renderer
        .read_hdr_target(gpu)
        .expect("the picture reads back");
    halves
        .as_chunks::<4>()
        .0
        .iter()
        .map(|texel| texel.map(half_to_f32))
        .collect()
}

/// `temporal_shown` at exposure 1, the space the means are taken in.
fn shown(rgb: [f32; 3]) -> Vec3 {
    let rgb = Vec3::from_array(rgb);
    rgb / (1.0 + rgb.dot(Vec3::new(0.2126, 0.7152, 0.0722)))
}

/// Twice the area a polygon encloses, its sign the winding.
fn doubled_area(polygon: &[Vec2]) -> f32 {
    let next = polygon.iter().cycle().skip(1);
    polygon.iter().zip(next).map(|(p, q)| p.perp_dot(*q)).sum()
}

/// The share of the unit pixel at `corner` that the convex `card` covers, by clipping the pixel's square to each side.
fn covered(corner: Vec2, card: &[Vec2; 4]) -> f32 {
    let card = card.map(|p| p - corner);
    let winding = doubled_area(&card).signum();
    let mut kept = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .map(Vec2::from)
        .to_vec();
    for (index, &a) in card.iter().enumerate() {
        let inside = |p: Vec2| (card[(index + 1) % 4] - a).perp_dot(p - a) * winding;
        let shape = std::mem::take(&mut kept);
        for (&p, &q) in shape.iter().zip(shape.iter().cycle().skip(1)) {
            let (at_p, at_q) = (inside(p), inside(q));
            if at_p >= 0.0 {
                kept.push(p);
            }
            if at_p * at_q < 0.0 {
                kept.push(p + (q - p) * (at_p / (at_p - at_q)));
            }
        }
    }
    0.5 * doubled_area(&kept).abs()
}

/// Where `mode`'s frame samples a pixel, from its middle: the forward path at WebGPU's four places, the others there alone.
fn samples_of(mode: (RasterPath, RenderMode)) -> &'static [Vec2] {
    const ONE: [Vec2; 1] = [Vec2::ZERO];
    const FOUR: [Vec2; 4] = [
        Vec2::new(-0.125, -0.375),
        Vec2::new(0.375, -0.125),
        Vec2::new(-0.375, 0.125),
        Vec2::new(0.125, 0.375),
    ];
    if mode == MODES[0] {
        &FOUR
    } else {
        &ONE
    }
}

/// The near card's share of every pixel `camera` sees in `mode`, `shift` world units further right.
fn coverage(mode: (RasterPath, RenderMode), camera: &OrbitCamera, shift: f32) -> Vec<f32> {
    coverage_at((W, H), mode, camera, shift)
}

/// The frames of a mean move each of `mode`'s samples over a whole pixel, so a pixel holds the mean of as many squares.
fn coverage_at(
    (width, height): (u32, u32),
    mode: (RasterPath, RenderMode),
    camera: &OrbitCamera,
    shift: f32,
) -> Vec<f32> {
    let size = Vec2::new(width as f32, height as f32);
    let clip = camera.projection(size.x / size.y) * camera.view();
    let card = near_card().map(|p| {
        let ndc = clip.project_point3(p + Vec3::X * shift);
        Vec2::new(ndc.x + 1.0, 1.0 - ndc.y) * 0.5 * size
    });
    let samples = samples_of(mode);
    let share = |corner: Vec2| {
        let shares = samples.iter().map(|&at| covered(corner + at, &card));
        shares.sum::<f32>() / samples.len() as f32
    };
    (0..width * height)
        .map(|i| share(Vec2::new((i % width) as f32, (i / width) as f32)))
        .collect()
}

/// How far the picture's pixels lie from their exact shares of the two cards, as shares: (rms, worst) over the edge, and
/// the worst of the pixels further than `clear` pixels from it.
fn errors(
    picture: &[[f32; 4]],
    coverage: &[f32],
    shades: Shades,
    (width, clear): (u32, i32),
) -> (f32, f32, f32) {
    let [near, far] = shades.map(shown);
    let (mut squares, mut edge, mut worst, mut flat) = (0.0, 0, 0.0f32, 0.0f32);
    let size = (width as i32, coverage.len() as i32 / width as i32);
    let share_at = |x: i32, y: i32| {
        let (x, y) = (x.clamp(0, size.0 - 1), y.clamp(0, size.1 - 1));
        coverage[(y * size.0 + x) as usize]
    };
    for (index, (texel, &share)) in (0..).zip(picture.iter().zip(coverage)) {
        let found = shown([texel[0], texel[1], texel[2]]);
        let off = (found - far.lerp(near, share)).length() / (near - far).length();
        if share > 0.0 && share < 1.0 {
            squares += off * off;
            edge += 1;
            worst = worst.max(off);
            continue;
        }
        let (x, y) = (index % size.0, index / size.0);
        let mut around = (-clear..=clear).flat_map(|dy| (-clear..=clear).map(move |dx| (dx, dy)));
        if around.all(|(dx, dy)| share_at(x + dx, y + dy) == share) {
            flat = flat.max(off);
        }
    }
    assert!(edge > H as usize, "the card's edges cross {edge} pixels");
    ((squares / edge as f32).sqrt(), worst, flat)
}

/// Seventy frames from one place: every pixel of an edge holds its share of both sides, which one frame misses by far. A
/// later frame hardly moves it, and three hundred do not darken it, as a target that cuts a half's last bits off would.
#[test]
fn a_still_pictures_edges_reach_their_exact_coverage_in_every_mode() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let camera = head_on(Vec2::ZERO);
    for mode in MODES {
        let exact = coverage(mode, &camera, 0.0);
        let off = |picture: &[[f32; 4]]| errors(picture, &exact, SHADES, (W, 0));
        let mut renderer = renderer_of(&gpu, two_cards(SHADES), mode);
        frames(&gpu, &mut renderer, &camera, 1);
        assert!(renderer.temporal_runs() && !renderer.fxaa_runs());
        let first = picture(&gpu, &renderer);
        assert!(
            first.iter().all(|texel| texel[3] == 1.0),
            "one frame's mean"
        );
        let settled = frames(&gpu, &mut renderer, &camera, 69);
        let mean = picture(&gpu, &renderer);
        let next = frames(&gpu, &mut renderer, &camera, 1);
        frames(&gpu, &mut renderer, &camera, 300);
        let long = off(&picture(&gpu, &renderer));
        assert!(mean.iter().all(|texel| texel[3] == 64.0), "a full mean");
        let (single, converged) = (off(&first), off(&mean));
        println!("{mode:?}: one frame {single:.4?}, seventy {converged:.4?}, 371 {long:.4?}");
        assert!(single.0 > 0.1, "{mode:?}: one frame is smooth: {single:?}");
        assert!(converged.0 < 0.02, "{mode:?}: {converged:?}");
        assert!(converged.1 < 0.06, "{mode:?}: {converged:?}");
        // The G-buffer keeps eight bits of a card's colour.
        assert!(converged.2 < 0.008, "{mode:?}: {converged:?}");
        assert!(long.0 < 0.03 && long.2 < 0.008, "{mode:?}: {long:?}");
        // One frame is a 64th of the mean.
        let flicker = settled.iter().zip(&next).map(|(a, b)| a.abs_diff(*b));
        let worst = flicker.max().unwrap_or(0);
        assert!(worst <= 6, "{mode:?}: the edge flickers by {worst} levels");
    }
}

/// While the camera pans right and up by shares of a pixel a frame the mean follows both cards, each at its own speed, and
/// the bright one does not grow over the dark one.
#[test]
fn a_moving_cameras_edges_stay_smoother_than_one_frames() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    for mode in MODES {
        let mut renderer = renderer_of(&gpu, two_cards(STARK), mode);
        let mut alone = renderer_of(&gpu, two_cards(STARK), mode);
        let (mut single, mut moving, mut flat) = (0.0, 0.0, 0.0f32);
        const STEPS: u32 = 8;
        for step in 0..40 + STEPS {
            let camera = head_on(step as f32 * Vec2::new(0.37, 0.23));
            frames(&gpu, &mut renderer, &camera, 1);
            if step < 40 {
                continue;
            }
            let exact = coverage(mode, &camera, 0.0);
            let off = |picture: &[[f32; 4]]| errors(picture, &exact, STARK, (W, 2));
            let mean = picture(&gpu, &renderer);
            assert!(mean.iter().all(|texel| texel[3] <= 10.0));
            let found = off(&mean);
            moving += found.0 / STEPS as f32;
            flat = flat.max(found.2);
            // A frame without it forgets the mean, so the next one stands alone.
            for temporal in [false, true] {
                alone.temporal = temporal;
                frames(&gpu, &mut alone, &camera, 1);
            }
            single += off(&picture(&gpu, &alone)).0 / STEPS as f32;
        }
        println!("{mode:?}: one frame {single:.4}, the moving mean {moving:.4}, flat {flat:.4}");
        // Four samples a pixel leave a mean less to smooth.
        let most = if mode == MODES[0] { 0.6 } else { 0.45 };
        assert!(moving < most * single, "{mode:?}: {moving} of {single}");
        assert!(flat < 0.01, "{mode:?}: the edge smears by {flat}");
    }
}

/// A card that slides over the other one, a part of a pixel a frame, keeps edges as smooth as a panned picture's: the
/// motion picture finds it where the last frame drew it. By its instance, and by the model's transform as well.
#[test]
fn a_sliding_cards_edges_stay_smoother_than_one_frames() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let camera = head_on(Vec2::ZERO);
    let pixel = (head_on(Vec2::X).target - camera.target).x;
    for mode in MODES {
        let mut renderer = renderer_of(&gpu, two_cards(STARK), mode);
        let mut alone = renderer_of(&gpu, two_cards(STARK), mode);
        let (mut single, mut moving, mut flat) = (0.0, 0.0, 0.0f32);
        const STEPS: u32 = 8;
        for step in 0..40 + STEPS {
            let shift = step as f32 * 0.37 * pixel;
            let at = [Mat4::from_translation(Vec3::X * shift)];
            renderer.set_instances(&gpu, 0, &at);
            alone.set_instances(&gpu, 0, &at);
            frames(&gpu, &mut renderer, &camera, 1);
            if step < 40 {
                continue;
            }
            let exact = coverage(mode, &camera, shift);
            let off = |picture: &[[f32; 4]]| errors(picture, &exact, STARK, (W, 2));
            let found = off(&picture(&gpu, &renderer));
            moving += found.0 / STEPS as f32;
            flat = flat.max(found.2);
            for temporal in [false, true] {
                alone.temporal = temporal;
                frames(&gpu, &mut alone, &camera, 1);
            }
            single += off(&picture(&gpu, &alone)).0 / STEPS as f32;
        }
        println!("{mode:?}: one frame {single:.4}, the sliding mean {moving:.4}, flat {flat:.4}");
        let most = if mode == MODES[0] { 0.6 } else { 0.45 };
        assert!(moving < most * single, "{mode:?}: {moving} of {single}");
        assert!(flat < 0.02, "{mode:?}: the edge smears by {flat}");
    }
}

/// A card that jumps aside leaves nothing behind from the first frame on, and the edge it lands on settles again.
#[test]
fn a_moved_card_leaves_no_trail() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let camera = head_on(Vec2::ZERO);
    for mode in MODES {
        let mut renderer = renderer_of(&gpu, two_cards(SHADES), mode);
        frames(&gpu, &mut renderer, &camera, 70);
        renderer.set_instances(&gpu, 0, &[Mat4::from_translation(Vec3::X * 0.8)]);
        let exact = coverage(mode, &camera, 0.8);
        let off = |picture: &[[f32; 4]], clear| errors(picture, &exact, SHADES, (W, clear));
        frames(&gpu, &mut renderer, &camera, 1);
        let at_once = off(&picture(&gpu, &renderer), 1);
        frames(&gpu, &mut renderer, &camera, 69);
        let settled = off(&picture(&gpu, &renderer), 0);
        println!("{mode:?}: at once {at_once:.4?}, settled {settled:.4?}");
        assert!(at_once.2 < 0.01, "{mode:?}: a trail of {at_once:?}");
        // Where an edge has come to lie the history is the other card's, of which one frame's clip lets most through.
        assert!(
            settled.0 < 0.045 && settled.2 < 0.04,
            "{mode:?}: {settled:?}"
        );
    }
}

/// The fewest and the most frames a pixel's mean spans in the last picture.
fn spans(gpu: &GpuContext, renderer: &ForwardRenderer) -> (f32, f32) {
    let counts = picture(gpu, renderer).into_iter().map(|texel| texel[3]);
    counts.fold((f32::MAX, 0.0f32), |(low, high), n| {
        (low.min(n), high.max(n))
    })
}

/// A shot is a mean of its own, smooth where one frame is jagged, at another size as at the screen's; the screen's mean
/// goes on after it as if there had been none.
#[test]
fn a_shot_is_smooth_and_leaves_the_screens_mean() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let (screen, shot) = (head_on(Vec2::new(5.0, 3.0)), head_on(Vec2::ZERO));
    for mode in MODES {
        let mut renderer = renderer_of(&gpu, two_cards(SHADES), mode);
        let mut undisturbed = renderer_of(&gpu, two_cards(SHADES), mode);
        for renderer in [&mut renderer, &mut undisturbed] {
            frames(&gpu, renderer, &screen, 20);
        }
        for size in [(W * 2, H * 2), (W, H)] {
            let pixels = renderer
                .render_shot(&gpu, size, &shot)
                .expect("the shot reads back");
            assert_eq!(pixels.len(), size.0 as usize * size.1 as usize * 4);
            assert_eq!(spans(&gpu, &renderer), (16.0, 16.0), "{mode:?}: {size:?}");
            let exact = coverage_at(size, mode, &shot, 0.0);
            let found = errors(&picture(&gpu, &renderer), &exact, SHADES, (size.0, 0));
            println!("{mode:?}: a shot of {size:?} {found:.4?}");
            assert!(found.0 < 0.05, "{mode:?}: a jagged shot: {found:?}");
        }
        let after = frames(&gpu, &mut renderer, &screen, 1);
        let expected = frames(&gpu, &mut undisturbed, &screen, 1);
        assert_eq!(
            spans(&gpu, &renderer),
            (21.0, 21.0),
            "{mode:?}: the screen's mean"
        );
        assert!(after == expected, "{mode:?}: the shots changed the screen");
    }
}

/// Another scene, another size and a mode with a mean of its own each start the mean over.
#[test]
fn a_new_scene_and_a_new_size_start_the_mean_over() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let camera = head_on(Vec2::ZERO);
    let mut renderer = renderer_of(&gpu, two_cards(SHADES), MODES[1]);
    let spans = |renderer: &ForwardRenderer| spans(&gpu, renderer);
    frames(&gpu, &mut renderer, &camera, 12);
    assert_eq!(spans(&renderer), (12.0, 12.0));
    renderer.upload_scene(&gpu, &two_cards(SHADES));
    frames(&gpu, &mut renderer, &camera, 1);
    assert_eq!(spans(&renderer), (1.0, 1.0), "another scene");
    frames(&gpu, &mut renderer, &camera, 3);
    renderer
        .render_to_pixels(&gpu, W / 2, H / 2, &camera)
        .expect("the smaller frame reads back");
    assert_eq!(spans(&renderer), (1.0, 1.0), "another size");
    renderer.temporal = false;
    frames(&gpu, &mut renderer, &camera, 1);
    renderer.temporal = true;
    frames(&gpu, &mut renderer, &camera, 1);
    assert_eq!(spans(&renderer), (1.0, 1.0), "a frame without it");
    renderer.set_trace_source(Arc::new(two_cards(SHADES)));
    renderer.render_mode = RenderMode::PathTraced;
    assert!(renderer
        .tracer_mut()
        .finish_build(&gpu, Duration::from_secs(120)));
    frames(&gpu, &mut renderer, &camera, 1);
    assert!(!renderer.temporal_runs() && renderer.fxaa_runs());
}

/// The mean takes the clouds in, and bloom and the tonemap leave them alone then: the display shows them once.
#[test]
fn the_clouds_are_composited_once() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let camera = OrbitCamera {
        pitch_deg: -25.0,
        ..head_on(Vec2::ZERO)
    };
    for bloom in [0.0, 0.6] {
        let draw = |temporal: bool, clouds: bool| {
            let mut renderer = renderer_of(&gpu, CpuScene::default(), MODES[1]);
            renderer.temporal = temporal;
            renderer.fxaa = FxaaMode::Off;
            renderer.bloom_strength = bloom;
            renderer.clouds.enabled = clouds;
            frames(&gpu, &mut renderer, &camera, 8)
        };
        let (with, without) = (draw(true, true), draw(false, true));
        let clear = draw(false, false);
        let mean_gap = |a: &[u8], b: &[u8]| {
            let gaps = a.iter().zip(b).map(|(a, b)| f64::from(a.abs_diff(*b)));
            gaps.sum::<f64>() / a.len() as f64
        };
        let (off, clouded) = (mean_gap(&with, &without), mean_gap(&without, &clear));
        println!("bloom {bloom}: {off:.3} levels off, the clouds are {clouded:.1}");
        assert!(clouded > 10.0, "the view shows clouds: {clouded}");
        assert!(off < 0.5, "bloom {bloom}: {off} levels off");
    }
}

/// A smaller picture read between its pixels, as the tonemap reads it: what the output shows of it without a mean.
fn stretched(small: &[[f32; 4]], (width, height): (u32, u32)) -> Vec<[f32; 4]> {
    let texel = |x: i32, y: i32| {
        let (x, y) = (x.clamp(0, width as i32 - 1), y.clamp(0, height as i32 - 1));
        glam::Vec4::from_array(small[(y * width as i32 + x) as usize])
    };
    let ratio = Vec2::new(width as f32 / W as f32, height as f32 / H as f32);
    (0..W * H)
        .map(|i| {
            let at = (Vec2::new((i % W) as f32, (i / W) as f32) + 0.5) * ratio - 0.5;
            let (first, part) = (at.floor(), at - at.floor());
            let (x, y) = (first.x as i32, first.y as i32);
            let above = texel(x, y).lerp(texel(x + 1, y), part.x);
            let below = texel(x, y + 1).lerp(texel(x + 1, y + 1), part.x);
            above.lerp(below, part.y).to_array()
        })
        .collect()
}

/// Half as wide a scene fills the output's pixels over the frames: the edges lie far closer to what each pixel covers
/// than a stretched frame's do, standing still and under a panning camera. The forward path gains less: its resolve has
/// spread each frame's four samples over the scene's larger pixel before the mean sees them.
#[test]
fn a_smaller_scenes_mean_has_the_outputs_edges() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    for (mode, scale) in MODES
        .into_iter()
        .flat_map(|mode| [(mode, 0.5), (mode, 0.7)])
    {
        let (most_still, most_moving) = if mode == MODES[0] {
            (0.9, 0.9)
        } else {
            (0.5, 0.75)
        };
        let of_scale = |temporal: bool| {
            let mut renderer = renderer_of(&gpu, two_cards(STARK), mode);
            renderer.temporal = temporal;
            renderer.fxaa = FxaaMode::Off;
            renderer.render_scale.scale = scale;
            renderer
        };
        let (mut renderer, mut plain) = (of_scale(true), of_scale(false));
        let small = plain.render_scale.extent((W, H));
        let mut compare = |renderer: &ForwardRenderer, camera: &OrbitCamera| {
            let exact = coverage(MODES[1], camera, 0.0);
            let off = |picture: &[[f32; 4]]| errors(picture, &exact, STARK, (W, 4));
            frames(&gpu, &mut plain, camera, 1);
            let single = picture(&gpu, &plain);
            assert_eq!(single.len(), (small.0 * small.1) as usize, "the scene");
            let mean = picture(&gpu, renderer);
            assert_eq!(mean.len(), (W * H) as usize, "the mean");
            (off(&stretched(&single, small)), off(&mean))
        };
        let camera = head_on(Vec2::ZERO);
        frames(&gpu, &mut renderer, &camera, 1);
        let (_, first) = compare(&renderer, &camera);
        frames(&gpu, &mut renderer, &camera, 250);
        let (single, still) = compare(&renderer, &camera);
        println!(
            "{mode:?} at {scale}: stretched {single:.4?}, first {first:.4?}, still {still:.4?}"
        );
        assert!(
            still.0 < most_still * single.0,
            "{mode:?} at {scale}: {still:?}"
        );
        assert!(still.2 < 0.01, "{mode:?} at {scale}: {still:?}");
        let (mut stretched, mut moving, mut flat) = (0.0, 0.0, 0.0f32);
        const STEPS: u32 = 8;
        for step in 0..60 + STEPS {
            let camera = head_on(step as f32 * Vec2::new(0.37, 0.23));
            frames(&gpu, &mut renderer, &camera, 1);
            if step >= 60 {
                let (single, mean) = compare(&renderer, &camera);
                stretched += single.0 / STEPS as f32;
                moving += mean.0 / STEPS as f32;
                flat = flat.max(mean.2);
            }
        }
        println!("{mode:?} at {scale}: panned, stretched {stretched:.4}, the mean {moving:.4}, flat {flat:.4}");
        assert!(
            moving < most_moving * stretched,
            "{mode:?} at {scale}: {moving} of {stretched}"
        );
        assert!(
            flat < 0.02,
            "{mode:?} at {scale}: the edge smears by {flat}"
        );
    }
}

/// Stripes that a frame of half the size is too coarse for: its textures are read a level finer, so the mean has them.
#[test]
fn a_smaller_scenes_mean_keeps_the_textures_detail() {
    const TEXELS: u32 = 64;
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let camera = head_on(Vec2::ZERO);
    let pixel = head_on(Vec2::X).target.x - camera.target.x;
    let mut scene = two_cards(SHADES);
    scene.primitives.remove(0);
    let stripes = (0..TEXELS * TEXELS).flat_map(|i| [[0, 0, 0, 255], [255; 4]][(i % 2) as usize]);
    let wall = &mut scene.primitives[0];
    for vertex in &mut wall.vertices {
        vertex.position[2] = 0.0;
        // Three texels on four pixels.
        vertex.uv = [0, 1].map(|axis| vertex.position[axis] / pixel * 0.75 / TEXELS as f32);
    }
    wall.material.base_color = [0.8, 0.8, 0.8, 1.0];
    wall.material.base_color_texture = Some(CpuTextureRef {
        texture: Arc::new(CpuTexture {
            width: TEXELS,
            height: TEXELS,
            rgba8: stripes.collect(),
            compressed: None,
        }),
        sampler: CpuSampler::default(),
        srgb: false,
    });
    for mode in [MODES[0], MODES[1]] {
        let contrast = |scale: f32| {
            let mut renderer = renderer_of(&gpu, scene.clone(), mode);
            renderer.render_scale.scale = scale;
            frames(&gpu, &mut renderer, &camera, 250);
            let shades: Vec<f32> = picture(&gpu, &renderer)
                .iter()
                .map(|texel| texel[1])
                .collect();
            let mean = shades.iter().sum::<f32>() / shades.len() as f32;
            let spread = shades
                .iter()
                .map(|shade| (shade - mean).powi(2))
                .sum::<f32>();
            (spread / shades.len() as f32).sqrt()
        };
        let (full, half) = (contrast(1.0), contrast(0.5));
        println!("{mode:?}: the stripes' contrast {full:.4}, from half the size {half:.4}");
        assert!(full > 0.1, "{mode:?}: no stripes: {full}");
        assert!(half > 0.5 * full, "{mode:?}: {half} of {full}");
    }
}
