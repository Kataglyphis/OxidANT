//! What a board's message tells the app: a [`LinkEvent`], and its fields side by side in one [`Event`] for a caller
//! without Rust enums.

use kataglyphis_esp32_proto::{Chip, DeviceInfo, Message, Telemetry, TELEMETRY_BUTTON_DOWN};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq)]
pub enum LinkEvent {
    Hello(DeviceInfo),
    Telemetry(Telemetry),
    Pong { id: u32 },
    Ack { command: u8 },
    Button { pressed: bool, count: u32 },
    Error { code: u8 },
    CameraDetection { count: u16, score_permille: u16 },
    Disconnected(String),
}

impl LinkEvent {
    /// What a board-sent message tells the app; none for a host-bound one.
    pub fn from_message(message: Message) -> Option<Self> {
        Some(match message {
            Message::Hello(info) => Self::Hello(info),
            Message::Telemetry(telemetry) => Self::Telemetry(telemetry),
            Message::Pong { id } => Self::Pong { id },
            Message::Ack { command } => Self::Ack { command },
            Message::Button { pressed, count } => Self::Button { pressed, count },
            Message::Error { code } => Self::Error { code },
            Message::CameraDetection {
                count,
                score_permille,
            } => Self::CameraDetection {
                count,
                score_permille,
            },
            // Host-bound messages echoed by a confused device are ignored.
            Message::HostHello { .. }
            | Message::Ping { .. }
            | Message::SetLed { .. }
            | Message::Detection { .. }
            | Message::SetTelemetryPeriod { .. } => return None,
        })
    }
}

/// A [`LinkEvent`] for the app, Python and the browser: `kind` says which of the other fields are set.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Event {
    pub kind: &'static str,
    /// The chip's name, or why the link ended.
    pub text: Option<String>,
    pub firmware: Option<String>,
    pub protocol: Option<u32>,
    pub mac: Option<String>,
    pub uptime_ms: Option<u32>,
    pub free_heap: Option<u32>,
    pub temperature_centi_c: Option<i32>,
    /// Whether the button is down, for `button` and `telemetry`.
    pub flag: Option<bool>,
    pub detection_count: Option<u32>,
    /// Pong id, acknowledged command, error code, or the count of a `button` or `camera` event.
    pub value: Option<u32>,
    /// Best score in per mille for `camera`.
    pub score_permille: Option<u32>,
}

impl From<LinkEvent> for Event {
    fn from(event: LinkEvent) -> Self {
        let of = |kind| Self {
            kind,
            ..Self::default()
        };
        match event {
            LinkEvent::Hello(info) => Self {
                text: Some(
                    match info.chip {
                        Chip::Esp32S3 => "ESP32-S3",
                        Chip::Other => "ESP32",
                    }
                    .into(),
                ),
                firmware: Some(format!(
                    "{}.{}.{}",
                    info.firmware_major, info.firmware_minor, info.firmware_patch
                )),
                protocol: Some(info.protocol.into()),
                mac: Some(info.mac.map(|byte| format!("{byte:02X}")).join(":")),
                uptime_ms: Some(info.uptime_ms),
                ..of("hello")
            },
            LinkEvent::Telemetry(telemetry) => Self {
                uptime_ms: Some(telemetry.uptime_ms),
                free_heap: Some(telemetry.free_heap),
                temperature_centi_c: Some(telemetry.temperature_centi_c.into()),
                flag: Some(telemetry.flags & TELEMETRY_BUTTON_DOWN != 0),
                detection_count: Some(telemetry.detection_count.into()),
                ..of("telemetry")
            },
            LinkEvent::Pong { id } => Self {
                value: Some(id),
                ..of("pong")
            },
            LinkEvent::Ack { command } => Self {
                value: Some(command.into()),
                ..of("ack")
            },
            LinkEvent::Button { pressed, count } => Self {
                flag: Some(pressed),
                value: Some(count),
                ..of("button")
            },
            LinkEvent::Error { code } => Self {
                value: Some(code.into()),
                ..of("error")
            },
            LinkEvent::CameraDetection {
                count,
                score_permille,
            } => Self {
                value: Some(count.into()),
                score_permille: Some(score_permille.into()),
                ..of("camera")
            },
            LinkEvent::Disconnected(reason) => Self {
                text: Some(reason),
                ..of("disconnected")
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `kind` with every field unset, for the fields a case names.
    fn of(kind: &'static str) -> Event {
        Event {
            kind,
            ..Event::default()
        }
    }

    #[test]
    fn hello_names_the_chip_and_formats_firmware_and_mac() {
        let hello = |chip| {
            Event::from(LinkEvent::Hello(DeviceInfo {
                protocol: 1,
                firmware_major: 0,
                firmware_minor: 3,
                firmware_patch: 12,
                chip,
                mac: [0xE8, 0x06, 0x90, 0x9D, 0x3E, 0x78],
                uptime_ms: 42,
            }))
        };
        assert_eq!(
            hello(Chip::Esp32S3),
            Event {
                text: Some("ESP32-S3".into()),
                firmware: Some("0.3.12".into()),
                protocol: Some(1),
                mac: Some("E8:06:90:9D:3E:78".into()),
                uptime_ms: Some(42),
                ..of("hello")
            }
        );
        assert_eq!(hello(Chip::Other).text.as_deref(), Some("ESP32"));
    }

    #[test]
    fn telemetry_carries_its_readings_and_the_button_bit_as_its_flag() {
        let telemetry = |flags| {
            Event::from(LinkEvent::Telemetry(Telemetry {
                uptime_ms: 9000,
                free_heap: 123_456,
                temperature_centi_c: -1250,
                flags,
                detection_count: 4,
            }))
        };
        assert_eq!(
            telemetry(TELEMETRY_BUTTON_DOWN),
            Event {
                uptime_ms: Some(9000),
                free_heap: Some(123_456),
                temperature_centi_c: Some(-1250),
                flag: Some(true),
                detection_count: Some(4),
                ..of("telemetry")
            }
        );
        assert_eq!(telemetry(!TELEMETRY_BUTTON_DOWN).flag, Some(false));
    }

    #[test]
    fn the_small_events_set_one_or_two_fields() {
        let value = |kind, value| Event {
            value: Some(value),
            ..of(kind)
        };
        let button = LinkEvent::Button {
            pressed: false,
            count: 5,
        };
        let camera = LinkEvent::CameraDetection {
            count: 2,
            score_permille: 875,
        };
        let cases = [
            (LinkEvent::Pong { id: 7 }, value("pong", 7)),
            (LinkEvent::Ack { command: 3 }, value("ack", 3)),
            (LinkEvent::Error { code: 9 }, value("error", 9)),
            (
                button,
                Event {
                    flag: Some(false),
                    ..value("button", 5)
                },
            ),
            (
                camera,
                Event {
                    score_permille: Some(875),
                    ..value("camera", 2)
                },
            ),
            (
                LinkEvent::Disconnected("unplugged".into()),
                Event {
                    text: Some("unplugged".into()),
                    ..of("disconnected")
                },
            ),
        ];
        for (event, want) in cases {
            assert_eq!(Event::from(event), want);
        }
    }
}
