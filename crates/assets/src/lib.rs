//! CPU-side asset loading shared by the WebGPU renderer and BeschleunigerBallett's C++ engine (through `kataglyphis_cxx_bridge`).

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]
// The C++ engine links this crate through the bridge, where its sanitizers and FuzzTest cannot reach.
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]

mod accessor_check;
pub mod alias_table;
pub mod animation;
pub mod animator;
mod attributes;
#[doc(hidden)]
pub mod basis;
#[doc(hidden)]
pub mod bc_decode;
pub mod bounds;
pub mod bvh;
pub mod clustering;
pub mod color_lut;
pub mod coverage;
pub mod edits;
pub mod emitter_table;
mod files;
pub mod flat;
pub mod glowing;
mod gltf_images;
pub mod gltf_loader;
pub mod hdr_export;
pub mod image_decode;
mod instancing;
pub mod ktx2_loader;
mod ktx2_zstd;
pub mod levels;
mod material_layers;
pub mod mesh_levels;
mod meshopt;
#[doc(hidden)]
pub mod meshopt_codec;
pub mod obj;
mod parallel;
pub mod pick;
pub mod qem;
pub mod rig;
pub mod scene;
pub mod scene_meta;
pub mod skin;
pub mod sky_table;
pub mod sky_visibility;
pub mod skybox;
#[cfg(not(target_arch = "wasm32"))]
pub mod trace_bvh;
pub mod wireframe;

pub use gltf_loader::{
    load_gltf, load_gltf_slice, load_gltf_slice_with, load_gltf_with, LoadOptions,
};
pub use scene::{CpuMaterial, CpuPrimitive, CpuScene, CpuTexture};
