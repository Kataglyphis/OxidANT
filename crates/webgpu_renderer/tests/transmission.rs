//! `KHR_materials_transmission` and `_volume` in every mode, and `_iridescence` on them, against what `docs/shaders.md` says of each.

use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use glam::{DVec3, Mat4, Vec3, Vec4};
use kataglyphis_render_core::debug_view::DebugView;
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{
    AlphaMode, CpuMaterial, CpuPrimitive, CpuScene, MaterialLayers, SpecularFactors, Vertex,
};
use kataglyphis_webgpu_renderer::{ForwardRenderer, GpuContext, OrbitCamera};

mod common;
#[path = "common/film.rs"]
mod film;

const SIZE: u32 = 64;
/// The square at the frame's centre most tests read.
const CENTRE: u32 = 8;
type Mode = (RasterPath, RenderMode);
const PATH_TRACED: Mode = (RasterPath::Forward, RenderMode::PathTraced);
const RASTER: [Mode; 2] = [
    (RasterPath::Forward, RenderMode::Raster),
    (RasterPath::Deferred, RenderMode::Raster),
];
const MODES: [Mode; 4] = [
    RASTER[0],
    RASTER[1],
    (RasterPath::Forward, RenderMode::RayTraced),
    PATH_TRACED,
];

/// The light a plain dielectric's lobe lets through towards an eye at a cosine of `mu`.
fn let_through(mu: f64, roughness: f64) -> f64 {
    // The renderers' least roughness.
    let energy = common::ggx_energy(mu, roughness.max(0.045));
    1.0 - common::specular_albedo(energy, 0.04)
}

