//! The moving half of a [`crate::flat::FlatModel`]: what a compute pass poses each range a clip moves from, and the
//! animator that says where to. The baked vertices keep the file's pose, so an engine that ignores this draws that.

use std::collections::HashMap;

use glam::{Mat4, Vec3};

use crate::animator::Animator;
use crate::bounds::PoseBounds;
use crate::flat::{flat_light, FlatLight};
use crate::scene::{MorphTarget, Vertex};
use crate::skin::{joint_matrices, RestWinding, Winding};

/// One vertex before it is posed, in its mesh's own space; colour and UVs stay in the baked vertex, which no pose moves.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct RigVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// xyz: tangent, w: bitangent handedness.
    pub tangent: [f32; 4],
    /// Joints of the part's skin; without a weight the part's first matrix places the vertex.
    pub joints: [u16; 4],
    pub weights: [f32; 4],
}

/// How one morph target at weight 1 moves one vertex.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct RigDelta {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tangent: [f32; 3],
}

/// One [`crate::flat::FlatRange`] a clip moves, whose vertices a pose rewrites in their order.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct RigPart {
    pub range: usize,
    /// Its first of [`FlatRig::vertices`], one per vertex of the range.
    pub first_vertex: usize,
    /// Target `t` moves vertex `v` by [`FlatRig::deltas`]' `first_delta + t * vertex_count + v`.
    pub first_delta: usize,
    pub target_count: usize,
    /// Its first of [`RigAnimator::matrices`]: the one for a vertex without a weight, then one per joint of its skin.
    pub first_matrix: usize,
}

/// Every part with the data that poses it, to upload once, and the animator to keep.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlatRig {
    /// Their ranges are the model's last ones, in order: the engine keeps one acceleration structure for all of them.
    pub parts: Vec<RigPart>,
    pub vertices: Vec<RigVertex>,
    pub deltas: Vec<RigDelta>,
    pub animator: RigAnimator,
}

/// What places a part: its node's world matrix, or its skin's joints.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Placement {
    Node(usize),
    Skin(usize),
}

/// What of a part the animator needs at every pose.
#[derive(Clone, Debug, PartialEq)]
struct PartRest {
    /// An index into [`RigAnimator::placements`].
    placement: usize,
    /// What the file's pose mirrors, which the part's triangles are wound for.
    winding: RestWinding,
    bounds: PoseBounds,
}

/// One morph target a pose gives a weight.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct PoseWeight {
    pub target: u32,
    pub weight: f32,
}

/// One part at the current pose.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct PartPose {
    /// The box its vertices lie in, in the model's space.
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// How its front faces wind against its indices.
    pub winding: Winding,
    /// Its run of [`RigAnimator::weights`]; a target missing there moves nothing.
    pub first_weight: usize,
    pub weight_count: usize,
}

/// What [`RigAnimator::pose`] changed.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct PoseChange {
    /// A matrix or a weight, so the parts need posing again.
    pub parts: bool,
    pub lights: bool,
}

/// The parts' animator: each pose fills the matrices, weights and boxes the engine draws them with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RigAnimator {
    animator: Animator,
    /// Each distinct placement once, in the order of its matrices; parts with one skin share them.
    placements: Vec<Placement>,
    parts: Vec<PartRest>,
    matrices: Vec<[f32; 12]>,
    weights: Vec<PoseWeight>,
    poses: Vec<PartPose>,
}

impl RigAnimator {
    /// Each clip's name and length in seconds, in file order.
    pub fn clips(&self) -> impl Iterator<Item = (&str, f32)> {
        self.animator
            .clips()
            .iter()
            .map(|clip| (clip.name.as_str(), clip.duration))
    }

    /// Poses every part and light `time` seconds into clip `clip`, past the last clip as the file has them, and says
    /// what moved since the last pose.
    pub fn pose(&mut self, clip: usize, time: f64) -> PoseChange {
        let lights = self.animator.lights().to_vec();
        if !self.animator.pose(clip, time) {
            return PoseChange::default();
        }
        let placed: Vec<(Mat4, Vec<Mat4>)> = self
            .placements
            .iter()
            .map(|placement| self.placed(*placement))
            .collect();
        let matrices: Vec<[f32; 12]> = placed
            .iter()
            .flat_map(|(own, joints)| std::iter::once(own).chain(joints))
            .map(affine_rows)
            .collect();
        let (weights, poses) = self.posed_parts(&placed);
        let change = PoseChange {
            // Before the first pose there are no matrices, so it always counts.
            parts: matrices != self.matrices || weights != self.weights,
            lights: lights != self.animator.lights(),
        };
        (self.matrices, self.weights, self.poses) = (matrices, weights, poses);
        change
    }

