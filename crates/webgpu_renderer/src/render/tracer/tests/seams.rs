//! Rays aimed at the edges and corners that triangles share: a closed surface lets none of them through.

use std::sync::Arc;

use glam::{DVec3, Mat4, Quat, Vec3};

use super::scenes::{build, primitive, vertex};
use super::Rng;
use crate::context::GpuContext;
use crate::render::tracer::build::{TraceBuildOptions, TraceSceneBuilder};
use crate::render::tracer::debug::TraceDebugPass;
use crate::render::tracer::gpu::TraceGpuScene;
use crate::render::tracer::query::{TraceRay, FAR};
use crate::render::tracer::scene::TraceScene;
use crate::scene::{CpuPrimitive, CpuScene};

/// `side` x `side` squares of two triangles each over [-1, 1]^2, every inner corner lifted by up to `relief`.
fn sheet(side: u32, relief: f32, transform: Mat4) -> CpuPrimitive {
    let mut rng = Rng::new(17);
    let row = side + 1;
    let corners = (0..row * row).map(|i| {
        let (x, y) = (i % row, i / row);
        let inner = x % side != 0 && y % side != 0;
        let lift = if inner { rng.next_f32() * relief } else { 0.0 };
        let at = |k: u32| k as f32 / side as f32 * 2.0 - 1.0;
        vertex(Vec3::new(at(x), at(y), lift), [0.0; 2])
    });
    let corners = corners.collect();
    let square = |i: u32| [i, i + 1, i + row + 1, i, i + row + 1, i + row];
    let indices = (0..side * row).filter(|i| i % row != side);
    primitive(corners, indices.flat_map(square).collect(), transform)
}

/// A sheet by itself lies in the world's space; one beside a copy of itself is an instance with a space of its own.
struct Stand {
    name: &'static str,
    scene: TraceScene,
    side: u32,
    corners: Vec<Vec3>,
    transform: Mat4,
}

fn stand(name: &'static str, side: u32, transform: Mat4, instanced: bool) -> Stand {
    // A sheet along the axes stays flat, so that its boxes meet in the seams and have no depth.
    let relief = if name.contains("flat") { 0.0 } else { 0.004 };
    let sheet = sheet(side, relief, Mat4::IDENTITY);
    let corners = sheet.vertices.iter().map(|v| Vec3::from(v.position));
    let corners = corners.collect();
    let scene = if instanced {
        let far = Mat4::from_translation(Vec3::new(0.0, 0.0, 9.0e4));
        let places = vec![vec![transform, far]];
        let cpu = CpuScene {
            primitives: vec![sheet],
            ..CpuScene::default()
        };
        TraceSceneBuilder::new(Arc::new(cpu), places, TraceBuildOptions::default())
            .run()
            .expect("finishes")
    } else {
        build(CpuScene {
            primitives: vec![CpuPrimitive { transform, ..sheet }],
            ..CpuScene::default()
        })
    };
    assert_eq!(scene.instances.len(), 1 + usize::from(instanced), "{name}");
    Stand {
        name,
        scene,
        side,
        corners,
        transform,
    }
}

fn stands() -> Vec<Stand> {
    let turned = Mat4::from_rotation_translation(
        Quat::from_axis_angle(Vec3::new(0.3, 1.0, -0.2).normalize(), 0.7),
        Vec3::new(0.4, -0.3, 1.1),
    );
    let mirrored = turned * Mat4::from_scale(Vec3::new(-1.7, 0.6, 2.3));
    let far = Mat4::from_translation(Vec3::new(3100.0, -870.0, 5400.0)) * turned;
    let aside = Mat4::from_translation(Vec3::new(17.3, -41.1, 9.7));
    let stretched = aside * Mat4::from_scale(Vec3::new(13.0, 0.7, 1.0));
    vec![
        stand("quad", 1, Mat4::IDENTITY, false),
        stand("turned quad", 1, turned, false),
        stand("flat sheet", 96, Mat4::IDENTITY, false),
        stand("flat sheet beside the axes", 96, aside, false),
        stand("flat instance", 96, stretched, true),
        stand("fine sheet", 96, turned, false),
        stand("mirrored instance", 96, mirrored, true),
        stand("far quad", 1, far, false),
        stand("far sheet", 96, far, false),
        stand("far instance", 96, far, true),
    ]
}

