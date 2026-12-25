//! A [`FlatModel`]'s triangles, and a scene's instances over them, as the native engine's `bvh_walk.slang` meets them where
//! no hardware traces rays: one hierarchy for what stands still, one for what a clip moves, and the top level.

use std::ops::Range;
use std::sync::atomic::AtomicUsize;

use glam::{Mat4, Vec3, Vec3A};

use crate::bounds::transform_aabb;
use crate::bvh::{self, into_object, Aabb, BvhNode, BvhParams};
use crate::flat::{FlatModel, FlatRange};
use crate::rig::{RigAnimator, RigPart, RigVertex};
use crate::scene::AlphaMode;
use crate::skin::blend;

/// Set in [`TraceTriangle::range`] where the material's alpha may let a ray through: MASK and BLEND.
pub const TRIANGLE_MASKED: u32 = 1 << 31;

/// One triangle with its corners, so the walk reads nothing else to test it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TraceTriangle {
    pub p0: [f32; 3],
    /// Its place among its range's triangles.
    pub primitive: u32,
    pub p1: [f32; 3],
    /// Its range's place among its mesh's, with [`TRIANGLE_MASKED`].
    pub range: u32,
    pub p2: [f32; 3],
    pub unused: u32,
}

/// One mesh's place in the scene, as the walk enters it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TraceInstance {
    /// Rows of the world-to-object transform, which carries rays into the mesh.
    pub world_to_object: [[f32; 4]; 3],
    pub object_to_world: [[f32; 4]; 3],
    /// Where the mesh's nodes and triangles lie on the device.
    pub nodes: u64,
    pub triangles: u64,
    /// The scene's object that the mesh's first range is.
    pub first_object: u32,
    pub unused: [u32; 3],
}

/// What moves a mesh's corners: its rig's data, and which of its vertices each triangle has.
#[derive(Clone, Debug, Default, PartialEq)]
struct Rest {
    parts: Vec<(RigPart, usize)>,
    vertices: Vec<RigVertex>,
    /// Of the rig's morph deltas, their positions.
    deltas: Vec<[f32; 3]>,
    /// Index-parallel with the mesh's triangles.
    corners: Vec<[u32; 3]>,
}

/// A hierarchy over a run of a model's ranges, in the model's space; without a triangle it has no node.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraceMesh {
    first_range: usize,
    nodes: Vec<BvhNode>,
    /// In leaf order.
    triangles: Vec<TraceTriangle>,
    rest: Rest,
}

impl TraceMesh {
    /// The ranges no clip moves. `model` must have every copy baked, without [`crate::LoadOptions::share_meshes`].
    pub fn still(model: &FlatModel) -> Self {
        Self::over(model, 0..first_moving(model))
    }

    /// The ranges a clip moves, which are the last ones, at the file's pose.
    pub fn moving(model: &FlatModel) -> Self {
        let first = first_moving(model);
        let mut mesh = Self::over(model, first..model.ranges.len());
        let rig = &model.rig;
        let ranges = model.ranges.get(first..).unwrap_or_default();
        mesh.rest = Rest {
            parts: rig
                .parts
                .iter()
                .zip(ranges)
                .map(|(part, range)| (*part, range.vertex_count))
                .collect(),
            vertices: rig.vertices.clone(),
            deltas: rig.deltas.iter().map(|delta| delta.position).collect(),
            corners: mesh
                .triangles
                .iter()
                .map(|triangle| {
                    let slot = (triangle.range & !TRIANGLE_MASKED) as usize;
                    let base = |index: u32| {
                        let into = index as usize - ranges[slot].vertex_base;
                        (rig.parts[slot].first_vertex + into) as u32
                    };
                    corner_indices(model, &ranges[slot], triangle.primitive).map(base)
                })
                .collect(),
        };
        mesh
    }

