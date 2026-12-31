//! glTF BLEND in the traced modes: the ray tracer lays blended surfaces over each other as raster does, and a path meets
//! each as often as it covers what lies behind, so its mean is the same picture.

use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec3, Vec4};
use kataglyphis_render_core::fog::FogSettings;
use kataglyphis_webgpu_renderer::asset::skybox::CubemapFaces;
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::{RenderMode, TraceSettings};
use kataglyphis_webgpu_renderer::scene::{
    AlphaMode, CpuMaterial, CpuPrimitive, CpuScene, MaterialLayers, Vertex,
};
use kataglyphis_webgpu_renderer::{ForwardRenderer, GpuContext, OrbitCamera};

const SIZE: u32 = 64;
const FORWARD: (RasterPath, RenderMode) = (RasterPath::Forward, RenderMode::Raster);
const RAY_TRACED: (RasterPath, RenderMode) = (RasterPath::Forward, RenderMode::RayTraced);
const PATH_TRACED: (RasterPath, RenderMode) = (RasterPath::Forward, RenderMode::PathTraced);
/// What stands behind the panes, and the panes' own colours with their alphas.
const WALL: Vec4 = Vec4::new(0.1, 0.25, 0.5, 1.0);
const NEAR_PANE: Vec4 = Vec4::new(0.9, 0.45, 0.2, 0.3);
const FAR_PANE: Vec4 = Vec4::new(0.2, 0.8, 0.3, 0.6);