/// A square of half the size `half` at `z`, which faces +Z, or -Z where it is `turned`; `x` moves it aside.
fn card(material: CpuMaterial, half: f32, (x, z): (f32, f32), turned: bool) -> CpuPrimitive {
    let side = if turned { -1.0 } else { 1.0 };
    let corners = [[-1.0f32, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let vertices = corners.map(|[across, up]| {
        let position = [x + across * half * side, up * half, z];
        vertex(position, [0.0, 0.0, side])
    });
    mesh(material, vertices.to_vec(), vec![0, 1, 2, 0, 2, 3])
}

fn vertex(position: [f32; 3], normal: [f32; 3]) -> Vertex {
    Vertex {
        position,
        normal,
        uv: [0.0; 2],
        tangent: [1.0, 0.0, 0.0, 1.0],
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0; 4],
        uv1: [0.0; 2],
    }
}

fn mesh(material: CpuMaterial, vertices: Vec<Vertex>, indices: Vec<u32>) -> CpuPrimitive {
    CpuPrimitive {
        vertices,
        indices,
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material,
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// A ball of `radius` about the origin with smooth normals.
fn ball(material: CpuMaterial, radius: f32) -> CpuPrimitive {
    const RINGS: u32 = 48;
    const SPOKES: u32 = 96;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for ring in 0..=RINGS {
        let (across, up) = (ring as f32 / RINGS as f32 * std::f32::consts::PI).sin_cos();
        for spoke in 0..=SPOKES {
            let (z, x) = (spoke as f32 / SPOKES as f32 * std::f32::consts::TAU).sin_cos();
            let normal = Vec3::new(across * x, up, across * z);
            vertices.push(vertex((normal * radius).into(), normal.into()));
        }
    }
    for ring in 0..RINGS {
        for spoke in 0..SPOKES {
            let [a, b] = [ring, ring + 1].map(|r| r * (SPOKES + 1) + spoke);
            indices.extend([a, a + 1, b, b, a + 1, b + 1]);
        }
    }
    mesh(material, vertices, indices)
}

/// A surface of one colour that no light changes.
fn paint(color: [f32; 3]) -> CpuMaterial {
    let [r, g, b] = color;
    CpuMaterial {
        base_color: [r, g, b, 1.0],
        unlit: true,
        ..CpuMaterial::default()
    }
}

/// A dielectric of index 1.5 that lets all light through.
fn glass(color: [f32; 3], roughness_factor: f32, layers: MaterialLayers) -> CpuMaterial {
    let [r, g, b] = color;
    CpuMaterial {
        base_color: [r, g, b, 1.0],
        metallic_factor: 0.0,
        roughness_factor,
        layers,
        ..CpuMaterial::default()
    }
}

const WALL: MaterialLayers = MaterialLayers {
    transmission: 1.0,
    ..MaterialLayers::NONE
};

fn body(thickness: f32) -> MaterialLayers {
    MaterialLayers { thickness, ..WALL }
}

/// A slab from z = 0 down to -`thickness`; its rim is left out, as no test looks there.
fn slab(material: CpuMaterial, half: f32, thickness: f32) -> [CpuPrimitive; 2] {
    [
        card(material.clone(), half, (0.0, 0.0), false),
        card(material, half, (0.0, -thickness), true),
    ]
}

/// A renderer in the dark: no sun, no sky's light, no bloom, no SSAO.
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
        renderer.light_dir_ambient = Vec4::new(0.0, 0.0, 1.0, 0.0);
        renderer.trace_settings.samples_per_pixel = 32;
        renderer.trace_settings.max_bounces = 8;
        Some(Self { gpu, renderer })
    }

    fn show(&mut self, primitives: impl IntoIterator<Item = CpuPrimitive>) {
        let scene = CpuScene {
            primitives: primitives.into_iter().collect(),
            ..CpuScene::default()
        };
        self.renderer.upload_scene(&self.gpu, &scene);
        self.renderer.set_trace_source(Arc::new(scene));
        let tracer = self.renderer.tracer_mut();
        let built = tracer.finish_build(&self.gpu, Duration::from_secs(120));
        assert!(built, "{:?}", self.renderer.trace_status());
    }

    /// The radiance of every pixel seen by `camera`, after `frames` more frames.
    fn picture(&mut self, (path, mode): Mode, camera: &OrbitCamera, frames: u32) -> Vec<Vec3> {
        self.renderer.raster_path = path;
        self.renderer.render_mode = mode;
        self.renderer.reset_accumulation();
        for _ in 0..frames {
            self.renderer
                .render_to_pixels(&self.gpu, SIZE, SIZE, camera)
                .expect("renders");
        }
        assert_eq!(self.renderer.drawn_mode(), mode, "it drew another mode");
        let bits = self.renderer.read_hdr_target(&self.gpu).expect("reads");
        let texels = bits.as_chunks::<4>().0.iter();
        texels
            .map(|&[r, g, b, _]| Vec3::from([r, g, b].map(half_to_f32)))
            .collect()
    }

    /// The shown picture's bytes as shares of one, at the output's size whatever the render scale is.
    fn output(&mut self, mode: Mode, camera: &OrbitCamera, frames: u32) -> Vec<Vec3> {
        self.picture(mode, camera, frames);
        let pixels = self
            .renderer
            .render_to_pixels(&self.gpu, SIZE, SIZE, camera)
            .expect("renders");
        let pixels = pixels.as_chunks::<4>().0.iter();
        pixels
            .map(|&[r, g, b, _]| Vec3::from([r, g, b].map(f32::from)) / 255.0)
            .collect()
    }

    /// One frame of a mode that needs no more, eight of the path tracer's.
    fn settled(&mut self, mode: Mode, camera: &OrbitCamera) -> Vec<Vec3> {
        self.picture(mode, camera, if mode == PATH_TRACED { 8 } else { 1 })
    }

    /// The mean radiance at the frame's centre.
    fn centre(&mut self, mode: Mode, camera: &OrbitCamera) -> DVec3 {
        centre(&self.settled(mode, camera))
    }

    /// Every one of `modes` whose centre is `tolerance` or more off `expected`.
    fn off(
        &mut self,
        name: &str,
        modes: &[Mode],
        camera: &OrbitCamera,
        (expected, tolerance): (DVec3, f64),
    ) -> Vec<String> {
        let mut off = Vec::new();
        for &mode in modes {
            let measured = self.centre(mode, camera);
            let line = format!("{name}, {mode:?}: {measured:.4}, not {expected:.4}");
            eprintln!("{line}");
            if (measured - expected).abs().max_element() >= tolerance {
                off.push(line);
            }
        }
        off
    }
}

fn centre(picture: &[Vec3]) -> DVec3 {
    let rows = (SIZE - CENTRE) / 2..(SIZE + CENTRE) / 2;
    let mut sum = Vec3::ZERO;
    for y in rows.clone() {
        for x in rows.clone() {
            sum += picture[(y * SIZE + x) as usize];
        }
    }
    sum.as_dvec3() / f64::from(CENTRE * CENTRE)
}

/// Two units off the origin at a cosine of `mu` to +Z.
fn view(mu: f32) -> OrbitCamera {
    OrbitCamera {
        target: Vec3::ZERO,
        radius: 2.0,
        yaw_deg: mu.asin().to_degrees(),
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    }
}

/// A pane shows what lies behind it in its own colour, less what it mirrors, however frosted it is.
#[test]
fn a_pane_shows_what_lies_behind_it_in_its_colour() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let (behind, tint) = ([0.9, 0.6, 0.3], [0.8, 0.5, 1.0]);
    let mut off = Vec::new();
    for roughness in [0.0, 0.3, 0.7] {
        rig.show([
            card(glass(tint, roughness, WALL), 1.5, (0.0, 0.0), false),
            card(paint(behind), 300.0, (0.0, -1.0), false),
        ]);
        for mu in [1.0f32, 0.5] {
            let share = let_through(f64::from(mu), f64::from(roughness));
            let expected = (Vec3::from(behind) * Vec3::from(tint)).as_dvec3() * share;
            let name = format!("a pane of roughness {roughness}, mu {mu}");
            // A pixel's eye is up to 3 degrees off the centre's, where a mirror takes another percent.
            off.extend(rig.off(&name, &MODES, &view(mu), (expected, 0.015)));
        }
    }
    assert!(off.is_empty(), "panes off their tint: {off:#?}");
}

