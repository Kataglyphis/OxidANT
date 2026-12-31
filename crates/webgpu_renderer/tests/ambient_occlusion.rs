//! SSAO against the light rays cast from each point find. A white surface under a uniform environment of radiance 1
//! returns 1, so a pixel's radiance is its occlusion alone.

use std::f32::consts::TAU;
use std::sync::Arc;
use std::time::Duration;

use glam::{Mat4, Vec3};
use kataglyphis_webgpu_renderer::render::forward::RasterPath;
use kataglyphis_webgpu_renderer::render::ibl::half_to_f32;
use kataglyphis_webgpu_renderer::scene::{CpuMaterial, CpuPrimitive, CpuScene, Vertex};
use kataglyphis_webgpu_renderer::{
    EquirectImage, ForwardRenderer, GpuContext, OrbitCamera, SceneViewport,
};

const W: u32 = 320;
const H: u32 = 240;
/// The share of the radius over which an occluder fades out: `gtao.slang`'s `GTAO_FALLOFF`.
const FALLOFF: f32 = 0.615;

/// A parallelogram from `corner` along `u` and `v`, facing their cross product.
#[derive(Clone, Copy)]
struct Quad {
    corner: Vec3,
    u: Vec3,
    v: Vec3,
}

const FLOOR: Quad = Quad {
    corner: Vec3::new(-4.0, 0.0, 4.0),
    u: Vec3::new(8.0, 0.0, 0.0),
    v: Vec3::new(0.0, 0.0, -8.0),
};
const WALL: Quad = Quad {
    corner: Vec3::new(-4.0, 0.0, -1.0),
    u: Vec3::new(8.0, 0.0, 0.0),
    v: Vec3::new(0.0, 3.0, 0.0),
};
/// Two cards further from the wall and the floor than an occluder reaches: one before the corner they make, one before
/// the open wall.
const CARDS: [Quad; 2] = [
    Quad {
        corner: Vec3::new(0.05, 0.88, 1.0),
        u: Vec3::new(0.5, 0.0, 0.0),
        v: Vec3::new(0.0, 0.5, 0.0),
    },
    Quad {
        corner: Vec3::new(-0.9, 1.4, 0.2),
        u: Vec3::new(0.5, 0.0, 0.0),
        v: Vec3::new(0.0, 0.5, 0.0),
    },
];

impl Quad {
    fn normal(self) -> Vec3 {
        self.u.cross(self.v).normalize()
    }

    fn primitive(self) -> CpuPrimitive {
        let vertices = [
            self.corner,
            self.corner + self.u,
            self.corner + self.u + self.v,
            self.corner + self.v,
        ]
        .map(|position| Vertex {
            position: position.to_array(),
            normal: self.normal().to_array(),
            uv: [0.0; 2],
            tangent: self.u.normalize().extend(1.0).to_array(),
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
                metallic_factor: 0.0,
                roughness_factor: 1.0,
                ..CpuMaterial::default()
            },
            morph_targets: Vec::new(),
            morph_weights: Vec::new(),
        }
    }

    /// How far along `direction` a ray from `origin` meets the quad.
    fn hit(self, origin: Vec3, direction: Vec3) -> Option<f32> {
        let normal = self.normal();
        let t = (self.corner - origin).dot(normal) / direction.dot(normal);
        let at = origin + direction * t - self.corner;
        let (a, b) = (
            at.dot(self.u) / self.u.length_squared(),
            at.dot(self.v) / self.v.length_squared(),
        );
        let inside = (0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b);
        (t.is_finite() && t > 1e-4 && inside).then_some(t)
    }
}

