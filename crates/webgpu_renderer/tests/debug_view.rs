//! The debug views: each shows the stated code of a surface's value, on both raster paths and untouched by any effect.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec3};
use kataglyphis_render_core::debug_view::DebugView;
use kataglyphis_webgpu_renderer::render::forward::{RasterPath, ShaderSources};
use kataglyphis_webgpu_renderer::render::fxaa::FxaaMode;
use kataglyphis_webgpu_renderer::render::tonemap::Tonemapper;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::qem::{level_chain, Mesh};
use kataglyphis_webgpu_renderer::scene::{AlphaMode, CpuSampler, CpuTextureRef, Vertex};
use kataglyphis_webgpu_renderer::{
    load_gltf, CpuMaterial, CpuPrimitive, CpuScene, CpuTexture, ForwardRenderer, GpuContext,
    OrbitCamera,
};

const W: u32 = 160;
const H: u32 = 120;
/// The distance from the eye to the front card.
const DISTANCE: f32 = 4.0;
/// Rounding on the way through an 8-bit G-buffer target and the encode.
const ROUNDING: u8 = 1;
const FACE: [u8; 3] = [32; 3];
const EDGE: [u8; 3] = [64, 255, 191];

/// A card in the XY plane that faces +Z, `half` wide and high about `centre`; `normal` is its shading normal.
fn card(centre: Vec3, half: f32, normal: Vec3, material: CpuMaterial) -> CpuPrimitive {
    let corner = |x: f32, y: f32| Vertex {
        position: (centre + Vec3::new(x, y, 0.0) * half).to_array(),
        normal: normal.to_array(),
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
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material,
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// A material whose every value differs from the others, so no view passes with a neighbour's.
fn told_apart() -> CpuMaterial {
    let black = CpuTextureRef {
        texture: Arc::new(CpuTexture {
            width: 1,
            height: 1,
            rgba8: vec![0, 0, 0, 255],
            compressed: None,
        }),
        sampler: CpuSampler::default(),
        srgb: false,
    };
    CpuMaterial {
        base_color: [0.25, 0.5, 0.75, 1.0],
        metallic_factor: 0.25,
        roughness_factor: 0.5,
        emissive_factor: [0.125, 0.0, 4.0],
        occlusion_strength: 0.25,
        occlusion_texture: Some(black),
        dielectric: [0.04, 0.25, 1.0, 1.0],
        ..CpuMaterial::default()
    }
}

/// The front card at the origin, 1 wide, and a larger one behind it, the scene's far end.
fn cards(front: CpuMaterial) -> CpuScene {
    let slanted = Vec3::new(0.6, 0.0, 0.8);
    CpuScene {
        primitives: vec![
            card(Vec3::ZERO, 0.5, slanted, front),
            card(Vec3::NEG_Z * DISTANCE, 1.5, Vec3::Z, CpuMaterial::default()),
        ],
        ..CpuScene::default()
    }
}

/// Straight at the front card's face.
fn head_on() -> OrbitCamera {
    OrbitCamera {
        target: Vec3::ZERO,
        radius: DISTANCE,
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    }
}

fn asset(name: &str) -> CpuScene {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/tests/assets");
    load_gltf(assets.join(name)).unwrap_or_else(|e| panic!("{name} must load: {e:#}"))
}

struct Rig {
    gpu: GpuContext,
    renderer: ForwardRenderer,
    camera: OrbitCamera,
}

impl Rig {
    fn new(scene: &CpuScene, camera: OrbitCamera) -> Option<Self> {
        let gpu = GpuContext::headless_or_skip()?;
        let mut renderer = ForwardRenderer::new(&gpu, W, H);
        renderer.upload_scene(&gpu, scene);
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

    fn view(&mut self, view: DebugView, path: RasterPath) -> Vec<u8> {
        self.renderer.debug_view = view;
        self.renderer.raster_path = path;
        self.frame()
    }

    /// The pixel that shows `point`.
    fn pixel_of(&self, point: Vec3) -> (u32, u32) {
        let clip = self.camera.view_projection(W as f32 / H as f32) * point.extend(1.0);
        let ndc = clip.truncate() / clip.w;
        let x = (ndc.x * 0.5 + 0.5) * W as f32;
        let y = (0.5 - ndc.y * 0.5) * H as f32;
        (x as u32, y as u32)
    }
}

fn at(frame: &[u8], (x, y): (u32, u32)) -> [u8; 3] {
    let start = ((y * W + x) * 4) as usize;
    [frame[start], frame[start + 1], frame[start + 2]]
}

fn apart(a: [u8; 3], b: [u8; 3]) -> u8 {
    (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0)
}

fn pixels(frame: &[u8]) -> impl Iterator<Item = [u8; 3]> + '_ {
    frame.as_chunks::<4>().0.iter().map(|p| [p[0], p[1], p[2]])
}

/// A point of the front card on neither its diagonal nor its rim.
const ON_FRONT: Vec3 = Vec3::new(0.3, -0.1, 0.0);
/// A point of the back card beside the front one, on neither's diagonal nor rim.
const ON_BACK: Vec3 = Vec3::new(1.35, 0.4, -DISTANCE);

/// Colours are read as light, so 0.25 shows as the display's 137; the other values are the codes themselves.
#[test]
fn every_view_shows_the_stated_code_of_its_value_on_both_paths() {
    let Some(mut rig) = Rig::new(&cards(told_apart()), head_on()) else {
        return;
    };
    let expected = [
        (DebugView::BaseColor, [137, 188, 225]),
        // (0.6, 0, 0.8), halved and lifted by a half.
        (DebugView::Normal, [204, 128, 230]),
        (DebugView::Roughness, [128; 3]),
        (DebugView::Metallic, [64; 3]),
        // 4 shows as 1.
        (DebugView::Emissive, [99, 0, 255]),
        // A quarter of a black map.
        (DebugView::Occlusion, [191; 3]),
        (DebugView::DielectricReflectance, [56, 137, 255]),
        // Half of the way to the back card.
        (DebugView::Depth, [128; 3]),
        (DebugView::ShadowCascades, [255, 64, 64]),
        (DebugView::Wireframe, FACE),
    ];
    assert_eq!(
        expected.len() + 1,
        DebugView::ALL.len(),
        "a view is missing"
    );
    rig.renderer.shadows.cascade_count = 1;
    let front = rig.pixel_of(ON_FRONT);
    for (view, code) in expected {
        for path in RasterPath::ALL {
            let shown = at(&rig.view(view, path), front);
            assert!(
                apart(shown, code) <= ROUNDING,
                "{view:?}, {path:?}: {shown:?}, not {code:?}"
            );
        }
    }
}

/// The far card's value, the empty background and a frame without a shadow map.
#[test]
fn the_background_is_black_and_the_scenes_far_end_too() {
    let Some(mut rig) = Rig::new(&cards(told_apart()), head_on()) else {
        return;
    };
    rig.renderer.shadows.enabled = false;
    let back = rig.pixel_of(ON_BACK);
    for path in RasterPath::ALL {
        for view in DebugView::ALL.into_iter().filter(|view| view.is_on()) {
            assert_eq!(at(&rig.view(view, path), (2, 2)), [0; 3], "{view:?}");
        }
        let depth = at(&rig.view(DebugView::Depth, path), back);
        assert!(apart(depth, [0; 3]) <= ROUNDING, "{path:?}: {depth:?}");
        let normal = at(&rig.view(DebugView::Normal, path), back);
        assert!(apart(normal, [128, 128, 255]) <= ROUNDING, "{normal:?}");
        let cascade = at(&rig.view(DebugView::ShadowCascades, path), back);
        assert!(apart(cascade, [128; 3]) <= ROUNDING, "{cascade:?}");
    }
}

/// A floor that runs away from the camera passes through the three maps in their order.
#[test]
fn the_cascades_show_red_green_and_blue_from_the_camera_on() {
    let mut floor = card(Vec3::ZERO, 30.0, Vec3::Z, CpuMaterial::default());
    floor.transform = Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    let scene = CpuScene {
        primitives: vec![floor],
        ..CpuScene::default()
    };
    let camera = OrbitCamera {
        target: Vec3::ZERO,
        radius: 25.0,
        yaw_deg: 90.0,
        pitch_deg: 12.0,
        ..OrbitCamera::default()
    };
    let Some(mut rig) = Rig::new(&scene, camera) else {
        return;
    };
    rig.renderer.shadows.cascade_count = 3;
    for path in RasterPath::ALL {
        let frame = rig.view(DebugView::ShadowCascades, path);
        let mut seen: Vec<[u8; 3]> = Vec::new();
        for y in (0..H).rev() {
            let code = at(&frame, (W / 2, y));
            if seen.last() != Some(&code) {
                seen.push(code);
            }
        }
        let expected = [[255, 64, 64], [64, 255, 64], [64, 64, 255]];
        assert!(seen.starts_with(&expected), "{path:?}: {seen:?}");
    }
}

/// Every view of real materials: textures, a cut-out, a blended pane, emission past 1 and an unlit cube.
#[test]
fn forward_and_deferred_show_the_same_picture_for_every_view() {
    for name in [
        "cube_on_plane.gltf",
        "cube_textured.gltf",
        "cube_alpha.gltf",
        "cube_emissive_strength.gltf",
        "cube_unlit.gltf",
    ] {
        let Some(mut rig) = Rig::new(&asset(name), OrbitCamera::default()) else {
            return;
        };
        for view in DebugView::ALL.into_iter().filter(|view| view.is_on()) {
            let forward = rig.view(view, RasterPath::Forward);
            let deferred = rig.view(view, RasterPath::Deferred);
            let mut compared = 0;
            for y in 1..H - 1 {
                for x in 1..W - 1 {
                    let centre = at(&deferred, (x, y));
                    // A line's own pixels: forward smooths them, so both must have the line and not its whole colour.
                    if view == DebugView::Wireframe && centre == EDGE {
                        let drawn = has_edge(&forward, (x, y));
                        assert!(drawn, "{name}: forward has no edge at {x},{y}");
                        continue;
                    }
                    // Forward resolves four samples where a neighbour differs; deferred has one.
                    let edge = (y - 1..=y + 1)
                        .flat_map(|y| (x - 1..=x + 1).map(move |x| (x, y)))
                        .any(|near| apart(at(&deferred, near), centre) > 2 * ROUNDING);
                    if edge {
                        continue;
                    }
                    compared += 1;
                    let other = at(&forward, (x, y));
                    assert!(
                        apart(centre, other) <= 2 * ROUNDING,
                        "{name}, {view:?} at {x},{y}: forward {other:?}, deferred {centre:?}"
                    );
                }
            }
            assert!(compared > W * H / 4, "{name}, {view:?}: only {compared}");
        }
    }
}

/// An unlit surface has no metallic; a blended one shows its whole value, and a clear one what lies behind.
#[test]
fn an_unlit_a_blended_and_a_clear_surface_show_one_surfaces_value() {
    let blended = |alpha: f32| CpuMaterial {
        base_color: [0.25, 0.5, 0.75, alpha],
        alpha_mode: AlphaMode::Blend,
        ..told_apart()
    };
    let unlit = CpuMaterial {
        unlit: true,
        ..told_apart()
    };
    let cases = [
        (unlit.clone(), DebugView::Metallic, [0; 3]),
        (unlit, DebugView::BaseColor, [137, 188, 225]),
        (blended(0.5), DebugView::BaseColor, [137, 188, 225]),
        (blended(0.5), DebugView::Roughness, [128; 3]),
        (blended(0.0), DebugView::BaseColor, [255; 3]),
    ];
    for (material, view, code) in cases {
        let alpha = material.base_color[3];
        let Some(mut rig) = Rig::new(&cards(material), head_on()) else {
            return;
        };
        let front = rig.pixel_of(ON_FRONT);
        for path in RasterPath::ALL {
            let shown = at(&rig.view(view, path), front);
            assert!(
                apart(shown, code) <= ROUNDING,
                "{view:?}, alpha {alpha}, {path:?}: {shown:?}, not {code:?}"
            );
        }
    }
}

/// Exposure, bloom, SSAO, clouds, fog, the sky's air, temporal and FXAA, any tonemapper and the dither: not one byte.
#[test]
fn no_effect_bends_a_debug_view() {
    let Some(mut rig) = Rig::new(&cards(told_apart()), head_on()) else {
        return;
    };
    for path in RasterPath::ALL {
        for view in [DebugView::BaseColor, DebugView::Depth, DebugView::Wireframe] {
            let renderer = &mut rig.renderer;
            renderer.exposure_ev = 0.0;
            renderer.auto_exposure = false;
            renderer.bloom_strength = 0.0;
            renderer.ssao_strength = 0.0;
            renderer.clouds.enabled = false;
            renderer.fog.enabled = false;
            renderer.atmosphere.enabled = false;
            renderer.temporal = false;
            renderer.fxaa = FxaaMode::Off;
            renderer.dither = false;
            let plain = rig.view(view, path);
            let renderer = &mut rig.renderer;
            renderer.exposure_ev = 2.0;
            renderer.auto_exposure = true;
            renderer.bloom_strength = 1.0;
            renderer.ssao_strength = 1.0;
            renderer.clouds.enabled = true;
            renderer.fog.enabled = true;
            renderer.fog.density = 0.9;
            renderer.atmosphere.enabled = true;
            renderer.temporal = true;
            renderer.fxaa = FxaaMode::Always;
            renderer.dither = true;
            for tonemapper in [Tonemapper::Aces, Tonemapper::Agx, Tonemapper::PbrNeutral] {
                rig.renderer.tonemapper = tonemapper;
                for _ in 0..3 {
                    assert!(
                        rig.view(view, path) == plain,
                        "{view:?}, {path:?}, {tonemapper:?}: the picture changed"
                    );
                }
            }
        }
    }
}

/// A browser's canvas holds plain bytes, which the shader encodes itself.
#[test]
fn a_canvas_without_an_srgb_format_shows_the_same_codes() {
    let Some(mut rig) = Rig::new(&cards(told_apart()), head_on()) else {
        return;
    };
    for view in [DebugView::BaseColor, DebugView::Roughness] {
        let native = rig.view(view, RasterPath::Forward);
        let web = rig
            .renderer
            .render_to_pixels_with_format(
                &rig.gpu,
                W,
                H,
                &rig.camera,
                wgpu::TextureFormat::Rgba8Unorm,
            )
            .expect("renders");
        let front = rig.pixel_of(ON_FRONT);
        let (native, web) = (at(&native, front), at(&web, front));
        assert!(apart(native, web) <= ROUNDING, "{native:?} and {web:?}");
    }
}

/// The eye's adaptation, which reads the picture's brightness, stands still under a debug view.
#[test]
fn off_draws_the_lit_picture_as_it_was_before_the_view() {
    let Some(mut rig) = Rig::new(&asset("cube_on_plane.gltf"), OrbitCamera::default()) else {
        return;
    };
    rig.renderer.auto_exposure = true;
    rig.renderer.bloom_strength = 0.5;
    for path in RasterPath::ALL {
        rig.renderer.frame_delta_seconds = 0.5;
        for _ in 0..60 {
            rig.view(DebugView::Off, path);
        }
        // From here on a frame moves the exposure by nothing, unless something changed it.
        let before = rig.view(DebugView::Off, path);
        rig.renderer.frame_delta_seconds = 1e-6;
        assert!(
            rig.view(DebugView::Off, path) == before,
            "{path:?}: unsettled"
        );
        rig.renderer.frame_delta_seconds = 0.5;
        for view in DebugView::ALL {
            let shown = rig.view(view, path);
            assert_eq!(shown == before, !view.is_on(), "{path:?}: {view:?}");
        }
        rig.renderer.frame_delta_seconds = 1e-6;
        assert!(
            rig.view(DebugView::Off, path) == before,
            "{path:?}: the lit picture changed"
        );
    }
}

/// Whether a pixel within one of `centre` shows an edge; forward resolves a line's samples, so it need not be whole.
fn has_edge(frame: &[u8], centre: (u32, u32)) -> bool {
    let near = (centre.1 - 1..=centre.1 + 1)
        .flat_map(|y| (centre.0 - 1..=centre.0 + 1).map(move |x| (x, y)));
    near.into_iter().any(|p| {
        let shown = at(frame, p);
        shown[1] > 120 && shown[1] > shown[0] && shown[2] > shown[0]
    })
}

#[test]
fn the_wireframe_draws_the_edges_and_leaves_the_faces() {
    let Some(mut rig) = Rig::new(&cards(told_apart()), head_on()) else {
        return;
    };
    // The front card's rim and diagonal, then the back one's top and its diagonal beside the front card.
    let edges = [
        Vec3::new(0.5, 0.1, 0.0),
        Vec3::new(-0.5, 0.1, 0.0),
        Vec3::new(0.1, 0.5, 0.0),
        Vec3::new(0.1, -0.5, 0.0),
        Vec3::new(0.25, 0.25, 0.0),
        Vec3::new(0.4, 1.5, -DISTANCE),
        Vec3::new(1.25, 1.25, -DISTANCE),
    ];
    // The back card's diagonal runs behind the last one.
    let faces = [ON_FRONT, ON_BACK, Vec3::new(-0.2, 0.3, 0.0)];
    for path in RasterPath::ALL {
        let frame = rig.view(DebugView::Wireframe, path);
        for edge in edges {
            assert!(has_edge(&frame, rig.pixel_of(edge)), "{path:?}: {edge}");
        }
        for face in faces {
            let shown = at(&frame, rig.pixel_of(face));
            assert!(apart(shown, FACE) <= ROUNDING, "{path:?}: {shown:?}");
        }
        let (mut drawn, mut face) = (0, 0);
        for shown in pixels(&frame) {
            drawn += usize::from(shown[1] > 120);
            face += usize::from(apart(shown, FACE) <= ROUNDING);
        }
        eprintln!("{path:?}: {drawn} edge pixels, {face} face pixels");
        assert!(drawn > 150 && face > 2 * drawn, "{path:?}: {drawn}, {face}");
    }
    let deferred = rig.view(DebugView::Wireframe, RasterPath::Deferred);
    let whole = pixels(&deferred).filter(|shown| apart(*shown, EDGE) <= ROUNDING);
    assert!(whole.count() > 150, "one sample shows the edge's own code");
}

/// The nearer card hides the back card's rim, although it is drawn a little behind its place.
#[test]
fn a_face_hides_the_edges_behind_it() {
    let front = card(Vec3::ZERO, 0.5, Vec3::Z, CpuMaterial::default());
    let behind = card(
        Vec3::new(0.4, 0.4, -0.5),
        0.5,
        Vec3::Z,
        CpuMaterial::default(),
    );
    let scene = CpuScene {
        primitives: vec![front, behind],
        ..CpuScene::default()
    };
    let Some(mut rig) = Rig::new(&scene, head_on()) else {
        return;
    };
    for path in RasterPath::ALL {
        let frame = rig.view(DebugView::Wireframe, path);
        // The left rim at x = -0.1: hidden below the front card's top, seen above it.
        let seen = rig.pixel_of(Vec3::new(-0.1, 0.75, -0.5));
        assert!(has_edge(&frame, seen), "{path:?}: the free rim is missing");
        let hidden = rig.pixel_of(Vec3::new(-0.1, 0.2, -0.5));
        assert!(!has_edge(&frame, hidden), "{path:?}: a rim shows through");
    }
}

/// Glass before an opaque card: its faces are not there, so the card shows behind it whole, face and edges.
#[test]
fn a_blended_surface_shows_its_edges_and_all_that_lies_behind_it() {
    let glass = CpuMaterial {
        alpha_mode: AlphaMode::Blend,
        ..told_apart()
    };
    let opaque = card(Vec3::NEG_Z * 0.5, 0.25, Vec3::Z, CpuMaterial::default());
    let scene = |primitives: Vec<CpuPrimitive>| CpuScene {
        primitives,
        ..CpuScene::default()
    };
    let pane = card(Vec3::ZERO, 0.5, Vec3::Z, glass);
    let Some(mut rig) = Rig::new(&scene(vec![opaque.clone()]), head_on()) else {
        return;
    };
    let rim = Vec3::new(0.25, -0.1, -0.5);
    let face = Vec3::new(0.1, -0.1, -0.5);
    // Within the pane, and beside the card behind it.
    let glass_face = Vec3::new(0.4, -0.1, 0.0);
    let glass_rim = Vec3::new(0.5, -0.1, 0.0);
    for path in RasterPath::ALL {
        rig.renderer
            .upload_scene(&rig.gpu, &scene(vec![opaque.clone()]));
        let alone = rig.view(DebugView::Wireframe, path);
        rig.renderer
            .upload_scene(&rig.gpu, &scene(vec![pane.clone(), opaque.clone()]));
        let behind = rig.view(DebugView::Wireframe, path);
        for (point, code) in [(face, FACE), (glass_face, [0; 3])] {
            let pixel = rig.pixel_of(point);
            for (frame, name) in [(&alone, "without glass"), (&behind, "behind glass")] {
                let shown = at(frame, pixel);
                assert!(
                    apart(shown, code) <= ROUNDING,
                    "{path:?}: {point} {name}: {shown:?}"
                );
            }
        }
        assert!(has_edge(&behind, rig.pixel_of(rim)), "{path:?}: the card's");
        let glass_rim = rig.pixel_of(glass_rim);
        assert!(!has_edge(&alone, glass_rim), "{path:?}: there is no pane");
        assert!(has_edge(&behind, glass_rim), "{path:?}: the pane's");
    }
}

/// The lists cost memory, so only a wireframe makes them, and another scene's are its own.
#[test]
fn the_edges_are_made_when_the_wireframe_is_first_chosen() {
    let Some(mut rig) = Rig::new(&cards(told_apart()), head_on()) else {
        return;
    };
    for view in [DebugView::Off, DebugView::Normal] {
        rig.view(view, RasterPath::Forward);
        assert!(!rig.renderer.wireframe_is_made(), "{view:?}");
    }
    rig.view(DebugView::Wireframe, RasterPath::Forward);
    assert!(rig.renderer.wireframe_is_made());
    let smaller = CpuScene {
        primitives: vec![card(Vec3::ZERO, 0.3, Vec3::Z, CpuMaterial::default())],
        ..CpuScene::default()
    };
    rig.renderer.upload_scene(&rig.gpu, &smaller);
    assert!(!rig.renderer.wireframe_is_made(), "another scene's edges");
    let frame = rig.view(DebugView::Wireframe, RasterPath::Deferred);
    assert!(has_edge(&frame, rig.pixel_of(Vec3::new(0.3, 0.1, 0.0))));
    assert!(!has_edge(&frame, rig.pixel_of(Vec3::new(0.5, 0.1, 0.0))));
    rig.renderer.upload_scene(&rig.gpu, &CpuScene::default());
    let empty = rig.view(DebugView::Wireframe, RasterPath::Forward);
    assert!(pixels(&empty).all(|shown| shown == [0; 3]));
}

/// A flat grid of `cells` by `cells` squares over a card 2 wide.
fn grid(cells: u32) -> CpuPrimitive {
    let mut grid = card(Vec3::ZERO, 1.0, Vec3::Z, CpuMaterial::default());
    let vertex = grid.vertices[0];
    let place = |i: u32| i as f32 / cells as f32 * 2.0 - 1.0;
    grid.vertices = (0..=cells)
        .flat_map(|y| (0..=cells).map(move |x| (x, y)))
        .map(|(x, y)| Vertex {
            position: [place(x), place(y), 0.0],
            ..vertex
        })
        .collect();
    grid.indices = (0..cells)
        .flat_map(|y| (0..cells).map(move |x| y * (cells + 1) + x))
        .flat_map(|a| {
            let b = a + cells + 1;
            [a, a + 1, b + 1, a, b + 1, b]
        })
        .collect();
    grid
}

/// The picture is the one of the level's own mesh drawn alone, to the byte.
#[test]
fn the_wireframe_shows_the_level_of_detail_that_is_drawn() {
    let scene = |primitive: CpuPrimitive| CpuScene {
        primitives: vec![primitive],
        ..CpuScene::default()
    };
    let grid = grid(8);
    let Some(mut rig) = Rig::new(&scene(grid.clone()), head_on()) else {
        return;
    };
    let full = rig.view(DebugView::Wireframe, RasterPath::Deferred);
    // A flat sheet is the same picture at any level, so its coarsest one is drawn wherever the camera stands.
    let level = level_chain(&Mesh::of(&grid))
        .expect("the grid is sound")
        .pop()
        .expect("levels");
    assert!(level.indices.len() < grid.indices.len() / 8);
    let alone = CpuPrimitive {
        vertices: level.vertices,
        indices: level.indices,
        ..grid.clone()
    };
    rig.renderer.upload_scene(&rig.gpu, &scene(alone));
    let simplified = rig.view(DebugView::Wireframe, RasterPath::Deferred);
    assert!(simplified != full, "the level has the full mesh's edges");
    rig.renderer.lod_enabled = true;
    rig.renderer.upload_scene(&rig.gpu, &scene(grid));
    let drawn = rig.view(DebugView::Wireframe, RasterPath::Deferred);
    assert!(drawn == simplified, "another mesh's edges");
    rig.renderer.lod_enabled = false;
    let drawn = rig.view(DebugView::Wireframe, RasterPath::Deferred);
    assert!(drawn == full, "switched off, a level is still drawn");
}

/// A floor seen at 8 degrees covers a sixteenth of its distance in one pixel, and still hides none of its own edges.
#[test]
fn a_slanted_face_does_not_hide_its_own_edges() {
    let mut floor = grid(2);
    floor.transform = Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    let mut mirrored = floor.clone();
    mirrored.transform = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) * floor.transform;
    // Turned, so that the lines cross the rows of pixels and lie now above and now below their centres.
    let camera = OrbitCamera {
        yaw_deg: 100.0,
        pitch_deg: 8.0,
        ..head_on()
    };
    for floor in [floor, mirrored] {
        let scene = CpuScene {
            primitives: vec![floor],
            ..CpuScene::default()
        };
        let Some(mut rig) = Rig::new(&scene, camera.clone()) else {
            return;
        };
        for path in RasterPath::ALL {
            let frame = rig.view(DebugView::Wireframe, path);
            for z in [-1.0, 0.0, 1.0] {
                for step in -18..=18 {
                    let point = Vec3::new(step as f32 * 0.05, 0.0, z);
                    let shown = has_edge(&frame, rig.pixel_of(point));
                    assert!(shown, "{path:?}: no edge at {point}");
                }
            }
        }
    }
}

/// The traced modes have no debug view of their own: the rasteriser draws it, and the trace comes back with Off.
#[test]
fn a_traced_mode_rasters_a_debug_view_and_says_why() {
    let scene = cards(told_apart());
    let Some(mut rig) = Rig::new(&scene, head_on()) else {
        return;
    };
    rig.renderer.set_trace_source(Arc::new(scene));
    let built = rig
        .renderer
        .tracer_mut()
        .finish_build(&rig.gpu, Duration::from_secs(120));
    assert!(built, "{:?}", rig.renderer.trace_status());
    let raster = rig.view(DebugView::Normal, RasterPath::Forward);
    for mode in [RenderMode::RayTraced, RenderMode::PathTraced] {
        rig.renderer.render_mode = mode;
        let shown = rig.view(DebugView::Normal, RasterPath::Forward);
        assert!(shown == raster, "{mode:?}: another picture");
        assert_eq!(rig.renderer.drawn_mode(), RenderMode::Raster);
        let why = rig.renderer.traced_fallback().expect("a reason");
        assert!(why.contains("debug view"), "{why}");
        rig.view(DebugView::Off, RasterPath::Forward);
        assert_eq!(rig.renderer.drawn_mode(), mode);
        assert_eq!(rig.renderer.traced_fallback(), None);
    }
}

/// The wireframe's pipelines build lazily, yet a reload refuses a module without their entry point.
#[test]
fn a_reload_checks_the_wireframes_entry_points() {
    let Some(mut rig) = Rig::new(&cards(told_apart()), head_on()) else {
        return;
    };
    let shipped = ShaderSources::shipped();
    let renamed = shipped.forward.replace("fn fs_wire(", "fn fs_wire_gone(");
    assert_ne!(renamed, shipped.forward, "fs_wire is no longer named so");
    let broken = ShaderSources {
        forward: &renamed,
        ..shipped
    };
    assert!(rig.renderer.reload_shaders(&rig.gpu, &broken).is_err());
    let before = rig.view(DebugView::Wireframe, RasterPath::Forward);
    let shipped = ShaderSources::shipped();
    rig.renderer
        .reload_shaders(&rig.gpu, &shipped)
        .expect("the shipped shaders reload");
    assert!(rig.view(DebugView::Wireframe, RasterPath::Forward) == before);
}

/// The shaders name the views by value; the numbers cross three languages.
#[test]
fn the_shaders_views_carry_the_settings_values() {
    let shaders = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders");
    let text = std::fs::read_to_string(shaders.join("common/debug_view.slang")).expect("read");
    let declared = text.matches("static const uint DEBUG_VIEW_").count();
    assert_eq!(declared, DebugView::ALL.len());
    for view in DebugView::ALL {
        let name = view.name().replace('-', "_").to_uppercase();
        let line = format!("uint DEBUG_VIEW_{name} = {}u;", view.value());
        assert!(text.contains(&line), "{line}");
    }
}
