//! The serial link's numbers, for this crate's link and the browser's over Web Serial.

use std::time::Duration;

/// Espressif's USB vendor ID.
pub const ESPRESSIF_VID: u16 = 0x303A;
pub const BAUD: u32 = 115_200;
/// The host greets a board this often until it says hello.
pub const HELLO_RETRY: Duration = Duration::from_millis(500);
/// A board that said hello and then sends no frame for this long is gone.
pub const CONNECTION_IDLE: Duration = Duration::from_secs(6);

/// The reason a link gives for [`CONNECTION_IDLE`].
pub fn idle_reason() -> String {
    format!(
        "no frames for {} s; is the board still running?",
        CONNECTION_IDLE.as_secs()
    )
}