    /// Every placement's matrices, the top three rows of each, row by row; empty before the first pose.
    pub fn matrices(&self) -> &[[f32; 12]] {
        &self.matrices
    }

    /// How many matrices every pose fills.
    pub fn matrix_count(&self) -> usize {
        self.placements
            .iter()
            .map(|placement| match placement {
                Placement::Node(_) => 1,
                Placement::Skin(skin) => 1 + self.joint_count(*skin),
            })
            .sum()
    }

    /// The targets the pose gives a weight, part by part.
    pub fn weights(&self) -> &[PoseWeight] {
        &self.weights
    }

    /// The most weights a pose can have: every target of every part.
    pub fn weight_capacity(&self) -> usize {
        (0..self.parts.len())
            .map(|part| self.animator.morph_weights(part).len())
            .sum()
    }

    /// Each part at the pose, in the order of [`FlatRig::parts`]; empty before the first one.
    pub fn poses(&self) -> &[PartPose] {
        &self.poses
    }

    /// The file's punctual lights but its Sun, where the pose has them.
    pub fn lights(&self) -> impl Iterator<Item = FlatLight> + '_ {
        self.animator.lights().iter().map(flat_light)
    }

    fn joint_count(&self, skin: usize) -> usize {
        self.animator
            .skins()
            .get(skin)
            .map_or(0, |skin| skin.joints.len())
    }

    /// The matrix of a placement's vertices without a weight, and its joints'.
    fn placed(&self, placement: Placement) -> (Mat4, Vec<Mat4>) {
        let world = self.animator.world();
        match placement {
            Placement::Node(node) => (
                world.get(node).copied().unwrap_or(Mat4::IDENTITY),
                Vec::new(),
            ),
            // glTF ignores a skinned mesh's node, so a vertex without a weight stays where the mesh has it.
            Placement::Skin(skin) => (
                Mat4::IDENTITY,
                self.animator
                    .skins()
                    .get(skin)
                    .map_or_else(Vec::new, |skin| joint_matrices(skin, world)),
            ),
        }
    }

    fn posed_parts(&self, placed: &[(Mat4, Vec<Mat4>)]) -> (Vec<PoseWeight>, Vec<PartPose>) {
        let mut weights = Vec::new();
        let mut poses = Vec::with_capacity(self.parts.len());
        for (i, part) in self.parts.iter().enumerate() {
            let (own, joints) = placed
                .get(part.placement)
                .map_or((Mat4::IDENTITY, &[][..]), |(own, joints)| {
                    (*own, joints.as_slice())
                });
            let morph = self.animator.morph_weights(i);
            let first_weight = weights.len();
            weights.extend(
                (0u32..)
                    .zip(morph)
                    .filter(|(_, weight)| **weight != 0.0)
                    .map(|(target, &weight)| PoseWeight { target, weight }),
            );
            let (min, max) = part.bounds.posed(own, joints, morph);
            poses.push(PartPose {
                min: min.to_array(),
                max: max.to_array(),
                winding: part.winding.at(own, joints),
                first_weight,
                weight_count: weights.len() - first_weight,
            });
        }
        (weights, poses)
    }
}

/// The top three rows of an affine matrix, row by row.
fn affine_rows(m: &Mat4) -> [f32; 12] {
    let rows = m.transpose().to_cols_array();
    std::array::from_fn(|i| rows[i])
}

/// A primitive as the file has it, before its default pose is baked into the flat vertices.
pub(crate) struct Unposed {
    pub node: usize,
    pub vertices: Vec<Vertex>,
    pub targets: Vec<MorphTarget>,
    /// The file's morph weights, one per target.
    pub weights: Vec<f32>,
    /// Its skin, with the joints' matrices in the file's pose.
    pub skin: Option<(usize, Vec<Mat4>)>,
    /// Its node's world matrix in the file's pose; the identity for a skinned one.
    pub world: Mat4,
}