/// The nearest quad a ray meets: its index and distance.
fn nearest(quads: &[Quad], origin: Vec3, direction: Vec3) -> Option<(usize, f32)> {
    quads
        .iter()
        .enumerate()
        .filter_map(|(index, quad)| Some((index, quad.hit(origin, direction)?)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// The cosine-weighted light left at `point` when an occluder counts by its distance as in the shader.
fn light_left(quads: &[Quad], point: Vec3, normal: Vec3, radius: f32) -> f32 {
    sky_left(quads, point, normal, radius, |_| 1.0)
}

/// How much of an occluder this far away counts.
fn counted(distance: f32, radius: f32) -> f32 {
    ((radius - distance) / (radius * FALLOFF)).clamp(0.0, 1.0)
}

/// [`light_left`] of a sky whose radiance `sky` gives by direction.
fn sky_left(
    quads: &[Quad],
    point: Vec3,
    normal: Vec3,
    radius: f32,
    sky: impl Fn(Vec3) -> f32,
) -> f32 {
    const SIDE: usize = 24;
    let (t, b) = normal.any_orthonormal_pair();
    let mut light = 0.0;
    for i in 0..SIDE * SIDE {
        let u = ((i % SIDE) as f32 + 0.5) / SIDE as f32;
        let angle = ((i / SIDE) as f32 + 0.5) / SIDE as f32 * TAU;
        let r = u.sqrt();
        let direction = t * (r * angle.cos()) + b * (r * angle.sin()) + normal * (1.0 - u).sqrt();
        let hidden = nearest(quads, point, direction).map_or(0.0, |hit| counted(hit.1, radius));
        light += (1.0 - hidden) * sky(direction);
    }
    light / (SIDE * SIDE) as f32
}

fn renderer_over(gpu: &GpuContext, quads: &[Quad]) -> ForwardRenderer {
    let mut renderer = ForwardRenderer::new(gpu, W, H);
    renderer.upload_scene(
        gpu,
        &CpuScene {
            primitives: quads.iter().map(|quad| quad.primitive()).collect(),
            ..CpuScene::default()
        },
    );
    renderer.set_environment(gpu, &EquirectImage::constant(64, 32, [1.0; 3]));
    renderer.light_color_intensity.w = 0.0;
    renderer.light_dir_ambient.w = 1.0;
    renderer.bloom_strength = 0.0;
    renderer.ssao_strength = 1.0;
    renderer
}

/// Every pixel's radiance and the surface behind it: its quad and point. The sky has none, nor a pixel the rasteriser
/// may have given to another surface: an edge runs through its centre or, with the forward path's samples, any of it.
fn frame(
    gpu: &GpuContext,
    renderer: &mut ForwardRenderer,
    camera: &OrbitCamera,
    quads: &[Quad],
) -> Vec<Option<(usize, Vec3, f32)>> {
    renderer
        .render_to_pixels(gpu, W, H, camera)
        .expect("renders");
    let hdr = renderer.read_hdr_target(gpu).expect("reads back");
    let to_world = camera.view_projection(W as f32 / H as f32).inverse();
    let about = match renderer.raster_path {
        RasterPath::Forward => 0.5,
        RasterPath::Deferred => 0.01,
    };
    hdr.as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .map(|(index, texel)| {
            let eye = camera.eye();
            let ray = |across: f32, down: f32| {
                let x = ((index as u32 % W) as f32 + across) / W as f32 * 2.0 - 1.0;
                let y = 1.0 - ((index as u32 / W) as f32 + down) / H as f32 * 2.0;
                (to_world.project_point3(Vec3::new(x, y, 0.5)) - eye).normalize()
            };
            let direction = ray(0.5, 0.5);
            let (quad, distance) = nearest(quads, eye, direction)?;
            let whole = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
                .into_iter()
                .map(|(x, y)| ray(0.5 + about * x, 0.5 + about * y))
                .all(|corner| nearest(quads, eye, corner).is_some_and(|hit| hit.0 == quad));
            whole.then(|| (quad, eye + direction * distance, half_to_f32(texel[0])))
        })
        .collect()
}

/// A flat floor hides none of its own sky, however flat the eye looks along it; no bias hides that it would.
#[test]
fn a_flat_floor_never_hides_itself() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let quads = [FLOOR];
    let mut renderer = renderer_over(&gpu, &quads);
    for path in RasterPath::ALL {
        renderer.raster_path = path;
        for pitch_deg in [2.0, 8.0, 40.0] {
            let camera = OrbitCamera {
                radius: 3.0,
                yaw_deg: 37.0,
                pitch_deg,
                ..OrbitCamera::default()
            };
            let pixels = frame(&gpu, &mut renderer, &camera, &quads);
            let light: Vec<f32> = pixels.iter().flatten().map(|p| p.2).collect();
            let darkest = light.iter().copied().fold(f32::MAX, f32::min);
            eprintln!(
                "{path:?}, pitch {pitch_deg}: the darkest of {} floor pixels keeps {darkest:.4}",
                light.len()
            );
            assert!(light.len() > 2000, "the floor fills too little of the view");
            assert!(darkest > 0.999, "{path:?}, pitch {pitch_deg}: {darkest}");
        }
    }
}

/// A wire before a near wall has nothing over it: neither the wall behind it tilts its slope, nor does the wall's own
/// occlusion reach it where the wire passes between the half-size texels.
#[test]
fn a_wire_before_a_wall_keeps_its_light() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let camera = OrbitCamera {
        target: Vec3::new(0.0, 1.5, WALL.corner.z + 0.4),
        radius: 3.5,
        yaw_deg: 90.0,
        pitch_deg: 0.0,
        ..OrbitCamera::default()
    };
    let pixel = 2.0 * camera.radius * (0.5 * camera.fov_y_deg.to_radians()).tan() / H as f32;
    // Each width in pixels at four places between the texels.
    let widths = [0.7, 1.0, 1.5, 2.0, 3.0, 5.0];
    let wire = |index: usize| Quad {
        corner: Vec3::new(-1.7 + 0.143 * index as f32, 0.5, camera.target.z),
        u: Vec3::new(widths[index % widths.len()] * pixel, 0.0, 0.0),
        v: Vec3::new(0.0, 2.0, 0.0),
    };
    let quads: Vec<Quad> = std::iter::once(WALL).chain((0..24).map(wire)).collect();
    let mut renderer = renderer_over(&gpu, &quads);
    for path in RasterPath::ALL {
        renderer.raster_path = path;
        let pixels = frame(&gpu, &mut renderer, &camera, &quads);
        for (index, width) in widths.into_iter().enumerate() {
            let light: Vec<f32> = pixels
                .iter()
                .flatten()
                .filter(|p| p.0 > 0 && (p.0 - 1) % widths.len() == index)
                .map(|p| p.2)
                .collect();
            let darkest = light.iter().copied().fold(1.0, f32::min);
            eprintln!(
                "{path:?}, {width} pixels wide: the darkest of {} keeps {darkest:.4}",
                light.len()
            );
            // The forward path mixes every pixel of a narrower one with the wall.
            let seen = path == RasterPath::Deferred || width >= 2.0;
            assert!(!seen || light.len() > 100, "{path:?}, {width}: too few");
            assert!(darkest > 0.9, "{path:?}, {width} pixels wide: {darkest}");
        }
    }
}

/// Under a corner, the light left follows what rays find. The cards before it keep theirs to their last pixel and cast
/// no halo on the wall behind them.
#[test]
fn a_corner_darkens_as_rays_find_it_and_nothing_before_it_does() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let quads = [FLOOR, WALL, CARDS[0], CARDS[1]];
    let mut renderer = renderer_over(&gpu, &quads);
    let centred = OrbitCamera {
        target: Vec3::new(0.0, 0.4, -1.0),
        radius: 4.5,
        yaw_deg: 90.0,
        pitch_deg: 25.0,
        ..OrbitCamera::default()
    };
    // Docks shift the lens, which a depth's position and an occluder's direction must follow.
    let docked = OrbitCamera {
        viewport: SceneViewport {
            x0: 0.15,
            y0: 0.05,
            x1: 0.8,
            y1: 0.8,
        },
        ..centred
    };
    let grazing = OrbitCamera {
        yaw_deg: 60.0,
        pitch_deg: 8.0,
        ..centred
    };
    // The floor that hides the wall's light is a strip of a few pixels, which even steps leap over.
    let along_the_floor = OrbitCamera {
        target: Vec3::new(0.0, 0.05, -0.95),
        radius: 2.0,
        yaw_deg: 80.0,
        pitch_deg: 3.0,
        ..centred
    };
    for path in RasterPath::ALL {
        renderer.raster_path = path;
        for (name, camera) in [
            ("centred", &centred),
            ("docked", &docked),
            ("grazing", &grazing),
            ("along the floor", &along_the_floor),
        ] {
            for radius in [0.6_f32, 0.3] {
                renderer.ssao_radius = radius;
                let pixels = frame(&gpu, &mut renderer, camera, &quads);
                check(
                    &format!("{path:?}, {name}, radius {radius}"),
                    &pixels,
                    &quads,
                    radius,
                );
            }
        }
    }
}

