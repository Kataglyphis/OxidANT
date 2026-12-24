//! What a click meets, against every triangle tried one by one, in both renderers' forms of the same files.

use std::path::{Path, PathBuf};

use glam::{Mat4, Quat, Vec3};
use kataglyphis_assets::animator::Animator;
use kataglyphis_assets::bounds::compute_world_bounds;
use kataglyphis_assets::flat::load_flat;
use kataglyphis_assets::gltf_loader::{load_gltf, LoadOptions};
use kataglyphis_assets::pick::{FlatPicker, PickModel, PickPose, Picked};
use kataglyphis_assets::scene::{blend_morph_targets, CpuMaterial, CpuPrimitive, CpuScene, Vertex};
use kataglyphis_assets::skin::{joint_matrices, mirrors, skin_vertex};
use kataglyphis_render_core::ray::Ray;

fn asset(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/assets")
        .join(name)
}

/// A `side` by `side` grid of quads over [0, 1] in x and y at height `z`, its front up.
fn grid(side: u32, z: f32) -> CpuPrimitive {
    let row = side + 1;
    let at = |i: u32| i as f32 / side as f32;
    let vertices = (0..row * row).map(|i| Vertex {
        position: [at(i % row), at(i / row), z],
        ..bytemuck::Zeroable::zeroed()
    });
    let quads = (0..side * side).flat_map(|i| {
        let a = i / side * row + i % side;
        [a, a + 1, a + row, a + 1, a + row + 1, a + row]
    });
    CpuPrimitive {
        vertices: vertices.collect(),
        indices: quads.collect(),
        transform: Mat4::IDENTITY,
        node_index: None,
        skin_index: None,
        material: CpuMaterial::default(),
        morph_targets: Vec::new(),
        morph_weights: Vec::new(),
    }
}

fn model(primitives: Vec<CpuPrimitive>) -> PickModel {
    PickModel::of_scene(&CpuScene {
        primitives,
        ..CpuScene::default()
    })
}

fn at_rest(_: usize) -> PickPose {
    PickPose::default()
}

fn down(x: f32, y: f32) -> Ray {
    Ray {
        origin: Vec3::new(x, y, 5.0),
        toward: Vec3::NEG_Z,
    }
}

#[test]
fn the_nearest_front_is_picked_and_a_back_only_where_it_is_drawn() {
    let mut sheets = vec![grid(1, 0.0), grid(1, 1.0)];
    let below = Ray {
        origin: Vec3::new(0.3, 0.3, -5.0),
        toward: Vec3::Z,
    };
    let picked = |sheets: &[CpuPrimitive], ray: Ray| model(sheets.to_vec()).nearest(&ray, at_rest);
    let of = |part, distance| {
        let instance = 0;
        Some(Picked {
            part,
            instance,
            distance,
        })
    };
    assert_eq!(picked(&sheets, down(0.3, 0.3)), of(1, 4.0));
    assert_eq!(picked(&sheets, down(1.3, 0.3)), None, "beside both");
    assert_eq!(picked(&sheets, below), None, "nobody sees either back");
    sheets[1].material.double_sided = true;
    assert_eq!(picked(&sheets, below), of(1, 6.0));
}

#[test]
fn the_instance_under_the_pointer_is_named_and_a_mirrored_one_keeps_its_front() {
    let sheets = model(vec![grid(1, 0.0)]);
    let pose = |_| PickPose {
        instances: vec![
            Mat4::from_translation(Vec3::new(3.0, 0.0, 0.0)),
            Mat4::from_scale_rotation_translation(
                Vec3::new(-2.0, 2.0, 1.0),
                Quat::IDENTITY,
                Vec3::new(-1.0, 0.0, 1.0),
            ),
            Mat4::from_scale(Vec3::ZERO),
        ],
        ..PickPose::default()
    };
    let instance = |ray: Ray| sheets.nearest(&ray, pose).map(|p| (p.instance, p.distance));
    assert_eq!(instance(down(3.5, 0.5)), Some((0, 5.0)));
    assert_eq!(instance(down(-2.0, 1.5)), Some((1, 4.0)));
    assert_eq!(instance(down(0.5, 0.5)), None);
    let corners = sheets.corners(0, 1, &pose(0)).expect("it is drawn");
    assert_eq!(corners[0], Vec3::new(-1.0, 0.0, 1.0));
    assert!((corners[7] - Vec3::new(-3.0, 2.0, 1.0)).length() < 1e-5);
    assert_eq!(sheets.corners(0, 3, &pose(0)), None);
    assert_eq!(sheets.corners(1, 0, &pose(0)), None);
}

