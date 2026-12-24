//! `KHR_materials_clearcoat` and `_sheen` in every mode, against what `docs/shaders.md` says each layer returns.

use std::f64::consts::PI;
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
        ..MaterialLayers::NONE
    }
}

fn sheen(sheen_color: [f32; 3], sheen_roughness: f32) -> MaterialLayers {
    MaterialLayers {
        sheen_color,
        sheen_roughness,
        ..MaterialLayers::NONE
    }
}

/// How much a cloth's fibres hide one another at a cosine of `x` to its normal: KHR_materials_sheen's fit.
fn sheen_hiding(x: f64, alpha: f64) -> f64 {
    let t = (1.0 - alpha).powi(2);
    let mix = |rough: f64, smooth: f64| rough + (smooth - rough) * t;
    let (a, b, c) = (
        mix(21.5473, 25.3245),
        mix(3.82987, 3.32435),
        mix(0.19823, 0.16801),
    );
    let (d, e) = (mix(-1.97760, -1.27393), mix(-4.32054, -4.85967));
    let curve = |x: f64| a / (1.0 + b * x.powf(c)) + d * x + e;
    if x < 0.5 {
        curve(x).exp()
    } else {
        (2.0 * curve(0.5) - curve(1.0 - x)).exp()
    }
}

/// `f n.l` of a white sheen on the card, whose normal is +Z.
fn sheen_lobe(v: DVec3, l: DVec3, roughness: f64) -> f64 {
    let alpha = roughness * roughness;
    let cosine = (v + l).normalize().z;
    let density =
        (2.0 + 1.0 / alpha) * (1.0 - cosine * cosine).powf(0.5 / alpha) / (2.0 * PI);
    density / ((1.0 + sheen_hiding(v.z, alpha) + sheen_hiding(l.z, alpha)) * 4.0 * v.z)
}

