//! `KHR_materials_clearcoat` in every mode, against what `docs/shaders.md` says a coat returns.

use std::sync::Arc;
use std::time::Duration;

use glam::{DVec3, Mat4, Vec3, Vec4};
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{
    CpuMaterial, CpuPrimitive, CpuSampler, CpuScene, CpuTexture, CpuTextureRef, MaterialLayers,
    Vertex,
};
use kataglyphis_webgpu_renderer::{EquirectImage, ForwardRenderer, GpuContext, OrbitCamera};

mod common;
#[path = "common/direct.rs"]
mod direct;

const SIZE: u32 = 64;
/// The square at the frame's centre each test reads, inside the card at every angle.
const CENTRE: u32 = 8;
const MODES: [(RasterPath, RenderMode); 4] = [
    (RasterPath::Forward, RenderMode::Raster),
    (RasterPath::Deferred, RenderMode::Raster),
    (RasterPath::Forward, RenderMode::RayTraced),
    (RasterPath::Forward, RenderMode::PathTraced),
];
/// Cosines between the card's normal and the view.
const VIEWS: [f32; 3] = [1.0, 0.5, 0.25];

/// A coat's share of a uniform sky seen at `mu`, and of the light it keeps from its base.
fn coat_albedo(layers: MaterialLayers, mu: f32) -> f64 {
    let energy = common::ggx_energy(f64::from(mu), f64::from(layers.clearcoat_roughness));
    f64::from(layers.clearcoat) * common::specular_albedo(energy, 0.04)
}

fn coat(clearcoat: f32, clearcoat_roughness: f32) -> MaterialLayers {
    MaterialLayers {
        clearcoat,
        clearcoat_roughness,
    }
}

/// A 2 x 2 card in the XY plane facing +Z.
fn card(material: CpuMaterial) -> CpuScene {
    let corners = [[-1.0f32, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let vertices = corners.map(|[x, y]| Vertex {
        position: [x, y, 0.0],
        normal: [0.0, 0.0, 1.0],
        uv: [(x + 1.0) * 0.5, (1.0 - y) * 0.5],
        tangent: [1.0, 0.0, 0.0, 1.0],
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0; 4],
        uv1: [0.0; 2],
    });
    CpuScene {
        primitives: vec![CpuPrimitive {
            vertices: vertices.to_vec(),
            indices: vec![0, 1, 2, 0, 2, 3],
            transform: Mat4::IDENTITY,
            node_index: None,
            skin_index: None,
            material,
            morph_targets: Vec::new(),
            morph_weights: Vec::new(),
        }],
        ..CpuScene::default()
    }
}

/// A dielectric that reflects nothing by itself, so only its layers and what it emits show.
fn black(layers: MaterialLayers) -> CpuMaterial {
    CpuMaterial {
        base_color: [0.0, 0.0, 0.0, 1.0],
        metallic_factor: 0.0,
        dielectric: [0.0; 4],
        layers,
        ..CpuMaterial::default()
    }
}

/// A renderer in a uniform sky of radiance 1, without a sun, bloom or SSAO.
struct Rig {
    gpu: GpuContext,
    renderer: ForwardRenderer,
}

impl Rig {
    fn new() -> Option<Self> {
        let gpu = GpuContext::headless_or_skip()?;
        let mut renderer = ForwardRenderer::new(&gpu, SIZE, SIZE);
        renderer.bloom_strength = 0.0;
        renderer.ssao_strength = 0.0;
        renderer.light_color_intensity.w = 0.0;
        renderer.light_dir_ambient = Vec4::new(0.0, 0.0, 1.0, 1.0);
        renderer.trace_settings.samples_per_pixel = 32;
        renderer.trace_settings.max_bounces = 2;
        renderer.set_environment(&gpu, &EquirectImage::constant(64, 32, [1.0, 1.0, 1.0]));
        Some(Self { gpu, renderer })
    }

    fn show(&mut self, material: CpuMaterial) {
        let scene = card(material);
        self.renderer.upload_scene(&self.gpu, &scene);
        self.renderer.set_trace_source(Arc::new(scene));
        let tracer = self.renderer.tracer_mut();
        let built = tracer.finish_build(&self.gpu, Duration::from_secs(120));
        assert!(built, "{:?}", self.renderer.trace_status());
    }

    /// The card's mean radiance at its centre, seen at a cosine of `mu` to its normal.
    fn centre(&mut self, (path, mode): (RasterPath, RenderMode), mu: f32) -> f64 {
        self.renderer.raster_path = path;
        self.renderer.render_mode = mode;
        self.renderer.reset_accumulation();
        let camera = view(mu);
        let frames = if mode == RenderMode::PathTraced { 8 } else { 1 };
        for _ in 0..frames {
            self.renderer
                .render_to_pixels(&self.gpu, SIZE, SIZE, &camera)
                .expect("renders");
        }
        assert_eq!(self.renderer.drawn_mode(), mode, "it drew another mode");
        let bits = self.renderer.read_hdr_target(&self.gpu).expect("reads");
        let hdr = bits.as_chunks::<4>().0;
        let rows = (SIZE - CENTRE) / 2..(SIZE + CENTRE) / 2;
        let mut sum = 0.0;
        for y in rows.clone() {
            for x in rows.clone() {
                let p = hdr[(y * SIZE + x) as usize];
                sum += p[..3].iter().map(|&c| half_to_f32(c)).sum::<f32>() / 3.0;
            }
        }
        f64::from(sum) / f64::from(CENTRE * CENTRE)
    }

    /// Every mode and view of `material` whose radiance is `tolerance` or more off `expected(mu)`.
    fn off(
        &mut self,
        name: &str,
        material: CpuMaterial,
        tolerance: f64,
        expected: impl Fn(f32) -> f64,
    ) -> Vec<String> {
        self.show(material);
        let mut off = Vec::new();
        for of in MODES {
            for mu in VIEWS {
                let (measured, expected) = (self.centre(of, mu), expected(mu));
                let line = format!("{name}, {of:?}, mu {mu}: {measured:.4}, not {expected:.4}");
                eprintln!("{line}");
                if (measured - expected).abs() >= tolerance {
                    off.push(line);
                }
            }
        }
        off
    }
}

/// Two units off the card, whose normal is +Z: the eye's yaw from +X is asin(mu).
fn view(mu: f32) -> OrbitCamera {
    OrbitCamera {
        target: Vec3::ZERO,
        radius: 2.0,
        yaw_deg: mu.asin().to_degrees(),
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    }
}

/// The white furnace: what a coat reflects, it takes from its base, so a coated white card still returns the whole sky.
#[test]
fn a_coated_white_card_returns_a_uniform_sky_whole() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let mut off = Vec::new();
    for (metallic, roughness, layers) in [
        (0.0, 0.5, coat(1.0, 0.3)),
        (0.0, 1.0, coat(1.0, 0.9)),
        (1.0, 0.4, coat(0.6, 0.5)),
    ] {
        let white = CpuMaterial {
            metallic_factor: metallic,
            roughness_factor: roughness,
            layers,
            ..CpuMaterial::default()
        };
        let name = format!("metallic {metallic}, roughness {roughness}, {layers:?}");
        off.extend(rig.off(&name, white, 0.01, |_| 1.0));
    }
    assert!(off.is_empty(), "coated white cards off the sky: {off:#?}");
}

