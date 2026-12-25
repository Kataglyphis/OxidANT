//! The outline: its width at any distance, what cannot hide it, and that it lies round the part as the frame posed it.

use std::sync::Arc;
use std::time::Duration;

use kataglyphis_render_core::debug_view::DebugView;

use super::*;
use crate::load_gltf;
use crate::render::forward::readback::read_rgba8;
use crate::render::forward::RasterPath;
use crate::render::fxaa::FxaaMode;
use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};
use crate::render::texture::create_viewable_2d_texture;
use crate::render::tracer::RenderMode;
use crate::scene::{AlphaMode, CpuMaterial, CpuPrimitive, CpuScene, Vertex};

const W: u32 = 160;
const H: u32 = 120;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Eight bits' rounding over a few pixels.
const ROUNDING: f32 = 0.02;

/// A red card in the XY plane, `half` wide and high; each corner's opacity is `alpha` of its x.
fn card(half: f32, at: Vec3, alpha: impl Fn(f32) -> f32) -> CpuPrimitive {
    let corner = |x: f32, y: f32| Vertex {
        position: [x * half, y * half, 0.0],
        normal: [0.0, 0.0, 1.0],
        uv: [0.0; 2],
        tangent: [0.0; 4],
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0, 1.0, 1.0, alpha(x)],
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
        transform: Mat4::from_translation(at),
        node_index: None,
        skin_index: None,
        material: red(),
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

fn red() -> CpuMaterial {
    CpuMaterial {
        base_color: [1.0, 0.0, 0.0, 1.0],
        ..CpuMaterial::default()
    }
}

fn scene_of(primitives: Vec<CpuPrimitive>) -> CpuScene {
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

/// A white line of `width` round the first instance of `part`.
fn round(part: usize, width: f32) -> OutlinedPart {
    OutlinedPart {
        part,
        instance: 0,
        width,
        color: [1.0; 4],
    }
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
        // Every surface in its plain colour, so a red pixel is the part's.
        renderer.debug_view = DebugView::BaseColor;
        renderer.fxaa = FxaaMode::Off;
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

    /// The line alone over black, as each pixel's share of it.
    fn line(&mut self, outlined: Option<&OutlinedPart>) -> Vec<f32> {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
        let device = &self.gpu.device;
        let texture = create_viewable_2d_texture(device, None, (W, H), (FORMAT, usage), &[]);
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&Default::default());
        let clear = wgpu::LoadOp::Clear(wgpu::Color::BLACK);
        drop(begin(&mut encoder, "black", (&view, None), clear));
        let target = (&view, FORMAT, (W, H));
        self.renderer
            .encode_outline(&self.gpu, &mut encoder, target, &self.camera, outlined);
        self.gpu.queue.submit(Some(encoder.finish()));
        let pixels = read_rgba8(&self.gpu, &texture, W, H).expect("reads back");
        let (pixels, _) = pixels.as_chunks::<4>();
        pixels.iter().map(|p| f32::from(p[0]) / 255.0).collect()
    }

    /// The line of the frame drawn now.
    fn drawn(&mut self, outlined: &OutlinedPart) -> Vec<f32> {
        self.frame();
        self.line(Some(outlined))
    }

    /// Holds the line to the red pixels of a frame: beside every one at the part's edge and within none that has only
    /// red ones about it.
    fn assert_round_the_red(&mut self, outlined: &OutlinedPart) {
        let frame = self.frame();
        let line = self.line(Some(outlined));
        let red: Vec<bool> = frame.as_chunks::<4>().0.iter().map(is_red).collect();
        let at = |x: u32, y: u32| (y * W + x) as usize;
        let mut edges = 0;
        for y in 1..H - 1 {
            for x in 1..W - 1 {
                let beside = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
                let about = beside.into_iter().filter(|&(x, y)| red[at(x, y)]).count();
                let share = line[at(x, y)];
                if red[at(x, y)] && about == 4 {
                    assert!(share < ROUNDING, "({x}, {y}) lies in the part: {share}");
                } else if !red[at(x, y)] && about > 0 {
                    edges += 1;
                    assert!(share > 0.2, "({x}, {y}) lies at its edge: {share}");
                }
            }
        }
        assert!(edges > 20, "the part has {edges} pixels at its edge");
    }
}

/// The part covers the whole pixel.
fn is_red(p: &[u8; 4]) -> bool {
    p[0] >= 250 && p[1] < 60 && p[2] < 60
}

/// The line's widths from the picture's left and top edges to its middle.
fn widths(line: &[f32]) -> [f32; 2] {
    let row = line.chunks(W as usize).nth(H as usize / 2).expect("a row");
    let column = line.iter().skip(W as usize / 2).step_by(W as usize);
    [
        row[..W as usize / 2].iter().sum(),
        column.take(H as usize / 2).sum(),
    ]
}

#[test]
fn the_line_is_as_wide_as_asked_at_any_distance_and_on_the_outside() {
    let scene = scene_of(vec![card(1.0, Vec3::ZERO, |_| 1.0)]);
    let Some(mut rig) = Rig::new(&scene, head_on(4.0)) else {
        return;
    };
    for radius in [4.0, 13.7] {
        rig.camera = head_on(radius);
        for width in [1.0, 2.0, 3.0, 5.0] {
            let line = rig.drawn(&round(0, width));
            for (side, wide) in ["left", "top"].iter().zip(widths(&line)) {
                let off = (wide - width).abs();
                assert!(off < ROUNDING, "{side} at {radius}: {wide}, not {width}");
            }
        }
        rig.assert_round_the_red(&round(0, 2.0));
    }
}

#[test]
fn nothing_before_the_part_hides_its_line_and_every_mode_shows_it() {
    let small = card(0.5, Vec3::ZERO, |_| 1.0);
    let Some(mut alone) = Rig::new(&scene_of(vec![small.clone()]), head_on(4.0)) else {
        return;
    };
    let expected = alone.drawn(&round(0, 2.0));
    assert!(expected.iter().any(|&share| share > 0.9));
    let hidden = scene_of(vec![small, card(1.0, Vec3::Z, |_| 1.0)]);
    let mut rig = Rig::new(&hidden, head_on(4.0)).expect("the adapter is there");
    rig.renderer.debug_view = DebugView::Off;
    for path in [RasterPath::Forward, RasterPath::Deferred] {
        rig.renderer.raster_path = path;
        assert_eq!(rig.drawn(&round(0, 2.0)), expected, "{path:?}");
    }
    // A frame's jitter moves the scene's samples and not the line.
    rig.renderer.temporal = true;
    for _ in 0..3 {
        assert_eq!(rig.drawn(&round(0, 2.0)), expected, "temporal");
    }
    rig.renderer.temporal = false;
    rig.renderer.set_trace_source(Arc::new(hidden));
    let built = rig
        .renderer
        .tracer_mut()
        .finish_build(&rig.gpu, Duration::from_secs(120));
    assert!(built, "{:?}", rig.renderer.trace_status());
    for mode in [RenderMode::RayTraced, RenderMode::PathTraced] {
        rig.renderer.render_mode = mode;
        let line = rig.drawn(&round(0, 2.0));
        assert_eq!(rig.renderer.drawn_mode(), mode);
        assert_eq!(line, expected, "{mode:?}");
    }
}

#[test]
fn no_part_an_absent_one_and_one_out_of_sight_have_no_line() {
    let aside = card(0.5, Vec3::new(500.0, 0.0, 0.0), |_| 1.0);
    let scene = scene_of(vec![card(0.5, Vec3::ZERO, |_| 1.0), aside]);
    let Some(mut rig) = Rig::new(&scene, head_on(4.0)) else {
        return;
    };
    rig.drawn(&round(0, 2.0));
    let other = OutlinedPart {
        instance: 1,
        ..round(0, 2.0)
    };
    for outlined in [
        None,
        Some(&round(7, 2.0)),
        Some(&other),
        Some(&round(1, 2.0)),
    ] {
        let line = rig.line(outlined);
        assert!(line.iter().all(|&share| share == 0.0), "{outlined:?}");
    }
}

/// The instance buffer holds the mirrored ones last, whatever their order in the list a pick counts.
#[test]
fn the_picked_instance_alone_has_the_line() {
    let scene = scene_of(vec![card(0.4, Vec3::ZERO, |_| 1.0)]);
    let Some(mut rig) = Rig::new(&scene, head_on(4.0)) else {
        return;
    };
    let mirror = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
    let places = [-1.0_f32, 0.0, 1.0];
    let transforms = [
        Mat4::from_translation(Vec3::X * places[0]) * mirror,
        Mat4::from_translation(Vec3::X * places[1]),
        Mat4::from_translation(Vec3::X * places[2]) * mirror,
    ];
    rig.renderer.set_instances(&rig.gpu, 0, &transforms);
    rig.frame();
    for (instance, place) in places.into_iter().enumerate() {
        let outlined = OutlinedPart {
            instance,
            ..round(0, 2.0)
        };
        let line = rig.line(Some(&outlined));
        let lit = |i: usize| line[i] > 0.5;
        let columns: Vec<u32> = (0..line.len())
            .filter(|&i| lit(i))
            .map(|i| i as u32 % W)
            .collect();
        let (first, last) = (columns.iter().min(), columns.iter().max());
        let middle = (first.expect("a line") + last.expect("a line")) as f32 * 0.5;
        let clip = rig.camera.view_projection(W as f32 / H as f32) * (Vec3::X * place).extend(1.0);
        let expected = (clip.x / clip.w * 0.5 + 0.5) * W as f32 - 0.5;
        assert!(
            (middle - expected).abs() < 1.0,
            "{instance}: {middle}, not {expected}"
        );
    }
}

/// A simplified level's vertices lie behind the full mesh's, which the casters' positions do not hold.
#[test]
fn a_part_drawn_at_a_simplified_level_has_the_line_round_that_level() {
    const SIDE: u32 = 24;
    let mut sheet = card(1.0, Vec3::ZERO, |_| 1.0);
    let corner = sheet.vertices[0];
    let place = |k: u32| k as f32 / SIDE as f32 * 2.0 - 1.0;
    let rows = (0..=SIDE).flat_map(|y| (0..=SIDE).map(move |x| [place(x), place(y), 0.0]));
    sheet.vertices = rows
        .map(|position| Vertex { position, ..corner })
        .collect();
    let row = SIDE + 1;
    sheet.indices = (0..SIDE * SIDE)
        .map(|cell| cell / SIDE * row + cell % SIDE)
        .flat_map(|k| [k, k + 1, k + row + 1, k, k + row + 1, k + row])
        .collect();
    let scene = scene_of(vec![sheet]);
    let Some(mut rig) = Rig::new(&scene, head_on(4.0)) else {
        return;
    };
    rig.renderer.lod_enabled = true;
    rig.renderer.lod_switch_distances = vec![0.0];
    rig.renderer.upload_scene(&rig.gpu, &scene);
    let level = rig.renderer.lod_level_index_count(0, 0);
    let full = scene.primitives[0].indices.len() as u32;
    assert!(level.is_some_and(|count| count < full), "{level:?}");
    rig.assert_round_the_red(&round(0, 2.0));
    for wide in widths(&rig.drawn(&round(0, 2.0))) {
        assert!((wide - 2.0).abs() < ROUNDING, "{wide}");
    }
}

#[test]
fn a_cut_out_part_has_its_line_round_what_is_left_of_it() {
    let cut = CpuPrimitive {
        material: CpuMaterial {
            alpha_mode: AlphaMode::Mask(0.5),
            ..red()
        },
        // The left half falls below the cutoff.
        ..card(1.0, Vec3::ZERO, |x| 0.5 + 0.5 * x)
    };
    let Some(mut rig) = Rig::new(&scene_of(vec![cut]), head_on(4.0)) else {
        return;
    };
    rig.assert_round_the_red(&round(0, 2.0));
    let line = rig.line(Some(&round(0, 2.0)));
    let [left, _] = widths(&line);
    assert!(
        (left - 2.0).abs() < 0.3,
        "{left}: the line stands in the middle"
    );
    let middle = W as usize * (H as usize / 2);
    let quarter = &line[middle..middle + W as usize / 3];
    assert!(
        quarter.iter().all(|&share| share == 0.0),
        "not at the card's own edge"
    );
}

#[test]
fn a_posed_skin_and_a_morphed_shape_have_the_line_where_the_frame_drew_them() {
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/tests/assets");
    for (asset, moves) in [("skinned_bar.gltf", true), ("cube_morph.gltf", false)] {
        let mut scene = load_gltf(assets.join(asset)).expect("the asset loads");
        for part in &mut scene.primitives {
            part.material = red();
        }
        let (low, high) = crate::render::bounds::compute_world_bounds(&scene).expect("a shape");
        let camera = OrbitCamera {
            target: 0.5 * (low + high),
            ..head_on(2.5 * (high - low).length())
        };
        let Some(mut rig) = Rig::new(&scene, camera) else {
            return;
        };
        let rest = rig.drawn(&round(0, 2.0));
        rig.renderer.set_animation_time(0.5);
        let posed = rig.drawn(&round(0, 2.0));
        assert_eq!(rest != posed, moves, "{asset}");
        rig.assert_round_the_red(&round(0, 2.0));
    }
}

#[test]
fn outline_uniforms_match_their_wgsl() {
    assert_matches_wgsl(
        &pod_layout!(OutlineUniforms { color, params }),
        &wgsl("outline.wgsl"),
        "OutlineUniforms_std140_0",
    );
}

#[test]
fn the_line_touches_only_the_pixels_round_the_box() {
    let size = (200, 100);
    // Looks along -z from the origin; at 1 away, half the height is 1.
    let lens =
        glam::camera::rh::proj::directx::perspective(std::f32::consts::FRAC_PI_2, 2.0, 0.1, 100.0);
    let cube = |at: Vec3| (at - Vec3::splat(0.5), at + Vec3::splat(0.5));
    let ahead = cube(Vec3::new(0.0, 0.0, -10.5));
    // The near face spans 1/20 of the half height to each side: 2.5 pixels round (100, 50).
    assert_eq!(
        pixels_of(ahead, &lens, size, 2.0),
        Some([94, 44, 12, 12]),
        "five pixels, and three more on every side"
    );
    let aside = cube(Vec3::new(500.0, 0.0, -10.0));
    assert_eq!(pixels_of(aside, &lens, size, 2.0), None);
    let whole = Some([0, 0, 200, 100]);
    assert_eq!(pixels_of(cube(Vec3::ZERO), &lens, size, 2.0), whole);
    let nowhere = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    assert_eq!(pixels_of(nowhere, &lens, size, 2.0), whole);
}
