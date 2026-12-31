//! The deferred path's sun shadows and ambient occlusion by rays, held to the rules of BeschleunigerBallett's goldens:
//! right against the sun's disk, steady, gone with their caster, and drawn only where the picks ask for them.
//! `ambient_occlusion.rs` holds the occlusion to the light that rays of its own find, `traced_modes.rs` and
//! `animation.rs` the shadows of cards and clips.

use glam::{Mat4, Vec3};
use kataglyphis_render_core::traced_occlusion::TracedOcclusionSettings;
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{AlphaMode, CpuPrimitive};
use kataglyphis_webgpu_renderer::{load_gltf, ForwardRenderer, GpuContext, OrbitCamera};

#[path = "common/sun_edge.rs"]
mod sun_edge;

use sun_edge::{
    build, camera, card, ground_points, quad, radiance, renderer_over, strays, sun_in_view, to_sun,
    unbuilt_over, H, W,
};

const HEIGHT: f32 = 4.0;
/// Frames after which a still view's samples come to a steady share.
const FRAMES: u32 = 64;

fn ground() -> CpuPrimitive {
    quad(0.0, (-12.0, 12.0))
}

/// [`renderer_over`] on the deferred path, its sun `size` degrees across and its shadows found by rays.
fn by_rays(gpu: &GpuContext, primitives: Vec<CpuPrimitive>, size: f32) -> ForwardRenderer {
    let mut renderer = renderer_over(gpu, primitives);
    renderer.raster_path = RasterPath::Deferred;
    renderer.sun_angular_size = size;
    renderer.traced_occlusion.shadows = true;
    renderer
}

/// The radiance of the last of `frames` frames.
fn after(
    gpu: &GpuContext,
    renderer: &mut ForwardRenderer,
    frames: u32,
    camera: &OrbitCamera,
) -> Vec<f32> {
    for _ in 1..frames {
        renderer
            .render_to_pixels(gpu, W, H, camera)
            .expect("renders");
    }
    radiance(gpu, renderer, (W, H), camera)
}

/// Each pixel's light over what it has without the card.
fn shares(shadowed: &[f32], lit: &[f32]) -> Vec<f32> {
    shadowed.iter().zip(lit).map(|(s, l)| s / l).collect()
}

/// The root of the mean square of how far two pictures are apart.
fn rms_apart(a: &[f32], b: &[f32]) -> f32 {
    let squares: f32 = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum();
    (squares / a.len() as f32).sqrt()
}

/// The disk's share that each pixel's point on the ground sees past the card.
fn disk_in_view(camera: &OrbitCamera, height: f32, size: f32) -> Vec<f32> {
    let points = ground_points(camera).into_iter();
    points
        .map(|point| sun_in_view(point, height, size))
        .collect()
}

