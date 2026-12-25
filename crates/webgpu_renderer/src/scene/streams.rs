//! A mesh's vertices as the raster passes read them, split by use: what shading reads, and a skin's joints apart from it.

use super::{Vertex, VertexLayout};

/// What the passes that shade read of a [`Vertex`], in the order and the 72 bytes of the C++ engine's.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct BaseVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 4],
    pub uv: [f32; 2],
    pub tangent: [f32; 4],
    pub uv1: [f32; 2],
}

impl From<&Vertex> for BaseVertex {
    fn from(v: &Vertex) -> Self {
        Self {
            position: v.position,
            normal: v.normal,
            color: v.color,
            uv: v.uv,
            tangent: v.tangent,
            uv1: v.uv1,
        }
    }
}

impl VertexLayout for BaseVertex {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<BaseVertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        // The locations are forward.slang's `VsIn`'s; entries stay in field order, which sets the offsets.
        attributes: &wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x4, 3 => Float32x2, 4 => Float32x4, 5 => Float32x2
        ],
    };
}

/// A vertex's position alone, all that an opaque shadow caster reads.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct PositionVertex(pub [f32; 3]);

impl From<&Vertex> for PositionVertex {
    fn from(v: &Vertex) -> Self {
        Self(v.position)
    }
}

impl VertexLayout for PositionVertex {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<PositionVertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3],
    };
}

/// A vertex's joints and weights, which the vertex stage reads from a storage buffer by vertex index.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SkinVertex {
    pub joints: [f32; 4],
    pub weights: [f32; 4],
}

impl From<&Vertex> for SkinVertex {
    fn from(v: &Vertex) -> Self {
        Self {
            joints: v.joints,
            weights: v.weights,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::mem::offset_of;

    use super::*;
    use crate::render::pod_layout::{assert_matches_wgsl, pod_layout, wgsl};

    const VERTEX: Vertex = Vertex {
        position: [1.0, 2.0, 3.0],
        normal: [4.0, 5.0, 6.0],
        uv: [7.0, 8.0],
        tangent: [9.0, 10.0, 11.0, 12.0],
        joints: [13.0, 14.0, 15.0, 16.0],
        weights: [17.0, 18.0, 19.0, 20.0],
        color: [21.0, 22.0, 23.0, 24.0],
        uv1: [25.0, 26.0],
    };

    /// `Src/shared/scene/Vertex.hpp` of the C++ engine: position, normal, color, uv, tangent, uv1.
    #[test]
    fn the_base_stream_is_the_cpp_engines_vertex() {
        let offsets = [
            offset_of!(BaseVertex, position),
            offset_of!(BaseVertex, normal),
            offset_of!(BaseVertex, color),
            offset_of!(BaseVertex, uv),
            offset_of!(BaseVertex, tangent),
            offset_of!(BaseVertex, uv1),
        ];
        assert_eq!(offsets, [0, 12, 24, 40, 48, 64]);
        assert_eq!(std::mem::size_of::<BaseVertex>(), 72);
        for (attribute, offset) in BaseVertex::LAYOUT.attributes.iter().zip(offsets) {
            assert_eq!(attribute.offset, offset as u64);
        }
    }

    /// Every number of a vertex is in a stream, and each once but for the position.
    #[test]
    fn the_streams_hold_the_whole_vertex() {
        let mut numbers: Vec<f32> = Vec::new();
        numbers.extend(bytemuck::cast::<BaseVertex, [f32; 18]>((&VERTEX).into()));
        numbers.extend(bytemuck::cast::<SkinVertex, [f32; 8]>((&VERTEX).into()));
        numbers.sort_by(f32::total_cmp);
        assert!(numbers.iter().copied().eq((1..=26_u8).map(f32::from)));
        assert_eq!(PositionVertex::from(&VERTEX).0, VERTEX.position);
        assert_eq!(BaseVertex::from(&VERTEX).position, VERTEX.position);
    }

    #[test]
    fn a_skin_vertex_matches_its_wgsl() {
        for shader in ["forward.wgsl", "motion.wgsl"] {
            assert_matches_wgsl(
                &pod_layout!(SkinVertex { joints, weights }),
                &wgsl(shader),
                "SkinVertex_std430_0",
            );
        }
    }
}
