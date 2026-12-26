//! Path-traced pictures of small scenes, and the means and the noise the sampling tests compare them by.

use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec3, Vec4};
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::{RenderMode, TraceSettings};
use kataglyphis_webgpu_renderer::scene::{
    CpuLight, CpuMaterial, CpuPrimitive, CpuScene, MaterialLayers, Vertex,
};
use kataglyphis_webgpu_renderer::{ForwardRenderer, GpuContext, OrbitCamera};

pub const SIZE: u32 = 64;

/// A renderer with its traced scene built, lit by the scene's punctual lights alone: no sun, no sky light, no bloom or SSAO.
pub struct Rig {
    pub gpu: GpuContext,
    pub renderer: ForwardRenderer,
    pub camera: OrbitCamera,
}

impl Rig {
    pub fn new(scene: &CpuScene, camera: OrbitCamera) -> Option<Self> {
        let gpu = GpuContext::headless_or_skip()?;
        let mut renderer = ForwardRenderer::new(&gpu, SIZE, SIZE);
        renderer.upload_scene(&gpu, scene);
        renderer.set_trace_source(Arc::new(scene.clone()));
        renderer.bloom_strength = 0.0;
        renderer.ssao_strength = 0.0;
        renderer.light_color_intensity.w = 0.0;
        renderer.light_dir_ambient.w = 0.0;
        renderer.trace_settings = TraceSettings {
            samples_per_pixel: 16,
            max_bounces: 2,
            furnace: None,
            ..TraceSettings::default()
        };
        let built = renderer
            .tracer_mut()
            .finish_build(&gpu, Duration::from_secs(120));
        assert!(built, "{:?}", renderer.trace_status());
        Some(Self {
            gpu,
            renderer,
            camera,
        })
    }

    /// The HDR radiance after `frames` frames in `mode`.
    pub fn radiance(&mut self, mode: RenderMode, frames: u32) -> Vec<Vec3> {
        self.renderer.render_mode = mode;
        for _ in 0..frames {
            self.renderer
                .render_to_pixels(&self.gpu, SIZE, SIZE, &self.camera)
                .expect("renders");
        }
        let bits = self
            .renderer
            .read_hdr_target(&self.gpu)
            .expect("reads back");
        bits.as_chunks::<4>()
            .0
            .iter()
            .map(|p| Vec3::new(half_to_f32(p[0]), half_to_f32(p[1]), half_to_f32(p[2])))
            .collect()
    }
}

pub fn vertex(position: Vec3, normal: Vec3) -> Vertex {
    Vertex {
        position: position.to_array(),
        normal: normal.to_array(),
        uv: [0.0, 0.0],
        tangent: [1.0, 0.0, 0.0, 1.0],
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0; 4],
        uv1: [0.0, 0.0],
    }
}

/// A white dielectric of `roughness`.
pub fn white(roughness: f32) -> CpuMaterial {
    CpuMaterial {
        metallic_factor: 0.0,
        roughness_factor: roughness,
        ..CpuMaterial::default()
    }
}

/// A quad from four counter-clockwise corners, its normal theirs.
pub fn quad(corners: [Vec3; 4], material: CpuMaterial) -> CpuPrimitive {
    let normal = (corners[1] - corners[0])
        .cross(corners[2] - corners[0])
        .normalize();
    CpuPrimitive {
        vertices: corners.iter().map(|&c| vertex(c, normal)).collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material,
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

pub fn scene(primitives: Vec<CpuPrimitive>, lights: Vec<CpuLight>) -> CpuScene {
    CpuScene {
        primitives,
        lights,
        ..CpuScene::default()
    }
}

pub fn mean(values: impl Iterator<Item = f32>) -> f32 {
    let (sum, count) = values.fold((0.0, 0u32), |(s, c), v| (s + v, c + 1));
    assert!(count > 0, "an empty patch");
    sum / count as f32
}

/// A card facing +Z that fills the view of [`head_on`].
pub fn card(material: CpuMaterial) -> CpuPrimitive {
    quad(
        [
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
        ],
        material,
    )
}

/// The scene seen along -Z from 2 before the origin, under a sky.
pub fn head_on(primitives: Vec<CpuPrimitive>, lights: Vec<CpuLight>) -> Option<Rig> {
    let camera = OrbitCamera {
        radius: 2.0,
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    };
    let mut rig = Rig::new(&scene(primitives, lights), camera)?;
    rig.renderer.light_dir_ambient = Vec4::new(0.0, 1.0, 0.0, 1.0);
    Some(rig)
}

/// Both pictures have one mean, to four standard errors by their pixels' own differences and a thousandth for the half
/// floats; those errors stay below `most` of the picture, or the comparison says nothing.
pub fn assert_one_mean(name: &str, [with, without]: &[Vec<Vec3>; 2], most: f32) {
    assert!(with != without, "{name}: no draw took part");
    for channel in 0..3 {
        let level = mean(without.iter().map(|p| p[channel]));
        let apart: Vec<f32> = with
            .iter()
            .zip(without)
            .map(|(a, b)| a[channel] - b[channel])
            .collect();
        let offset = mean(apart.iter().copied());
        let spread = mean(apart.iter().map(|d| (d - offset).powi(2))).sqrt();
        let tolerance = 4.0 * spread / (apart.len() as f32).sqrt() + 1e-3 * level;
        eprintln!("{name}, channel {channel}: {level} without the draws, {offset} more with them, to {tolerance}");
        assert!(
            tolerance < most * level,
            "{name}: noise of {tolerance} hides a wrong mean of {level}"
        );
        assert!(
            offset.abs() < tolerance,
            "{name}: the draws move the mean {level} by {offset}, past {tolerance}"
        );
    }
}

/// A pixel's standard deviation from what its neighbour shows, which is all noise on a card under a distant sky.
pub fn noise(frame: &[Vec3]) -> f32 {
    let row = SIZE as usize;
    let beside = (0..frame.len()).filter(|i| i % row + 1 < row);
    (mean(beside.map(|i| (frame[i].x - frame[i + 1].x).powi(2))) / 2.0).sqrt()
}

/// A coated plastic, a cloth and a brushed metal, whose bounces pick from more lobes than a plain surface's.
pub fn layered_cards() -> [(&'static str, CpuMaterial); 3] {
    let coat = MaterialLayers {
        clearcoat: 1.0,
        clearcoat_roughness: 0.3,
        ..MaterialLayers::NONE
    };
    let sheen = MaterialLayers {
        sheen_color: [1.0, 0.8, 0.6],
        sheen_roughness: 0.4,
        ..MaterialLayers::NONE
    };
    let stretched = MaterialLayers {
        anisotropy: 0.8,
        anisotropy_rotation: 0.6,
        ..MaterialLayers::NONE
    };
    let card = |base_color, metallic_factor, layers| CpuMaterial {
        base_color,
        metallic_factor,
        layers,
        ..white(0.5)
    };
    [
        ("a coat", card([0.3, 0.1, 0.1, 1.0], 0.0, coat)),
        ("a cloth", card([0.1, 0.1, 0.1, 1.0], 0.0, sheen)),
        (
            "a brushed metal",
            card([0.9, 0.8, 0.7, 1.0], 1.0, stretched),
        ),
    ]
}