/// The rays that take SSAO's place count an occluder by its distance as SSAO does, so 64 of them come to what
/// [`light_left`] finds. C++ `TracedAoLeavesACornerTheLightThatRaysFind`.
#[test]
fn traced_occlusion_leaves_a_corner_the_light_that_rays_find() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let quads = [FLOOR, WALL, CARDS[0], CARDS[1]];
    let mut renderer = renderer_over(&gpu, &quads);
    renderer.set_trace_source(Arc::new(CpuScene {
        primitives: quads.iter().map(|quad| quad.primitive()).collect(),
        ..CpuScene::default()
    }));
    let built = renderer
        .tracer_mut()
        .finish_build(&gpu, Duration::from_secs(120));
    assert!(built, "{:?}", renderer.trace_status());
    renderer.raster_path = RasterPath::Deferred;
    renderer.traced_occlusion.ambient = true;
    let centred = OrbitCamera {
        target: Vec3::new(0.0, 0.4, -1.0),
        radius: 4.5,
        yaw_deg: 90.0,
        pitch_deg: 25.0,
        ..OrbitCamera::default()
    };
    let docked = OrbitCamera {
        viewport: SceneViewport {
            x0: 0.15,
            y0: 0.05,
            x1: 0.8,
            y1: 0.8,
        },
        ..centred
    };
    for (name, camera) in [("centred", &centred), ("docked", &docked)] {
        for radius in [0.6_f32, 0.3] {
            renderer.ssao_radius = radius;
            for _ in 0..63 {
                renderer
                    .render_to_pixels(&gpu, W, H, camera)
                    .expect("renders");
            }
            let pixels = frame(&gpu, &mut renderer, camera, &quads);
            assert!(renderer.traced_shares().sky);
            check(
                &format!("traced, {name}, radius {radius}"),
                &pixels,
                &quads,
                radius,
            );
        }
    }
}