/// A white sheen's share of a uniform sky seen at `mu`: its lobe over the hemisphere.
fn sheen_albedo(mu: f32, roughness: f32) -> f64 {
    const STEPS: u32 = 200;
    let mu = f64::from(mu);
    let v = DVec3::new((1.0 - mu * mu).sqrt(), 0.0, mu);
    let step = |i: u32, whole: f64| (f64::from(i) + 0.5) / f64::from(STEPS) * whole;
    let mut sum = 0.0;
    for ring in 0..STEPS {
        let (across, up) = step(ring, PI / 2.0).sin_cos();
        for spoke in 0..STEPS {
            let (y, x) = step(spoke, 2.0 * PI).sin_cos();
            let l = DVec3::new(across * x, across * y, up);
            sum += sheen_lobe(v, l, f64::from(roughness)) * across;
        }
    }
    sum * PI * PI / f64::from(STEPS * STEPS)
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
    fn centre(&mut self, (path, mode): (RasterPath, RenderMode), mu: f32) -> DVec3 {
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
        let mut sum = Vec3::ZERO;
        for y in rows.clone() {
            for x in rows.clone() {
                let [r, g, b, _] = hdr[(y * SIZE + x) as usize].map(half_to_f32);
                sum += Vec3::new(r, g, b);
            }
        }
        sum.as_dvec3() / f64::from(CENTRE * CENTRE)
    }

    /// Every mode and view of `material` whose radiance is `tolerance` or more off `expected(mu)`.
    fn off(
        &mut self,
        name: &str,
        material: CpuMaterial,
        tolerance: f64,
        expected: impl Fn(f32) -> DVec3,
    ) -> Vec<String> {
        self.show(material);
        let mut off = Vec::new();
        for of in MODES {
            for mu in VIEWS {
                let (measured, expected) = (self.centre(of, mu), expected(mu));
                let line = format!("{name}, {of:?}, mu {mu}: {measured:.4}, not {expected:.4}");
                eprintln!("{line}");
                if (measured - expected).abs().max_element() >= tolerance {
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

/// The white furnace: what a layer reflects, it takes from what lies below, so a white card still returns the whole sky.
#[test]
fn a_layered_white_card_returns_a_uniform_sky_whole() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let mut off = Vec::new();
    for (metallic, roughness, layers) in [
        (0.0, 0.5, coat(1.0, 0.3)),
        (0.0, 1.0, coat(1.0, 0.9)),
        (1.0, 0.4, coat(0.6, 0.5)),
        (0.0, 0.8, sheen([1.0; 3], 0.3)),
        (0.0, 0.8, sheen([1.0; 3], 0.9)),
        (
            1.0,
            0.5,
            MaterialLayers {
                sheen_color: [1.0; 3],
                sheen_roughness: 0.5,
                ..coat(0.8, 0.4)
            },
        ),
    ] {
        let white = CpuMaterial {
            metallic_factor: metallic,
            roughness_factor: roughness,
            layers,
            ..CpuMaterial::default()
        };
        let name = format!("metallic {metallic}, roughness {roughness}, {layers:?}");
        off.extend(rig.off(&name, white, 0.01, |_| DVec3::ONE));
    }
    assert!(off.is_empty(), "layered white cards off the sky: {off:#?}");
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
            off.extend(rig.off(&name, material, 0.01, |mu| {
                DVec3::splat(coat_albedo(layers, mu))
            }));
        }
    }
    assert!(off.is_empty(), "coats off their albedo: {off:#?}");
    let bare = rig.off("bare black", black(MaterialLayers::NONE), 1e-3, |_| DVec3::ZERO);
    assert!(bare.is_empty(), "black without a coat reflects: {bare:#?}");
}

/// A black cloth shows its fibres alone: their colour times their lobe over the hemisphere, more of it towards the rim.
#[test]
fn a_sheen_on_black_reflects_its_colour_by_its_albedo() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let color = [0.9, 0.5, 0.1];
    let mut off = Vec::new();
    for roughness in [0.3, 0.6, 1.0] {
        let name = format!("black under a sheen of roughness {roughness}");
        let material = black(sheen(color, roughness));
        // The shaders' fit to the lobe's integral is off by 0.0075 at most here, times the colour.
        off.extend(rig.off(&name, material, 0.01, |mu| {
            Vec3::from(color).as_dvec3() * sheen_albedo(mu, roughness)
        }));
    }
    assert!(off.is_empty(), "sheens off their albedo: {off:#?}");
    assert!(sheen_albedo(0.25, 0.3) > 5.0 * sheen_albedo(1.0, 0.3));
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
    let mut off = rig.off("a bare glow", glowing(MaterialLayers::NONE), 2e-3, |_| {
        DVec3::ONE
    });
    off.extend(rig.off("a coated glow", glowing(layers), 5e-3, |mu| {
        DVec3::splat(1.0 - coat_albedo(layers, mu))
    }));
    assert!(off.is_empty(), "glows off what the coat leaves: {off:#?}");
}

/// Under the sun alone each layer adds its own lobe to what it leaves of those below, in every mode.
#[test]
fn a_coat_and_a_sheen_add_their_own_lobes_under_the_sun() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let layers = MaterialLayers {
        sheen_color: [0.8, 0.4, 0.2],
        sheen_roughness: 0.5,
        ..coat(1.0, 0.45)
    };
    let base = CpuMaterial {
        base_color: [0.5, 0.5, 0.5, 1.0],
        metallic_factor: 0.0,
        roughness_factor: 0.9,
        layers,
        ..CpuMaterial::default()
    };
    rig.renderer.light_color_intensity = Vec4::new(1.0, 1.0, 1.0, 2.0);
    // The first mirrors the eye at mu 0.5, where the coat shines; the second stands beside it, where the fibres do.
    for (name, to_sun, mu) in [
        ("coat", Vec3::new(-(0.75f32.sqrt()), 0.0, 0.5), 0.5),
        ("sheen", Vec3::new(0.6, 0.7, 0.4).normalize(), 0.25),
    ] {
        rig.renderer.light_dir_ambient = to_sun.extend(0.0);
        let l = to_sun.as_dvec3();
        let eye = |mu: f32| view(mu).eye().as_dvec3().normalize();
        let shaded = |mu: f32, albedo: f64, roughness: f64| {
            direct::brdf_direct(DVec3::Z, eye(mu), l, albedo, roughness, 2.0)
        };
        let shine = |mu: f32| shaded(mu, 0.0, 0.45);
        let fibres = |mu: f32| {
            let color = Vec3::from(layers.sheen_color).as_dvec3();
            color * 2.0 * sheen_lobe(eye(mu), l, 0.5) * (1.0 - coat_albedo(layers, mu))
        };
        let expected = |mu: f32| {
            // The brightest channel's share leaves the base, in every colour alike.
            let left = 1.0 - 0.8 * sheen_albedo(mu, 0.5);
            let base = shaded(mu, 0.5, 0.9) * left * (1.0 - coat_albedo(layers, mu));
            fibres(mu) + base + shine(mu)
        };
        // The path tracer's bounces see a black sky, so all of it is the sun's.
        let off = rig.off(name, base.clone(), 0.02, expected);
        assert!(off.is_empty(), "off the layers' lobes: {off:#?}");
        let own = if name == "coat" { shine(mu) } else { fibres(mu).x };
        let share = own / expected(mu).x;
        assert!(share > 0.2, "the {name} is only {share} of what it lies on");
    }
}
