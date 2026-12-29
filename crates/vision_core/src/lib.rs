//! The detector's shared CPU half without ORT, tract or environment reads: frames to the NCHW tensor, rows to detections,
//! one box per object.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]
// A bridge may link this crate for the C++ detector, where its sanitizers and FuzzTest cannot reach.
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

pub mod decode;
pub mod detection;
pub mod overlap;
pub mod postprocess;
pub mod preprocess;

pub use decode::{decode, decode_objects, DecodeOptions, OutputLayout};
pub use detection::Detection;
pub use overlap::without_extra_boxes;
pub use postprocess::{parse_yolo_like_detections, DecodeError};
pub use preprocess::{
    preprocess_frame_into, preprocess_frame_to_slice, tensor_len, Frame, ImageMapping, PixelFormat,
    PreprocessError, ResizeMode,
};