#[test]
fn a_vertex_that_is_nowhere_takes_only_its_own_triangles_along() {
    let mut sheet = grid(20, 0.0);
    sheet.vertices[0].position[1] = f32::NAN;
    let sheets = model(vec![
        sheet,
        CpuPrimitive {
            vertices: Vec::new(),
            ..grid(1, 9.0)
        },
    ]);
    assert_eq!(sheets.len(), 2);
    assert!(!sheets.is_empty());
    let picks = |x, y| sheets.nearest(&down(x, y), at_rest).map(|p| p.part);
    assert_eq!(picks(0.01, 0.01), None);
    assert_eq!(picks(0.51, 0.77), Some(0));
    assert_eq!(sheets.corners(1, 0, &PickPose::default()), None);
}

/// Every triangle of `scene` as `animator` poses it, with whether its back is drawn.
fn posed(scene: &CpuScene, animator: &Animator) -> Vec<(usize, [Vec3; 3], bool)> {
    let mut triangles = Vec::new();
    for (part, primitive) in scene.primitives.iter().enumerate() {
        let (own, joints) = placement(primitive, animator);
        let weights = animator.morph_weights(part);
        let vertices = blend_morph_targets(&primitive.vertices, &primitive.morph_targets, weights);
        let place =
            |&i: &u32| Vec3::from(skin_vertex(&vertices[i as usize], &joints, own).position);
        let loose = primitive.skin_index.is_some() || weights.iter().any(|&w| w != 0.0);
        let both = primitive.material.double_sided || loose;
        for corners in primitive.indices.as_chunks::<3>().0 {
            let [a, b, c] = corners.each_ref().map(place);
            // A mirroring transform turns the winding about.
            let corners = if mirrors(own) { [a, c, b] } else { [a, b, c] };
            triangles.push((part, corners, both));
        }
    }
    triangles
}

fn placement(primitive: &CpuPrimitive, animator: &Animator) -> (Mat4, Vec<Mat4>) {
    let skin = primitive.skin_index.map(|skin| &animator.skins()[skin]);
    let joints = skin.map_or_else(Vec::new, |skin| joint_matrices(skin, animator.world()));
    let node = primitive.node_index.filter(|_| skin.is_none());
    let own = node.map_or(primitive.transform, |node| animator.world()[node]);
    (own, joints)
}

fn slowly(triangles: &[(usize, [Vec3; 3], bool)], ray: &Ray) -> Option<(usize, f32)> {
    let mut found: Option<(usize, f32)> = None;
    for &(part, [a, b, c], both) in triangles {
        let edges = [b - a, c - a];
        let far = found.map_or(f32::INFINITY, |found| found.1);
        if both || edges[0].cross(edges[1]).dot(ray.toward) < 0.0 {
            let met = ray.meets_triangle(a, edges, 0.0, far);
            found = met.map(|distance| (part, distance)).or(found);
        }
    }
    found
}

