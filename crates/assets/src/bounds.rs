//! Boxes around geometry an upload, a clip or an instance places, for both renderers' culling and cascades.
//! See `../../webgpu_renderer/docs/renderer-bounds-invariant.md` § The rule

use std::collections::BTreeMap;

use glam::{Mat4, Vec3};

use crate::scene::{CpuPrimitive, CpuScene, MorphTarget, Vertex};
use crate::skin::is_weighted;

/// A box as its lowest and highest corner.
pub type Aabb = (Vec3, Vec3);

/// Holds nothing: the union's neutral element.
const EMPTY: Aabb = (Vec3::INFINITY, Vec3::NEG_INFINITY);

/// The box of both; an empty one adds nothing.
fn union(a: Aabb, b: Aabb) -> Aabb {
    (a.0.min(b.0), a.1.max(b.1))
}

/// `bounds`, or a box without volume at the origin when it holds nothing, which no cascade may fit as infinite.
fn or_collapsed(bounds: Aabb) -> Aabb {
    if bounds.0.x > bounds.1.x {
        (Vec3::ZERO, Vec3::ZERO)
    } else {
        bounds
    }
}

/// The box of `min..max` moved by `m`.
pub fn transform_aabb(m: Mat4, min: Vec3, max: Vec3) -> Aabb {
    let corner = |i: usize| {
        let pick = |bit: usize, lo: f32, hi: f32| if i & bit == 0 { lo } else { hi };
        Vec3::new(
            pick(1, min.x, max.x),
            pick(2, min.y, max.y),
            pick(4, min.z, max.z),
        )
    };
    (0..8).fold(EMPTY, |bounds, i| {
        let p = m.transform_point3(corner(i));
        union(bounds, (p, p))
    })
}

/// Bounds covering every instance of `pre`; empty `instances` means one identity instance.
/// See `../../webgpu_renderer/docs/renderer-bounds-invariant.md` § How to be conservative correctly
pub fn instanced_bounds(pre: Aabb, instances: &[Mat4]) -> Aabb {
    if instances.is_empty() {
        return pre;
    }
    instances.iter().fold(EMPTY, |bounds, m| {
        union(bounds, transform_aabb(*m, pre.0, pre.1))
    })
}

/// What bounds one primitive at any pose, worked out once from its vertices: a box per matrix that moves them, and how
/// far each morph target moves one. A skinned vertex is a weighted mean of its joints' images, inside their boxes' union.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PoseBounds {
    /// The vertices the node's own matrix places: all of an unskinned primitive, else those without a weight.
    node: Option<Aabb>,
    /// Each joint that weights a vertex, by its index in the skin, with the box of the vertices it weights.
    joints: Vec<(usize, Aabb)>,
    /// Each morph target's deltas, from the least to the greatest on each axis.
    reach: Vec<Aabb>,
}

impl PoseBounds {
    pub fn new(vertices: &[Vertex], targets: &[MorphTarget], skinned: bool) -> Self {
        let mut node = EMPTY;
        let mut joints: BTreeMap<usize, Aabb> = BTreeMap::new();
        for vertex in vertices {
            let p = Vec3::from_array(vertex.position);
            // One NaN vertex would NaN the scene bounds and every cascade matrix, so skip it.
            if !p.is_finite() {
                continue;
            }
            if !skinned || !is_weighted(vertex) {
                node = union(node, (p, p));
                continue;
            }
            for (&joint, _) in vertex
                .joints
                .iter()
                .zip(&vertex.weights)
                .filter(|(_, &weight)| weight != 0.0)
            {
                let bounds = joints.entry(joint as usize).or_insert(EMPTY);
                *bounds = union(*bounds, (p, p));
            }
        }
        Self {
            node: (node.0.x <= node.1.x).then_some(node),
            joints: joints.into_iter().collect(),
            reach: targets
                .iter()
                .map(|target| reach(&target.position_deltas, vertices.len()))
                .collect(),
        }
    }

    /// The world box with the node at `node`, the skin's joints at `joints` and the targets at `weights`; a box without
    /// volume at the origin when nothing finite is left.
    pub fn posed(&self, node: Mat4, joints: &[Mat4], weights: &[f32]) -> Aabb {
        // An interval sum over the targets, so a weight glTF leaves unbounded needs no second look at the vertices.
        let (below, above) = self
            .reach
            .iter()
            .zip(weights)
            .filter(|(_, weight)| weight.is_finite())
            .fold(
                (Vec3::ZERO, Vec3::ZERO),
                |(below, above), (&(min, max), &weight)| {
                    let (a, b) = (min * weight, max * weight);
                    (below + a.min(b), above + a.max(b))
                },
            );
        let moved = |matrix: Mat4, (min, max): Aabb| {
            let bounds = transform_aabb(matrix, min + below, max + above);
            if bounds.0.is_finite() && bounds.1.is_finite() {
                bounds
            } else {
                EMPTY
            }
        };
        let own = self.node.map_or(EMPTY, |bounds| moved(node, bounds));
        or_collapsed(self.joints.iter().fold(own, |total, &(joint, bounds)| {
            let matrix = joints.get(joint).copied().unwrap_or(Mat4::IDENTITY);
            union(total, moved(matrix, bounds))
        }))
    }
}