/// The six faces of the box from `low` to `high`, each facing out.
fn block(low: Vec3, high: Vec3) -> [Quad; 6] {
    let size = high - low;
    let (x, y, z) = (size.x * Vec3::X, size.y * Vec3::Y, size.z * Vec3::Z);
    [
        (low + z, x, y),
        (high - y - z, -x, y),
        (low + y + z, x, -z),
        (low, x, z),
        (low + x + z, -z, y),
        (low, z, y),
    ]
    .map(|(corner, u, v)| Quad { corner, u, v })
}

/// The image shows only the front of what hangs over a floor. A body's hidden faces shade the floor behind it, as rays
/// find, also where the eye looks deep under it; a bar has next to none, and must cast no broad shade.
#[test]
fn a_low_body_shades_the_floor_behind_its_front_and_a_bar_hardly_does() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let body = (Vec3::new(-1.2, 0.15, -2.0), Vec3::new(1.2, 1.2, -0.6));
    let bar = (Vec3::new(-3.0, 0.15, -0.65), Vec3::new(3.0, 0.2, -0.6));
    for (name, (low, high)) in [("a body", body), ("a bar", bar)] {
        let quads: Vec<Quad> = std::iter::once(FLOOR).chain(block(low, high)).collect();
        let mut renderer = renderer_over(&gpu, &quads);
        renderer.ssao_radius = BODY_RADIUS;
        for path in RasterPath::ALL {
            renderer.raster_path = path;
            for pitch_deg in [20.0, 8.0] {
                let camera = OrbitCamera {
                    target: Vec3::new(0.0, 0.1, -0.7),
                    radius: 4.5,
                    yaw_deg: 90.0,
                    pitch_deg,
                    ..OrbitCamera::default()
                };
                let pixels = frame(&gpu, &mut renderer, &camera, &quads);
                let floor = pixels.iter().flatten().filter(|p| p.0 == 0).step_by(3);
                let lit: Vec<(Vec3, f32, f32)> = floor
                    .map(|&(_, p, light)| (p, light, light_left(&quads, p, Vec3::Y, BODY_RADIUS)))
                    .collect();
                check_body(
                    &format!("{path:?}, {name} from {pitch_deg}"),
                    &lit,
                    (low, high),
                );
            }
        }
    }
}

