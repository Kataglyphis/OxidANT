//! The cxx bridge BeschleunigerBallett's C++ engine calls; Corrosion's `corrosion_add_cxxbridge` generates its C++ half.
//!
//! One bridge file per area, each in the C++ namespace `kataglyphis::oxidant::<file stem>`: [`gltf`], [`settings`],
//! [`render_scale`], [`quality`], [`camera`], [`animation`], [`cascades`], [`cloud_ambient`], [`color_lut`],
//! [`skybox`], [`atmosphere`], [`frame_math`], [`temporal`], [`denoise`], [`light_tiles`], [`debug_view`],
//! [`debug_lines`], [`lod`], [`occlusion`], [`particles`], [`reference`], [`views`], [`scene_tools`], [`adapters`],
//! [`trace_scene`], [`emitters`], [`edits`] and [`diagnostics`]. Every bridged function runs inside `guarded`, since the
//! engine builds without exceptions: the loader's calls return their errors as values, the others, which have none, their
//! type's zero value on a panic (`nothing`); a path arrives as UTF-8 bytes. `contract.rs` holds every bridge file to that.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

pub mod adapters;
pub mod animation;
pub mod atmosphere;
pub mod camera;
pub mod cascades;
pub mod cloud_ambient;
pub mod color_lut;
#[cfg(test)]
mod contract;
pub mod debug_lines;
pub mod debug_view;
pub mod denoise;
pub mod diagnostics;
pub mod edits;
pub mod emitters;
pub mod frame_math;
pub mod gltf;
pub mod hdr_display;
pub mod light_tiles;
pub mod lod;
pub mod occlusion;
pub mod particles;
pub mod quality;
pub mod reference;
pub mod render_scale;
pub mod scene_tools;
pub mod settings;
pub mod skybox;
pub mod temporal;
pub mod trace_scene;
pub mod views;

// One guard for both C++ bridges: AccelerANTgine's links the same support crate.
pub(crate) use kataglyphis_bridge_support::{guarded, nothing};
