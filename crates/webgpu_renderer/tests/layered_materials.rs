//! `KHR_materials_clearcoat`, `_sheen`, `_anisotropy` and `_iridescence` in every mode, against what `docs/shaders.md` says of each.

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
#[path = "common/film.rs"]
mod film;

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
fn coat_albedo(layers: MaterialLayers, mu: f64) -> f64 {
    let energy = common::ggx_energy(mu, f64::from(layers.clearcoat_roughness));
    f64::from(layers.clearcoat) * common::specular_albedo(energy, 0.04)
}

fn coat(clearcoat: f32, clearcoat_roughness: f32) -> MaterialLayers {
    MaterialLayers {
        clearcoat,
        clearcoat_roughness,
        ..MaterialLayers::NONE
    }
}

/// A highlight stretched by `anisotropy` along `anisotropy_rotation` radians from +X towards +Y.
fn stretched(anisotropy: f32, anisotropy_rotation: f32) -> MaterialLayers {
    MaterialLayers {
        anisotropy,
        anisotropy_rotation,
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

/// A film over the whole highlight, of an index and so many nanometres.
fn filmed((iridescence_ior, iridescence_thickness): (f32, f32)) -> MaterialLayers {
    MaterialLayers {
        iridescence: 1.0,
        iridescence_ior,
        iridescence_thickness,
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
        (2.0 + 1.0 / alpha) * (1.0 - cosine * cosine).max(0.0).powf(0.5 / alpha) / (2.0 * PI);
    density / ((1.0 + sheen_hiding(v.z, alpha) + sheen_hiding(l.z, alpha)) * 4.0 * v.z)
}

/// A white sheen's share of a uniform sky seen at `mu`: its lobe over the hemisphere.
fn sheen_albedo(mu: f64, roughness: f64) -> f64 {
    const STEPS: u32 = 96;
    let v = DVec3::new((1.0 - mu * mu).max(0.0).sqrt(), 0.0, mu);
    let step = |i: u32, whole: f64| (f64::from(i) + 0.5) / f64::from(STEPS) * whole;
    let mut sum = 0.0;
    for ring in 0..STEPS {
        let (across, up) = step(ring, PI / 2.0).sin_cos();
        for spoke in 0..STEPS {
            // The other half of the hemisphere mirrors this one.
            let (y, x) = step(spoke, PI).sin_cos();
            let l = DVec3::new(across * x, across * y, up);
            sum += sheen_lobe(v, l, roughness) * across;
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

    /// The radiance of every pixel after `frames` more frames, seen at a cosine of `mu` to the card's normal.
    fn picture(&mut self, mu: f32, frames: u32) -> Vec<Vec3> {
        for _ in 0..frames {
            self.renderer
                .render_to_pixels(&self.gpu, SIZE, SIZE, &view(mu))
                .expect("renders");
        }
        let bits = self.renderer.read_hdr_target(&self.gpu).expect("reads");
        let texels = bits.as_chunks::<4>().0.iter();
        texels
            .map(|&[r, g, b, _]| Vec3::from([r, g, b].map(half_to_f32)))
            .collect()
    }

    /// The card's mean radiance at its centre, seen at a cosine of `mu` to its normal.
    fn centre(&mut self, (path, mode): (RasterPath, RenderMode), mu: f32) -> DVec3 {
        self.renderer.raster_path = path;
        self.renderer.render_mode = mode;
        self.renderer.reset_accumulation();
        let frames = if mode == RenderMode::PathTraced { 8 } else { 1 };
        let hdr = self.picture(mu, frames);
        assert_eq!(self.renderer.drawn_mode(), mode, "it drew another mode");
        let rows = (SIZE - CENTRE) / 2..(SIZE + CENTRE) / 2;
        let mut sum = Vec3::ZERO;
        for y in rows.clone() {
            for x in rows.clone() {
                sum += hdr[(y * SIZE + x) as usize];
            }
        }
        sum.as_dvec3() / f64::from(CENTRE * CENTRE)
    }

    /// Every mode and view of `material` whose radiance is `tolerance` or more off `expected` towards the eye.
    fn off(
        &mut self,
        name: &str,
        material: CpuMaterial,
        tolerance: f64,
        expected: impl Fn(DVec3) -> DVec3,
    ) -> Vec<String> {
        self.show(material);
        let mut off = Vec::new();
        for mu in VIEWS {
            let towards = eyes(mu);
            let expected = towards.iter().map(|&v| expected(v)).sum::<DVec3>();
            let expected = expected / towards.len() as f64;
            for of in MODES {
                let measured = self.centre(of, mu);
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

/// The way from the card to the eye at each pixel of the centre; the card's normal is +Z.
fn eyes(mu: f32) -> Vec<DVec3> {
    let camera = view(mu);
    let to_world = camera.view_projection(1.0).inverse();
    let centre = (SIZE - CENTRE) / 2..(SIZE + CENTRE) / 2;
    let ndc = |pixel: u32| (pixel as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
    let pixels = centre
        .clone()
        .flat_map(|y| centre.clone().map(move |x| (x, y)));
    pixels
        .map(|(x, y)| to_world.project_point3(Vec3::new(ndc(x), -ndc(y), 0.5)))
        .map(|ahead| (camera.eye() - ahead).as_dvec3().normalize())
        .collect()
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

/// The white furnace: what a layer reflects, it takes from what lies below, so a white card returns the whole sky.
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
        (1.0, 0.4, stretched(0.8, 0.6)),
        (0.0, 0.3, filmed((1.8, 250.0))),
        (1.0, 0.6, filmed((1.3, 400.0))),
    ] {
        let white = CpuMaterial {
            metallic_factor: metallic,
            roughness_factor: roughness,
            layers,
            ..CpuMaterial::default()
        };
        let name = format!("metallic {metallic}, roughness {roughness}, {layers:?}");
        // The shaders' 32 samples of a stretched lobe's energy miss by 0.007 here.
        let tolerance = if layers.anisotropy > 0.0 { 0.015 } else { 0.01 };
        off.extend(rig.off(&name, white, tolerance, |_| DVec3::ONE));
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
            off.extend(rig.off(&name, material, 0.01, |v| {
                DVec3::splat(coat_albedo(layers, v.z))
            }));
        }
    }
    assert!(off.is_empty(), "coats off their albedo: {off:#?}");
    let bare = rig.off("bare black", black(MaterialLayers::NONE), 1e-3, |_| {
        DVec3::ZERO
    });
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
        off.extend(rig.off(&name, material, 0.01, |v| {
            Vec3::from(color).as_dvec3() * sheen_albedo(v.z, f64::from(roughness))
        }));
    }
    assert!(off.is_empty(), "sheens off their albedo: {off:#?}");
    assert!(sheen_albedo(0.25, 0.3) > 5.0 * sheen_albedo(1.0, 0.3));
}

/// A smooth mirror in a white sky shows its film's colours, which turn with the view: those of its waves, summed one by one.
#[test]
fn a_film_colours_what_the_surface_mirrors() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let brass = [0.9f32, 0.5, 0.2];
    let mut off = Vec::new();
    // The shaders' fit to the eye's curves is up to 0.01 off over a dielectric and 0.026 over brass here.
    for (metallic, film, tolerance) in [
        (0.0, (1.8, 250.0), 0.015),
        (0.0, (1.3, 400.0), 0.015),
        (1.0, (1.8, 250.0), 0.035),
        (1.0, (1.33, 300.0), 0.035),
    ] {
        let [r, g, b] = brass.map(|channel| channel * metallic);
        let material = CpuMaterial {
            base_color: [r, g, b, 1.0],
            metallic_factor: metallic,
            roughness_factor: 0.0,
            layers: filmed(film),
            ..CpuMaterial::default()
        };
        let base = if metallic > 0.0 { brass } else { [0.04; 3] };
        let (base, film) = (base.map(f64::from), (f64::from(film.0), f64::from(film.1)));
        let name = format!("a film {film:?}, metallic {metallic}");
        off.extend(rig.off(&name, material, tolerance, |v| {
            // The renderers' least roughness.
            let energy = common::ggx_energy(v.z, 0.045);
            let facing = film::facing(base, film, v.z);
            DVec3::from(facing.map(|f0| common::specular_albedo(energy, f0)))
        }));
    }
    assert!(off.is_empty(), "films off their colours: {off:#?}");
}

/// The Sun's highlight takes the film's colours, and a share of the film a share of them.
#[test]
fn a_film_colours_the_suns_highlight() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    rig.renderer.light_dir_ambient = Vec4::new(0.0, 0.0, 1.0, 0.0);
    rig.renderer.light_color_intensity = Vec4::new(1.0, 1.0, 1.0, 3.0);
    let whole = filmed((1.8, 250.0));
    let half = MaterialLayers {
        iridescence: 0.5,
        ..whole
    };
    let mut highlight = |layers| {
        rig.show(CpuMaterial {
            base_color: [0.0, 0.0, 0.0, 1.0],
            metallic_factor: 0.0,
            roughness_factor: 0.4,
            layers,
            ..CpuMaterial::default()
        });
        MODES.map(|mode| rig.centre(mode, 1.0))
    };
    let bare = highlight(MaterialLayers::NONE);
    let facing = DVec3::from(film::facing([0.04; 3], (1.8, 250.0), 1.0));
    let energy = common::ggx_energy(1.0, 0.4);
    let lit = |f0: DVec3| f0 * f0.map(|f0| common::multiscatter_gain(energy, f0));
    for (share, layers) in [(1.0, whole), (0.5, half)] {
        let f0 = DVec3::splat(0.04).lerp(facing, share);
        let expected = lit(f0) / lit(DVec3::splat(0.04));
        for ((mode, shown), bare) in MODES.iter().zip(highlight(layers)).zip(bare) {
            let ratio = shown / bare;
            eprintln!(
                "{share} of a film, {mode:?}: {ratio:.3} times the highlight, not {expected:.3}"
            );
            let off = (ratio - expected).abs().max_element();
            assert!(off < 0.12, "{mode:?}: {ratio}, not {expected}");
        }
    }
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
    off.extend(rig.off("a coated glow", glowing(layers), 5e-3, |v| {
        DVec3::splat(1.0 - coat_albedo(layers, v.z))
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
        let shaded = |v: DVec3, albedo: f64, roughness: f64| {
            direct::brdf_direct(DVec3::Z, v, l, albedo, roughness, 2.0)
        };
        let shine = |v: DVec3| shaded(v, 0.0, 0.45);
        let fibres = |v: DVec3| {
            let color = Vec3::from(layers.sheen_color).as_dvec3();
            color * 2.0 * sheen_lobe(v, l, 0.5) * (1.0 - coat_albedo(layers, v.z))
        };
        let expected = |v: DVec3| {
            // The brightest channel's share leaves the base, in every colour alike.
            let left = 1.0 - 0.8 * sheen_albedo(v.z, 0.5);
            let base = shaded(v, 0.5, 0.9) * left * (1.0 - coat_albedo(layers, v.z));
            fibres(v) + base + shine(v)
        };
        // The path tracer's bounces see a black sky, so all of it is the sun's.
        let off = rig.off(name, base.clone(), 0.02, expected);
        assert!(off.is_empty(), "off the layers' lobes: {off:#?}");
        let v = view(mu).eye().as_dvec3().normalize();
        let own = if name == "coat" {
            shine(v)
        } else {
            fibres(v).x
        };
        let share = own / expected(v).x;
        assert!(share > 0.2, "the {name} is only {share} of what it lies on");
    }
}

/// The denoiser filters the light and not what a surface makes of it. The fibres over a black stripe return light too:
/// were they left out, that stripe would seem lit many times brighter than the white one beside it.
#[test]
fn a_denoised_cloth_keeps_the_stripes_below_its_layers() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    rig.renderer.raster_path = RasterPath::Forward;
    rig.renderer.render_mode = RenderMode::PathTraced;
    let stripes = CpuTextureRef {
        texture: Arc::new(CpuTexture {
            width: 1,
            height: 8,
            rgba8: [[0, 0, 0, 255], [255; 4]].concat().repeat(4),
            compressed: None,
        }),
        sampler: CpuSampler {
            mag_nearest: true,
            min_nearest: true,
            mipmaps: false,
            ..CpuSampler::default()
        },
        srgb: true,
    };
    for (name, layers) in [("sheen", sheen([1.0; 3], 0.5)), ("coat", coat(1.0, 0.5))] {
        rig.show(CpuMaterial {
            base_color: [1.0; 4],
            base_color_texture: Some(stripes.clone()),
            ..black(layers)
        });
        rig.renderer.reset_accumulation();
        let grown = rig.picture(0.25, 32);
        // A pixel across two stripes keeps its noise, since how much of each its samples met is no light to filter.
        let black = grown.iter().map(|light| light.y).fold(f32::MAX, f32::min);
        let in_one_stripe = |light: &Vec3| (light.y - black).min(1.0 - light.y).abs() < 0.08;
        let mut young = |denoise: bool| {
            rig.renderer.trace_settings.samples_per_pixel = 4;
            rig.renderer.trace_settings.denoise = denoise;
            rig.renderer.reset_accumulation();
            let picture = rig.picture(0.25, 1);
            let whole = picture.iter().zip(&grown).filter(|(_, b)| in_one_stripe(b));
            let squares: Vec<f32> = whole.map(|(a, b)| (*a - *b).length_squared()).collect();
            assert!(
                squares.len() > 1000,
                "{} pixels show one stripe",
                squares.len()
            );
            (squares.iter().sum::<f32>() / squares.len() as f32).sqrt()
        };
        let (raw, denoised) = (young(false), young(true));
        rig.renderer.trace_settings.samples_per_pixel = 32;
        rig.renderer.trace_settings.denoise = false;
        eprintln!("striped cloth under a {name}: {raw:.4} raw, {denoised:.4} denoised");
        assert!(denoised < 0.4 * raw, "{name}: {denoised} against {raw}");
    }
}

/// `f n.l` of a black plain dielectric whose GGX lobe is stretched, on the card, whose tangent is +X and normal +Z.
fn stretched_lobe(v: DVec3, l: DVec3, roughness: f64, layers: MaterialLayers) -> f64 {
    let (sin, cos) = f64::from(layers.anisotropy_rotation).sin_cos();
    let turned = |d: DVec3| DVec3::new(d.x * cos + d.y * sin, d.y * cos - d.x * sin, d.z);
    let (v, l) = (turned(v), turned(l));
    let across = roughness * roughness;
    let along = across + (1.0 - across) * f64::from(layers.anisotropy).powi(2);
    let h = (v + l).normalize();
    let slope = (h.x / along).powi(2) + (h.y / across).powi(2) + h.z * h.z;
    let density = 1.0 / (PI * along * across * slope * slope);
    let masking = |d: DVec3| {
        let width = ((along * d.x).powi(2) + (across * d.y).powi(2)) / (d.x * d.x + d.y * d.y);
        let k = (width.powf(0.25) + 1.0).powi(2) / 8.0;
        d.z / (d.z * (1.0 - k) + k)
    };
    let fresnel = 0.04 + 0.96 * (1.0 - h.dot(v)).powi(5);
    density * masking(v) * masking(l) * fresnel / (4.0 * v.z)
}

/// A brushed surface under the sun: the highlight reaches the eye along the stretch and stays dark across it.
#[test]
fn a_stretched_highlight_follows_its_rotation() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let to_sun = Vec3::new(-0.6, 0.35, 0.6).normalize();
    rig.renderer.light_dir_ambient = to_sun.extend(0.0);
    rig.renderer.light_color_intensity = Vec4::new(1.0, 1.0, 1.0, 20.0);
    let lobe = |v: DVec3, layers: MaterialLayers| {
        20.0 * stretched_lobe(v, to_sun.as_dvec3(), 0.35, layers)
    };
    let mut off = Vec::new();
    for rotation in [0.0, 0.7, -0.7] {
        let layers = stretched(0.8, rotation);
        let brushed = CpuMaterial {
            dielectric: CpuMaterial::default().dielectric,
            roughness_factor: 0.35,
            ..black(layers)
        };
        let name = format!("stretched along {rotation}");
        // The gain for lost bounces, at most 1 + 0.04, is left out of the expectation.
        off.extend(rig.off(&name, brushed, 0.03, |v| DVec3::splat(lobe(v, layers))));
    }
    assert!(off.is_empty(), "off the stretched lobe: {off:#?}");
    let v = view(0.25).eye().as_dvec3().normalize();
    let (along, against) = (lobe(v, stretched(0.8, 0.7)), lobe(v, stretched(0.8, -0.7)));
    assert!(along > 0.5 && against < 0.02, "{along} and {against}");
}