/// What a film mirrors of each colour is missing behind the pane, so that shows the other colours.
#[test]
fn a_filmed_pane_lets_the_other_colours_through() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let layers = MaterialLayers {
        iridescence: 1.0,
        iridescence_ior: 2.0,
        iridescence_thickness: 380.0,
        ..WALL
    };
    rig.show([
        card(glass([1.0; 3], 0.0, layers), 1.5, (0.0, 0.0), false),
        card(paint([1.0; 3]), 300.0, (0.0, -1.0), false),
    ]);
    let mut off = Vec::new();
    for mu in [1.0f32, 0.5] {
        let energy = common::ggx_energy(f64::from(mu), 0.045);
        let facing = film::facing([0.04; 3], (2.0, 380.0), f64::from(mu));
        let left = facing.map(|f0| 1.0 - common::specular_albedo(energy, f0));
        // A pixel's eye is up to 3 degrees off the centre's, and the shaders' fit up to 0.01.
        let expected = (DVec3::from(left), 0.03);
        off.extend(rig.off(&format!("mu {mu}"), &MODES, &view(mu), expected));
    }
    assert!(off.is_empty(), "panes off their film: {off:#?}");
}

/// Half a pane scatters the other half like paper, and a metal lets nothing through.
#[test]
fn only_a_dielectrics_diffuse_light_goes_through() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let back = || card(paint([1.0; 3]), 300.0, (0.0, -1.0), false);
    let half = MaterialLayers {
        transmission: 0.5,
        ..WALL
    };
    rig.show([
        card(glass([1.0; 3], 0.4, half), 1.5, (0.0, 0.0), false),
        back(),
    ]);
    let expected = DVec3::splat(0.5 * let_through(1.0, 0.4));
    let mut off = rig.off("half a pane", &MODES, &view(1.0), (expected, 0.015));
    let gilded = CpuMaterial {
        metallic_factor: 1.0,
        ..glass([1.0; 3], 0.4, WALL)
    };
    rig.show([card(gilded, 1.5, (0.0, 0.0), false), back()]);
    off.extend(rig.off("a metal", &MODES, &view(1.0), (DVec3::ZERO, 1e-3)));
    assert!(off.is_empty(), "off what goes through: {off:#?}");
}

