//! Skinning on the CPU as `forward.slang` skins: each joint's matrix, and a vertex through its weighted joints.

use std::collections::BTreeSet;

use glam::{Mat3, Mat4, Vec3};

use crate::scene::{CpuSkin, Vertex};

/// The weight below which no joint moves a vertex and its node does, as `forward.slang` draws it.
const UNWEIGHTED: f32 = 1e-4;

/// Whether joints move `v`; an unweighted vertex follows its primitive's own matrix.
pub fn is_weighted(v: &Vertex) -> bool {
    holds(v.weights)
}

fn holds(weights: [f32; 4]) -> bool {
    weights.iter().sum::<f32>() > UNWEIGHTED
}

/// Each joint's world matrix times its inverse bind matrix, as the raster's joint buffer holds them.
pub fn joint_matrices(skin: &CpuSkin, world: &[Mat4]) -> Vec<Mat4> {
    skin.joints
        .iter()
        .enumerate()
        .map(|(j, &node)| {
            let bind = skin
                .inverse_bind_matrices
                .get(j)
                .copied()
                .unwrap_or(Mat4::IDENTITY);
            world.get(node).copied().unwrap_or(Mat4::IDENTITY) * bind
        })
        .collect()
}

/// The matrix [`skin_vertex`] moves `v` by: its joints blended by weight, or `node` when unweighted.
pub fn skin_matrix(v: &Vertex, joints: &[Mat4], node: Mat4) -> Mat4 {
    blend(
        v.joints.map(|joint| joint as usize),
        v.weights,
        joints,
        node,
    )
}

/// [`skin_matrix`] of a vertex kept without its rest: the joints `held` by `weights`, or `node`.
pub fn blend(held: [usize; 4], weights: [f32; 4], joints: &[Mat4], node: Mat4) -> Mat4 {
    if !holds(weights) {
        return node;
    }
    let total: f32 = weights.iter().sum();
    let mut m = Mat4::ZERO;
    for (joint, weight) in held.into_iter().zip(weights) {
        m += joints.get(joint).copied().unwrap_or(Mat4::IDENTITY) * weight;
    }
    m * (1.0 / total)
}

/// One vertex through its weighted joints, or through `node` when unweighted, as `forward.slang` does.
/// `node` is the primitive's own transform: identity for a skinned one, whose node's transform glTF ignores.
pub fn skin_vertex(v: &Vertex, joints: &[Mat4], node: Mat4) -> Vertex {
    let matrix = skin_matrix(v, joints, node);
    let (normal, tangent, handedness) = Pose::new(matrix).frame(v);
    Vertex {
        position: matrix
            .transform_point3(Vec3::from_array(v.position))
            .to_array(),
        normal: normal.to_array(),
        tangent: [tangent.x, tangent.y, tangent.z, handedness],
        ..*v
    }
}

/// Reverses each triangle whose skin mirrors space at two or three of its corners, so its front stays front once
/// posed by `joints`; the corners' tangent signs flip on their own in [`skin_vertex`]. Returns how many it reversed.
pub fn rewind_mirrored_triangles(
    vertices: &[Vertex],
    indices: &mut [u32],
    joints: &[Mat4],
    node: Mat4,
) -> usize {
    let mirrored: Vec<bool> = vertices
        .iter()
        .map(|v| Pose::new(skin_matrix(v, joints, node)).mirrors())
        .collect();
    let mut reversed = 0;
    for triangle in indices.as_chunks_mut::<3>().0 {
        let corners = triangle
            .iter()
            .filter(|&&i| mirrored.get(i as usize).copied().unwrap_or(false))
            .count();
        if corners >= 2 {
            triangle.swap(1, 2);
            reversed += 1;
        }
    }
    reversed
}

/// Whether `m` mirrors space, which reverses a triangle's winding.
pub fn mirrors(m: Mat4) -> bool {
    Mat3::from_mat4(m).determinant() < 0.0
}

/// How a pose winds a primitive's front faces against its indices, which are wound for the file's pose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum Winding {
    #[default]
    Kept = 0,
    /// Every matrix that moves a vertex mirrors where it did not, or the other way round.
    Reversed = 1,
    /// Only some of them do: a triangle's winding tells nothing, its normals do.
    Unsure = 2,
}

/// Which of the matrices that move a primitive's vertices mirror space in the file's pose.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RestWinding {
    /// The primitive's own matrix, unless every vertex hangs from a joint.
    own: Option<bool>,
    joints: Vec<(usize, bool)>,
}

impl RestWinding {
    /// For `vertices` placed by `own`, or by `joints` where the primitive has a skin.
    pub fn new(vertices: &[Vertex], own: Mat4, joints: Option<&[Mat4]>) -> Self {
        let Some(joints) = joints else {
            return Self {
                own: Some(mirrors(own)),
                joints: Vec::new(),
            };
        };
        let used: BTreeSet<usize> = vertices
            .iter()
            .filter(|v| is_weighted(v))
            .flat_map(|v| v.joints.iter().zip(&v.weights))
            .filter(|(_, &weight)| weight != 0.0)
            .map(|(&joint, _)| joint as usize)
            .collect();
        Self {
            own: vertices
                .iter()
                .any(|v| !is_weighted(v))
                .then(|| mirrors(own)),
            joints: used
                .into_iter()
                .map(|joint| (joint, joint_mirrors(joints, joint)))
                .collect(),
        }
    }