/// Collects the parts while the flat loader appends their ranges.
#[derive(Default)]
pub(crate) struct RigBuilder {
    rig: FlatRig,
    /// Each placement's index and first matrix.
    placed: HashMap<Placement, (usize, usize)>,
    matrix_count: usize,
    morphs: Vec<(Option<usize>, Vec<f32>)>,
}

impl RigBuilder {
    /// Adds `unposed`, whose baked vertices are range `range` of the model.
    pub fn push(&mut self, range: usize, unposed: Unposed) {
        let (placement, matrices) = match &unposed.skin {
            Some((skin, joints)) => (Placement::Skin(*skin), 1 + joints.len()),
            None => (Placement::Node(unposed.node), 1),
        };
        let animator = &mut self.rig.animator;
        let (index, first_matrix) = *self.placed.entry(placement).or_insert_with(|| {
            animator.placements.push(placement);
            self.matrix_count += matrices;
            (animator.placements.len() - 1, self.matrix_count - matrices)
        });
        animator.parts.push(PartRest {
            placement: index,
            winding: RestWinding::new(
                &unposed.vertices,
                unposed.world,
                unposed.skin.as_ref().map(|(_, joints)| joints.as_slice()),
            ),
            bounds: PoseBounds::new(&unposed.vertices, &unposed.targets, unposed.skin.is_some()),
        });
        self.rig.parts.push(RigPart {
            range,
            first_vertex: self.rig.vertices.len(),
            first_delta: self.rig.deltas.len(),
            target_count: unposed.targets.len(),
            first_matrix,
        });
        self.rig
            .vertices
            .extend(unposed.vertices.iter().map(rig_vertex));
        for target in &unposed.targets {
            let deltas = (0..unposed.vertices.len()).map(|v| rig_delta(target, v));
            self.rig.deltas.extend(deltas);
        }
        self.morphs.push((Some(unposed.node), unposed.weights));
    }

    /// The rig, its clips played by the animator `animator` makes of each part's node and morph weights.
    pub fn finish(
        mut self,
        animator: impl FnOnce(Vec<(Option<usize>, Vec<f32>)>) -> Animator,
    ) -> FlatRig {
        self.rig.animator.animator = animator(self.morphs);
        self.rig
    }
}

fn rig_vertex(v: &Vertex) -> RigVertex {
    RigVertex {
        position: v.position,
        normal: v.normal,
        tangent: v.tangent,
        joints: v.joints.map(|joint| joint as u16),
        weights: v.weights,
    }
}