/// Rays from around the scene into it, each at a place of its own.
fn rays(scene: &CpuScene) -> impl Iterator<Item = Ray> {
    let (low, high) = compute_world_bounds(scene).expect("the scene has a box");
    let (middle, reach) = (0.5 * (low + high), (high - low).length());
    (0..600).map(move |i| {
        let turn = |k: f32| (i as f32 * k).fract() - 0.5;
        let side = Quat::from_rotation_y(i as f32 * 2.4) * Quat::from_rotation_x(3.0 * turn(0.618));
        let aim = middle + 0.6 * reach * Vec3::new(turn(0.755), turn(0.57), turn(0.31));
        let origin = middle + side * Vec3::new(0.0, 0.0, 2.0 * reach);
        Ray {
            origin,
            toward: (aim - origin).normalize(),
        }
    })
}

/// Both pickers against [`slowly`] in the file's pose and, where it has a clip, in the middle of it.
fn agrees(name: &str, share_meshes: bool) {
    let scene = load_gltf(asset(name)).expect("the scene loads");
    let options = LoadOptions {
        share_meshes,
        ..LoadOptions::default()
    };
    let mut flat = load_flat(asset(name), &options).expect("the flat model loads");
    let (model, flat_picker) = (PickModel::of_scene(&scene), FlatPicker::new(&flat));
    let mut animator = Animator::for_scene(&scene);
    let length = animator.clips().first().map(|clip| clip.duration);
    let mut met = 0;
    for time in [None, length.map(|length| 0.4 * length)] {
        if let Some(time) = time {
            animator.pose(0, time.into());
            flat.rig.animator.pose(0, time.into());
        }
        let triangles = posed(&scene, &animator);
        let pose = |part: usize| {
            let (own, joints) = placement(&scene.primitives[part], &animator);
            PickPose {
                own,
                joints,
                weights: animator.morph_weights(part).to_vec(),
                instances: Vec::new(),
            }
        };
        for ray in rays(&scene) {
            let expected = slowly(&triangles, &ray);
            let picked = model.nearest(&ray, pose);
            let ranged = flat_picker.nearest(&ray, Mat4::IDENTITY, &flat.rig.animator);
            // A ray along an edge may meet either side of it.
            let close = |a: Option<f32>, b: Option<f32>| match (a, b) {
                (Some(a), Some(b)) => (a - b).abs() < 2e-3 * a,
                _ => a.is_none() && b.is_none(),
            };
            let distance = expected.map(|expected| expected.1);
            assert!(
                close(distance, picked.map(|p| p.distance)),
                "{name}: {expected:?} is not {picked:?}"
            );
            assert!(
                close(distance, ranged.map(|p| p.distance)),
                "{name}, flat: {expected:?} is not {ranged:?}"
            );
            if let (Some((part, _)), Some(picked), Some(ranged)) = (expected, picked, ranged) {
                assert_eq!(picked.part, part, "{name}");
                let box_of = flat_picker.corners(ranged, Mat4::IDENTITY, &flat.rig.animator);
                holds(
                    &box_of.expect("a picked range has a box"),
                    ray.at(ranged.distance),
                );
                met += 1;
            }
        }
    }
    assert!(met > 60, "{name}: only {met} rays met anything");
}

/// The box with these corners has `point` in it, whichever way it stands.
fn holds(corners: &[Vec3; 8], point: Vec3) {
    for axis in [1, 2, 4] {
        let edge = corners[axis] - corners[0];
        let along = (point - corners[0]).dot(edge) / edge.length_squared().max(1e-12);
        let inside = (-0.01..=1.01).contains(&along) || edge.length() < 1e-4;
        assert!(inside, "{point} lies {along} along {edge}");
    }
}

#[test]
fn a_click_meets_what_every_triangle_tried_in_turn_meets() {
    for name in [
        "cube_on_plane.gltf",
        "cube_animated.gltf",
        "cube_morph.gltf",
        "skinned_bar.gltf",
        "skinned_mirroring.gltf",
        "moving_parts.gltf",
    ] {
        agrees(name, false);
    }
}

#[test]
fn shared_meshes_are_met_where_each_of_them_stands() {
    for name in ["copied_props.gltf", "instanced_props.gltf"] {
        agrees(name, true);
        agrees(name, false);
    }
}