    /// The winding once the primitive's own matrix is `own` and its joints' are `joints`.
    pub fn at(&self, own: Mat4, joints: &[Mat4]) -> Winding {
        let own = self.own.map(|rest| mirrors(own) != rest);
        let mut turned = self
            .joints
            .iter()
            .map(|&(joint, rest)| joint_mirrors(joints, joint) != rest)
            .chain(own);
        let first = turned.next().unwrap_or(false);
        if turned.any(|other| other != first) {
            Winding::Unsure
        } else if first {
            Winding::Reversed
        } else {
            Winding::Kept
        }
    }
}

fn joint_mirrors(joints: &[Mat4], joint: usize) -> bool {
    joints.get(joint).is_some_and(|m| mirrors(*m))
}

/// Inverse-transpose of a model matrix, identity when singular.
/// Zero-scale nodes (how exporters hide objects) are common; a NaN normal matrix shades garbage.
pub fn normal_matrix_of(model: Mat4) -> Mat4 {
    let inv = model.inverse();
    if inv.is_finite() {
        inv.transpose()
    } else {
        Mat4::IDENTITY
    }
}

/// A transform with its normal matrix and mirror sign, worked out once for all of a primitive's vertices.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    model: Mat4,
    normal: Mat4,
    mirror: f32,
}

impl Pose {
    pub fn new(model: Mat4) -> Self {
        let mirror = if mirrors(model) { -1.0 } else { 1.0 };
        Self {
            model,
            normal: normal_matrix_of(model),
            mirror,
        }
    }

    pub fn model(&self) -> Mat4 {
        self.model
    }

    /// Whether the transform mirrors space, which reverses a triangle's winding.
    pub fn mirrors(&self) -> bool {
        self.mirror < 0.0
    }

    /// The normal, tangent and bitangent sign of `v`; a mirroring pose flips the sign, as the raster does.
    pub fn frame(&self, v: &Vertex) -> (Vec3, Vec3, f32) {
        let normal = self.normal.transform_vector3(Vec3::from_array(v.normal));
        let tangent =
            self.model
                .transform_vector3(Vec3::new(v.tangent[0], v.tangent[1], v.tangent[2]));
        (
            normal.normalize_or_zero(),
            tangent.normalize_or_zero(),
            v.tangent[3] * self.mirror,
        )
    }
}

#[cfg(test)]
mod tests {
    use bytemuck::Zeroable;

    use super::*;

    /// A vertex fully weighted to `joint`, or unweighted for `None`.
    fn on(joint: Option<f32>) -> Vertex {
        Vertex {
            joints: [joint.unwrap_or(0.0), 0.0, 0.0, 0.0],
            weights: [if joint.is_some() { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0],
            ..Vertex::zeroed()
        }
    }

    /// Two or three mirrored corners reverse a triangle, one or none keep it; an out-of-range index counts as upright.
    #[test]
    fn a_triangle_follows_the_mirror_of_most_of_its_corners() {
        let joints = [Mat4::IDENTITY, Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0))];
        // 0 and 1 upright, 2 and 3 mirrored, 4 unweighted on the node.
        let vertices = [
            on(Some(0.0)),
            on(Some(0.0)),
            on(Some(1.0)),
            on(Some(1.0)),
            on(None),
        ];
        let mut indices = [0, 1, 4, 2, 3, 2, 2, 3, 0, 2, 0, 1, 2, 3, 99, 0, 2, 4];
        let reversed = rewind_mirrored_triangles(&vertices, &mut indices, &joints, Mat4::IDENTITY);
        assert_eq!(reversed, 3);
        assert_eq!(
            indices,
            [0, 1, 4, 2, 2, 3, 2, 0, 3, 2, 0, 1, 2, 99, 3, 0, 2, 4]
        );
    }

    /// Only what moves a vertex counts, and only against the file's pose, which the triangles are wound for.
    #[test]
    fn a_pose_that_mirrors_some_joints_leaves_the_winding_unsure() {
        let mirror = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
        let (upright, turned) = (Mat4::IDENTITY, mirror);
        // Joint 2 moves nothing; joint 1 mirrors in the file already.
        let vertices = [on(Some(0.0)), on(Some(1.0))];
        let rest = RestWinding::new(&vertices, upright, Some(&[upright, turned, upright]));
        let at = |joints: [Mat4; 3]| rest.at(turned, &joints);
        assert_eq!(at([upright, turned, turned]), Winding::Kept);
        assert_eq!(at([turned, upright, upright]), Winding::Reversed);
        assert_eq!(at([turned, turned, upright]), Winding::Unsure);
        assert_eq!(at([upright, upright, upright]), Winding::Unsure);

        let half_held = RestWinding::new(&[on(Some(0.0)), on(None)], upright, Some(&[upright]));
        assert_eq!(half_held.at(upright, &[turned]), Winding::Unsure);
        let unskinned = RestWinding::new(&[on(None)], turned, None);
        assert_eq!(unskinned.at(turned, &[]), Winding::Kept);
        assert_eq!(unskinned.at(upright, &[]), Winding::Reversed);
    }

    /// An unweighted vertex follows the node, so a mirroring node reverses its triangles too.
    #[test]
    fn unweighted_corners_follow_the_node() {
        let vertices = [on(None), on(None), on(None)];
        let mut indices = [0, 1, 2];
        let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
        assert_eq!(
            rewind_mirrored_triangles(&vertices, &mut indices, &[], mirror),
            1
        );
        assert_eq!(indices, [0, 2, 1]);
    }
}