    fn over(model: &FlatModel, ranges: Range<usize>) -> Self {
        let first_range = ranges.start;
        let ranges = model.ranges.get(ranges).unwrap_or_default();
        // Two words a triangle until the leaves have their order, instead of every corner twice.
        let ids: Vec<(u32, u32)> = (0u32..)
            .zip(ranges)
            .flat_map(|(slot, range)| {
                let count = range.index_count as u32 / 3;
                (0..count).map(move |primitive| (slot, primitive))
            })
            .collect();
        if ids.is_empty() {
            return Self::default();
        }
        let corners = |&(slot, primitive): &(u32, u32)| {
            corner_indices(model, &ranges[slot as usize], primitive)
                .map(|index| model.vertices[index as usize].position)
        };
        let boxes = ids
            .iter()
            .map(|id| Aabb::from_points(&corners(id).map(Vec3A::from)))
            .collect();
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let built =
            bvh::build_parallel(boxes, BvhParams::BLAS, threads.min(8), &AtomicUsize::new(0));
        let triangles = built
            .order
            .iter()
            .map(|&slot| {
                let id @ (range, primitive) = ids[slot as usize];
                let [p0, p1, p2] = corners(&id);
                let triangle = ranges[range as usize].tri_start + primitive as usize;
                let masked = lets_rays_through(model, triangle);
                TraceTriangle {
                    p0,
                    primitive,
                    p1,
                    range: range | if masked { TRIANGLE_MASKED } else { 0 },
                    p2,
                    unused: 0,
                }
            })
            .collect();
        Self {
            first_range,
            nodes: built.nodes,
            triangles,
            rest: Rest::default(),
        }
    }

    /// Moves the triangles to `animator`'s pose, as `vertex_pose.slang` moves the drawn ones, and refits the boxes; the
    /// tree keeps its shape. A mesh no clip moves, or an animator that has not posed yet, changes nothing.
    pub fn pose(&mut self, animator: &RigAnimator) {
        if self.rest.parts.is_empty() || animator.poses().len() != self.rest.parts.len() {
            return;
        }
        let positions = self.rest.posed(animator);
        for (triangle, corners) in self.triangles.iter_mut().zip(&self.rest.corners) {
            let [p0, p1, p2] = corners.map(|corner| positions[corner as usize].to_array());
            (triangle.p0, triangle.p1, triangle.p2) = (p0, p1, p2);
        }
        let triangles = &self.triangles;
        let nodes = 0..self.nodes.len();
        bvh::refit(&mut self.nodes, nodes, |first, count| {
            let mut bounds = Aabb::EMPTY;
            for triangle in &triangles[first as usize..][..count as usize] {
                for corner in [triangle.p0, triangle.p1, triangle.p2] {
                    bounds.grow_point(Vec3A::from(corner));
                }
            }
            bounds
        });
    }

    /// The model's first range that is in the mesh.
    pub fn first_range(&self) -> usize {
        self.first_range
    }

    /// The root first.
    pub fn nodes(&self) -> &[BvhNode] {
        &self.nodes
    }

    pub fn triangles(&self) -> &[TraceTriangle] {
        &self.triangles
    }

    /// The box of every triangle; `None` without one.
    pub fn bounds(&self) -> Option<Aabb> {
        self.nodes.first().map(BvhNode::bounds)
    }
}

impl Rest {
    /// Every rig vertex at `animator`'s pose, in the model's space: the morphs summed, then the weighted matrices.
    fn posed(&self, animator: &RigAnimator) -> Vec<Vec3> {
        let matrices: Vec<Mat4> = animator.matrices().iter().map(affine).collect();
        let mut positions = Vec::with_capacity(self.vertices.len());
        for ((part, vertex_count), pose) in self.parts.iter().zip(animator.poses()) {
            let weights = &animator.weights()[pose.first_weight..][..pose.weight_count];
            let vertices = &self.vertices[part.first_vertex..][..*vertex_count];
            positions.extend(vertices.iter().enumerate().map(|(v, vertex)| {
                let mut position = Vec3::from(vertex.position);
                for weight in weights {
                    let delta = part.first_delta + weight.target as usize * vertex_count + v;
                    position += Vec3::from(self.deltas[delta]) * weight.weight;
                }
                let own = matrices[part.first_matrix];
                let joints = &matrices[part.first_matrix + 1..];
                blend(vertex.joints.map(usize::from), vertex.weights, joints, own)
                    .transform_point3(position)
            }));
        }
        positions
    }
}

