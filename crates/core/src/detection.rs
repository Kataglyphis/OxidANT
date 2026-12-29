//! The detection type and its geometry live in `kataglyphis_vision_core`, which the decode fills without depending on this crate.
pub use kataglyphis_vision_core::detection::Detection;
pub use kataglyphis_vision_core::overlap::{area, iou};