/// Beer and Lambert: a slab as thick as the attenuation distance leaves the attenuation colour, twice as thick its square.
#[test]
fn a_volume_absorbs_by_its_thickness() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let color = [0.8f32, 0.4, 0.1];
    let mut off = Vec::new();
    for thickness in [0.25f32, 0.5] {
        let layers = MaterialLayers {
            attenuation_color: color,
            attenuation_distance: 0.25,
            ..body(thickness)
        };
        let [front, back] = slab(glass([1.0; 3], 0.0, layers), 1.5, thickness);
        rig.show([
            front,
            back,
            card(paint([1.0; 3]), 300.0, (0.0, -1.5), false),
        ]);
        let turns = f64::from(thickness / 0.25);
        let left = Vec3::from(color).as_dvec3().powf(turns);
        // Head on: both faces mirror four percent, and what turns back twice adds less than a thousandth.
        let expected = left * let_through(1.0, 0.0).powi(2);
        let name = format!("a slab {thickness} thick");
        off.extend(rig.off(&name, &MODES, &view(1.0), (expected, 0.01)));
    }
    assert!(off.is_empty(), "slabs off Beer and Lambert: {off:#?}");
}

/// The column of the middle row where a picture turns from green to red, to a fraction of a pixel.
fn edge(picture: &[Vec3]) -> f32 {
    let row = (SIZE / 2 * SIZE) as usize;
    let row = &picture[row..row + SIZE as usize];
    // The red share summed over the row: every pixel left of the edge has none.
    let red: f32 = row.iter().map(|c| c.x / (c.x + c.y).max(1e-6)).sum::<f32>();
    SIZE as f32 - red
}

/// A green field left of `x` and a red one right of it, at `z`.
fn two_fields(x: f32, z: f32) -> [CpuPrimitive; 2] {
    [
        card(paint([0.0, 1.0, 0.0]), 20.0, (x - 20.0, z), false),
        card(paint([1.0, 0.0, 0.0]), 20.0, (x + 20.0, z), false),
    ]
}

/// A slab seen at a slant shifts the edge that lies against its far side, by Snell's law and alike in every mode.
#[test]
fn a_slab_shifts_what_lies_behind_it() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let (thickness, mu) = (0.6f32, 0.7f32);
    // Where the eye's ray through the origin meets the slab's far side, bent and unbent; the eye stands towards +X.
    let sine = (1.0 - mu * mu).sqrt();
    let bent = -thickness * (sine / 1.5) / (1.0 - (sine / 1.5).powi(2)).sqrt();
    let straight = -thickness * sine / mu;
    let far = -thickness - 0.01;
    rig.show(two_fields(bent, far));
    let bare = edge(&rig.settled(RASTER[0], &view(mu)));
    let [front, back] = slab(glass([1.0; 3], 0.0, body(thickness)), 3.0, thickness);
    let fields = two_fields(bent, far);
    rig.show([front, back].into_iter().chain(fields));
    let middle = SIZE as f32 / 2.0;
    eprintln!("the edge: {bare} bare, {middle} by Snell ({bent} against {straight})");
    assert!((bare - middle).abs() > 4.0, "nothing to see: {bare}");
    for mode in MODES {
        let shown = edge(&rig.settled(mode, &view(mu)));
        eprintln!("the edge behind a slab, {mode:?}: {shown}");
        assert!(
            (shown - middle).abs() < 1.0,
            "{mode:?}: the edge at {shown}"
        );
    }
}