/// How `target` moves vertex `v`; a list the target leaves out or ends early moves nothing.
fn rig_delta(target: &MorphTarget, v: usize) -> RigDelta {
    let delta = |deltas: &[Vec3]| deltas.get(v).map_or([0.0; 3], |delta| delta.to_array());
    RigDelta {
        position: delta(&target.position_deltas),
        normal: delta(&target.normal_deltas),
        tangent: delta(&target.tangent_deltas),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::flat::{load_flat, FlatModel, FlatVertex};
    use crate::gltf_loader::LoadOptions;
    use crate::scene::blend_morph_targets;
    use crate::skin::skin_vertex;
    use crate::{load_gltf, CpuScene};

    fn path(name: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/assets")
            .join(name)
    }

    pub(crate) fn flat(name: &str) -> FlatModel {
        load_flat(path(name), &LoadOptions::default()).expect("the fixture loads")
    }

    /// Past every clip: the file's own pose.
    pub(crate) const AT_REST: usize = usize::MAX;

    /// Part `part` posed as `vertex_pose.slang` poses it: the morphs summed, then the weighted matrices.
    pub(crate) fn posed(
        rig: &FlatRig,
        part: usize,
        vertex_count: usize,
    ) -> Vec<(Vec3, Vec3, Vec3, f32)> {
        let (part, pose) = (&rig.parts[part], &rig.animator.poses()[part]);
        let weights = &rig.animator.weights()[pose.first_weight..][..pose.weight_count];
        let matrices = &rig.animator.matrices()[part.first_matrix..];
        let matrix = |i: usize| {
            let mut rows = [0.0; 16];
            rows[..12].copy_from_slice(&matrices[i]);
            rows[15] = 1.0;
            Mat4::from_cols_array(&rows).transpose()
        };
        (0..vertex_count)
            .map(|v| {
                let vertex = &rig.vertices[part.first_vertex + v];
                let mut position = Vec3::from_array(vertex.position);
                let mut normal = Vec3::from_array(vertex.normal);
                let mut tangent = Vec3::from_slice(&vertex.tangent[..3]);
                for weight in weights {
                    let target = weight.target as usize;
                    let delta = &rig.deltas[part.first_delta + target * vertex_count + v];
                    position += Vec3::from_array(delta.position) * weight.weight;
                    normal += Vec3::from_array(delta.normal) * weight.weight;
                    tangent += Vec3::from_array(delta.tangent) * weight.weight;
                }
                let total: f32 = vertex.weights.iter().sum();
                let m = if total <= 1e-4 {
                    matrix(0)
                } else {
                    let blend = |m: Mat4, k: usize| {
                        m + matrix(1 + vertex.joints[k] as usize) * vertex.weights[k]
                    };
                    (0..4).fold(Mat4::ZERO, blend) * (1.0 / total)
                };
                let linear = glam::Mat3::from_mat4(m);
                (
                    m.transform_point3(position),
                    (linear.inverse().transpose() * normal).normalize_or_zero(),
                    (linear * tangent).normalize_or_zero(),
                    vertex.tangent[3] * linear.determinant().signum(),
                )
            })
            .collect()
    }

    fn part_vertices(model: &FlatModel, part: usize) -> &[FlatVertex] {
        let range = &model.ranges[model.rig.parts[part].range];
        &model.vertices[range.vertex_base..][..range.vertex_count]
    }

    /// The rig at the file's pose lands on the baked vertices, so a clip starts from what a still engine draws.
    #[test]
    fn a_rig_at_rest_is_the_baked_model() {
        for name in [
            "cube_animated.gltf",
            "moving_parts.gltf",
            "skinned_bar.gltf",
            "skinned_bar_quantized.gltf",
            "instanced_props.gltf",
        ] {
            let mut model = flat(name);
            assert!(!model.rig.parts.is_empty(), "{name}");
            assert!(model.rig.animator.pose(AT_REST, 0.0).parts, "{name}");
            for part in 0..model.rig.parts.len() {
                let baked = part_vertices(&model, part);
                for (v, (p, n, t, sign)) in
                    posed(&model.rig, part, baked.len()).into_iter().enumerate()
                {
                    let expected = &baked[v];
                    let close = |a: Vec3, b: &[f32]| a.abs_diff_eq(Vec3::from_slice(&b[..3]), 1e-5);
                    assert!(
                        close(p, &expected.position)
                            && close(n, &expected.normal)
                            && close(t, &expected.tangent)
                            && sign == expected.tangent[3],
                        "{name} part {part} vertex {v}: {p} {n} {t} {sign}, baked {expected:?}"
                    );
                }
            }
        }
    }

    /// Each fixture's rig and scene agree along the whole clip, and every posed vertex lies in the part's box.
    #[test]
    fn a_rig_plays_what_the_scene_does() {
        let mut played = 0;
        // Each part's primitive in the scene, which keeps the file's order where the flat model moves it to the end.
        for (name, clip, primitives) in [
            ("cube_animated.gltf", 0, &[0][..]),
            ("skinned_bar.gltf", 0, &[0]),
            ("moving_parts.gltf", 0, &[1, 2, 3]),
            ("moving_parts.gltf", 1, &[1, 2, 3]),
            // A prop's two primitives, then each of a tree's at its two instances.
            ("instanced_props.gltf", 0, &[15, 16, 17, 18, 19, 20]),
        ] {
            let scene: CpuScene = load_gltf(path(name)).expect("the fixture loads");
            let mut animator = Animator::for_scene(&scene);
            let mut model = flat(name);
            assert_eq!(model.rig.parts.len(), primitives.len(), "{name}");
            for step in 0..8 {
                let time = f64::from(step) * 0.37;
                animator.pose(clip, time);
                model.rig.animator.pose(clip, time);
                for (part, &index) in primitives.iter().enumerate() {
                    let prim = &scene.primitives[index];
                    let morphed = blend_morph_targets(
                        &prim.vertices,
                        &prim.morph_targets,
                        animator.morph_weights(index),
                    );
                    let skin = prim.skin_index.map(|skin| &scene.skins[skin]);
                    let joints =
                        skin.map_or_else(Vec::new, |skin| joint_matrices(skin, animator.world()));
                    let node = match (skin, prim.node_index) {
                        (None, Some(node)) => animator.world()[node],
                        _ => Mat4::IDENTITY,
                    };
                    let pose = model.rig.animator.poses()[part];
                    let slack = Vec3::splat(1e-4);
                    for (vertex, (p, ..)) in
                        morphed
                            .iter()
                            .zip(posed(&model.rig, part, prim.vertices.len()))
                    {
                        let expected =
                            Vec3::from_array(skin_vertex(vertex, &joints, node).position);
                        assert!(
                            p.abs_diff_eq(expected, 1e-5),
                            "{name} at {time}: {p} {expected}"
                        );
                        assert!(
                            (Vec3::from_array(pose.min) - slack).cmple(p).all()
                                && p.cmple(Vec3::from_array(pose.max) + slack).all(),
                            "{name} at {time}: {p} outside {pose:?}"
                        );
                        played += 1;
                    }
                }
            }
        }
        assert!(played > 0, "no fixture had a moving part");
    }

    /// What moves comes last, whatever its place in the file, so one acceleration structure holds what stands still.
    #[test]
    fn the_moving_ranges_follow_the_still_ones() {
        let model = flat("moving_parts.gltf");
        let ranges: Vec<usize> = model.rig.parts.iter().map(|part| part.range).collect();
        assert_eq!((model.ranges.len(), ranges), (5, vec![2, 3, 4]));
        let targets: Vec<usize> = model.rig.parts.iter().map(|p| p.target_count).collect();
        assert_eq!(targets, [0, 0, 2], "the slider, the bar, the grower");
        assert_eq!(
            model.rig.animator.matrix_count(),
            1 + 3 + 1,
            "the bar has its own and one per joint"
        );
        assert_eq!(model.rig.animator.weight_capacity(), 2);
    }

    #[test]
    fn a_pose_reports_its_weights_its_lights_and_a_mirrored_part() {
        let mut animator = flat("moving_parts.gltf").rig.animator;
        assert!(animator.pose(0, 0.5).lights, "the lamp left its place");
        let weights: Vec<(u32, f32)> = animator
            .weights()
            .iter()
            .map(|w| (w.target, w.weight))
            .collect();
        assert_eq!(weights, [(0, 0.5), (1, 0.25)]);
        assert_eq!(animator.lights().count(), 1);
        assert!(animator
            .poses()
            .iter()
            .all(|pose| pose.winding == Winding::Kept));

        animator.pose(1, 0.75);
        let windings: Vec<Winding> = animator.poses().iter().map(|pose| pose.winding).collect();
        assert_eq!(
            windings,
            [Winding::Reversed, Winding::Kept, Winding::Kept],
            "the slider's x is negative"
        );
        assert!(animator.weights().is_empty(), "back at the file's zero");
        assert_eq!(animator.weight_capacity(), 2, "whatever the pose");
    }

    #[test]
    fn a_joint_a_clip_mirrors_leaves_its_parts_winding_unsure() {
        let mut animator = flat("skinned_mirroring.gltf").rig.animator;
        animator.pose(0, 0.25);
        assert_eq!(animator.poses()[0].winding, Winding::Kept);
        animator.pose(0, 0.75);
        assert_eq!(animator.poses()[0].winding, Winding::Unsure);
    }

    #[test]
    fn a_repeated_pose_changes_nothing_and_a_still_file_has_no_rig() {
        let mut rig = flat("cube_animated.gltf").rig;
        assert_eq!(rig.animator.matrix_count(), 1);
        assert!(rig.animator.pose(0, 0.5).parts);
        assert_eq!(rig.animator.matrices().len(), rig.animator.matrix_count());
        assert_eq!(rig.animator.pose(0, 0.5), PoseChange::default());
        assert!(rig.animator.pose(0, 0.75).parts, "the next frame moves it");
        assert!(
            !rig.animator.pose(0, 2.75).parts,
            "a whole clip later it stands where it stood"
        );
        assert_eq!(flat("cube.gltf").rig, FlatRig::default());
    }

    #[test]
    fn the_layouts_are_the_ones_the_compute_pass_reads() {
        assert_eq!(size_of::<RigVertex>(), 64);
        assert_eq!(std::mem::offset_of!(RigVertex, joints), 40);
        assert_eq!(std::mem::offset_of!(RigVertex, weights), 48);
        assert_eq!(size_of::<RigDelta>(), 36);
        assert_eq!(size_of::<PoseWeight>(), 8);
    }
}
