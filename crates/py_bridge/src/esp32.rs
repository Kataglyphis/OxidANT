//! The ESP32-S3-EYE companion for Python: the serial link's events queue on its reader thread and Python polls them,
//! since a Python callback on that thread would need the interpreter there.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Mutex;
use std::time::Duration;

use anyhow::Result;
use kataglyphis_esp32::kataglyphis_esp32_proto::{Chip, DeviceInfo, TELEMETRY_BUTTON_DOWN};
use kataglyphis_esp32::{Link, LinkEvent};

pub use kataglyphis_esp32::list_devices;
/// A serial port [`list_devices`] found, Espressif boards first.
pub use kataglyphis_esp32::DeviceInfo as Port;

/// One link event flattened for Python: its kind and the fields that kind sets, as the app's `Esp32Event`.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub kind: &'static str,
    pub fields: Vec<(&'static str, Field)>,
}

/// A field's value: text, a count, a signed reading or a flag.
#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    Text(String),
    Unsigned(u32),
    Signed(i32),
    Flag(bool),
}

impl From<LinkEvent> for Event {
    fn from(event: LinkEvent) -> Self {
        use Field::{Flag, Signed, Text, Unsigned};
        let (kind, fields) = match event {
            LinkEvent::Hello(info) => ("hello", hello(&info)),
            LinkEvent::Telemetry(t) => (
                "telemetry",
                vec![
                    ("uptime_ms", Unsigned(t.uptime_ms)),
                    ("free_heap", Unsigned(t.free_heap)),
                    ("temperature_centi_c", Signed(t.temperature_centi_c.into())),
                    ("flag", Flag(t.flags & TELEMETRY_BUTTON_DOWN != 0)),
                    ("detection_count", Unsigned(t.detection_count.into())),
                ],
            ),
            LinkEvent::Pong { id } => ("pong", vec![("value", Unsigned(id))]),
            LinkEvent::Ack { command } => ("ack", vec![("value", Unsigned(command.into()))]),
            LinkEvent::Button { pressed, count } => (
                "button",
                vec![("flag", Flag(pressed)), ("value", Unsigned(count))],
            ),
            LinkEvent::Error { code } => ("error", vec![("value", Unsigned(code.into()))]),
            LinkEvent::CameraDetection {
                count,
                score_permille,
            } => (
                "camera",
                vec![
                    ("value", Unsigned(count.into())),
                    ("score_permille", Unsigned(score_permille.into())),
                ],
            ),
            LinkEvent::Disconnected(reason) => ("disconnected", vec![("text", Text(reason))]),
        };
        Self { kind, fields }
    }
}

/// The handshake's fields under the app's names: the chip, `major.minor.patch`, the protocol and the MAC.
fn hello(info: &DeviceInfo) -> Vec<(&'static str, Field)> {
    let chip = match info.chip {
        Chip::Esp32S3 => "ESP32-S3",
        Chip::Other => "ESP32",
    };
    let mac: Vec<String> = info.mac.iter().map(|byte| format!("{byte:02X}")).collect();
    vec![
        ("text", Field::Text(chip.into())),
        (
            "firmware",
            Field::Text(format!(
                "{}.{}.{}",
                info.firmware_major, info.firmware_minor, info.firmware_patch
            )),
        ),
        ("protocol", Field::Unsigned(info.protocol.into())),
        ("mac", Field::Text(mac.join(":"))),
        ("uptime_ms", Field::Unsigned(info.uptime_ms)),
    ]
}

/// An open link and the queue its reader thread fills; dropping it stops both threads.
pub struct Board {
    link: Link,
    events: Mutex<Receiver<Event>>,
    next_ping: AtomicU32,
}

impl Board {
    /// Opens `path` (`/dev/ttyACM0`, `COM5`) and starts the handshake.
    pub fn open(path: &str) -> Result<Self> {
        let (sender, events) = mpsc::channel();
        let link = Link::open(path, move |event| {
            // The receiver gone means the board is being dropped, so the event has no reader.
            let _ = sender.send(Event::from(event));
        })?;
        Ok(Self::new(link, events))
    }

    fn new(link: Link, events: Receiver<Event>) -> Self {
        Self {
            link,
            events: Mutex::new(events),
            next_ping: AtomicU32::new(1),
        }
    }

    pub fn path(&self) -> &str {
        self.link.path()
    }

    /// Whether the board answered the handshake.
    pub fn connected(&self) -> bool {
        self.link.is_connected()
    }

    /// The next queued event, waiting up to `timeout`; `None` when none came.
    pub fn next_event(&self, timeout: Duration) -> Option<Event> {
        let events = self.events.lock().unwrap_or_else(|e| e.into_inner());
        // A timeout and a closed link both mean no event; `connected` tells them apart.
        events.recv_timeout(timeout).ok()
    }

    pub fn set_led(&self, red: u8, green: u8, blue: u8, blink_ms: u16) -> Result<()> {
        written(self.link.set_led(red, green, blue, blink_ms))
    }

    /// Sends a ping whose id the `pong` event returns.
    pub fn ping(&self) -> Result<u32> {
        let id = self.next_ping.fetch_add(1, Ordering::Relaxed);
        written(self.link.ping(id)).map(|()| id)
    }

    pub fn set_telemetry_period(&self, ms: u16) -> Result<()> {
        written(self.link.set_telemetry_period(ms))
    }

    /// Reports a detection batch; the link throttles what reaches the board.
    pub fn notify_detection(&self, count: u16, score: f32) {
        self.link.notify_detection(count, score);
    }
}

fn written(sent: bool) -> Result<()> {
    if sent {
        Ok(())
    } else {
        anyhow::bail!("the ESP32 writer has stopped; reconnect the board")
    }
}

#[cfg(test)]
mod tests;
