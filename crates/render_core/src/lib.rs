//! The renderers' shared CPU half, without wgpu, winit or egui: `kataglyphis_cxx_bridge` links it for the C++ engine
//! and `kataglyphis_webgpu_renderer` re-exports it under its old paths. A module moves here in the change that bridges it.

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

pub mod adapter_class;
pub mod adapter_list;
pub mod atmosphere;
pub mod cascades;
mod clamp;
pub mod clouds;
pub mod color;
pub mod debug_lines;
pub mod debug_view;
pub mod denoise;
pub mod flight;
pub mod fly_speed;
pub mod fog;
pub mod framing;
pub mod frustum;
pub mod fxaa_mode;
pub mod gizmo;
pub mod hdr_display;
pub mod history;
pub mod layout_settings;
mod lenient;
pub mod lens;
pub mod load_notice;
pub mod lod;
pub mod model_transform;
pub mod occlusion;
pub mod orbit_camera;
pub mod orbit_controls;
pub mod outline;
pub mod particles;
pub mod path_target;
pub mod photo_sun;
pub mod picture_settings;
pub mod playback;
pub mod preference_book;
pub mod preferences;
pub mod quality;
pub mod raster_path;
pub mod ray;
pub mod render_scale;
pub mod scene_tools;
pub mod screen_view;
pub mod shader_limits;
pub mod shadow_settings;
pub mod shot;
pub mod sun;
pub mod temporal;
pub mod text_store;
pub mod tile_grid;
pub mod trace_settings;
pub mod traced_occlusion;
pub mod view_book;
pub mod viewport;
pub mod views;