const BODY_RADIUS: f32 = 0.6;

/// Floor points as (point, light, light by rays): near the body from `low` to `high` they agree, deep under it no patch
/// is lit, and the floor that nothing shades keeps its light.
fn check_body(name: &str, lit: &[(Vec3, f32, f32)], (low, high): (Vec3, Vec3)) {
    let near = |p: Vec3| p.distance(p.clamp(low, high)) < 0.8 * BODY_RADIUS;
    let off: Vec<f32> = lit
        .iter()
        .filter(|p| near(p.0))
        .map(|p| p.1 - p.2)
        .collect();
    let count = off.len() as f32;
    let mean = off.iter().sum::<f32>() / count;
    let rms = (off.iter().map(|off| off * off).sum::<f32>() / count).sqrt();
    let deep = lit.iter().filter(|p| p.2 < 0.25);
    let brightest = deep.clone().map(|p| p.1).fold(0.0, f32::max);
    let open: Vec<f32> = lit.iter().filter(|p| p.2 > 0.999).map(|p| p.1).collect();
    let kept = open.iter().sum::<f32>() / open.len() as f32;
    eprintln!(
        "{name}: {count} points stray {rms:.4} (rms), {mean:+.4} (mean); the brightest of {} deep under it \
         {brightest:.4}; {} open ones keep {kept:.4}",
        deep.count(),
        open.len()
    );
    assert!(count > 200.0 && open.len() > 200, "{name}: too few points");
    assert!(rms < 0.16, "{name}: rms {rms}");
    assert!(brightest < 0.6, "{name}: a lit patch under it, {brightest}");
    assert!(kept > 0.97, "{name}: open floor keeps {kept}");
}

fn check(name: &str, pixels: &[Option<(usize, Vec3, f32)>], quads: &[Quad], radius: f32) {
    let card = pixels.iter().flatten().filter(|p| p.0 >= 2);
    let card_darkest = card.clone().map(|p| p.2).fold(f32::MAX, f32::min);
    // The blur carries the corner's darkness a few pixels past the radius.
    let open = pixels
        .iter()
        .flatten()
        .filter(|(quad, p, _)| *quad < 2 && p.y.max(p.z + 1.0) > radius * 1.25);
    let open_darkest = open.clone().map(|p| p.2).fold(f32::MAX, f32::min);

    let near = |p: Vec3| p.y.max(p.z + 1.0) < radius * 0.9;
    let (mut squares, mut sum, mut worst, mut count) = (0.0, 0.0, 0.0_f32, 0);
    for (index, pixel) in pixels.iter().enumerate() {
        let Some((quad, point, light)) = *pixel else {
            continue;
        };
        if quad >= 2 || !near(point) || index % 5 != 0 {
            continue;
        }
        let expected = light_left(quads, point, quads[quad].normal(), radius);
        let off = light - expected;
        squares += off * off;
        sum += off;
        worst = worst.max(off.abs());
        count += 1;
    }
    let (rms, bias) = ((squares / count as f32).sqrt(), sum / count as f32);
    eprintln!(
        "{name}: the corner's {count} points stray {rms:.4} (rms), {bias:+.4} (mean), {worst:.4} (worst); darkest of \
         the open {} {open_darkest:.4}, of the cards' {} {card_darkest:.4}",
        open.count(),
        card.count(),
    );
    assert!(count > 200, "{name}: too few points in the corner");
    assert!(card_darkest > 0.95, "{name}: a card kept {card_darkest}");
    assert!(
        open_darkest > 0.95,
        "{name}: open ground kept {open_darkest}"
    );
    assert!(rms < 0.08, "{name}: rms {rms}");
    assert!(bias.abs() < 0.035, "{name}: mean {bias}");
}