/// The deferred mode of C++ `AShadowsEdgeSpreadsOverTheSunsDiskInEveryMode`; `sun_size.rs` has the others.
#[test]
fn a_traced_shadows_edge_spreads_over_the_suns_disk() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut open = by_rays(&gpu, vec![ground()], 5.0);
    let mut failures = Vec::new();
    for (height, sizes) in [(HEIGHT, [2.0, 5.0, 10.0]), (1.5, [3.0, 5.0, 10.0])] {
        let camera = camera(height);
        let mut under = by_rays(&gpu, vec![ground(), quad(height, (0.0, 10.0))], 5.0);
        // The maps' filter alone goes by it, so the rays' edge stays as soft.
        under.shadows.soft_edges = false;
        for size in sizes {
            open.sun_angular_size = size;
            under.sun_angular_size = size;
            let lit = after(&gpu, &mut open, 2, &camera);
            let shadowed = after(&gpu, &mut under, FRAMES, &camera);
            assert!(under.traced_shares().sun, "the maps drew the shadow");
            let expected = disk_in_view(&camera, height, size);
            let (rms, worst) = strays(&shares(&shadowed, &lit), &expected);
            let name = format!("a card {height} up, a sun of {size} degrees");
            eprintln!("{name}: strays {rms:.4} (rms), {worst:.4} (a tenth's mean, at worst)");
            if rms > 0.08 || worst > 0.05 {
                failures.push(name);
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Where nothing or everything of a sun half as large again is in view, neither way draws an edge.
#[test]
fn traced_shadows_are_the_maps_away_from_the_edge() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    const SIZE: f32 = 5.0;
    let camera = camera(HEIGHT);
    let mut open = by_rays(&gpu, vec![ground()], SIZE);
    let mut under = by_rays(&gpu, vec![ground(), quad(HEIGHT, (0.0, 10.0))], SIZE);
    let mut seen = |traced: bool| {
        for renderer in [&mut open, &mut under] {
            renderer.traced_occlusion.shadows = traced;
        }
        let lit = after(&gpu, &mut open, 2, &camera);
        let shadowed = after(&gpu, &mut under, FRAMES, &camera);
        assert_eq!(under.traced_shares().sun, traced);
        shares(&shadowed, &lit)
    };
    let (mapped, traced) = (seen(false), seen(true));
    let in_view = disk_in_view(&camera, HEIGHT, 1.5 * SIZE);
    let off = |keep: fn(f32) -> bool| -> Vec<f32> {
        let pixels = in_view.iter().zip(traced.iter().zip(&mapped));
        let kept = pixels.filter(|(in_view, _)| keep(**in_view));
        kept.map(|(_, (traced, mapped))| (traced - mapped).abs())
            .collect()
    };
    let (umbra, lit) = (off(|share| share <= 0.0), off(|share| share >= 1.0));
    let all = || umbra.iter().chain(&lit).copied();
    let mean = all().sum::<f32>() / (umbra.len() + lit.len()) as f32;
    let worst = all().fold(0.0, f32::max);
    let (umbra, lit) = (umbra.len(), lit.len());
    eprintln!("{umbra} pixels in the umbra and {lit} in the open differ by {mean:.5} (mean), {worst:.4} (worst)");
    assert!(
        umbra.min(lit) > 1000,
        "the edge leaves too little beside it"
    );
    assert!(mean < 0.002, "{mean}");
    assert!(worst < 0.05, "{worst}");
}

#[test]
fn a_still_views_traced_shadow_settles() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    const SIZE: f32 = 10.0;
    let camera = camera(HEIGHT);
    let lit = after(&gpu, &mut by_rays(&gpu, vec![ground()], SIZE), 2, &camera);
    let mut under = by_rays(&gpu, vec![ground(), quad(HEIGHT, (0.0, 10.0))], SIZE);
    let expected = disk_in_view(&camera, HEIGHT, SIZE);
    // How far two frames after `more` stray from the disk, and the last from the one before.
    let mut now = |more: u32| {
        let before = shares(&after(&gpu, &mut under, more, &camera), &lit);
        let last = shares(&after(&gpu, &mut under, 1, &camera), &lit);
        (strays(&last, &expected).0, rms_apart(&before, &last))
    };
    let (young, restless) = now(1);
    let (grown, still) = now(200);
    eprintln!(
        "two frames in {young:.4} (rms) off the disk, moving by {restless:.5} a frame; after 200 more {grown:.4}, \
         moving by {still:.5}"
    );
    assert!(grown < 0.03, "a still view does not converge: {grown}");
    assert!(grown < 0.5 * young, "{grown} after {young}");
    assert!(still < 0.002, "a still view flickers by {still}");
}

/// It keeps up to 255 samples, which a shadow that only averaged would hold on to.
#[test]
fn a_moved_casters_traced_shadow_leaves_its_place() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let camera = camera(HEIGHT);
    let open = after(&gpu, &mut by_rays(&gpu, vec![ground()], 5.0), 2, &camera);
    let mut renderer = unbuilt_over(&gpu, vec![ground(), quad(0.0, (0.0, 10.0))]);
    renderer.raster_path = RasterPath::Deferred;
    renderer.sun_angular_size = 5.0;
    renderer.traced_occlusion.shadows = true;
    // An instance of its own, which the tracer can move without a build.
    let at = |y: f32| [Mat4::from_translation(Vec3::Y * y)];
    renderer.set_instances(&gpu, 1, &at(HEIGHT));
    build(&gpu, &mut renderer);
    let under = after(&gpu, &mut renderer, 300, &camera);
    renderer.set_instances(&gpu, 1, &at(-5.0));
    let left = after(&gpu, &mut renderer, 40, &camera);
    assert!(renderer.tracer().instances_current() && renderer.traced_shares().sun);
    let umbra = under.iter().zip(left.iter().zip(&open));
    let umbra: Vec<f32> = umbra
        .filter(|(under, (_, open))| **under <= 0.1 * **open)
        .map(|(_, (left, open))| left / open)
        .collect();
    let darkest = umbra.iter().copied().fold(1.0, f32::min);
    let count = umbra.len();
    eprintln!("40 frames after it left the darkest of the umbra's {count} pixels has {darkest:.4} of its light");
    assert!(count > 1000, "the umbra is not in view");
    assert!(darkest > 0.97, "the old shadow stays: {darkest}");
}