/// The ends of an edge that two triangles share: a square's diagonal, its lower side or its left one.
/// `inner` keeps the first end off the sheet's outline.
fn shared_edge(rng: &mut Rng, stand: &Stand, inner: bool) -> [DVec3; 2] {
    let mut below = |end: u32| (rng.next_f32() * end as f32) as u32;
    let row = stand.side + 1;
    let least = u32::from(inner);
    let mut place = || least + below(stand.side - least);
    let (x, y) = (place(), place());
    let kinds = 1 + u32::from(y > 0) + u32::from(x > 0);
    let first = y * row + x;
    let last = match below(kinds) {
        0 => first + row + 1,
        1 if y > 0 => first + 1,
        _ => first + row,
    };
    let to_world = stand.transform.as_dmat4();
    [first, last].map(|i| to_world.transform_point3(stand.corners[i as usize].as_dvec3()))
}

/// Rays from before the sheet: at any place of a shared edge, at its middle, or at the corner it ends in.
fn rays_at_shared_edges(stand: &Stand, count: usize) -> Vec<TraceRay> {
    let mut rng = Rng::new(53);
    let to_world = stand.transform;
    let eye = to_world.transform_point3(Vec3::new(0.31, -0.22, 3.7));
    (0..count)
        .map(|i| {
            let hub = i % 4 == 0 && stand.side > 1;
            let [a, b] = shared_edge(&mut rng, stand, hub);
            let along = match i % 4 {
                0 if hub => 0.0,
                1 => 0.5,
                _ => 0.02 + 0.96 * f64::from(rng.next_f32()),
            };
            let origin = if i % 2 == 0 {
                eye
            } else {
                to_world.transform_point3(rng.signed3() * 2.0 + Vec3::new(0.0, 0.0, 4.0))
            };
            let target = a + (b - a) * along;
            TraceRay {
                origin,
                tmin: 0.0,
                direction: (target - origin.as_dvec3()).as_vec3().normalize(),
                tmax: FAR,
            }
        })
        .collect()
}

/// A ray aimed at a seam meets the surface, on the GPU's walk and the CPU's, and once: glass there would cover twice.
#[test]
fn a_ray_at_a_seam_meets_the_surface_once() {
    let gpu = GpuContext::headless_or_skip();
    let pass = gpu.as_ref().map(|gpu| TraceDebugPass::new(&gpu.device));
    let mut leaks = Vec::new();
    for stand in stands() {
        let rays = rays_at_shared_edges(&stand, 60_000);
        let missed = |hits: Vec<bool>| hits.iter().filter(|hit| !**hit).count();
        let mut walks = vec![(
            "CPU",
            missed(rays.iter().map(|ray| stand.scene.trace_any(ray)).collect()),
        )];
        if let (Some(gpu), Some(pass)) = (&gpu, &pass) {
            let scene = TraceGpuScene::upload(gpu, &stand.scene).expect("uploads");
            let closest = pass.trace_closest(gpu, &scene, &rays).expect("traces");
            let closest = closest.iter().map(|hit| hit.is_hit()).collect();
            let any = pass.trace_any(gpu, &scene, &rays).expect("traces");
            walks.extend([("GPU closest", missed(closest)), ("GPU any", missed(any))]);
            let met = pass.count_surfaces(gpu, &scene, &rays).expect("traces");
            let twice = met.iter().filter(|met| **met > 1).count();
            eprintln!("SEAMS: {}: {twice} meet both sides", stand.name);
            if twice > 0 {
                leaks.push((stand.name, "GPU twice", twice));
            }
        }
        for (walk, missed) in walks {
            eprintln!(
                "SEAMS: {}, {walk}: {missed} of {} slip through",
                stand.name,
                rays.len()
            );
            if missed > 0 {
                leaks.push((stand.name, walk, missed));
            }
        }
    }
    assert_eq!(leaks, [], "rays slipped between triangles or met two");
}

/// What closes the seams does not widen the surface: a ray that passes its outline by a hair still passes it.
#[test]
fn a_ray_just_past_the_outline_meets_nothing() {
    let near = stands().into_iter().filter(|s| !s.name.contains("far"));
    for stand in near {
        let mut rng = Rng::new(91);
        let to_world = stand.transform;
        for i in 0..20_000 {
            let along = rng.next_f32() * 1.8 - 0.9;
            let past = if i % 4 < 2 { 1.0 + 1e-5 } else { -1.0 - 1e-5 };
            let target = if i % 2 == 0 {
                Vec3::new(along, past, 0.0)
            } else {
                Vec3::new(past, along, 0.0)
            };
            let origin = to_world.transform_point3(rng.signed3() + Vec3::new(0.0, 0.0, 4.0));
            let direction = (to_world.transform_point3(target) - origin).normalize();
            let ray = TraceRay {
                origin,
                tmin: 0.0,
                direction,
                tmax: FAR,
            };
            assert!(!stand.scene.trace_any(&ray), "{}: {ray:?}", stand.name);
        }
    }
}