/// The sun stands behind the wall: the depth alone darkens the floor at its foot, as
/// far out as a ray of the walk's length meets it, and nothing beyond.
#[test]
fn contact_shadows_darken_the_floor_at_a_walls_foot_and_no_further() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    const REACH: f32 = 0.6;
    let quads = [FLOOR, WALL];
    let sun = Vec3::new(0.0, 1.0, -1.0).normalize();
    let mut renderer = renderer_over(&gpu, &quads);
    renderer.ssao_strength = 0.0;
    renderer.light_dir_ambient = sun.extend(0.1);
    renderer.light_color_intensity.w = 3.0;
    renderer.shadows.strength = 1.0;
    let camera = OrbitCamera {
        target: Vec3::new(0.0, 0.2, -0.6),
        radius: 9.0,
        yaw_deg: 90.0,
        pitch_deg: 35.0,
        fov_y_deg: 15.0,
        ..OrbitCamera::default()
    };
    // The maps end before the wall, so the depth alone can shadow the floor.
    renderer.shadows.distance = 5.0;
    for path in RasterPath::ALL {
        renderer.raster_path = path;
        renderer.shadows.contact = 0.0;
        let open = frame(&gpu, &mut renderer, &camera, &quads);
        renderer.shadows.contact = REACH;
        let shadowed = frame(&gpu, &mut renderer, &camera, &quads);
        renderer.light_color_intensity.w = 0.0;
        let sunless = frame(&gpu, &mut renderer, &camera, &quads);
        renderer.light_color_intensity.w = 3.0;
        let (mut near, mut far) = ((0, 0.0f32), (0, 1.0f32));
        for ((open, shadowed), sunless) in open.iter().zip(&shadowed).zip(&sunless) {
            let (Some((0, at, before)), Some((_, _, after)), Some((_, _, sky))) =
                (open, shadowed, sunless)
            else {
                continue;
            };
            // Of the sun alone; the sky's light is no contact shadow's to take.
            let kept = (after - sky) / (before - sky);
            // The share of the walk after which its ray crosses the wall.
            let crossing = (at.z - WALL.corner.z) / sun.z.abs() / REACH;
            if (0.1..0.5).contains(&crossing) {
                near = (near.0 + 1, near.1.max(kept));
            } else if crossing > 1.15 {
                far = (far.0 + 1, far.1.min(kept));
            }
        }
        eprintln!("{path:?}: the lightest of {} near pixels keeps {:.3}, the darkest of {} far ones {:.3}", near.0, near.1, far.0, far.1);
        assert!(near.0 > 300 && far.0 > 300, "{path:?}: too few pixels");
        assert!(
            near.1 < 0.05,
            "{path:?}: {} of the sun at the wall's foot",
            near.1
        );
        assert!(far.1 > 0.995, "{path:?}: {} of the sun in the open", far.1);
    }
}

/// Two skies as bright on average, one brighter towards +Z, which the wall leaves open, one behind the wall.
fn slanted(towards_z: f32) -> impl Fn(Vec3) -> f32 {
    move |direction| 1.0 + towards_z * direction.z
}

fn environment(sky: impl Fn(Vec3) -> f32) -> EquirectImage {
    let (width, height) = (128_u32, 64_u32);
    let texels = (0..width * height).flat_map(|index| {
        let latitude = (0.5 - ((index / width) as f32 + 0.5) / height as f32) * TAU / 2.0;
        let longitude = (((index % width) as f32 + 0.5) / width as f32 - 0.5) * TAU;
        let (x, z) = (longitude.cos(), longitude.sin());
        let light = sky(Vec3::new(
            latitude.cos() * x,
            latitude.sin(),
            latitude.cos() * z,
        ));
        [light, light, light, 1.0]
    });
    EquirectImage::new(width, height, texels.collect()).expect("the sky's size")
}