/// A rectangle around `centre`, its front towards the camera at +z; one that `faces_away` shows its back.
fn pane(centre: Vec3, half: [f32; 2], material: CpuMaterial, faces_away: bool) -> CpuPrimitive {
    let vertex = |[x, y]: [f32; 2]| Vertex {
        position: (centre + Vec3::new(x * half[0], y * half[1], 0.0)).to_array(),
        normal: [0.0, 0.0, if faces_away { -1.0 } else { 1.0 }],
        uv: [0.0; 2],
        tangent: [1.0, 0.0, 0.0, 1.0],
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0; 4],
        uv1: [0.0; 2],
    };
    CpuPrimitive {
        vertices: [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .map(vertex)
            .to_vec(),
        indices: if faces_away {
            vec![0, 2, 1, 0, 3, 2]
        } else {
            vec![0, 1, 2, 0, 2, 3]
        },
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material,
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// One colour whatever lights it, and glass below alpha 1.
fn unlit(color: Vec4) -> CpuMaterial {
    CpuMaterial {
        base_color: color.to_array(),
        alpha_mode: if color.w < 1.0 {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        },
        unlit: true,
        ..CpuMaterial::default()
    }
}

/// The near pane over the picture's left half, the far one over its lower half.
fn panes() -> Vec<CpuPrimitive> {
    vec![
        pane(
            Vec3::new(-20.0, 0.0, 0.5),
            [20.0; 2],
            unlit(NEAR_PANE),
            false,
        ),
        pane(
            Vec3::new(0.0, -20.0, -0.5),
            [20.0; 2],
            unlit(FAR_PANE),
            false,
        ),
    ]
}

struct Stage {
    gpu: GpuContext,
    renderer: ForwardRenderer,
}

impl Stage {
    fn new(primitives: Vec<CpuPrimitive>) -> Option<Self> {
        let gpu = GpuContext::headless_or_skip()?;
        let scene = CpuScene {
            primitives,
            ..CpuScene::default()
        };
        let mut renderer = ForwardRenderer::new(&gpu, SIZE, SIZE);
        renderer.upload_scene(&gpu, &scene);
        (renderer.bloom_strength, renderer.ssao_strength) = (0.0, 0.0);
        renderer.set_trace_source(Arc::new(scene));
        let built = renderer
            .tracer_mut()
            .finish_build(&gpu, Duration::from_secs(120));
        assert!(built, "{:?}", renderer.trace_status());
        Some(Self { gpu, renderer })
    }

    /// The radiance per pixel after `count` frames of four paths each, from +z.
    fn frames(&mut self, (path, mode): (RasterPath, RenderMode), count: u32) -> Vec<Vec3> {
        self.renderer.raster_path = path;
        self.renderer.render_mode = mode;
        self.renderer.trace_settings = TraceSettings {
            samples_per_pixel: 4,
            max_bounces: 3,
            ..TraceSettings::default()
        };
        self.renderer.reset_accumulation();
        let camera = OrbitCamera {
            yaw_deg: 90.0,
            pitch_deg: 0.0,
            ..OrbitCamera::default()
        };
        for _ in 0..count {
            self.renderer
                .render_to_pixels(&self.gpu, SIZE, SIZE, &camera)
                .expect("renders");
        }
        assert_eq!(self.renderer.drawn_mode(), mode, "another mode was drawn");
        let hdr = self
            .renderer
            .read_hdr_target(&self.gpu)
            .expect("reads back");
        hdr.as_chunks::<4>()
            .0
            .iter()
            .map(|texel| Vec3::from_slice(&texel.map(half_to_f32)))
            .collect()
    }
}

/// The means of the picture's quarters, their edges left out: upper left, upper right, lower left, lower right.
fn quarters(picture: &[Vec3]) -> [Vec3; 4] {
    let (half, rim) = (SIZE / 2, 4);
    [(0, 0), (half, 0), (0, half), (half, half)].map(|(left, top)| {
        let cells = (top + rim..top + half - rim)
            .flat_map(|y| (left + rim..left + half - rim).map(move |x| (y * SIZE + x) as usize));
        let inside: Vec<Vec3> = cells.map(|i| picture[i]).collect();
        inside.iter().sum::<Vec3>() / inside.len() as f32
    })
}

/// `pane` over what lies behind it.
fn over(pane: Vec4, behind: Vec3) -> Vec3 {
    behind.lerp(pane.truncate(), pane.w)
}

/// A scene pays only for the kernels its materials need: the path tracer's small one knows no layer either.
#[test]
fn a_scenes_materials_pick_its_kernels() {
    let wall = |material| vec![pane(Vec3::ZERO, [2.0; 2], material, false)];
    let blended = unlit(NEAR_PANE);
    let glass = CpuMaterial {
        layers: MaterialLayers {
            transmission: 1.0,
            ..MaterialLayers::NONE
        },
        ..CpuMaterial::default()
    };
    let coated = CpuMaterial {
        layers: MaterialLayers {
            clearcoat: 1.0,
            ..MaterialLayers::NONE
        },
        ..CpuMaterial::default()
    };
    let (small, full) = ([true, false], [false, true]);
    for (material, ray, path) in [
        (CpuMaterial::default(), small, small),
        (coated, small, full),
        (blended, full, full),
        (glass, full, full),
    ] {
        let Some(mut stage) = Stage::new(wall(material)) else {
            return;
        };
        for (mode, picked) in [(RAY_TRACED, ray), (PATH_TRACED, path)] {
            stage.frames(mode, 1);
            assert_eq!(
                stage.renderer.traced_kernel_compiled(mode.1),
                picked,
                "{mode:?}"
            );
        }
    }
}

/// Each quarter of the wall shows through no pane, one or both, as alpha blending has it.
#[test]
fn panes_show_what_lies_behind_them_in_every_mode() {
    let mut scene = panes();
    let wall = Vec3::new(0.0, 0.0, -2.0);
    scene.push(pane(wall, [40.0; 2], unlit(WALL), false));
    let Some(mut stage) = Stage::new(scene) else {
        return;
    };
    let wall = WALL.truncate();
    let expected = [
        over(NEAR_PANE, wall),
        wall,
        over(NEAR_PANE, over(FAR_PANE, wall)),
        over(FAR_PANE, wall),
    ];
    for (mode, frames, room) in [
        (FORWARD, 1, 0.003),
        (RAY_TRACED, 1, 0.003),
        (PATH_TRACED, 64, 0.006),
    ] {
        let seen = quarters(&stage.frames(mode, frames));
        println!("{mode:?}: {seen:.3?}\n  for {expected:.3?}");
        for (seen, expected) in seen.iter().zip(expected) {
            assert!(
                seen.abs_diff_eq(expected, room),
                "{mode:?}: {seen} for {expected}"
            );
        }
    }
}

/// Before the sky a pane shows the sky that the sky pass draws, through the fog as it does.
#[test]
fn panes_before_the_sky_show_the_drawn_sky() {
    let Some(mut stage) = Stage::new(panes()) else {
        return;
    };
    let sky = CubemapFaces::solid([[64, 128, 188, 255]; 6]);
    stage.renderer.set_skybox(&stage.gpu, &sky);
    for density in [0.0, 0.6] {
        stage.renderer.fog = FogSettings {
            enabled: density > 0.0,
            density,
            ..FogSettings::default()
        };
        let raster = quarters(&stage.frames(FORWARD, 1));
        assert!(
            !raster[0].abs_diff_eq(raster[1], 0.05),
            "the pane does not show: {raster:?}"
        );
        for (mode, frames, room) in [(RAY_TRACED, 1, 0.005), (PATH_TRACED, 64, 0.006)] {
            let seen = quarters(&stage.frames(mode, frames));
            println!("{mode:?} in fog {density}: {seen:.3?}\n  for {raster:.3?}");
            for (seen, raster) in seen.iter().zip(raster) {
                assert!(
                    seen.abs_diff_eq(raster, room),
                    "{mode:?} in fog {density}: {seen} for {raster}"
                );
            }
        }
    }
}

/// Raster culls the back of glass that has one side, so a closed one covers once; a second side makes it cover again.
#[test]
fn the_back_of_one_sided_glass_covers_nothing() {
    for double_sided in [false, true] {
        let glass = CpuMaterial {
            double_sided,
            ..unlit(FAR_PANE)
        };
        let scene = vec![
            pane(Vec3::Z * 0.5, [20.0; 2], glass.clone(), false),
            pane(Vec3::Z * -0.5, [20.0; 2], glass, true),
            pane(Vec3::Z * -2.0, [40.0; 2], unlit(WALL), false),
        ];
        let Some(mut stage) = Stage::new(scene) else {
            return;
        };
        let once = over(FAR_PANE, WALL.truncate());
        let expected = if double_sided {
            over(FAR_PANE, once)
        } else {
            once
        };
        for (mode, frames, room) in [
            (FORWARD, 1, 0.003),
            (RAY_TRACED, 1, 0.003),
            (PATH_TRACED, 64, 0.006),
        ] {
            let seen = quarters(&stage.frames(mode, frames))[0];
            println!("{mode:?}, two sides {double_sided}: {seen} for {expected}");
            assert!(
                seen.abs_diff_eq(expected, room),
                "{mode:?}, two sides {double_sided}: {seen} for {expected}"
            );
        }
    }
}

/// Glass that covers nothing hides neither the camera's view nor the sky's light, drawn from the table or bounced.
#[test]
fn glass_that_covers_nothing_changes_no_light_but_the_suns() {
    let lit = CpuMaterial {
        metallic_factor: 0.0,
        ..CpuMaterial::default()
    };
    let wall = pane(Vec3::Z * -1.0, [2.0; 2], lit, false);
    let clear = CpuMaterial {
        double_sided: true,
        ..unlit(NEAR_PANE.truncate().extend(0.0))
    };
    let glass = pane(Vec3::Z * -0.5, [30.0; 2], clear, false);
    let pictures = [vec![wall.clone()], vec![wall, glass]].map(|scene| {
        let mut stage = Stage::new(scene)?;
        // The sun's shadow rays stop at every blended surface, in the traced modes as in raster.
        stage.renderer.light_color_intensity = Vec4::ZERO;
        let half_bright = [[250, 250, 250, 255], [4, 4, 4, 255]];
        let faces = [0, 1, 0, 1, 0, 1].map(|face: usize| half_bright[face]);
        stage
            .renderer
            .set_skybox(&stage.gpu, &CubemapFaces::solid(faces));
        Some([RAY_TRACED, PATH_TRACED].map(|mode| stage.frames(mode, 4)))
    });
    let [Some(bare), Some(behind_glass)] = pictures else {
        return;
    };
    for (bare, glazed) in bare.iter().zip(&behind_glass) {
        let brightest = bare
            .iter()
            .map(|shade| shade.max_element())
            .fold(0.0, f32::max);
        assert!(brightest > 0.1, "nothing is lit: {brightest}");
        let off = bare
            .iter()
            .zip(glazed)
            .map(|(a, b)| (*a - *b).abs().max_element())
            .fold(0.0, f32::max);
        println!("brightest {brightest}, off by {off}");
        assert!(off < 1e-3, "the clear glass changed the picture by {off}");
    }
}