/// The least and greatest of `deltas` on each axis; a vertex past their end does not move.
fn reach(deltas: &[Vec3], vertices: usize) -> Aabb {
    let still = if deltas.len() < vertices {
        (Vec3::ZERO, Vec3::ZERO)
    } else {
        EMPTY
    };
    or_collapsed(
        deltas
            .iter()
            .take(vertices)
            .filter(|delta| delta.is_finite())
            .fold(still, |bounds, &delta| union(bounds, (delta, delta))),
    )
}

/// The world box of `prim` at its own transform and weights, without its skin.
pub fn primitive_world_aabb(prim: &CpuPrimitive) -> Aabb {
    // A morphed primitive takes the box its animation frames will; the rest keep a per-vertex fit.
    if !prim.morph_targets.is_empty() {
        return PoseBounds::new(&prim.vertices, &prim.morph_targets, false).posed(
            prim.transform,
            &[],
            &prim.morph_weights,
        );
    }
    or_collapsed(
        prim.vertices
            .iter()
            .map(|vertex| {
                prim.transform
                    .transform_point3(Vec3::from_array(vertex.position))
            })
            // A non-finite vertex or transform must never reach the cascade fitting.
            .filter(|p| p.is_finite())
            .fold(EMPTY, |bounds, p| union(bounds, (p, p))),
    )
}

pub fn compute_world_bounds(scene: &CpuScene) -> Option<Aabb> {
    // Per-primitive boxes, not raw vertices, so the cascades fit the morphed pose actually drawn.
    scene
        .primitives
        .iter()
        .filter(|prim| !prim.vertices.is_empty())
        .map(primitive_world_aabb)
        .reduce(union)
}

#[cfg(test)]
mod tests {
    use bytemuck::Zeroable;
    use glam::Quat;

    use super::*;
    use crate::skin::skin_vertex;

    fn asset(name: &str) -> CpuScene {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/assets")
            .join(name);
        crate::load_gltf(path).expect("the fixture loads")
    }

    /// A vertex at `position`, `weights` on joints 0 and 1.
    fn on(position: [f32; 3], weights: [f32; 2]) -> Vertex {
        Vertex {
            position,
            joints: [0.0, 1.0, 0.0, 0.0],
            weights: [weights[0], weights[1], 0.0, 0.0],
            ..Vertex::zeroed()
        }
    }

    fn holds((min, max): Aabb, p: Vec3) -> bool {
        (min - Vec3::splat(1e-4)).cmple(p).all() && p.cmple(max + Vec3::splat(1e-4)).all()
    }

    #[test]
    fn a_non_finite_vertex_cannot_poison_the_bounds() {
        // One bad vertex would otherwise break shadows for every object in the scene.
        let mut prim = asset("cube.gltf").primitives[0].clone();
        prim.vertices[0].position = [f32::NAN, 1.0, f32::INFINITY];
        for bounds in [
            PoseBounds::new(&prim.vertices, &[], false).posed(Mat4::IDENTITY, &[], &[]),
            primitive_world_aabb(&prim),
        ] {
            assert!(
                bounds.0.is_finite() && bounds.1.is_finite(),
                "the box must stay finite, got {bounds:?}"
            );
            assert!(
                bounds.1.x > bounds.0.x,
                "the good vertices must still bound something"
            );
        }
    }

    #[test]
    fn nothing_finite_bounds_a_point_not_infinity() {
        let nothing = PoseBounds::new(&[on([f32::NAN; 3], [1.0, 0.0])], &[], true);
        assert_eq!(
            nothing.posed(Mat4::IDENTITY, &[], &[]),
            (Vec3::ZERO, Vec3::ZERO)
        );
        let one = PoseBounds::new(&[on([1.0; 3], [1.0, 0.0])], &[], true);
        assert_eq!(
            one.posed(Mat4::IDENTITY, &[Mat4::NAN], &[]),
            (Vec3::ZERO, Vec3::ZERO),
            "a matrix without a finite image adds nothing"
        );
    }