/// Its frames are its own, enough of them to look settled, and the screen goes on with its samples.
#[test]
fn a_shots_traced_shadow_is_steady_and_keeps_the_screens_samples() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let camera = camera(HEIGHT);
    let mut renderer = by_rays(&gpu, vec![ground(), quad(HEIGHT, (0.0, 10.0))], 10.0);
    let screen = |renderer: &mut ForwardRenderer, frames: u32| -> Vec<f32> {
        let mut pixels = Vec::new();
        for _ in 0..frames {
            pixels = renderer
                .render_to_pixels(&gpu, W, H, &camera)
                .expect("renders");
        }
        green(&pixels)
    };
    let young = screen(&mut renderer, 1);
    let grown = screen(&mut renderer, 200);
    let shot = renderer
        .render_shot(&gpu, (W, H), &camera)
        .expect("the shot reads back");
    let after = screen(&mut renderer, 1);
    let [young, shot, after] = [young, green(&shot), after].map(|p| rms_apart(&p, &grown));
    eprintln!("off the grown picture, in levels: a first frame {young:.3}, the shot {shot:.3}, the frame after {after:.3}");
    assert!(shot < 0.5 * young, "the shot shows a first frame's noise");
    assert!(after < 0.1 * young, "the shot threw the samples away");
}

fn green(rgba: &[u8]) -> Vec<f32> {
    let texels = rgba.as_chunks::<4>().0.iter();
    texels.map(|texel| f32::from(texel[1])).collect()
}

/// Eight rays a pixel go tile by tile over a picture this large, and a hard sun leaves no noise to hide a lost one.
#[test]
fn every_tile_of_a_large_picture_finds_the_maps_shadow() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    const SIZE: (u32, u32) = (1024, 640);
    let camera = camera(HEIGHT);
    let mut renderer = by_rays(&gpu, vec![ground(), quad(HEIGHT, (0.0, 10.0))], 0.0);
    renderer.shadows.pcf_radius = 0;
    renderer.traced_occlusion.rays_per_pixel = 8;
    let traced = radiance(&gpu, &mut renderer, SIZE, &camera);
    assert!(renderer.traced_shares().sun);
    renderer.traced_occlusion.shadows = false;
    let mapped = radiance(&gpu, &mut renderer, SIZE, &camera);
    let brightest = mapped.iter().copied().fold(0.0, f32::max);
    let lit = mapped.iter().filter(|l| **l > 0.5 * brightest).count();
    let pairs = traced.iter().zip(&mapped);
    let off = pairs.filter(|(t, m)| (*t - *m).abs() > 0.05 * brightest);
    let (lit, off) = (
        lit as f32 / mapped.len() as f32,
        off.count() as f32 / mapped.len() as f32,
    );
    eprintln!("{lit:.3} of the picture is lit, {off:.5} of it differs from the maps'");
    assert!((0.2..0.8).contains(&lit), "one side of the edge is missing");
    assert!(off < 0.01, "{off} of the picture differs");
}

/// The test cube on its plane, on `path`, its traced scene built if `ready`.
fn cube(gpu: &GpuContext, path: RasterPath, ready: bool) -> ForwardRenderer {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../assets/tests/assets/cube_on_plane.gltf");
    let scene = load_gltf(file).expect("the test scene loads");
    let mut renderer = unbuilt_over(gpu, scene.primitives);
    if ready {
        build(gpu, &mut renderer);
    }
    renderer.raster_path = path;
    renderer.light_dir_ambient = to_sun().extend(0.5);
    renderer.ssao_strength = 0.7;
    renderer.trace_settings.samples_per_pixel = 1;
    renderer
}

const PICKS: [TracedOcclusionSettings; 2] = [
    TracedOcclusionSettings {
        shadows: true,
        ambient: false,
        rays_per_pixel: 1,
    },
    TracedOcclusionSettings {
        shadows: false,
        ambient: true,
        rays_per_pixel: 1,
    },
];