/// The mean of the middle eight rows, over which the ray tracer dithers the few rays it sends through frosted glass.
/// A dispersing slab shows each colour where a slab of that colour's index shows it, alike in every mode.
#[test]
fn a_dispersing_slab_spreads_the_colours_of_an_edge() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    // KHR_materials_dispersion: red and blue lie (1.5 - 1) * 0.025 * 20 off the middle index.
    const INDICES: [f32; 3] = [1.25, 1.5, 1.75];
    let thickness = 0.6f32;
    let camera = view(0.7);
    let mut shown = |mode: Mode, ior: f32, dispersion: f32| {
        let layers = MaterialLayers {
            dispersion,
            ..body(thickness)
        };
        let specular = SpecularFactors {
            ior,
            ..SpecularFactors::default()
        };
        let material = CpuMaterial {
            specular,
            dielectric: specular.reflectance(),
            ..glass([1.0; 3], 0.0, layers)
        };
        let [front, back] = slab(material, 3.0, thickness);
        let far = -thickness - 0.01;
        let fields = [
            card(paint([0.0; 3]), 20.0, (-20.3, far), false),
            card(paint([1.0; 3]), 20.0, (19.7, far), false),
        ];
        rig.show([front, back].into_iter().chain(fields));
        let picture = rig.settled(mode, &camera);
        let row = (SIZE / 2 * SIZE) as usize;
        let row = &picture[row..row + SIZE as usize];
        // A mean, as the brightest pixel of a path-traced row is its noisiest.
        let lit = &row[row.len() * 3 / 4..];
        let bright = lit.iter().sum::<Vec3>() / lit.len() as f32;
        // The dark columns left of the edge, for each colour.
        Vec3::splat(SIZE as f32) - row.iter().map(|c| *c / bright).sum::<Vec3>()
    };
    for mode in MODES {
        let spread = shown(mode, 1.5, 20.0);
        let alone = INDICES.map(|index| shown(mode, index, 0.0));
        let expected = Vec3::new(alone[0].x, alone[1].y, alone[2].z);
        eprintln!("the edge behind a dispersing slab, {mode:?}: {spread}, not {expected}");
        assert!(
            (expected.x - expected.z).abs() > 3.0,
            "nothing to see: {expected}"
        );
        assert!(
            (spread - expected).abs().max_element() < 0.5,
            "{mode:?}: the edges at {spread}, not {expected}"
        );
    }
}

fn middle_rows(picture: &[Vec3]) -> Vec<Vec3> {
    let rows = SIZE / 2 - 4..SIZE / 2 + 4;
    let column = |x: u32| rows.clone().map(move |y| picture[(y * SIZE + x) as usize]);
    (0..SIZE).map(|x| column(x).sum::<Vec3>() / 8.0).collect()
}

/// How far a picture is off another along its middle rows, in the mean and at the worst column.
fn apart(a: &[Vec3], b: &[Vec3]) -> (f32, f32) {
    let (a, b) = (middle_rows(a), middle_rows(b));
    let gaps = a.iter().zip(&b).map(|(a, b)| (a - b).abs().max_element());
    let gaps: Vec<f32> = gaps.collect();
    let worst = gaps.iter().copied().fold(0.0, f32::max);
    (gaps.iter().sum::<f32>() / gaps.len() as f32, worst)
}

/// Frosted glass blurs what lies behind it by its roughness and how far behind that is, as the path tracer does.
#[test]
fn frosted_glass_blurs_by_roughness_and_distance() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let mut widths = Vec::new();
    for (roughness, behind) in [(0.25, 0.4), (0.45, 0.4), (0.45, 0.1), (0.0, 0.4)] {
        let pane = card(glass([1.0; 3], roughness, WALL), 3.0, (0.0, 0.0), false);
        let fields = two_fields(0.0, -behind);
        rig.show([pane].into_iter().chain(fields));
        let truth = rig.settled(PATH_TRACED, &view(1.0));
        // The columns in which both fields show by a tenth at least.
        let mixed = middle_rows(&truth)
            .into_iter()
            .filter(|c| c.x.min(c.y) > 0.1 * c.x.max(c.y));
        widths.push(mixed.count());
        for mode in &MODES[..3] {
            let shown = rig.settled(*mode, &view(1.0));
            let (mean, worst) = apart(&shown, &truth);
            eprintln!(
                "roughness {roughness}, {behind} behind, {mode:?}: {mean:.4} off, {worst:.4} at worst, over {} columns",
                widths.last().unwrap()
            );
            // A mip's compact footprint lacks the lobe's long tails: 0.041 is the least any level leaves on the widest blur.
            let bound = if RASTER.contains(mode) { 0.045 } else { 0.03 };
            assert!(mean < bound && worst < 0.15, "{mode:?}: {mean}, {worst}");
        }
    }
    let [little, much, near, none] = widths[..] else {
        panic!("four panes");
    };
    assert!(none <= 2 && little > none + 2, "{widths:?}");
    assert!(much > little && near < much, "{widths:?}");
}