    #[test]
    fn morph_targets_move_the_box_by_their_weights() {
        // cube_morph.gltf: the unit cube plus one target lifting every vertex +1.0 in Y.
        let scene = asset("cube_morph.gltf");
        let prim = &scene.primitives[0];
        assert_eq!(prim.morph_targets.len(), 1, "fixture must carry a target");
        let bounds = PoseBounds::new(&prim.vertices, &prim.morph_targets, false);
        for weight in [0.0, 1.0, 2.0, -1.0, 0.25] {
            let (min, max) = bounds.posed(Mat4::IDENTITY, &[], &[weight]);
            assert!(
                (max.y - 0.5 - weight).abs() < 1e-5 && (min.y + 0.5 - weight).abs() < 1e-5,
                "at {weight} the cube spans y {}..{}",
                min.y,
                max.y
            );
            assert!((max.x - 0.5).abs() < 1e-5 && (min.x + 0.5).abs() < 1e-5);
        }
    }

    #[test]
    fn a_target_shorter_than_its_mesh_leaves_the_rest_where_it_is() {
        let vertices = [on([0.0; 3], [0.0; 2]), on([1.0, 0.0, 0.0], [0.0; 2])];
        let target = MorphTarget {
            position_deltas: vec![Vec3::new(0.0, 5.0, 0.0)],
            ..MorphTarget::default()
        };
        let (min, max) =
            PoseBounds::new(&vertices, &[target], false).posed(Mat4::IDENTITY, &[], &[1.0]);
        assert_eq!((min.y, max.y), (0.0, 5.0), "vertex 1 stays at y = 0");
    }

    /// Each joint moves only the box of the vertices it weights: the whole mesh's box per joint filled a swinging arm's
    /// bounds with the body it hangs from, and the cascades fitted the empty space.
    #[test]
    fn a_joint_carries_only_the_vertices_it_weights() {
        let vertices = [on([0.0; 3], [1.0, 0.0]), on([10.0, 0.0, 0.0], [0.0, 1.0])];
        let bounds = PoseBounds::new(&vertices, &[], true);
        let joints = [
            Mat4::IDENTITY,
            Mat4::from_translation(Vec3::new(0.0, 2.0, 0.0)),
        ];
        assert_eq!(
            bounds.posed(Mat4::IDENTITY, &joints, &[]),
            (Vec3::ZERO, Vec3::new(10.0, 2.0, 0.0))
        );
        let far = Mat4::from_translation(Vec3::new(100.0, 0.0, 0.0));
        let (min, _) = bounds.posed(Mat4::IDENTITY, &[far, Mat4::IDENTITY], &[]);
        assert_eq!(min.x, 10.0, "joint 0's far image takes only its own vertex");
    }

    /// 200 random poses: every skinned vertex lies in the box, the morphs and unweighted vertices included.
    #[test]
    fn every_posed_vertex_lies_in_the_box() {
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        let mut random = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
        };
        let mut vertices: Vec<Vertex> = (0..40)
            .map(|_| {
                let split = random().abs();
                on(
                    [random() * 3.0, random(), random() * 0.2],
                    [split, 1.0 - split],
                )
            })
            .collect();
        vertices.push(on([0.0, -4.0, 0.0], [0.0; 2]));
        let targets: Vec<MorphTarget> = (0..3)
            .map(|_| MorphTarget {
                position_deltas: (0..vertices.len())
                    .map(|_| Vec3::new(random(), random(), random()))
                    .collect(),
                ..MorphTarget::default()
            })
            .collect();
        let bounds = PoseBounds::new(&vertices, &targets, true);
        for _ in 0..200 {
            let mut pose = || {
                Mat4::from_scale_rotation_translation(
                    Vec3::new(random() * 2.0, random() * 2.0, random() * 2.0),
                    Quat::from_xyzw(random(), random(), random(), 1.1).normalize(),
                    Vec3::new(random(), random(), random()) * 5.0,
                )
            };
            let (node, joints) = (pose(), [pose(), pose()]);
            let weights = [random() * 2.0, random() * 2.0, random() * 2.0];
            let posed = bounds.posed(node, &joints, &weights);
            for vertex in crate::scene::blend_morph_targets(&vertices, &targets, &weights) {
                let p = Vec3::from_array(skin_vertex(&vertex, &joints, node).position);
                assert!(holds(posed, p), "{p} lies outside {posed:?}");
            }
        }
    }

    #[test]
    fn instances_join_the_box_and_none_keep_it() {
        let unit = (Vec3::splat(-0.5), Vec3::splat(0.5));
        assert_eq!(instanced_bounds(unit, &[]), unit);
        let apart = [-50.0, 50.0].map(|x| Mat4::from_translation(Vec3::new(x, 0.0, 0.0)));
        assert_eq!(
            instanced_bounds(unit, &apart),
            (Vec3::new(-50.5, -0.5, -0.5), Vec3::new(50.5, 0.5, 0.5))
        );
    }
}
