//! Height fog on a real adapter. Where nothing shadows it, what the eye sees through it has a closed form, which every
//! mode must draw; where something does, the volume must hold the shafts of light the path tracer's rays find.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec3, Vec4};
use kataglyphis_render_core::color::{aces_tonemap_inverse, srgb_to_linear};
use kataglyphis_render_core::fog::FogSettings;
use kataglyphis_webgpu_renderer::asset::skybox::CubemapFaces;
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::RenderMode;
use kataglyphis_webgpu_renderer::scene::{AlphaMode, CpuMaterial, CpuPrimitive, CpuScene, Vertex};
use kataglyphis_webgpu_renderer::{ForwardRenderer, GpuContext, OrbitCamera};

const W: u32 = 96;
const H: u32 = 64;
const FORWARD: (RasterPath, RenderMode) = (RasterPath::Forward, RenderMode::Raster);
const DEFERRED: (RasterPath, RenderMode) = (RasterPath::Deferred, RenderMode::Raster);
const RAY_TRACED: (RasterPath, RenderMode) = (RasterPath::Forward, RenderMode::RayTraced);
const PATH_TRACED: (RasterPath, RenderMode) = (RasterPath::Forward, RenderMode::PathTraced);
/// The sky's one colour, as its faces store it.
const SKY: [u8; 4] = [64, 128, 188, 255];
/// The Sun's colour, and its radiance in w.
const SUN: Vec4 = Vec4::new(1.0, 0.9, 0.8, 3.0);

