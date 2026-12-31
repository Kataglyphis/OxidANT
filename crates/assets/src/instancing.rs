//! `EXT_mesh_gpu_instancing`, and one mesh placed many times: where each copy stands, and a copy with its place baked.

use anyhow::{ensure, Context as _};
use glam::{Mat3, Mat4, Quat, Vec3, Vec4};
use gltf::json::Value;

use crate::accessor_check::check_instance_attribute;
use crate::attributes::read_f32;
use crate::gltf_loader::Geometry;
use crate::scene::{CpuPrimitive, Vertex};

pub(crate) const EXTENSION: &str = "EXT_mesh_gpu_instancing";

/// The most vertices one node's instances may be copied to: past it a load fails instead of running out of memory.
const MAX_COPIED_VERTICES: usize = 1 << 26;

/// Where `node`'s instances stand in its own space; `None` for a node that draws its mesh once.
pub(crate) fn read_instances(
    node: &gltf::Node,
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
) -> anyhow::Result<Option<Vec<Mat4>>> {
    let Some(extension) = node.extension_value(EXTENSION) else {
        return Ok(None);
    };
    if node.skin().is_some() {
        // The extension multiplies by the node's transform, which glTF ignores for a skinned mesh.
        log::warn!(
            "glTF node {}: its skin places it, so {EXTENSION} is ignored and it draws once",
            node.index()
        );
        return Ok(None);
    }
    transforms(extension, document, buffers)
        .with_context(|| format!("node {}'s {EXTENSION}", node.index()))
}

fn transforms(
    extension: &Value,
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
) -> anyhow::Result<Option<Vec<Mat4>>> {
    let translation = attribute(extension, "TRANSLATION", document)?;
    let rotation = attribute(extension, "ROTATION", document)?;
    let scale = attribute(extension, "SCALE", document)?;
    let counts: Vec<usize> = [&translation, &rotation, &scale]
        .into_iter()
        .flatten()
        .map(gltf::Accessor::count)
        .collect();
    // Only custom attributes, or none: every copy would lie in the same place.
    let Some(&count) = counts.first() else {
        return Ok(None);
    };
    ensure!(
        counts.iter().all(|other| *other == count),
        "its attributes differ in length"
    );
    let translations = values::<3>(translation, [0.0; 3], count, buffers)?;
    let rotations = values::<4>(rotation, [0.0, 0.0, 0.0, 1.0], count, buffers)?;
    let scales = values::<3>(scale, [1.0; 3], count, buffers)?;
    let placed: Vec<Mat4> = translations
        .into_iter()
        .zip(rotations)
        .zip(scales)
        .map(|((translation, rotation), scale)| {
            // Normalized bytes and shorts are a unit quaternion only to their precision.
            let rotation = Quat::from_vec4(Vec4::from_array(rotation).normalize_or(Vec4::W));
            Mat4::from_scale_rotation_translation(
                Vec3::from_array(scale),
                rotation,
                Vec3::from_array(translation),
            )
        })
        .collect();
    ensure!(
        placed.iter().all(|at| at.is_finite()),
        "an instance's transform is not finite"
    );
    Ok(Some(placed))
}

/// The accessor attribute `name` names, checked; `None` when the extension leaves it out.
fn attribute<'a>(
    extension: &Value,
    name: &str,
    document: &'a gltf::Document,
) -> anyhow::Result<Option<gltf::Accessor<'a>>> {
    let Some(index) = extension.get("attributes").and_then(|a| a.get(name)) else {
        return Ok(None);
    };
    let accessor = index
        .as_u64()
        .and_then(|index| document.accessors().nth(usize::try_from(index).ok()?))
        .with_context(|| format!("{name} names accessor {index}, which does not exist"))?;
    check_instance_attribute(&accessor, name == "ROTATION").context(name.to_owned())?;
    Ok(Some(accessor))
}

/// `accessor`'s elements, or `count` times `absent` without one.
fn values<const N: usize>(
    accessor: Option<gltf::Accessor>,
    absent: [f32; N],
    count: usize,
    buffers: &[gltf::buffer::Data],
) -> anyhow::Result<Vec<[f32; N]>>
where
    [f32; N]: gltf::accessor::Item,
    [i8; N]: gltf::accessor::Item,
    [u8; N]: gltf::accessor::Item,
    [i16; N]: gltf::accessor::Item,
    [u16; N]: gltf::accessor::Item,
{
    match accessor {
        Some(accessor) => read_f32::<N>(accessor, buffers).context("an attribute has no data"),
        None => Ok(vec![absent; count]),
    }
}