/// A black base shows the coat alone: its directional albedo along the vertex normal, whatever the normal map says.
#[test]
fn a_coat_on_black_reflects_its_albedo_along_the_vertex_normal() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    // A normal leaning 45 degrees to +X, towards every eye of `view`: a coat that took it would reflect far less.
    let leaning = CpuTextureRef {
        texture: Arc::new(CpuTexture {
            width: 1,
            height: 1,
            rgba8: vec![218, 128, 218, 255],
            compressed: None,
        }),
        sampler: CpuSampler::default(),
        srgb: false,
    };
    let mut off = Vec::new();
    for layers in [coat(1.0, 0.2), coat(0.5, 0.7)] {
        let flat = black(layers);
        let mapped = CpuMaterial {
            normal_texture: Some(leaning.clone()),
            ..flat.clone()
        };
        for (name, material) in [("flat", flat), ("normal-mapped", mapped)] {
            let name = format!("{name} black under {layers:?}");
            off.extend(rig.off(&name, material, 0.01, |mu| coat_albedo(layers, mu)));
        }
    }
    assert!(off.is_empty(), "coats off their albedo: {off:#?}");
    let bare = rig.off("bare black", black(MaterialLayers::NONE), 1e-3, |_| 0.0);
    assert!(bare.is_empty(), "black without a coat reflects: {bare:#?}");
}

/// The coat lies over what its base emits: the card's glow loses what the coat reflects.
#[test]
fn a_coat_dims_the_glow_below_it() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    rig.renderer.light_dir_ambient.w = 0.0;
    let layers = coat(1.0, 0.4);
    let glowing = |layers| CpuMaterial {
        emissive_factor: [1.0; 3],
        ..black(layers)
    };
    let mut off = rig.off("a bare glow", glowing(MaterialLayers::NONE), 2e-3, |_| 1.0);
    off.extend(rig.off("a coated glow", glowing(layers), 5e-3, |mu| {
        1.0 - coat_albedo(layers, mu)
    }));
    assert!(off.is_empty(), "glows off what the coat leaves: {off:#?}");
}

/// Under the sun alone the coat adds its own lobe to what it leaves of the base's, in every mode.
#[test]
fn a_coat_adds_its_own_highlight_under_the_sun() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let layers = coat(1.0, 0.45);
    let base = CpuMaterial {
        base_color: [0.5, 0.5, 0.5, 1.0],
        metallic_factor: 0.0,
        roughness_factor: 0.9,
        layers,
        ..CpuMaterial::default()
    };
    // Mirrors the eye at mu 0.5, so that view sits on the highlight's peak and the others beside it.
    let to_sun = Vec3::new(-(0.75f32.sqrt()), 0.0, 0.5);
    rig.renderer.light_dir_ambient = to_sun.extend(0.0);
    rig.renderer.light_color_intensity = Vec4::new(1.0, 1.0, 1.0, 2.0);
    let shaded = |mu: f32, albedo: f64, roughness: f64| {
        let v = view(mu).eye().as_dvec3().normalize();
        direct::brdf_direct(DVec3::Z, v, to_sun.as_dvec3(), albedo, roughness, 2.0)
    };
    let expected = |mu: f32| {
        shaded(mu, 0.5, 0.9) * (1.0 - coat_albedo(layers, mu)) + shaded(mu, 0.0, 0.45)
    };
    // The path tracer's bounces see a black sky, so all of it is the sun's.
    let off = rig.off("a coated card", base, 0.02, expected);
    assert!(off.is_empty(), "highlights off the coat's lobe: {off:#?}");
    let share = shaded(0.5, 0.0, 0.45) / expected(0.5);
    assert!(share > 0.3, "the coat is {share} of the view that shows it");
}
