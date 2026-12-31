//! The debug lines on both raster paths: where they lie, their colours before and behind the scene, and what culls
//! while the culling frustum is held.

use std::f32::consts::TAU;
use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec3};
use kataglyphis_render_core::color::aces_tonemap;
use kataglyphis_render_core::debug_lines::{LineSet, LineSets};
use kataglyphis_render_core::debug_view::DebugView;
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::fxaa::FxaaMode;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{CpuLight, CpuLightKind, Vertex};
use kataglyphis_webgpu_renderer::{
    CpuMaterial, CpuPrimitive, CpuScene, ForwardRenderer, GpuContext, OrbitCamera,
};

const W: u32 = 320;
const H: u32 = 240;
/// Rounding on the way through the half-float target and the encode.
const ROUNDING: u8 = 2;
/// What a line leaves of the scene in front of it.
const BEHIND: f32 = 0.2;
/// The cards' colour.
const GREY: f32 = 0.1;

const WHITE: [f32; 3] = [1.0; 3];
const MESH: [f32; 3] = [0.05, 0.6, 1.0];
const LIGHT: [f32; 3] = [1.0, 0.45, 0.02];
const CULLING: [f32; 3] = [1.0, 0.05, 0.8];

/// A card in its own XY plane, `half` wide and high, that `transform` places.
fn card(half: f32, transform: Mat4) -> CpuPrimitive {
    let corner = |x: f32, y: f32| Vertex {
        position: [x * half, y * half, 0.0],
        normal: [0.0, 0.0, 1.0],
        uv: [0.0; 2],
        tangent: [0.0; 4],
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0; 4],
        uv1: [0.0; 2],
    };
    CpuPrimitive {
        vertices: vec![
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        transform,
        node_index: None,
        skin_index: None,
        material: CpuMaterial {
            base_color: [GREY, GREY, GREY, 1.0],
            ..CpuMaterial::default()
        },
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

fn scene(primitives: Vec<CpuPrimitive>) -> CpuScene {
    CpuScene {
        primitives,
        ..CpuScene::default()
    }
}

/// On +z, `radius` from the origin, which it looks at.
fn head_on(radius: f32) -> OrbitCamera {
    OrbitCamera {
        target: Vec3::ZERO,
        radius,
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    }
}

struct Rig {
    gpu: GpuContext,
    renderer: ForwardRenderer,
    camera: OrbitCamera,
}

impl Rig {
    /// The surfaces show their plain colour, so a line has its own code.
    fn new(scene: &CpuScene, camera: OrbitCamera) -> Option<Self> {
        let gpu = GpuContext::headless_or_skip()?;
        let mut renderer = ForwardRenderer::new(&gpu, W, H);
        renderer.upload_scene(&gpu, scene);
        renderer.debug_view = DebugView::BaseColor;
        Some(Self {
            gpu,
            renderer,
            camera,
        })
    }

    fn frame(&mut self) -> Vec<u8> {
        self.renderer
            .render_to_pixels(&self.gpu, W, H, &self.camera)
            .expect("renders")
    }

    fn lines(&mut self, sets: &[LineSet], path: RasterPath) -> Vec<u8> {
        let none = LineSets::NONE;
        self.renderer.debug_lines = sets.iter().fold(none, |sets, &set| sets.with(set, true));
        self.renderer.raster_path = path;
        self.frame()
    }

    /// The pixel that shows `point`, two or more from the picture's edge.
    fn pixel_of(&self, point: Vec3) -> Option<(u32, u32)> {
        let clip = self.camera.view_projection(W as f32 / H as f32) * point.extend(1.0);
        if clip.w <= 0.0 || clip.z < 0.0 || clip.z > clip.w {
            return None;
        }
        let ndc = clip.truncate() / clip.w;
        let x = (ndc.x * 0.5 + 0.5) * W as f32;
        let y = (0.5 - ndc.y * 0.5) * H as f32;
        let inside = |at: f32, size: u32| at >= 2.0 && at < size as f32 - 2.0;
        (inside(x, W) && inside(y, H)).then_some((x as u32, y as u32))
    }
}

/// The display's code of `light`.
fn code(light: [f32; 3]) -> [u8; 3] {
    light.map(|c| {
        let encoded = if c <= 0.003_130_8 {
            12.92 * c
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (encoded * 255.0).round() as u8
    })
}

/// A line of `light` behind a card.
fn faint(light: [f32; 3]) -> [f32; 3] {
    light.map(|c| BEHIND * c + (1.0 - BEHIND) * GREY)
}

fn at(frame: &[u8], (x, y): (u32, u32)) -> [u8; 3] {
    let start = ((y * W + x) * 4) as usize;
    [frame[start], frame[start + 1], frame[start + 2]]
}

fn apart(a: [u8; 3], b: [u8; 3]) -> u8 {
    (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0)
}

/// The colours within a pixel of `centre`.
fn near(frame: &[u8], centre: (u32, u32)) -> Vec<[u8; 3]> {
    let around = (centre.1 - 1..=centre.1 + 1)
        .flat_map(|y| (centre.0 - 1..=centre.0 + 1).map(move |x| (x, y)));
    around.map(|pixel| at(frame, pixel)).collect()
}

/// Whether a line of `light` runs through the pixel: its very code in deferred, mixed with other samples in forward.
fn has_line(frame: &[u8], pixel: (u32, u32), light: [f32; 3], path: RasterPath) -> bool {
    let wanted = code(light);
    near(frame, pixel).into_iter().any(|shown| match path {
        RasterPath::Deferred => apart(shown, wanted) <= ROUNDING,
        RasterPath::Forward => {
            let ground = code([GREY; 3]);
            let whole = (0..3).max_by_key(|&c| wanted[c]).unwrap_or(0);
            let least = (0..3).min_by_key(|&c| wanted[c]).unwrap_or(0);
            // Half of the way from the ground to the line, with the line's own hue.
            let bright = 2 * u16::from(shown[whole]) + 2
                >= u16::from(ground[whole]) + u16::from(wanted[whole]);
            bright && (wanted[least] == wanted[whole] || shown[whole] > shown[least])
        }
    })
}

fn along(from: Vec3, to: Vec3) -> impl Iterator<Item = Vec3> {
    (1..16).map(move |part| from.lerp(to, part as f32 / 16.0))
}

/// A slanted card, whose box stands out before it, and a wall that hides the box's left half.
#[test]
fn a_box_is_whole_before_the_scene_and_faint_behind_it() {
    let slanted = card(0.5, Mat4::from_rotation_y(45f32.to_radians()));
    let wall = card(0.5, Mat4::from_translation(Vec3::new(-0.5, 0.0, 1.0)));
    let Some(mut rig) = Rig::new(&scene(vec![slanted, wall]), head_on(4.0)) else {
        return;
    };
    let (min, max) = rig.renderer.primitive_world_aabb(0).expect("the card");
    let edge = |x: f32, z: f32| (Vec3::new(x, -0.4, z), Vec3::new(x, 0.4, z));
    for path in RasterPath::ALL {
        let frame = rig.lines(&[LineSet::Boxes], path);
        let check = |(from, to): (Vec3, Vec3), light: [f32; 3], what: &str| {
            for point in along(from, to) {
                let pixel = rig.pixel_of(point).expect("in the picture");
                let shown = near(&frame, pixel);
                assert!(
                    has_line(&frame, pixel, light, path),
                    "{path:?}, {what} at {point}: {shown:?}, not {:?}",
                    code(light)
                );
            }
        };
        check(edge(max.x, max.z), MESH, "the free edge");
        // The card's own edge, which must not flicker through the scene's box, whose edge this is too.
        check(edge(max.x, min.z), WHITE, "the edge on the card's");
        check(edge(min.x, max.z), faint(MESH), "the edge behind the wall");
        check(edge(max.x, 1.0), WHITE, "the scene's");
        for point in along(edge(min.x, max.z).0, edge(min.x, max.z).1) {
            let pixel = rig.pixel_of(point).expect("in the picture");
            let whole = near(&frame, pixel);
            let whole = whole.iter().any(|&shown| apart(shown, code(MESH)) < 40);
            assert!(!whole, "{path:?}: the wall does not hide {point}");
        }
    }
}

#[test]
fn a_light_shows_where_its_range_and_its_cone_end() {
    let light = |kind, position: Vec3| CpuLight {
        kind,
        color: [1.0; 3],
        intensity: 1.0,
        range: 2.0,
        position: position.to_array(),
        direction: [0.0, -1.0, 0.0],
        node: None,
    };
    let half = 30f32.to_radians();
    let spot = CpuLightKind::Spot {
        cos_inner: 1.0,
        cos_outer: half.cos(),
    };
    // A card far below, out of the picture.
    let ground = card(0.1, Mat4::from_translation(Vec3::new(0.0, -20.0, 0.0)));
    let top = Vec3::new(0.0, 1.0, 0.0);
    let turn = |right: Vec3, up: Vec3| {
        (0..32).map(move |part| {
            let (sin, cos) = (part as f32 / 32.0 * TAU).sin_cos();
            cos * right + sin * up
        })
    };
    let circle: Vec<Vec3> = turn(2.0 * Vec3::X, 2.0 * Vec3::Y).collect();
    let rim = turn(Vec3::X, Vec3::Z).map(|side| top + side - 2.0 * half.cos() * Vec3::Y);
    let cone = rim.chain([top - 2.0 * Vec3::Y]).collect();
    for (kind, place, points) in [(CpuLightKind::Point, Vec3::ZERO, circle), (spot, top, cone)] {
        let lit = CpuScene {
            lights: vec![light(kind, place)],
            ..scene(vec![ground.clone()])
        };
        let Some(mut rig) = Rig::new(&lit, head_on(7.0)) else {
            return;
        };
        for path in RasterPath::ALL {
            let frame = rig.lines(&[LineSet::LightRanges], path);
            for &point in &points {
                let pixel = rig.pixel_of(point).expect("in the picture");
                let shown = near(&frame, pixel);
                assert!(
                    has_line(&frame, pixel, LIGHT, path),
                    "{path:?}, {kind:?} at {point}: {shown:?}"
                );
            }
            let beside = rig.pixel_of(Vec3::new(2.4, 2.4, 0.0)).expect("inside");
            assert_eq!(at(&frame, beside), [0; 3], "{path:?}: beside the light");
        }
    }
}

/// Each map's box, by the matrices the shadow pass drew with.
#[test]
fn the_cascades_show_as_boxes_in_red_green_and_blue() {
    let floor = card(30.0, Mat4::from_rotation_x(-TAU / 4.0));
    let camera = OrbitCamera {
        pitch_deg: 12.0,
        ..head_on(25.0)
    };
    let Some(mut rig) = Rig::new(&scene(vec![floor]), camera) else {
        return;
    };
    rig.renderer.light_dir_ambient = Vec3::new(0.3, 1.0, 0.2).extend(0.1);
    rig.renderer.shadows.cascade_count = 3;
    for path in RasterPath::ALL {
        let frame = rig.lines(&[LineSet::ShadowCascades], path);
        for (cascade, matrix) in rig.renderer.shadow_cascade_matrices().iter().enumerate() {
            let to_world = matrix.inverse();
            let corner = |i: usize| {
                let side = |bit: usize| (i >> bit & 1) as f32;
                let clip = Vec3::new(2.0 * side(0) - 1.0, 2.0 * side(1) - 1.0, side(2));
                to_world.project_point3(clip)
            };
            let (mut seen, mut drawn) = (0, 0);
            for (i, bit) in (0..24).map(|n| (n % 8, 1 << (n / 8))) {
                if i & bit != 0 {
                    continue;
                }
                for part in 0..=64 {
                    let point = corner(i).lerp(corner(i | bit), part as f32 / 64.0);
                    let Some(pixel) = rig.pixel_of(point) else {
                        continue;
                    };
                    seen += 1;
                    let own = |shown: [u8; 3]| {
                        let others = (0..3).filter(|&c| c != cascade).map(|c| shown[c]).max();
                        shown[cascade] > others.unwrap_or(0) + 15
                    };
                    drawn += usize::from(near(&frame, pixel).into_iter().any(own));
                }
            }
            eprintln!("{path:?}, cascade {cascade}: {drawn} of {seen} points");
            assert!(seen > 40 && 10 * drawn >= 9 * seen, "{path:?}, {cascade}");
        }
    }
}

/// Held where the camera was: its lines stand in the scene, and what it leaves out is gone although the camera sees it.
#[test]
fn the_culling_frustum_stays_behind_and_still_culls() {
    let aside = Vec3::new(6.0, 0.0, 0.0);
    let cards = scene(vec![
        card(0.5, Mat4::IDENTITY),
        card(0.5, Mat4::from_translation(aside)),
    ]);
    let (inside, outside) = (head_on(4.0), head_on(20.0));
    let Some(mut rig) = Rig::new(&cards, outside.clone()) else {
        return;
    };
    let ground = code([GREY; 3]);
    for path in RasterPath::ALL {
        rig.camera = outside.clone();
        let far = rig.pixel_of(aside).expect("in the picture");
        // Above the held view's near side, whose own lines lie over the card's middle.
        let above = rig.pixel_of(0.3 * Vec3::Y).expect("in the picture");
        let free = rig.lines(&[], path);
        assert!(apart(at(&free, far), ground) <= ROUNDING, "{path:?}");

        rig.camera = inside.clone();
        rig.lines(&[LineSet::CullingFrustum], path);
        rig.camera = outside.clone();
        let held = rig.lines(&[LineSet::CullingFrustum], path);
        assert_eq!(at(&held, far), [0; 3], "{path:?}: outside the held view");
        assert!(apart(at(&held, above), ground) <= ROUNDING, "{path:?}");
        let up = (0.5 * inside.fov_y_deg.to_radians()).tan();
        let right = up * W as f32 / H as f32;
        for (x, y) in [(right, up), (-right, up), (right, -up), (-right, -up)] {
            for depth in 3..12 {
                let point = inside.eye() + depth as f32 * Vec3::new(x, y, -1.0);
                let pixel = rig.pixel_of(point).expect("in the picture");
                let shown = near(&held, pixel);
                assert!(
                    has_line(&held, pixel, CULLING, path),
                    "{path:?} at {point}: {shown:?}"
                );
            }
        }
        assert!(rig.lines(&[], path) == free, "{path:?}: it did not let go");
    }
    rig.camera = inside;
    rig.lines(&[LineSet::CullingFrustum], RasterPath::Forward);
    rig.camera = outside;
    let far = rig.pixel_of(aside).expect("in the picture");
    rig.renderer.upload_scene(&rig.gpu, &cards);
    let next = rig.lines(&[LineSet::CullingFrustum], RasterPath::Forward);
    assert!(
        apart(at(&next, far), ground) <= ROUNDING,
        "a new scene is culled by the last one's view"
    );
}

/// The lit picture: a line has one brightness at any exposure, and once off not a byte is left of it.
#[test]
fn a_line_is_as_bright_at_any_exposure_and_leaves_nothing_behind() {
    let slanted = card(0.5, Mat4::from_rotation_y(45f32.to_radians()));
    let Some(mut rig) = Rig::new(&scene(vec![slanted]), head_on(4.0)) else {
        return;
    };
    let (_, max) = rig.renderer.primitive_world_aabb(0).expect("the card");
    let renderer = &mut rig.renderer;
    renderer.debug_view = DebugView::Off;
    renderer.bloom_strength = 0.0;
    renderer.dither = false;
    renderer.fxaa = FxaaMode::Off;
    let pixel = rig.pixel_of(Vec3::new(max.x, 0.1, max.z)).expect("inside");
    // White light through the tonemapper; the sky beside the line is brighter or darker with the exposure.
    let white = code([aces_tonemap(1.0); 3]);
    let closest = |frame: &[u8]| {
        let shown = near(frame, pixel).into_iter();
        shown
            .min_by_key(|shown| apart(*shown, white))
            .unwrap_or_default()
    };
    let mut seen: Vec<[u8; 3]> = Vec::new();
    for ev in [-4.0, 0.0, 4.0] {
        rig.renderer.exposure_ev = ev;
        let before = rig.lines(&[], RasterPath::Deferred);
        assert_eq!(rig.renderer.debug_line_count(), 0);
        let with = rig.lines(&[LineSet::Boxes], RasterPath::Deferred);
        assert_eq!(
            rig.renderer.debug_line_count(),
            24,
            "the card's and the scene's"
        );
        assert!(with != before);
        seen.push(closest(&with));
        let after = rig.lines(&[], RasterPath::Deferred);
        assert!(after == before, "EV {ev}: the picture changed for good");
    }
    rig.renderer.exposure_ev = 0.0;
    rig.renderer.auto_exposure = true;
    rig.renderer.frame_delta_seconds = 0.5;
    for _ in 0..60 {
        rig.lines(&[LineSet::Boxes], RasterPath::Deferred);
    }
    seen.push(closest(&rig.lines(&[LineSet::Boxes], RasterPath::Deferred)));
    eprintln!("a white line at EV -4, 0, 4 and adapted: {seen:?}");
    for shown in &seen {
        assert!(
            apart(*shown, white) <= 2 * ROUNDING,
            "{seen:?}, not {white:?}"
        );
    }
}

/// Half the size, an averaged history and four samples keep the lines.
#[test]
fn every_raster_frame_shows_the_lines() {
    let slanted = card(0.5, Mat4::from_rotation_y(45f32.to_radians()));
    let Some(mut rig) = Rig::new(&scene(vec![slanted]), head_on(4.0)) else {
        return;
    };
    rig.renderer.debug_view = DebugView::Off;
    // The sky is nearly as bright as the white line before it.
    rig.renderer.skybox_enabled = false;
    let (_, max) = rig.renderer.primitive_world_aabb(0).expect("the card");
    let pixel = rig.pixel_of(Vec3::new(max.x, 0.1, max.z)).expect("inside");
    let scale = rig.renderer.render_scale;
    for path in RasterPath::ALL {
        for (half, temporal) in [(false, true), (true, false), (true, true)] {
            rig.renderer.render_scale.scale = if half { 0.5 } else { scale.scale };
            rig.renderer.temporal = temporal;
            let mut frame = Vec::new();
            for _ in 0..4 {
                frame = rig.lines(&[LineSet::Boxes], path);
            }
            let plain = rig.lines(&[], path);
            let change = near(&frame, pixel).into_iter().zip(near(&plain, pixel));
            let change = change.map(|(with, without)| apart(with, without)).max();
            assert!(
                change > Some(40),
                "{path:?}, {half}, {temporal}: {change:?}"
            );
        }
    }
}

/// The lines lie over the traced picture by the depth its rays found, and the path tracer's mean never holds one.
#[test]
fn a_traced_frame_shows_the_lines_whole_before_its_surfaces_and_faint_behind() {
    let slanted = card(0.5, Mat4::from_rotation_y(45f32.to_radians()));
    let wall = card(0.5, Mat4::from_translation(Vec3::new(-0.5, 0.0, 1.0)));
    let cards = scene(vec![slanted, wall]);
    let Some(mut rig) = Rig::new(&cards, head_on(4.0)) else {
        return;
    };
    let (min, max) = rig.renderer.primitive_world_aabb(0).expect("the card");
    let renderer = &mut rig.renderer;
    renderer.debug_view = DebugView::Off;
    renderer.bloom_strength = 0.0;
    renderer.dither = false;
    renderer.fxaa = FxaaMode::Off;
    renderer.trace_settings.samples_per_pixel = 2;
    // A mean that stands still, so that two frames differ by their lines alone.
    renderer.trace_settings.target_samples = 4;
    renderer.set_trace_source(Arc::new(cards));
    let built = renderer
        .tracer_mut()
        .finish_build(&rig.gpu, Duration::from_secs(120));
    assert!(built, "{:?}", rig.renderer.trace_status());
    let edge = |x: f32, z: f32| {
        let ends = along(Vec3::new(x, -0.4, z), Vec3::new(x, 0.4, z));
        let pixels = ends.map(|point| rig.pixel_of(point).expect("in the picture"));
        pixels.collect::<Vec<_>>()
    };
    let (free, on_card, hidden) = (edge(max.x, max.z), edge(max.x, min.z), edge(min.x, max.z));
    let shown_as = |light: [f32; 3]| code(light.map(aces_tonemap));
    for mode in [RenderMode::RayTraced, RenderMode::PathTraced] {
        rig.renderer.render_mode = mode;
        for _ in 0..3 {
            rig.lines(&[], RasterPath::Forward);
        }
        assert_eq!(rig.renderer.drawn_mode(), mode);
        let plain = rig.lines(&[], RasterPath::Forward);
        let with = rig.lines(&[LineSet::Boxes], RasterPath::Forward);
        let closest = |pixel: (u32, u32), light: [f32; 3]| {
            let shown = near(&with, pixel).into_iter();
            shown.map(|shown| apart(shown, shown_as(light))).min()
        };
        for (pixels, light) in [(&free, MESH), (&on_card, WHITE)] {
            for &pixel in pixels {
                let off = closest(pixel, light);
                assert!(off <= Some(2 * ROUNDING), "{mode:?} at {pixel:?}: {off:?}");
            }
        }
        for &pixel in &hidden {
            assert!(
                closest(pixel, MESH) > Some(40),
                "{mode:?} at {pixel:?}: whole"
            );
            let change = near(&with, pixel).into_iter().zip(near(&plain, pixel));
            let change = change.map(|(with, without)| apart(with, without)).max();
            assert!(change > Some(4), "{mode:?} at {pixel:?}: {change:?}");
        }
        let after = rig.lines(&[], RasterPath::Forward);
        assert!(after == plain, "{mode:?}: a line is left in the picture");
    }
}