/// Refuses to copy `vertices` vertices to each of `instances` places when that is past [`MAX_COPIED_VERTICES`].
pub(crate) fn check_copies(instances: &[Mat4], vertices: usize) -> anyhow::Result<()> {
    let copied = instances.len().saturating_mul(vertices);
    ensure!(
        copied <= MAX_COPIED_VERTICES,
        "{EXTENSION} makes {copied} vertices of one mesh, over {MAX_COPIED_VERTICES}"
    );
    Ok(())
}

/// Whether one stored mesh can stand at `world`: Vulkan refuses an instance matrix without an inverse.
pub(crate) fn can_share(world: &Mat4) -> bool {
    // A tiny scale far from the origin has a determinant, but its inverse overflows.
    world.is_finite()
        && Mat3::from_mat4(*world).determinant().is_normal()
        && world.inverse().is_finite()
}

/// `primitive`, its node's, at each of `instances`. A clip replaces a moving node's transform, so there a copy's place
/// goes into its vertices; elsewhere it goes into the transform, and no clip may reset that to the node's.
pub(crate) fn instance_primitive(
    primitive: &CpuPrimitive,
    instances: &[Mat4],
    moves: bool,
) -> anyhow::Result<Vec<CpuPrimitive>> {
    check_copies(instances, primitive.vertices.len())?;
    let copies = instances.iter().map(|at| {
        let mut copy = primitive.clone();
        if moves {
            let placed = Geometry {
                vertices: copy.vertices,
                indices: copy.indices,
                morph_targets: copy.morph_targets,
            }
            .placed(*at);
            copy.vertices = placed.vertices;
            copy.indices = placed.indices;
            copy.morph_targets = placed.morph_targets;
        } else {
            copy.transform = primitive.transform * *at;
            copy.node_index = None;
        }
        copy
    });
    Ok(copies.collect())
}

/// What a transform makes of a vertex and of a triangle.
pub(crate) struct Frame {
    world: Mat4,
    linear: Mat3,
    normal: Mat3,
    mirrored: bool,
}

impl Frame {
    pub fn new(world: Mat4) -> Self {
        let linear = Mat3::from_mat4(world);
        Self {
            world,
            linear,
            normal: linear.inverse().transpose(),
            mirrored: linear.determinant() < 0.0,
        }
    }

    /// `vertex` moved, its normal and tangent of unit length again and its handedness turned by a mirror.
    pub fn vertex(&self, vertex: &Vertex) -> Vertex {
        let tangent = self.moved_tangent(vertex).normalize_or_zero();
        let handedness = if self.mirrored { -1.0 } else { 1.0 };
        Vertex {
            position: self
                .world
                .transform_point3(Vec3::from_array(vertex.position))
                .to_array(),
            normal: self.moved_normal(vertex).normalize_or_zero().to_array(),
            tangent: [
                tangent.x,
                tangent.y,
                tangent.z,
                vertex.tangent[3] * handedness,
            ],
            ..*vertex
        }
    }

    /// The triangle's corners, two of them swapped by a mirror so that its front stays its front.
    pub fn triangle(&self, [a, b, c]: [u32; 3]) -> [u32; 3] {
        if self.mirrored {
            [a, c, b]
        } else {
            [a, b, c]
        }
    }

    fn moved_normal(&self, vertex: &Vertex) -> Vec3 {
        self.normal * Vec3::from_array(vertex.normal)
    }

    fn moved_tangent(&self, vertex: &Vertex) -> Vec3 {
        self.linear * Vec3::from_slice(&vertex.tangent[..3])
    }
}

