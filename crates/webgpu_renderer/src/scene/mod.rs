//! CPU-side scene produced by the asset loaders and consumed by the render passes.

pub mod camera;
pub mod controller;
pub mod fly;
pub mod streams;
// The viewport moved to kataglyphis_render_core, which the C++ engine links without wgpu; the docs link it (docs/ci.md).
#[doc(no_inline)]
pub use kataglyphis_render_core::viewport;

// The CPU types live in kataglyphis_assets, which the C++ engine links without wgpu.
pub use kataglyphis_assets::scene::*;
pub use kataglyphis_assets::{clustering, qem};
pub use streams::{BaseVertex, PositionVertex, SkinVertex};

/// A type's wgpu vertex-buffer layout.
pub trait VertexLayout {
    const LAYOUT: wgpu::VertexBufferLayout<'static>;
}

/// A per-instance transform as four vec4 columns, since mat4 has no vertex-attribute format.
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct InstanceRaw {
    pub model: [[f32; 4]; 4],
}

impl InstanceRaw {
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<InstanceRaw>() as wgpu::BufferAddress,
        // The whole point: advance once per INSTANCE, not per vertex.
        step_mode: wgpu::VertexStepMode::Instance,
        // forward.slang's `Instance`.
        attributes: &wgpu::vertex_attr_array![6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4],
    };

    pub const IDENTITY: Self = Self {
        model: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
}
