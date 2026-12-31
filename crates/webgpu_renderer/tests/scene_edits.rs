//! The inspector's edits on a real adapter: a material's reach every part of it and no other, a light's reach its light,
//! alike in every mode, and a reset gives the first picture again.

use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec3, Vec4};
use kataglyphis_assets::edits::{LightValues, MaterialValues, SceneEdits};
use kataglyphis_webgpu_renderer::asset::skybox::CubemapFaces;
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::render::tracer::{RenderMode, TraceSettings};
use kataglyphis_webgpu_renderer::scene::{AlphaMode, CpuLight, CpuLightKind, Vertex};
use kataglyphis_webgpu_renderer::{
    CpuMaterial, CpuPrimitive, CpuScene, ForwardRenderer, GpuContext, OrbitCamera,
};

const W: u32 = 96;
const H: u32 = 64;
/// How far the raster and the traced modes' means over a card may lie apart: the paths' noise.
const ALIKE: f32 = 0.05;

/// The four pictures a scene has.
const MODES: [(RenderMode, RasterPath); 4] = [
    (RenderMode::Raster, RasterPath::Forward),
    (RenderMode::Raster, RasterPath::Deferred),
    (RenderMode::RayTraced, RasterPath::Forward),
    (RenderMode::PathTraced, RasterPath::Forward),
];