/// The sun behind frosted glass lights it by its transmitted lobe, in every mode alike.
#[test]
fn the_sun_shines_through_frosted_glass() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let (roughness, tint) = (0.6f64, [0.9f32, 0.5, 0.2]);
    let to_sun = Vec3::new(0.2, 0.3, -0.9).normalize();
    rig.renderer.light_dir_ambient = to_sun.extend(0.0);
    rig.renderer.light_color_intensity = Vec4::new(1.0, 1.0, 1.0, 3.0);
    rig.renderer.skybox_enabled = false;
    let pane = card(glass(tint, roughness as f32, WALL), 1.5, (0.0, 0.0), false);
    rig.show([pane]);
    let bare: Vec<DVec3> = MODES.map(|mode| rig.centre(mode, &view(1.0))).to_vec();
    rig.renderer.light_color_intensity.w = 0.0;
    let dark: Vec<DVec3> = MODES.map(|mode| rig.centre(mode, &view(1.0))).to_vec();
    // The reflected lobe folded down, GGX over the normals an eye on +Z sees: what a normal turns back up goes down too.
    let density = |l: DVec3| {
        let h = (DVec3::Z + l).normalize();
        let a2 = roughness.powi(4);
        a2 / (PI * (h.z * h.z * (a2 - 1.0) + 1.0).powi(2)) / 4.0
    };
    let l = to_sun.as_dvec3();
    let lobe = density(l * DVec3::new(1.0, 1.0, -1.0)) + density(l);
    let share = let_through(1.0, roughness);
    let expected = Vec3::from(tint).as_dvec3() * (3.0 * share * lobe);
    for ((mode, lit), dark) in MODES.into_iter().zip(bare).zip(dark) {
        let own = lit - dark;
        eprintln!("the sun through frosted glass, {mode:?}: {own:.4}, not {expected:.4}");
        let off = (own - expected).abs().max_element();
        assert!(off < 0.05 * expected.x, "{mode:?}: {own}, not {expected}");
    }
}

/// The white furnace: whatever way light takes through a white glass ball, all of it comes back out of a bright room.
#[test]
fn a_glass_ball_in_a_bright_room_vanishes() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    rig.renderer.trace_settings.max_bounces = 24;
    let room = CpuPrimitive {
        material: CpuMaterial {
            double_sided: true,
            ..paint([1.0; 3])
        },
        ..ball(CpuMaterial::default(), 30.0)
    };
    let mut off = Vec::new();
    let bubble = MaterialLayers {
        iridescence: 1.0,
        ..body(1.0)
    };
    for (roughness, layers) in [(0.0, body(1.0)), (0.5, body(1.0)), (0.0, bubble)] {
        let ball = ball(glass([1.0; 3], roughness, layers), 0.6);
        rig.show([ball, room.clone()]);
        let film = layers.iridescence;
        let name = format!("a ball of roughness {roughness} under {film} of a film");
        off.extend(rig.off(&name, &[PATH_TRACED], &view(1.0), (DVec3::ONE, 0.02)));
    }
    assert!(off.is_empty(), "balls that lose light: {off:#?}");
}

/// A pane hides nothing: what lies behind it stays drawn under occlusion culling, and the depth stays its.
#[test]
fn what_lies_behind_glass_is_not_culled_and_keeps_its_depth() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    rig.renderer.gpu_culling_enabled = true;
    let back = || card(paint([0.2, 0.9, 0.4]), 0.8, (0.0, -0.5), false);
    let pane = card(glass([1.0; 3], 0.0, WALL), 1.5, (0.0, 0.0), false);
    for mode in RASTER {
        rig.show([back()]);
        rig.picture(mode, &view(1.0), 4);
        let alone = rig.renderer.read_depth_target(&rig.gpu).expect("reads");
        rig.show([pane.clone(), back()]);
        let first = centre(&rig.picture(mode, &view(1.0), 1));
        let later = centre(&rig.picture(mode, &view(1.0), 4));
        assert_eq!(first, later, "{mode:?}: culling changed the picture");
        assert!(later.y > 0.8, "{mode:?}: the card is gone: {later}");
        let depth = rig.renderer.read_depth_target(&rig.gpu).expect("reads");
        assert_eq!(depth, alone, "{mode:?}: the pane left a depth");
    }
}