impl Geometry {
    /// The geometry moved by `at` within its mesh's space, its morph targets with it.
    pub(crate) fn placed(mut self, at: Mat4) -> Self {
        let frame = Frame::new(at);
        // `Frame::vertex` rescales a vertex's normal and tangent to unit length, so their deltas take the same factor.
        let rescale = |direction: Vec3| {
            let factor = direction.length_recip();
            if factor.is_finite() {
                factor
            } else {
                1.0
            }
        };
        let vertices = &self.vertices;
        for target in &mut self.morph_targets {
            for delta in &mut target.position_deltas {
                *delta = frame.linear * *delta;
            }
            for (delta, vertex) in target.normal_deltas.iter_mut().zip(vertices) {
                *delta = frame.normal * *delta * rescale(frame.moved_normal(vertex));
            }
            for (delta, vertex) in target.tangent_deltas.iter_mut().zip(vertices) {
                *delta = frame.linear * *delta * rescale(frame.moved_tangent(vertex));
            }
        }
        for vertex in &mut self.vertices {
            *vertex = frame.vertex(vertex);
        }
        for corners in self.indices.as_chunks_mut::<3>().0 {
            *corners = frame.triangle(*corners);
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{blend_morph_targets, MorphTarget};

    fn vertex(position: [f32; 3], normal: [f32; 3]) -> Vertex {
        Vertex {
            position,
            normal,
            tangent: [0.6, 0.0, 0.8, 1.0],
            ..bytemuck::Zeroable::zeroed()
        }
    }

    fn morphing_triangle() -> Geometry {
        let deltas = |by: f32| vec![Vec3::new(by, 0.2, -by), Vec3::Y * by, Vec3::X * by];
        Geometry {
            vertices: vec![
                vertex([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
                vertex([1.0, 0.0, 0.0], [0.6, 0.8, 0.0]),
                vertex([0.0, 0.0, 1.0], [0.0, 0.6, 0.8]),
            ],
            indices: vec![0, 1, 2],
            morph_targets: vec![MorphTarget {
                position_deltas: deltas(0.5),
                normal_deltas: deltas(0.3),
                tangent_deltas: deltas(0.1),
            }],
        }
    }

    /// A clip morphs a copy after its place was baked in, so either order must give the same surface.
    #[test]
    fn a_placed_copy_morphs_as_the_mesh_does_before_it_is_placed() {
        let at = Mat4::from_scale_rotation_translation(
            Vec3::new(-1.5, 0.5, 2.0),
            Quat::from_rotation_y(0.7),
            Vec3::new(3.0, 1.0, -2.0),
        );
        let mesh = morphing_triangle();
        let blended = blend_morph_targets(&mesh.vertices, &mesh.morph_targets, &[0.8]);
        let expected: Vec<Vertex> = blended.iter().map(|v| Frame::new(at).vertex(v)).collect();
        let copy = mesh.placed(at);
        assert_eq!(copy.indices, [0, 2, 1], "a mirror turns the winding");
        let morphed = blend_morph_targets(&copy.vertices, &copy.morph_targets, &[0.8]);
        for (got, want) in morphed.iter().zip(&expected) {
            for (got, want) in [(got.position, want.position), (got.normal, want.normal)] {
                assert!(Vec3::from_array(got).abs_diff_eq(Vec3::from_array(want), 1e-5));
            }
            let tangents = (
                Vec4::from_array(got.tangent),
                Vec4::from_array(want.tangent),
            );
            assert!(tangents.0.abs_diff_eq(tangents.1, 1e-5), "{tangents:?}");
            assert_eq!(got.tangent[3], -1.0, "and the handedness");
        }
    }

    #[test]
    fn a_vertex_without_a_normal_keeps_its_deltas_finite() {
        let mut mesh = morphing_triangle();
        mesh.vertices[0].normal = [0.0; 3];
        let copy = mesh.placed(Mat4::from_scale(Vec3::splat(2.0)));
        let delta = copy.morph_targets[0].normal_deltas[0];
        assert!(delta.is_finite() && delta != Vec3::ZERO, "{delta}");
    }

    #[test]
    fn only_a_finite_matrix_with_an_inverse_is_shared() {
        assert!(can_share(&Mat4::from_scale(Vec3::new(-1.0, 2.0, 0.5))));
        assert!(!can_share(&Mat4::from_scale(Vec3::new(1.0, 1.0, 0.0))));
        assert!(!can_share(&Mat4::from_translation(Vec3::X * f32::INFINITY)));
        assert!(!can_share(&Mat4::from_scale(Vec3::splat(1e30))));
        let far = Mat4::from_translation(Vec3::X * 1e30);
        assert!(!can_share(&(far * Mat4::from_scale(Vec3::splat(1e-12)))));
    }

    #[test]
    fn copies_past_the_limit_are_an_error() {
        let places = [Mat4::IDENTITY; 4];
        assert!(check_copies(&places, MAX_COPIED_VERTICES / 4).is_ok());
        let refused = check_copies(&places, MAX_COPIED_VERTICES / 4 + 1).unwrap_err();
        assert!(refused.to_string().contains(EXTENSION), "{refused}");
    }
}