/// The next frame's picture. The path tracer's mean starts over, the samples of picks that stay on do not.
fn picture(
    gpu: &GpuContext,
    renderer: &mut ForwardRenderer,
    picks: TracedOcclusionSettings,
) -> Vec<f32> {
    renderer.traced_occlusion = picks;
    renderer.reset_accumulation();
    radiance(gpu, renderer, (W, H), &OrbitCamera::default())
}

#[test]
fn the_picks_change_only_the_deferred_path_and_only_while_on() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let none = TracedOcclusionSettings::default();
    let mut forward = cube(&gpu, RasterPath::Forward, true);
    let mut deferred = cube(&gpu, RasterPath::Deferred, true);
    let without = [&mut forward, &mut deferred].map(|r| picture(&gpu, r, none));
    for picks in PICKS {
        assert!(
            picture(&gpu, &mut forward, picks) == without[0],
            "the forward path has no traced shares: {picks:?}"
        );
        assert!(!forward.traced_shares().any());
        assert!(
            picture(&gpu, &mut deferred, picks) != without[1],
            "{picks:?} does nothing"
        );
        let runs = deferred.traced_shares();
        assert_eq!((runs.sun, runs.sky), (picks.shadows, picks.ambient));
        assert_eq!(deferred.traced_shares_wait(), None);
        assert!(
            picture(&gpu, &mut deferred, none) == without[1],
            "{picks:?} left a trace"
        );
    }
    for mode in [RenderMode::RayTraced, RenderMode::PathTraced] {
        deferred.render_mode = mode;
        let own = picture(&gpu, &mut deferred, none);
        for picks in PICKS {
            assert!(
                picture(&gpu, &mut deferred, picks) == own,
                "{mode:?} has shadows of its own: {picks:?}"
            );
        }
    }
}

/// The picks have the scene built, and the maps draw on while it is.
#[test]
fn the_maps_and_ssao_stay_until_the_traced_scene_is_ready() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut renderer = cube(&gpu, RasterPath::Deferred, false);
    let mapped = picture(&gpu, &mut renderer, TracedOcclusionSettings::default());
    assert_eq!(renderer.traced_shares_wait(), None, "nobody asked");
    // One piece a frame: a small scene's build can end within the frame that asks for it.
    renderer.tracer_mut().options.upload_bytes_per_frame = 1;
    let waiting = picture(&gpu, &mut renderer, PICKS[0]);
    assert!(renderer.traced_shares_wait().is_some());
    assert!(waiting == mapped, "the frame had no scene to trace yet");
    build(&gpu, &mut renderer);
    let traced = picture(&gpu, &mut renderer, PICKS[0]);
    assert!(renderer.traced_shares().sun);
    assert_eq!(renderer.traced_shares_wait(), None);
    assert!(traced != mapped, "the built scene changed nothing");
}

/// The rays start from the G-buffer's depth, which glass is not in.
#[test]
fn glass_keeps_the_shadow_of_the_maps() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut glass = ground();
    glass.material.alpha_mode = AlphaMode::Blend;
    let over = card(HEIGHT, (0.0, 10.0), (-8.0, 8.0));
    let mut renderer = by_rays(&gpu, vec![glass, over], 5.0);
    let camera = camera(HEIGHT);
    let picked = after(&gpu, &mut renderer, 2, &camera);
    assert!(renderer.traced_shares().sun);
    renderer.traced_occlusion.shadows = false;
    let mapped = after(&gpu, &mut renderer, 1, &camera);
    let brightest = mapped.iter().copied().fold(0.0, f32::max);
    assert!(
        mapped.iter().any(|light| *light < 0.1 * brightest),
        "no shadow falls on the glass"
    );
    assert!(picked == mapped, "the glass read another surface's share");
}

/// Rays tell how much of the sky is hidden and not where, so bent normals change nothing under them.
#[test]
fn bent_normals_wait_while_rays_find_the_occlusion() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut renderer = cube(&gpu, RasterPath::Deferred, true);
    // They keep SSAO's passes under traced occlusion; without them no way is drawn that could leak.
    renderer.shadows.contact = 0.5;
    let mut pair = |picks| {
        [false, true].map(|bent| {
            renderer.bent_normals = bent;
            // Without a pick the rays' samples are dropped, so both pictures of a pair start at the first one.
            picture(&gpu, &mut renderer, TracedOcclusionSettings::default());
            picture(&gpu, &mut renderer, picks)
        })
    };
    let [plain, bent] = pair(TracedOcclusionSettings::default());
    assert!(plain != bent, "SSAO's bent normals do nothing here");
    let [plain, bent] = pair(PICKS[0]);
    assert!(plain != bent, "traced shadows alone leave SSAO its way");
    let [plain, bent] = pair(PICKS[1]);
    assert!(plain == bent, "bent normals reached the rays' occlusion");
}

