//! The ESP32-S3-EYE companion for Python: the serial link's events queue on its reader thread and Python polls them,
//! since a Python callback on that thread would need the interpreter there.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Mutex;
use std::time::Duration;

use anyhow::Result;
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
        let event = kataglyphis_esp32::Event::from(event);
        let fields = [
            ("text", event.text.map(Text)),
            ("firmware", event.firmware.map(Text)),
            ("protocol", event.protocol.map(Unsigned)),
            ("mac", event.mac.map(Text)),
            ("uptime_ms", event.uptime_ms.map(Unsigned)),
            ("free_heap", event.free_heap.map(Unsigned)),
            ("temperature_centi_c", event.temperature_centi_c.map(Signed)),
            ("flag", event.flag.map(Flag)),
            ("detection_count", event.detection_count.map(Unsigned)),
            ("value", event.value.map(Unsigned)),
            ("score_permille", event.score_permille.map(Unsigned)),
        ];
        let set = |(name, field): (&'static str, Option<Field>)| Some((name, field?));
        Self {
            kind: event.kind,
            fields: fields.into_iter().filter_map(set).collect(),
        }
    }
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