/// An unlit card, seen from both sides: it shows one colour and still casts a shadow.
fn card(centre: Vec3, u: Vec3, v: Vec3, color: [f32; 4]) -> CpuPrimitive {
    let vertices = [-u - v, u - v, u + v, v - u].map(|corner| Vertex {
        position: (centre + corner).to_array(),
        normal: u.cross(v).normalize().to_array(),
        uv: [0.0; 2],
        tangent: u.normalize().extend(1.0).to_array(),
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0; 4],
        uv1: [0.0; 2],
    });
    CpuPrimitive {
        vertices: vertices.to_vec(),
        indices: vec![0, 1, 2, 0, 2, 3],
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material: CpuMaterial {
            base_color: color,
            alpha_mode: if color[3] < 1.0 {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },
            double_sided: true,
            unlit: true,
            ..CpuMaterial::default()
        },
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// Unlit cards in fog under a sky of one colour, so the fog's light is all there is to compute.
struct Stage {
    gpu: GpuContext,
    renderer: ForwardRenderer,
    /// The cards' box, in which the fog lies.
    bounds: (Vec3, Vec3),
}

impl Stage {
    fn new(cards: Vec<CpuPrimitive>, to_sun: Vec3, fog: FogSettings) -> Option<Self> {
        let gpu = GpuContext::headless_or_skip()?;
        let corners = cards.iter().flat_map(|card| &card.vertices);
        let bounds = corners.map(|vertex| Vec3::from(vertex.position)).fold(
            (Vec3::INFINITY, Vec3::NEG_INFINITY),
            |(low, high), corner| (low.min(corner), high.max(corner)),
        );
        let scene = CpuScene {
            primitives: cards,
            ..CpuScene::default()
        };
        let mut renderer = ForwardRenderer::new(&gpu, W, H);
        renderer.upload_scene(&gpu, &scene);
        renderer.set_skybox(&gpu, &CubemapFaces::solid([SKY; 6]));
        renderer.light_dir_ambient = to_sun.extend(1.0);
        renderer.light_color_intensity = SUN;
        renderer.sun_angular_size = 0.0;
        renderer.shadows.strength = 1.0;
        renderer.fog = fog;
        renderer.set_trace_source(Arc::new(scene));
        let built = renderer
            .tracer_mut()
            .finish_build(&gpu, Duration::from_secs(120));
        assert!(built, "{:?}", renderer.trace_status());
        Some(Self {
            gpu,
            renderer,
            bounds,
        })
    }

    /// The radiance per pixel after `count` frames.
    fn frames(
        &mut self,
        (path, mode): (RasterPath, RenderMode),
        camera: &OrbitCamera,
        count: u32,
    ) -> Vec<Vec3> {
        self.renderer.raster_path = path;
        self.renderer.render_mode = mode;
        self.renderer.reset_accumulation();
        for _ in 0..count {
            self.renderer
                .render_to_pixels(&self.gpu, W, H, camera)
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

    /// How many times over the air along `dir` hides what stands `distance` away, or infinitely far without one.
    fn optical_depth(&self, eye: Vec3, dir: Vec3, distance: Option<f32>) -> f32 {
        let size = (self.bounds.1 - self.bounds.0).length();
        let fog = self.renderer.fog;
        let (density, height) = (-(1.0 - fog.density).ln() / size, fog.height * size);
        let above = |y: f32| (y - self.bounds.0.y) / height;
        let Some(distance) = distance else {
            assert!(eye.y > self.bounds.0.y, "looks out of the fog's top");
            return if dir.y > 0.0 {
                density * height * (-above(eye.y)).exp() / dir.y
            } else {
                f32::INFINITY
            };
        };
        const STEPS: u32 = 2000;
        let step = distance / STEPS as f32;
        let air = |i: u32| {
            let along = (i as f32 + 0.5) * step;
            (-above(eye.y + dir.y * along).max(0.0)).exp()
        };
        density * step * (0..STEPS).map(air).sum::<f32>()
    }

    /// `color`, `distance` along `dir` from the eye, through fog that all of the Sun's light reaches.
    fn through_fog(&self, eye: Vec3, dir: Vec3, (color, distance): (Vec3, Option<f32>)) -> Vec3 {
        let left = (-self.optical_depth(eye, dir, distance)).exp();
        let g = self.renderer.fog.glow;
        let towards = dir.dot(self.renderer.light_dir_ambient.truncate().normalize());
        let phase = (1.0 - g * g) / (4.0 * PI * (1.0 + g * g - 2.0 * g * towards).powf(1.5));
        color * left + (sky_color() + SUN.truncate() * SUN.w * phase) * (1.0 - left)
    }
}

/// The radiance the sky is drawn with: what the tonemapper shows as [`SKY`].
fn sky_color() -> Vec3 {
    let [r, g, b, _] = SKY.map(|byte| aces_tonemap_inverse(srgb_to_linear(byte)));
    Vec3::new(r, g, b)
}

/// The direction each pixel's centre looks along.
fn looks(camera: &OrbitCamera) -> Vec<Vec3> {
    let to_world = camera.view_projection(W as f32 / H as f32).inverse();
    let eye = camera.eye();
    (0..W * H)
        .map(|index| {
            let x = ((index % W) as f32 + 0.5) / W as f32 * 2.0 - 1.0;
            let y = 1.0 - ((index / W) as f32 + 0.5) / H as f32 * 2.0;
            (to_world.project_point3(Vec3::new(x, y, 0.5)) - eye).normalize()
        })
        .collect()
}

/// Looks along -Z and a little down at the plane z = 0, the horizon in view.
fn front_camera() -> OrbitCamera {
    OrbitCamera {
        target: Vec3::Y,
        radius: 14.0,
        yaw_deg: 90.0,
        pitch_deg: 10.0,
        ..OrbitCamera::default()
    }
}

/// How far along `dir` the plane at `z` is, and whether the ray meets a card there that spans `low` to `high`; `None`
/// within two pixels of its edge.
fn meets(eye: Vec3, dir: Vec3, z: f32, (low, high): (Vec3, Vec3)) -> Option<(f32, bool)> {
    let distance = (z - eye.z) / dir.z;
    let at = eye + dir * distance;
    let inside = (at - low).min(high - at).truncate().min_element();
    let border = 2.0 * distance * (45.0_f32.to_radians() / H as f32);
    (inside.abs() > border).then_some((distance, inside > 0.0))
}

/// Half of the picture a wall, half the sky from the ground's dark to over the horizon: with no shadow at all, and with
/// the wall's own, which falls behind it, out of view.
#[test]
fn what_stands_in_unshadowed_fog_has_its_closed_form_in_every_mode() {
    const WALL: Vec3 = Vec3::new(0.5, 0.25, 0.75);
    let fog = FogSettings {
        enabled: true,
        density: 0.6,
        height: 0.3,
        glow: 0.5,
    };
    let wall = card(
        Vec3::new(-6.0, 1.0, 0.0),
        6.0 * Vec3::X,
        7.0 * Vec3::Y,
        WALL.extend(1.0).to_array(),
    );
    let Some(mut stage) = Stage::new(vec![wall], Vec3::new(0.5, 0.8, 0.6), fog) else {
        return;
    };
    let camera = front_camera();
    let (eye, looks) = (camera.eye(), looks(&camera));
    for shadows in [false, true] {
        stage.renderer.shadows.enabled = shadows;
        for mode in [FORWARD, DEFERRED, RAY_TRACED, PATH_TRACED] {
            let seen = stage.frames(mode, &camera, 1);
            // The wall's pixels and the sky's, and the worst channel of each.
            let mut parts = [(0, 0.0_f32); 2];
            for (seen, dir) in seen.iter().zip(&looks) {
                let Some((distance, on_wall)) = meets(eye, *dir, 0.0, stage.bounds) else {
                    continue;
                };
                let sight = if on_wall {
                    (WALL, Some(distance))
                } else {
                    (sky_color(), None)
                };
                let expected = stage.through_fog(eye, *dir, sight);
                let part = &mut parts[usize::from(!on_wall)];
                part.0 += 1;
                part.1 = part.1.max((*seen - expected).abs().max_element());
            }
            eprintln!(
                "{mode:?}, shadows {shadows}: (pixels, off at most) of wall and sky {parts:?}"
            );
            for (pixels, worst) in parts {
                assert!(pixels > 1500, "{pixels} pixels");
                // The volume's slice at the wall ends behind it, in the wall's shadow.
                let limit = if shadows { 0.02 } else { 0.01 };
                assert!(worst < limit, "{mode:?}, shadows {shadows}: {worst}");
            }
        }
    }
    let fogless = FogSettings::default();
    let airless = FogSettings {
        density: 0.0,
        ..fog
    };
    for mode in [FORWARD, DEFERRED, RAY_TRACED, PATH_TRACED] {
        let [off, thin] = [fogless, airless].map(|fog| {
            stage.renderer.fog = fog;
            stage.frames(mode, &camera, 1)
        });
        assert!(off == thin, "{mode:?}: air of no density shows");
    }
}

/// Alpha blending puts fogged glass over a fogged wall, and that is what light through both comes to.
#[test]
fn glass_in_fog_shows_the_fog_before_and_behind_it() {
    const GLASS: Vec4 = Vec4::new(0.8, 0.1, 0.2, 0.4);
    const WALL: Vec3 = Vec3::new(0.25, 0.75, 0.5);
    let fog = FogSettings {
        enabled: true,
        density: 0.7,
        height: 0.5,
        glow: 0.3,
    };
    let glass = (Vec3::new(-9.0, -5.0, 3.0), Vec3::new(0.0, 7.0, 3.0));
    let half = (glass.1 - glass.0) * 0.5;
    let cards = vec![
        card(
            Vec3::new(0.0, 0.0, -5.0),
            20.0 * Vec3::X,
            15.0 * Vec3::Y,
            WALL.extend(1.0).to_array(),
        ),
        card(
            glass.0 + half,
            half.x * Vec3::X,
            half.y * Vec3::Y,
            GLASS.to_array(),
        ),
    ];
    let Some(mut stage) = Stage::new(cards, Vec3::new(0.5, 0.8, 0.6), fog) else {
        return;
    };
    stage.renderer.shadows.enabled = false;
    let camera = front_camera();
    let (eye, looks) = (camera.eye(), looks(&camera));
    for mode in [FORWARD, DEFERRED] {
        let seen = stage.frames(mode, &camera, 1);
        let mut parts = [(0, 0.0_f32); 2];
        for (seen, dir) in seen.iter().zip(&looks) {
            let Some((distance, behind_glass)) = meets(eye, *dir, glass.0.z, glass) else {
                continue;
            };
            let wall = (WALL, Some((-5.0 - eye.z) / dir.z));
            let mut expected = stage.through_fog(eye, *dir, wall);
            if behind_glass {
                let glass = stage.through_fog(eye, *dir, (GLASS.truncate(), Some(distance)));
                expected = expected.lerp(glass, GLASS.w);
            }
            let part = &mut parts[usize::from(!behind_glass)];
            part.0 += 1;
            part.1 = part.1.max((*seen - expected).abs().max_element());
        }
        eprintln!("{mode:?}: (pixels, off at most) behind glass and beside it {parts:?}");
        for (pixels, worst) in parts {
            assert!(pixels > 1500, "{pixels} pixels");
            assert!(worst < 0.01, "{mode:?}: {worst}");
        }
    }
}

/// The root mean square difference of two pictures' means over 4 x 4 pixels, which hold little of a path's noise, where
/// the picture without fog has one colour: at a card's edge their samples differ, whatever the fog does.
fn strays(a: &[Vec3], b: &[Vec3], fogless: &[Vec3]) -> f32 {
    const BLOCK: u32 = 4;
    const ACROSS: u32 = W / BLOCK;
    let (mut squares, mut blocks) = (0.0, 0);
    for block in 0..ACROSS * (H / BLOCK) {
        let corner = (block / ACROSS * W + block % ACROSS) * BLOCK;
        let pixels = (0..BLOCK * BLOCK).map(|i| (corner + i / BLOCK * W + i % BLOCK) as usize);
        let color = fogless[corner as usize];
        if pixels
            .clone()
            .all(|at| fogless[at].abs_diff_eq(color, 1e-3))
        {
            let sum: Vec3 = pixels.map(|at| a[at] - b[at]).sum();
            squares += (sum / (BLOCK * BLOCK) as f32).length_squared();
            blocks += 1;
        }
    }
    assert!(blocks > 200, "{blocks} blocks without an edge");
    (squares / blocks as f32).sqrt()
}

/// Slats over a dark floor under a slanted Sun: the volume finds the shafts between them that the path tracer's rays
/// find, from the first frame the fog is on.
#[test]
fn the_suns_shafts_stand_where_the_path_tracers_rays_find_them() {
    let fog = FogSettings {
        enabled: true,
        density: 0.8,
        height: 1.0,
        glow: 0.3,
    };
    let dark = [0.02, 0.02, 0.02, 1.0];
    let mut cards = vec![card(Vec3::ZERO, 9.0 * Vec3::X, 7.0 * Vec3::Z, dark)];
    cards.extend((-3..=3).map(|slat| {
        let centre = Vec3::new(2.4 * slat as f32, 7.0, 0.0);
        card(centre, 0.6 * Vec3::X, 7.0 * Vec3::Z, dark)
    }));
    let Some(mut stage) = Stage::new(cards, Vec3::new(0.4, 1.0, 0.1), fog) else {
        return;
    };
    let camera = OrbitCamera {
        target: Vec3::new(0.0, 3.5, 0.0),
        radius: 16.0,
        yaw_deg: 80.0,
        pitch_deg: 4.0,
        ..OrbitCamera::default()
    };
    let modes = [FORWARD, DEFERRED, RAY_TRACED];
    let drawn = modes.map(|mode| stage.frames(mode, &camera, 1));
    stage.renderer.trace_settings.samples_per_pixel = 64;
    let traced = stage.frames(PATH_TRACED, &camera, 8);
    stage.renderer.fog.enabled = false;
    let fogless = stage.frames(PATH_TRACED, &camera, 1);
    stage.renderer.fog.enabled = true;
    stage.renderer.shadows.enabled = false;
    let shafts = strays(&stage.frames(FORWARD, &camera, 1), &traced, &fogless);
    assert!(shafts > 0.02, "the slats shadow next to nothing: {shafts}");
    for (mode, drawn) in modes.iter().zip(&drawn) {
        let off = strays(drawn, &traced, &fogless);
        eprintln!("{mode:?}: {off:.4} off the traced shafts, which are {shafts:.4} deep");
        assert!(off < 0.1 * shafts, "{mode:?}: {off} of {shafts}");
    }
}