/// The first of the ranges a clip moves, past the last one for a still model.
fn first_moving(model: &FlatModel) -> usize {
    let first = model.rig.parts.first();
    first.map_or(model.ranges.len(), |part| part.range)
}

fn corner_indices(model: &FlatModel, range: &FlatRange, primitive: u32) -> [u32; 3] {
    let first = range.index_start + 3 * primitive as usize;
    [0, 1, 2].map(|k| model.indices[first + k])
}

fn lets_rays_through(model: &FlatModel, triangle: usize) -> bool {
    let material = model.material_index.get(triangle);
    material
        .and_then(|&index| model.materials.get(index as usize))
        .is_some_and(|material| !matches!(material.alpha_mode, AlphaMode::Opaque))
}

/// The matrix whose top three rows `rows` are.
fn affine(rows: &[f32; 12]) -> Mat4 {
    let mut all = [0.0; 16];
    all[..12].copy_from_slice(rows);
    all[15] = 1.0;
    Mat4::from_cols_array(&all).transpose()
}

/// A mesh placed in the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TracePlace {
    pub world: Mat4,
    /// [`TraceMesh::bounds`].
    pub bounds: Aabb,
    pub nodes: u64,
    pub triangles: u64,
    pub first_object: u32,
}

/// The top level over `places`: its nodes, whose leaves hold one of the instances behind them; both empty without a place.
pub fn top_level(places: &[TracePlace]) -> (Vec<BvhNode>, Vec<TraceInstance>) {
    if places.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let world_box = |place: &TracePlace| {
        let (min, max) = (place.bounds.min.into(), place.bounds.max.into());
        let (min, max) = transform_aabb(place.world, min, max);
        Aabb {
            min: min.into(),
            max: max.into(),
        }
    };
    let built = bvh::build(places.iter().map(world_box).collect(), BvhParams::TLAS);
    let rows = |m: Mat4| [0, 1, 2].map(|row| m.row(row).to_array());
    let instances = built.order.iter().map(|&slot| {
        let place = &places[slot as usize];
        TraceInstance {
            world_to_object: rows(into_object(place.world)),
            object_to_world: rows(place.world),
            nodes: place.nodes,
            triangles: place.triangles,
            first_object: place.first_object,
            unused: [0; 3],
        }
    });
    let instances = instances.collect();
    (built.nodes, instances)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::tests::{flat, posed, AT_REST};

    /// The corners the triangle has in the baked model.
    fn baked(model: &FlatModel, mesh: &TraceMesh, triangle: &TraceTriangle) -> [[f32; 3]; 3] {
        let slot = mesh.first_range() + (triangle.range & !TRIANGLE_MASKED) as usize;
        corner_indices(model, &model.ranges[slot], triangle.primitive)
            .map(|index| model.vertices[index as usize].position)
    }

    /// Every node bounds what is below it.
    fn check_boxes(mesh: &TraceMesh) {
        for node in mesh.nodes() {
            let bounds = node.bounds();
            if node.is_leaf() {
                for t in &mesh.triangles()[node.first as usize..][..node.count as usize] {
                    let corners = [t.p0, t.p1, t.p2].map(Vec3A::from);
                    assert!(bounds.contains(&Aabb::from_points(&corners)));
                }
            } else {
                for child in [node.first, node.first + 1] {
                    assert!(bounds.contains(&mesh.nodes()[child as usize].bounds()));
                }
            }
        }
    }

    #[test]
    fn what_stands_still_and_what_moves_hold_each_triangle_of_their_ranges_once() {
        let model = flat("moving_parts.gltf");
        let (still, moving) = (TraceMesh::still(&model), TraceMesh::moving(&model));
        assert_eq!((still.first_range(), moving.first_range()), (0, 2));
        for (mesh, ranges) in [(&still, 0..2), (&moving, 2..5)] {
            check_boxes(mesh);
            let mut ids: Vec<(u32, u32)> = mesh
                .triangles()
                .iter()
                .map(|t| (t.range, t.primitive))
                .collect();
            ids.sort_unstable();
            let expected: Vec<(u32, u32)> = (0u32..)
                .zip(&model.ranges[ranges])
                .flat_map(|(slot, range)| (0..range.tri_count as u32).map(move |t| (slot, t)))
                .collect();
            assert_eq!(ids, expected);
            for triangle in mesh.triangles() {
                let corners = [triangle.p0, triangle.p1, triangle.p2];
                assert_eq!(corners, baked(&model, mesh, triangle));
            }
        }
    }

    #[test]
    fn a_still_model_has_nothing_that_moves_and_an_empty_one_nothing_at_all() {
        let model = flat("cube.gltf");
        assert_eq!(TraceMesh::still(&model).triangles().len(), 12);
        for empty in [
            TraceMesh::moving(&model),
            TraceMesh::still(&FlatModel::default()),
        ] {
            assert!(empty.nodes().is_empty() && empty.triangles().is_empty());
            assert_eq!(empty.bounds(), None);
        }
    }

    #[test]
    fn only_a_material_whose_alpha_has_a_say_masks_its_triangles() {
        let mut model = flat("cube.gltf");
        let masked = |model: &FlatModel| {
            let mesh = TraceMesh::still(model);
            let set = mesh
                .triangles()
                .iter()
                .filter(|t| t.range == TRIANGLE_MASKED);
            (set.count(), mesh.triangles().len())
        };
        for (mode, count) in [
            (AlphaMode::Opaque, 0),
            (AlphaMode::Blend, 12),
            (AlphaMode::Mask(0.5), 12),
        ] {
            for material in &mut model.materials {
                material.alpha_mode = mode;
            }
            assert_eq!(masked(&model), (count, 12), "{mode:?}");
        }
    }

    /// The traced triangles follow the drawn vertices along each clip, and the boxes follow the triangles.
    #[test]
    fn a_pose_moves_the_triangles_with_the_drawn_vertices() {
        for (name, clip) in [
            ("cube_animated.gltf", 0),
            ("skinned_bar.gltf", 0),
            ("moving_parts.gltf", 0),
            ("moving_parts.gltf", 1),
            ("skinned_mirroring.gltf", 0),
        ] {
            let mut model = flat(name);
            let mut mesh = TraceMesh::moving(&model);
            let unposed = mesh.clone();
            mesh.pose(&model.rig.animator);
            assert_eq!(mesh, unposed, "{name}: before the first pose");
            let mut moved = false;
            for time in [0.2, 0.61, 1.4] {
                model.rig.animator.pose(clip, time);
                mesh.pose(&model.rig.animator);
                // Not the boxes, which a cube mirrored about its middle keeps.
                moved |= mesh.triangles() != unposed.triangles();
                check_boxes(&mesh);
                for (slot, part) in model.rig.parts.iter().enumerate() {
                    let range = &model.ranges[part.range];
                    let drawn = posed(&model.rig, slot, range.vertex_count);
                    for t in mesh.triangles().iter().filter(|t| t.range == slot as u32) {
                        let indices = corner_indices(&model, range, t.primitive);
                        for (corner, index) in [t.p0, t.p1, t.p2].into_iter().zip(indices) {
                            let expected = drawn[index as usize - range.vertex_base].0;
                            assert!(
                                Vec3::from(corner).abs_diff_eq(expected, 1e-5),
                                "{name} at {time}: {corner:?} for {expected}"
                            );
                        }
                    }
                }
            }
            assert!(moved, "{name} never moved");
            model.rig.animator.pose(AT_REST, 0.0);
            mesh.pose(&model.rig.animator);
            for (back, first) in mesh.triangles().iter().zip(unposed.triangles()) {
                assert!(
                    Vec3::from(back.p1).abs_diff_eq(Vec3::from(first.p1), 1e-5),
                    "{name}"
                );
            }
        }
    }

    #[test]
    fn a_still_mesh_ignores_a_pose() {
        let mut model = flat("moving_parts.gltf");
        let mut still = TraceMesh::still(&model);
        model.rig.animator.pose(0, 0.5);
        still.pose(&model.rig.animator);
        assert_eq!(still, TraceMesh::still(&model));
    }

    fn place(world: Mat4, first_object: u32) -> TracePlace {
        TracePlace {
            world,
            bounds: Aabb {
                min: Vec3A::splat(-1.0),
                max: Vec3A::ONE,
            },
            nodes: 0x1000 + u64::from(first_object),
            triangles: 0x2000 + u64::from(first_object),
            first_object,
        }
    }

    #[test]
    fn the_top_level_holds_every_place_and_its_way_into_the_mesh() {
        let turned = Mat4::from_rotation_y(0.7) * Mat4::from_scale(Vec3::new(2.0, -1.0, 0.5));
        let worlds = [
            Mat4::from_translation(Vec3::new(9.0, 0.0, 0.0)),
            Mat4::from_translation(Vec3::new(-9.0, 1.0, 0.0)) * turned,
            Mat4::from_translation(Vec3::new(0.0, 0.0, 30.0)),
        ];
        let places: Vec<TracePlace> = (0..).zip(worlds).map(|(i, w)| place(w, i)).collect();
        let (nodes, instances) = top_level(&places);
        assert_eq!((nodes.len(), instances.len()), (5, 3));
        let mut seen = Aabb::EMPTY;
        for node in nodes.iter().filter(|node| node.is_leaf()) {
            assert_eq!(node.count, 1);
            let instance = &instances[node.first as usize];
            let place = &places[instance.first_object as usize];
            assert_eq!(
                (instance.nodes, instance.triangles),
                (place.nodes, place.triangles)
            );
            let matrix = |rows: &[[f32; 4]; 3]| {
                let mut flat = [0.0; 12];
                flat.copy_from_slice(rows.as_flattened());
                affine(&flat)
            };
            let world = matrix(&instance.object_to_world);
            assert_eq!(world, place.world);
            let round = matrix(&instance.world_to_object) * world;
            assert!(round.abs_diff_eq(Mat4::IDENTITY, 1e-5), "{round}");
            let corner = Vec3A::from(world.transform_point3(Vec3::new(1.0, -1.0, 1.0)));
            assert!(node.bounds().contains(&Aabb::from_points(&[corner])));
            seen.grow(&node.bounds());
        }
        assert_eq!(nodes[0].bounds(), seen, "the root holds the leaves");
    }

    #[test]
    fn a_scene_without_places_has_no_top_level_and_a_flattened_mesh_is_out_of_reach() {
        assert_eq!(top_level(&[]), (Vec::new(), Vec::new()));
        let (_, instances) = top_level(&[place(Mat4::from_scale(Vec3::ZERO), 0)]);
        assert_eq!(instances[0].world_to_object[0], [0.0, 0.0, 0.0, 1e8]);
    }

    /// `bvh_scene.slang` in the engine reads these; its BuildIntegrity suite holds the Slang half to the same numbers.
    /// The C++ engine's `buildIntegrityStructLayoutSuite.cpp` holds its compiled shaders to the same numbers.
    #[test]
    fn the_layouts_are_the_ones_the_walk_reads() {
        macro_rules! offsets {
            ($name:ident: $($field:ident),+) => { [$(std::mem::offset_of!($name, $field)),+] };
        }
        assert_eq!(size_of::<BvhNode>(), 32);
        assert_eq!(offsets!(BvhNode: min, first, max, count), [0, 12, 16, 28]);
        assert_eq!(size_of::<TraceTriangle>(), 48);
        assert_eq!(
            offsets!(TraceTriangle: p0, primitive, p1, range, p2, unused),
            [0, 12, 16, 28, 32, 44]
        );
        assert_eq!(size_of::<TraceInstance>(), 128);
        assert_eq!(
            offsets!(TraceInstance: world_to_object, object_to_world, nodes, triangles, first_object, unused),
            [0, 48, 96, 104, 112, 116]
        );
    }
}