/// How far `found` strays from `expected`: root mean square and mean.
fn strayed(pairs: &[(f32, f32)]) -> (f32, f32) {
    let count = pairs.len() as f32;
    let squares: f32 = pairs.iter().map(|(a, b)| (a - b) * (a - b)).sum();
    let sum: f32 = pairs.iter().map(|(a, b)| a - b).sum();
    ((squares / count).sqrt(), sum / count)
}

/// At a wall's foot the light comes from the open side: from a sky bright there the floor and the wall keep more, from
/// one bright behind the wall less. Bent normals find both as rays do, and the normal alone neither.
#[test]
fn bent_normals_take_the_light_from_where_the_sky_is_open() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    const RADIUS: f32 = 0.6;
    let quads = [FLOOR, WALL];
    let mut renderer = renderer_over(&gpu, &quads);
    renderer.ssao_radius = RADIUS;
    let camera = OrbitCamera {
        target: Vec3::new(0.0, 0.3, -1.0),
        radius: 3.0,
        yaw_deg: 75.0,
        pitch_deg: 30.0,
        ..OrbitCamera::default()
    };
    for towards_z in [0.9, -0.9] {
        renderer.set_environment(&gpu, &environment(slanted(towards_z)));
        for path in RasterPath::ALL {
            renderer.raster_path = path;
            let [plain, bent] = [false, true].map(|bent| {
                renderer.bent_normals = bent;
                let pixels = frame(&gpu, &mut renderer, &camera, &quads);
                let near = pixels.iter().flatten().filter(|(_, p, _)| {
                    p.y.max(p.z + 1.0) < 0.5 * RADIUS && p.y.max(p.z + 1.0) > 0.03
                });
                let pairs: Vec<(f32, f32)> = near
                    .step_by(3)
                    .map(|&(quad, point, light)| {
                        let normal = quads[quad].normal();
                        let sky = slanted(towards_z);
                        (light, sky_left(&quads, point, normal, RADIUS, sky))
                    })
                    .collect();
                assert!(pairs.len() > 500, "too few points in the corner");
                strayed(&pairs)
            });
            eprintln!(
                "{path:?}, a sky slanted by {towards_z}: off (rms, mean) {plain:.4?}, bent {bent:.4?}"
            );
            assert!(
                bent.0 < 0.5 * plain.0,
                "{path:?}, {towards_z}: {bent:?} against {plain:?}"
            );
            assert!(bent.1.abs() < 0.05, "{path:?}, {towards_z}: {bent:?}");
        }
    }
}

/// Under an even sky the bent light is what the occlusion alone leaves, so the corner still darkens as rays find it.
/// With SSAO at 0 the switch changes no bit.
#[test]
fn bent_normals_leave_an_even_sky_and_a_frame_without_ssao_alone() {
    let Some(gpu) = GpuContext::headless_or_skip() else {
        return;
    };
    let quads = [FLOOR, WALL, CARDS[0], CARDS[1]];
    let mut renderer = renderer_over(&gpu, &quads);
    let camera = OrbitCamera {
        target: Vec3::new(0.0, 0.4, -1.0),
        radius: 4.5,
        yaw_deg: 90.0,
        pitch_deg: 25.0,
        ..OrbitCamera::default()
    };
    for path in RasterPath::ALL {
        renderer.raster_path = path;
        renderer.ssao_strength = 1.0;
        renderer.bent_normals = true;
        let pixels = frame(&gpu, &mut renderer, &camera, &quads);
        check(&format!("{path:?}, bent"), &pixels, &quads, 0.6);
        renderer.ssao_strength = 0.0;
        let [off, on] = [false, true].map(|bent| {
            renderer.bent_normals = bent;
            frame(&gpu, &mut renderer, &camera, &quads);
            renderer.read_hdr_target(&gpu).expect("reads back")
        });
        assert_eq!(off, on, "{path:?}: a frame without SSAO shows its switch");
    }
}
