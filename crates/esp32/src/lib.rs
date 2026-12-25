//! Bridge to the ESP32-S3 companion: USB discovery plus a framed, threaded serial link.
//! Desktop only; the parent crate gates it out of Android and wasm builds. wasm32 has the events and the link's
//! numbers alone, for the browser's link (`crates/esp32-protocol-web`).
#![warn(clippy::too_many_lines)]

#[cfg(not(target_arch = "wasm32"))]
pub mod discovery;
pub mod event;
#[cfg(not(target_arch = "wasm32"))]
pub mod link;
pub mod rules;

#[cfg(not(target_arch = "wasm32"))]
pub use discovery::{list_devices, DeviceInfo};
pub use event::{Event, LinkEvent};
pub use kataglyphis_esp32_proto;
#[cfg(not(target_arch = "wasm32"))]
pub use link::Link;
pub use rules::ESPRESSIF_VID;