/// A smooth steel floor before a wall of `shade`, half of it under a card's shadow, on the deferred path.
fn mirrored_wall(gpu: &GpuContext, shade: f32) -> ForwardRenderer {
    let mut floor = card(0.0, (-4.0, 4.0), (-2.0, 4.0));
    floor.material.metallic_factor = 1.0;
    floor.material.roughness_factor = 0.05;
    let mut wall = card(0.0, (-4.0, 4.0), (-3.0, 0.0));
    wall.material.base_color = [shade, shade, shade, 1.0];
    wall.transform = Mat4::from_translation(Vec3::NEG_Z * 2.0)
        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let over = card(2.0, (0.0, 4.0), (-1.9, -0.5));
    let mut renderer = renderer_over(gpu, vec![floor, wall, over]);
    renderer.raster_path = RasterPath::Deferred;
    renderer.light_dir_ambient = Vec3::new(0.3, 1.0, 1.0).normalize().extend(0.0);
    renderer.sun_angular_size = 0.0;
    renderer.shadows.pcf_radius = 0;
    renderer.sky_visibility = false;
    renderer
}

fn before_the_wall() -> OrbitCamera {
    OrbitCamera {
        target: Vec3::new(0.0, 0.5, -1.0),
        radius: 5.0,
        yaw_deg: 90.0,
        pitch_deg: 25.0,
        ..OrbitCamera::default()
    }
}

/// With a hard sun the rays find the maps' shadow, so the floor mirrors the same half of the wall dark.
#[test]
fn a_mirror_shows_the_traced_shadow_where_it_shows_the_maps() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut renderer = mirrored_wall(&gpu, 1.0);
    let mut drawn = |reflections, traced| {
        renderer.reflections.enabled = reflections;
        renderer.traced_occlusion.shadows = traced;
        let light = after(&gpu, &mut renderer, 1, &before_the_wall());
        assert_eq!(renderer.traced_shares().sun, traced);
        light
    };
    let (plain, mapped, traced) = (drawn(false, true), drawn(true, false), drawn(true, true));
    let brightest = mapped.iter().copied().fold(0.0, f32::max);
    let apart = |a: &[f32], b: &[f32]| {
        let off = a
            .iter()
            .zip(b)
            .filter(|(a, b)| (*a - *b).abs() > 0.05 * brightest);
        off.count() as f32 / a.len() as f32
    };
    let (mirrored, off) = (apart(&traced, &plain), apart(&traced, &mapped));
    eprintln!("{mirrored:.3} of the picture mirrors the wall, {off:.4} differs from the maps'");
    assert!(mirrored > 0.03, "the floor mirrors nothing");
    assert!(off < 0.01, "{off} of the picture differs");
}

/// A mirror shows a black wall black: the reflections take out the sky by the occlusion the lighting used.
#[test]
fn a_mirror_loses_the_whole_sky_under_traced_occlusion() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let mut renderer = mirrored_wall(&gpu, 0.0);
    renderer.light_dir_ambient.w = 1.0;
    renderer.light_color_intensity.w = 0.0;
    renderer.ssao_strength = 1.0;
    let mut black = |ambient| {
        renderer.traced_occlusion.ambient = ambient;
        let [sky, shown] = [false, true].map(|reflections| {
            renderer.reflections.enabled = reflections;
            renderer.reset_accumulation();
            after(&gpu, &mut renderer, 1, &before_the_wall())
        });
        assert_eq!(renderer.traced_shares().sky, ambient);
        let brightest = sky.iter().copied().fold(0.0, f32::max);
        let least = shown.iter().copied().fold(0.0, f32::min);
        assert!(least > -0.001 * brightest, "a pixel owes light: {least}");
        let pairs = sky.iter().zip(&shown);
        pairs
            .filter(|(sky, shown)| **sky > 0.1 * brightest && **shown < 0.02 * **sky)
            .count()
    };
    let (screen, rays) = (black(false), black(true));
    eprintln!("{screen} pixels show the black wall under SSAO, {rays} under traced occlusion");
    assert!(screen > 300, "the floor mirrors no wall");
    assert!(rays * 10 > screen * 9, "{rays} of {screen}");
}