/// Of two panes raster shows the nearer one and the tracers both, and what is blended before them lies over it.
#[test]
fn panes_behind_one_another_lie_below_a_blended_surface() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let pane = |color, z| card(glass(color, 0.0, WALL), 1.0, (0.0, z), false);
    let share = let_through(1.0, 0.0);
    let veil = CpuMaterial {
        base_color: [0.0, 0.0, 1.0, 0.25],
        alpha_mode: AlphaMode::Blend,
        ..paint([0.0; 3])
    };
    for mode in MODES {
        for flipped in [false, true] {
            let mut panes = [pane([1.0, 0.0, 0.0], 0.2), pane([0.0, 1.0, 0.0], -0.2)];
            if flipped {
                panes.reverse();
            }
            let veil = card(veil.clone(), 1.0, (0.0, 0.5), false);
            let back = card(paint([1.0; 3]), 9.0, (0.0, -1.0), false);
            rig.show(panes.into_iter().chain([veil, back]));
            // No light is left behind a red pane and a green one.
            let red = if RASTER.contains(&mode) { share } else { 0.0 };
            let expected = DVec3::new(0.75 * red, 0.0, 0.25);
            let measured = rig.centre(mode, &view(1.0));
            let off = (measured - expected).abs().max_element();
            // The path tracer meets the veil by chance: 16384 paths stray by 0.003.
            assert!(off < 0.012, "{mode:?}: {measured}, not {expected}");
        }
    }
}

/// A smaller picture, a mean of several and an odd size read what lies behind glass at the right place.
#[test]
fn glass_shows_the_same_under_a_mean_and_at_another_scale() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let pane = card(glass([1.0; 3], 0.0, WALL), 3.0, (0.0, 0.0), false);
    let fields = two_fields(0.21, -0.3);
    rig.show([pane].into_iter().chain(fields));
    let plain = edge(&rig.output(RASTER[0], &view(1.0), 1));
    for mode in RASTER {
        for scale in [1.0, 0.7] {
            rig.renderer.temporal = true;
            rig.renderer.render_scale.scale = scale;
            let mean = edge(&rig.output(mode, &view(1.0), 16));
            rig.renderer.temporal = false;
            rig.renderer.render_scale.scale = 1.0;
            eprintln!("{mode:?} at {scale}: the edge at {mean}, {plain} in a plain frame");
            assert!((mean - plain).abs() < 0.7, "{mode:?} at {scale}: {mean}");
        }
    }
}

/// A debug view shows the pane itself, not what lies behind it.
#[test]
fn a_debug_view_shows_the_glass() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    let pane = card(glass([1.0; 3], 0.5, WALL), 1.5, (0.0, 0.0), false);
    let behind = card(
        glass([1.0; 3], 0.9, MaterialLayers::NONE),
        9.0,
        (0.0, -1.0),
        false,
    );
    rig.show([pane, behind]);
    rig.renderer.debug_view = DebugView::Roughness;
    for mode in RASTER {
        let shown = centre(&rig.output(mode, &view(1.0), 1));
        assert!((shown.x - 0.5).abs() < 0.01, "{mode:?}: {shown}");
    }
}

/// A volume below a surface that lets nothing through changes nothing, from behind either.
#[test]
fn a_volume_nothing_goes_through_is_a_plain_surface() {
    let Some(mut rig) = Rig::new() else {
        return;
    };
    rig.renderer.light_dir_ambient.w = 1.0;
    let mut show = |layers| {
        let paper = CpuMaterial {
            double_sided: true,
            ..glass([0.8, 0.5, 0.2], 0.6, layers)
        };
        rig.show([card(paper, 1.5, (0.0, 0.0), true)]);
        MODES.map(|mode| rig.centre(mode, &view(1.0)))
    };
    let opaque = MaterialLayers {
        transmission: 0.0,
        ..body(0.5)
    };
    let (plain, thick) = (show(MaterialLayers::NONE), show(opaque));
    assert!(plain.iter().all(|c| c.x > 0.05), "a lit card: {plain:?}");
    assert_eq!(plain, thick);
}
