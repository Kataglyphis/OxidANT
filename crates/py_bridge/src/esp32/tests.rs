use std::io::{self, Read, Write};
use std::sync::{Arc, Mutex};

use kataglyphis_esp32::kataglyphis_esp32_proto::{
    Chip, DeviceInfo, Telemetry, TELEMETRY_BUTTON_DOWN,
};

use super::*;

#[test]
fn the_hello_keeps_the_apps_field_names() {
    let info = DeviceInfo {
        protocol: 2,
        firmware_major: 1,
        firmware_minor: 4,
        firmware_patch: 9,
        chip: Chip::Esp32S3,
        mac: [0xE8, 0x06, 0x90, 0x9D, 0x3E, 0x78],
        uptime_ms: 1234,
    };
    let event = Event::from(LinkEvent::Hello(info));
    assert_eq!(event.kind, "hello");
    assert_eq!(
        event.fields,
        [
            ("text", Field::Text("ESP32-S3".into())),
            ("firmware", Field::Text("1.4.9".into())),
            ("protocol", Field::Unsigned(2)),
            ("mac", Field::Text("E8:06:90:9D:3E:78".into())),
            ("uptime_ms", Field::Unsigned(1234)),
        ]
    );
}

#[test]
fn telemetry_carries_the_button_and_a_negative_temperature() {
    let telemetry = Telemetry {
        uptime_ms: 5,
        free_heap: 6,
        temperature_centi_c: -250,
        flags: TELEMETRY_BUTTON_DOWN,
        detection_count: 3,
    };
    let event = Event::from(LinkEvent::Telemetry(telemetry));
    assert!(
        event.fields.contains(&("flag", Field::Flag(true))),
        "{event:?}"
    );
    assert!(
        event
            .fields
            .contains(&("temperature_centi_c", Field::Signed(-250))),
        "{event:?}"
    );
}

#[test]
fn each_short_event_sets_its_value() {
    let cases = [
        (LinkEvent::Pong { id: 7 }, "pong", 7),
        (LinkEvent::Ack { command: 3 }, "ack", 3),
        (LinkEvent::Error { code: 9 }, "error", 9),
        (
            LinkEvent::CameraDetection {
                count: 2,
                score_permille: 870,
            },
            "camera",
            2,
        ),
    ];
    for (link_event, kind, value) in cases {
        let event = Event::from(link_event);
        assert_eq!(event.kind, kind);
        assert_eq!(event.fields[0], ("value", Field::Unsigned(value)));
    }
    let gone = Event::from(LinkEvent::Disconnected("unplugged".into()));
    assert_eq!(gone.fields, [("text", Field::Text("unplugged".into()))]);
}

/// A board that never speaks: every read times out, as a quiet port does.
struct Silent;

impl Read for Silent {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        std::thread::sleep(Duration::from_millis(5));
        Err(io::ErrorKind::TimedOut.into())
    }
}

/// The host's writes, kept for the test to read.
#[derive(Clone, Default)]
struct Sent(Arc<Mutex<Vec<u8>>>);

impl Write for Sent {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_silent_board_queues_nothing_and_takes_pings_with_rising_ids() {
    let (sender, events) = mpsc::channel();
    let link = Link::start("mem", Silent, Sent::default(), move |event| {
        let _ = sender.send(Event::from(event));
    })
    .unwrap();
    let board = Board::new(link, events);
    assert_eq!(board.path(), "mem");
    assert!(!board.connected());
    assert_eq!(board.next_event(Duration::from_millis(20)), None);
    let first = board.ping().unwrap();
    assert_eq!(board.ping().unwrap(), first + 1);
    board.set_led(1, 2, 3, 0).unwrap();
    board.notify_detection(1, 0.9);
}

#[test]
fn a_port_that_does_not_exist_is_refused() {
    assert!(Board::open("/dev/no-such-esp32").is_err());
}

#[test]
fn the_telemetry_period_reaches_the_writer() {
    let sent = Sent::default();
    let (_sender, events) = mpsc::channel();
    let link = Link::start("mem", Silent, sent.clone(), |_| {}).unwrap();
    let board = Board::new(link, events);
    let before = sent.0.lock().unwrap().len();
    board.set_telemetry_period(500).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while sent.0.lock().unwrap().len() == before && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(sent.0.lock().unwrap().len() > before);
}