/// A quad from four counter-clockwise corners.
fn quad(corners: [Vec3; 4], material: CpuMaterial) -> CpuPrimitive {
    let across = corners[1] - corners[0];
    let normal = across.cross(corners[2] - corners[0]).normalize();
    let vertex = |corner: &Vec3| Vertex {
        position: corner.to_array(),
        normal: normal.to_array(),
        uv: [0.0; 2],
        tangent: [1.0, 0.0, 0.0, 1.0],
        joints: [0.0; 4],
        weights: [0.0; 4],
        color: [1.0; 4],
        uv1: [0.0; 2],
    };
    CpuPrimitive {
        vertices: corners.iter().map(vertex).collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material,
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

/// A card in the plane z = 0 round (`x`, 0).
fn card(x: f32, name: &str) -> CpuPrimitive {
    let corner = |dx: f32, dy: f32| Vec3::new(x + dx, dy, 0.0);
    let corners = [
        corner(-0.8, -0.8),
        corner(0.8, -0.8),
        corner(0.8, 0.8),
        corner(-0.8, 0.8),
    ];
    let material = CpuMaterial {
        name: name.into(),
        base_color: [0.8, 0.8, 0.8, 1.0],
        metallic_factor: 1.0,
        roughness_factor: 0.8,
        ..CpuMaterial::default()
    };
    quad(corners, material)
}

/// A bulb before the card at `x`, whose light ends short of the cards beside it.
fn bulb(x: f32) -> CpuLight {
    CpuLight {
        kind: CpuLightKind::Point,
        color: [1.0, 0.9, 0.8],
        intensity: 4.0,
        range: 1.7,
        position: [x, 0.0, 1.0],
        direction: [0.0, -1.0, 0.0],
        node: None,
    }
}

/// Two cards of one paint with one of another between them, each with a bulb of its own: nothing sees anything else.
fn cards() -> CpuScene {
    CpuScene {
        primitives: vec![card(-2.0, "paint"), card(0.0, "other"), card(2.0, "paint")],
        lights: vec![bulb(-2.0), bulb(0.0), bulb(2.0)],
        ..CpuScene::default()
    }
}

struct Rig {
    gpu: GpuContext,
    renderer: ForwardRenderer,
    camera: OrbitCamera,
}

impl Rig {
    /// The scene lit by its punctual lights alone; `edits` are there before the traced scene is built.
    fn new(scene: &CpuScene, camera: OrbitCamera, edits: SceneEdits) -> Option<Self> {
        let gpu = GpuContext::headless_or_skip()?;
        let mut renderer = ForwardRenderer::new(&gpu, W, H);
        renderer.upload_scene(&gpu, scene);
        renderer.set_trace_source(Arc::new(scene.clone()));
        renderer.scene_edits = edits;
        renderer.bloom_strength = 0.0;
        renderer.ssao_strength = 0.0;
        renderer.light_color_intensity.w = 0.0;
        renderer.light_dir_ambient.w = 0.0;
        renderer.trace_settings = TraceSettings {
            samples_per_pixel: 16,
            max_bounces: 2,
            ..TraceSettings::default()
        };
        let mut rig = Self {
            gpu,
            renderer,
            camera,
        };
        // An edit made before the build, as one while it runs, has to outlast it.
        rig.radiance(MODES[0]);
        let tracer = rig.renderer.tracer_mut();
        let built = tracer.finish_build(&rig.gpu, Duration::from_secs(120));
        assert!(built, "{:?}", rig.renderer.trace_status());
        Some(rig)
    }

    fn head_on(scene: &CpuScene, edits: SceneEdits) -> Option<Self> {
        let camera = OrbitCamera {
            target: Vec3::ZERO,
            radius: 6.0,
            yaw_deg: 90.0,
            pitch_deg: 0.0,
            ..OrbitCamera::default()
        };
        Self::new(scene, camera, edits)
    }

    /// The HDR picture after two frames, the path tracer's as the mean of both.
    fn radiance(&mut self, (mode, path): (RenderMode, RasterPath)) -> Vec<Vec3> {
        self.renderer.render_mode = mode;
        self.renderer.raster_path = path;
        for _ in 0..2 {
            self.renderer
                .render_to_pixels(&self.gpu, W, H, &self.camera)
                .expect("renders");
        }
        let bits = self.renderer.read_hdr_target(&self.gpu);
        let bits = bits.expect("reads back");
        let texels = bits.as_chunks::<4>().0.iter();
        texels
            .map(|&[r, g, b, _]| Vec3::new(half_to_f32(r), half_to_f32(g), half_to_f32(b)))
            .collect()
    }

    /// Every mode's picture; the path tracer's mean starts anew for each call.
    fn pictures(&mut self) -> Vec<Vec<Vec3>> {
        let pictures = MODES.map(|mode| {
            self.renderer.reset_accumulation();
            let picture = self.radiance(mode);
            assert_eq!(self.renderer.drawn_mode(), mode.0);
            picture
        });
        pictures.to_vec()
    }

    /// The pixels whose ray meets the plane that `keep` keeps, by where it does.
    fn pixels_on(&self, normal: Vec3, keep: impl Fn(Vec3) -> bool) -> Vec<usize> {
        let inverse = self.camera.view_projection(W as f32 / H as f32).inverse();
        let kept = (0..W * H).filter(|i| {
            let (x, y) = ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
            let (x, y) = (x / W as f32 * 2.0 - 1.0, 1.0 - y / H as f32 * 2.0);
            let near = inverse.project_point3(Vec3::new(x, y, 1.0));
            let far = inverse.project_point3(Vec3::new(x, y, 0.5));
            let along = far - near;
            keep(near - along * near.dot(normal) / along.dot(normal))
        });
        kept.map(|i| i as usize).collect()
    }

    /// The pixels well within each card.
    fn on_cards(&self) -> [Vec<usize>; 3] {
        [-2.0, 0.0, 2.0].map(|x| {
            let pixels = self.pixels_on(Vec3::Z, |p| (p.x - x).abs() < 0.6 && p.y.abs() < 0.6);
            assert!(pixels.len() > 40, "{} pixels", pixels.len());
            pixels
        })
    }

    fn edit_material(&mut self, change: impl Fn(&mut MaterialValues)) {
        let scene = self.renderer.editable_scene().clone();
        let mut values = scene.materials[0].file;
        change(&mut values);
        self.renderer.scene_edits.set_material(&scene, 0, &values);
    }

    fn edit_light(&mut self, index: usize, change: impl Fn(&mut LightValues)) {
        let scene = self.renderer.editable_scene().clone();
        let mut values = scene.lights[index].file;
        change(&mut values);
        self.renderer.scene_edits.set_light(&scene, index, &values);
    }
}

fn mean(picture: &[Vec3], pixels: &[usize]) -> f32 {
    let sum: f32 = pixels.iter().map(|&i| picture[i].element_sum()).sum();
    sum / (3 * pixels.len()) as f32
}

fn alike(a: f32, b: f32) -> bool {
    (a / b - 1.0).abs() < ALIKE
}

#[test]
fn an_edited_roughness_changes_every_part_of_its_material_and_no_other_in_every_mode() {
    let Some(mut rig) = Rig::head_on(&cards(), SceneEdits::default()) else {
        return;
    };
    let cards = rig.on_cards();
    let first = rig.pictures();
    rig.edit_material(|values| values.roughness = 0.4);
    let edited = rig.pictures();
    let raster = [mean(&first[0], &cards[0]), mean(&edited[0], &cards[0])];
    assert!((raster[1] / raster[0] - 1.0).abs() > 0.2, "{raster:?}");
    for (index, mode) in MODES.iter().enumerate() {
        let (before, after) = (&first[index], &edited[index]);
        for paint in [&cards[0], &cards[2]] {
            let means = [mean(before, paint), mean(after, paint)];
            let same = means.iter().zip(raster).all(|(&a, b)| alike(a, b));
            assert!(same, "{mode:?}: {means:?}, the raster has {raster:?}");
        }
        for &pixel in &cards[1] {
            assert_eq!(before[pixel], after[pixel], "{mode:?}: the other card");
        }
    }
    // As the editor's Reset does.
    rig.renderer.scene_edits.reset_material(0);
    let reset = rig.pictures();
    for (index, mode) in MODES.iter().enumerate() {
        assert!(reset[index] == first[index], "{mode:?} is not as it was");
    }
}

/// Glass made in the editor needs the kernels that look behind it, which an opaque scene does without.
#[test]
fn an_edit_to_glass_picks_the_kernels_for_it() {
    let Some(mut rig) = Rig::head_on(&cards(), SceneEdits::default()) else {
        return;
    };
    let traced = MODES[2];
    rig.radiance(traced);
    assert_eq!(rig.renderer.traced_kernel_compiled(traced.0), [true, false]);
    rig.edit_material(|values| values.layers.transmission = 1.0);
    rig.radiance(traced);
    assert_eq!(rig.renderer.traced_kernel_compiled(traced.0), [true; 2]);
}

/// An edit that stands when the traced scene is built is in it, as one made after it.
#[test]
fn a_traced_scene_built_after_an_edit_holds_it() {
    let Some(mut late) = Rig::head_on(&cards(), SceneEdits::default()) else {
        return;
    };
    late.edit_material(|values| {
        values.base_color = [0.1, 0.6, 0.2, 1.0];
        values.emissive = [0.0, 0.0, 0.5];
    });
    let expected = late.pictures();
    let edits = late.renderer.scene_edits.clone();
    let mut early = Rig::head_on(&cards(), edits).expect("the adapter is there");
    let pictures = early.pictures();
    for (index, mode) in MODES.iter().enumerate() {
        assert!(pictures[index] == expected[index], "{mode:?}");
        let card = &late.on_cards()[0];
        let blue: f32 = card.iter().map(|&i| expected[index][i].z).sum();
        let blue = blue / card.len() as f32;
        assert!(blue > 0.5, "{mode:?}: it glows, {blue}");
    }
}

#[test]
fn a_lights_edited_intensity_scales_its_own_light_in_every_mode() {
    let Some(mut rig) = Rig::head_on(&cards(), SceneEdits::default()) else {
        return;
    };
    let cards = rig.on_cards();
    let first = rig.pictures();
    rig.edit_light(0, |values| values.intensity *= 0.5);
    let edited = rig.pictures();
    for (index, mode) in MODES.iter().enumerate() {
        let (before, after) = (&first[index], &edited[index]);
        assert!(mean(before, &cards[0]) > 0.05, "{mode:?}: it is lit");
        let share = mean(after, &cards[0]) / mean(before, &cards[0]);
        assert!((share - 0.5).abs() < 0.005, "{mode:?}: {share}");
        for &pixel in cards[1].iter().chain(&cards[2]) {
            assert_eq!(before[pixel], after[pixel], "{mode:?}: another's light");
        }
    }
    rig.renderer.scene_edits.reset_light(0);
    let reset = rig.pictures();
    for (index, mode) in MODES.iter().enumerate() {
        assert!(reset[index] == first[index], "{mode:?} is not as it was");
    }
}

/// A longer range reaches tiles that had no light, and the shadow cube reaches as far: behind the wall it stays dark.
#[test]
fn a_longer_range_reaches_the_ground_beyond_and_the_shadows_go_with_it() {
    let ground = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    let corners = [
        ground(-8.0, -8.0),
        ground(-8.0, 8.0),
        ground(8.0, 8.0),
        ground(8.0, -8.0),
    ];
    let floor = CpuMaterial {
        metallic_factor: 0.0,
        ..CpuMaterial::default()
    };
    let wall = [
        ground(2.0, -3.0),
        ground(2.0, 3.0),
        ground(2.0, 3.0) + Vec3::Y,
        ground(2.0, -3.0) + Vec3::Y,
    ];
    let both_sides = CpuMaterial {
        double_sided: true,
        ..floor.clone()
    };
    let lamp = CpuLight {
        intensity: 40.0,
        range: 1.8,
        position: [0.0, 1.5, 0.0],
        ..bulb(0.0)
    };
    let scene = CpuScene {
        primitives: vec![quad(corners, floor), quad(wall, both_sides)],
        lights: vec![lamp],
        ..CpuScene::default()
    };
    let above = OrbitCamera {
        target: Vec3::ZERO,
        radius: 14.0,
        yaw_deg: 90.0,
        pitch_deg: 80.0,
        ..OrbitCamera::default()
    };
    let Some(mut rig) = Rig::new(&scene, above, SceneEdits::default()) else {
        return;
    };
    let strip = |from: f32, to: f32| {
        move |p: Vec3| p.z.abs() < 1.0 && (from..to).contains(&p.x) && p.is_finite()
    };
    let open = rig.pixels_on(Vec3::Y, strip(-4.5, -3.0));
    let behind = rig.pixels_on(Vec3::Y, strip(3.0, 4.5));
    assert!(open.len() > 20 && behind.len() > 20);
    for picture in rig.pictures() {
        assert_eq!(mean(&picture, &open), 0.0, "out of the file's range");
    }
    rig.edit_light(0, |values| values.range = 50.0);
    let pictures = rig.pictures();
    let raster = mean(&pictures[0], &open);
    assert!(raster > 0.1, "{raster}");
    for (picture, mode) in pictures.iter().zip(MODES) {
        let lit = mean(picture, &open);
        // The path tracer adds what the wall sends back.
        let near = (lit / raster - 1.0).abs() < 0.1;
        assert!(near, "{mode:?}: {lit}, the raster has {raster}");
        let shade = mean(picture, &behind);
        assert!(shade < 0.1 * raster, "{mode:?}: {shade} behind the wall");
    }
}

#[test]
fn a_spots_wider_cone_lights_what_was_beside_it_in_every_mode() {
    let spot = CpuLight {
        kind: CpuLightKind::Spot {
            cos_inner: 5.0_f32.to_radians().cos(),
            cos_outer: 10.0_f32.to_radians().cos(),
        },
        direction: [0.0, 0.0, -1.0],
        ..bulb(0.0)
    };
    let scene = CpuScene {
        lights: vec![spot],
        ..cards()
    };
    let Some(mut rig) = Rig::head_on(&scene, SceneEdits::default()) else {
        return;
    };
    // 20 degrees off the axis, one away from the light.
    let beside = rig.pixels_on(Vec3::Z, |p| p.y.abs() < 0.2 && (0.3..0.45).contains(&p.x));
    assert!(beside.len() >= 4);
    for picture in rig.pictures() {
        assert_eq!(mean(&picture, &beside), 0.0);
    }
    rig.edit_light(0, |values| {
        values.inner_deg = 40.0;
        values.outer_deg = 60.0;
        values.color = [1.0, 0.0, 0.0];
    });
    let pictures = rig.pictures();
    let raster = mean(&pictures[0], &beside);
    assert!(raster > 0.01, "{raster}");
    for (picture, mode) in pictures.iter().zip(MODES) {
        let lit = mean(picture, &beside);
        assert!(
            alike(lit, raster),
            "{mode:?}: {lit}, the raster has {raster}"
        );
        let other: f32 = beside.iter().map(|&i| picture[i].y + picture[i].z).sum();
        assert_eq!(other, 0.0, "{mode:?}: the light is red now");
    }
}

#[test]
fn a_light_turned_off_leaves_its_card_dark_in_every_mode_and_comes_back() {
    let Some(mut rig) = Rig::head_on(&cards(), SceneEdits::default()) else {
        return;
    };
    let cards = rig.on_cards();
    let first = rig.pictures();
    rig.edit_light(0, |values| values.on = false);
    let off = rig.pictures();
    for (index, mode) in MODES.iter().enumerate() {
        assert!(mean(&first[index], &cards[0]) > 0.05, "{mode:?}: it is lit");
        assert_eq!(mean(&off[index], &cards[0]), 0.0, "{mode:?}");
        for &pixel in cards[1].iter().chain(&cards[2]) {
            let same = first[index][pixel] == off[index][pixel];
            assert!(same, "{mode:?}: another's light");
        }
    }
    rig.edit_light(0, |values| values.on = true);
    let on = rig.pictures();
    for (index, mode) in MODES.iter().enumerate() {
        assert!(on[index] == first[index], "{mode:?} is not as it was");
    }
}

/// Off is a radiance of 0 under every sky: the photo's ground and the computed sky take their light from the Sun too.
#[test]
fn a_sun_turned_off_is_one_without_radiance_under_every_sky_and_in_every_mode() {
    let Some(mut rig) = Rig::head_on(&cards(), SceneEdits::default()) else {
        return;
    };
    rig.renderer.light_dir_ambient = Vec4::new(0.2, 0.4, 0.9, 1.0);
    let photo = CubemapFaces {
        size: 8,
        rgba8: vec![90; 6 * 8 * 8 * 4],
    };
    for sky in ["procedural", "photo", "atmosphere"] {
        if sky == "photo" {
            rig.renderer.set_skybox(&rig.gpu, &photo);
        }
        rig.renderer.atmosphere.enabled = sky == "atmosphere";
        let mut pictures = |radiance: f32, on: bool| {
            rig.renderer.light_color_intensity.w = radiance;
            rig.renderer.scene_edits.set_sun_on(on);
            rig.pictures()
        };
        let (shining, off, none) = (
            pictures(3.0, true),
            pictures(3.0, false),
            pictures(0.0, true),
        );
        for (index, mode) in MODES.iter().enumerate() {
            assert!(shining[index] != off[index], "{sky}, {mode:?}: no sun");
            assert!(off[index] == none[index], "{sky}, {mode:?}: light is left");
        }
        rig.renderer.light_color_intensity.w = 3.0;
        assert_eq!(rig.renderer.sky_ground().x > 0.0, sky == "photo");
        rig.renderer.scene_edits.set_sun_on(false);
        assert_eq!(rig.renderer.sky_ground(), Vec3::ZERO, "{sky}");
    }
}

/// Raising the cutoff past the alpha and lowering the alpha below the cutoff cut the same card out.
#[test]
fn an_edited_cutoff_cuts_the_card_out_in_every_mode() {
    let mut scene = cards();
    for part in [0, 2] {
        let paint = &mut scene.primitives[part].material;
        paint.alpha_mode = AlphaMode::Mask(0.5);
        paint.base_color[3] = 0.6;
    }
    let Some(mut rig) = Rig::head_on(&scene, SceneEdits::default()) else {
        return;
    };
    let first = rig.pictures();
    rig.edit_material(|values| values.alpha_cutoff = 0.7);
    let cut = rig.pictures();
    rig.edit_material(|values| values.base_color[3] = 0.4);
    let faded = rig.pictures();
    rig.edit_material(|values| values.alpha_cutoff = 0.55);
    let kept = rig.pictures();
    for (index, mode) in MODES.iter().enumerate() {
        assert!(cut[index] != first[index], "{mode:?}: the card is there");
        assert!(cut[index] == faded[index], "{mode:?}: not as far as gone");
        assert!(kept[index] == first[index], "{mode:?}: it is cut too early");
    }
}
