//! The ESP32 protocol for Web Serial: the browser frames and parses the same bytes as the desktop bridge.
//! A message is the shared [`Message`] enum as serde JSON, e.g. `{"SetLed":{"red":0,"green":255,"blue":0,"blink_ms":0}}`.
//! An event is the app's [`Event`] as serde JSON, with `null` for the fields its `kind` does not set.

use kataglyphis_esp32::rules::{idle_reason, BAUD, CONNECTION_IDLE, ESPRESSIF_VID, HELLO_RETRY};
use kataglyphis_esp32::{Event, LinkEvent};
use kataglyphis_esp32_proto::{self as proto, EncodeError, Frame, Message, MAX_FRAME};
use wasm_bindgen::prelude::*;

/// A refusal as JS sees it: an Error whose `name` is the kind, so a caller branches without parsing text.
fn refusal(kind: &str, message: impl std::fmt::Display) -> JsValue {
    let error = js_sys::Error::new(&message.to_string());
    error.set_name(kind);
    error.into()
}

/// The frame of `message_json` with `sequence`, or why it has none; shared by [`encode`] and the native report.
pub fn encode_json(sequence: u16, message_json: &str) -> Result<Vec<u8>, (&'static str, String)> {
    let message: Message =
        serde_json::from_str(message_json).map_err(|e| ("message-unreadable", e.to_string()))?;
    let mut out = [0u8; MAX_FRAME];
    let len = proto::encode(sequence, &message, &mut out).map_err(|e| {
        let kind = match e {
            EncodeError::Serialize => "message-unencodable",
            EncodeError::PayloadTooLarge | EncodeError::BufferTooSmall => "message-too-large",
        };
        (kind, format!("{e:?}"))
    })?;
    Ok(out[..len].to_vec())
}

/// A decoded frame as JSON: `{"sequence": n, "message": {...}, "event": {...}}`; `event` is null for a host-bound message.
pub fn frame_json(frame: &Frame) -> String {
    let event = LinkEvent::from_message(frame.message).map(Event::from);
    serde_json::json!({ "sequence": frame.sequence, "message": frame.message, "event": event })
        .to_string()
}

/// One frame for the device: magic, version, sequence, length, postcard payload and CRC-16.
#[wasm_bindgen]
pub fn encode(sequence: u16, message_json: &str) -> Result<Vec<u8>, JsValue> {
    encode_json(sequence, message_json).map_err(|(kind, why)| refusal(kind, why))
}

/// CRC-16/CCITT-FALSE, as the frame carries it.
#[wasm_bindgen]
pub fn crc16(bytes: &[u8]) -> u16 {
    proto::crc16(bytes)
}

/// The protocol version a frame's third byte names.
#[wasm_bindgen(js_name = protocolVersion)]
pub fn protocol_version() -> u16 {
    proto::PROTOCOL_VERSION
}

/// The event of a link that ended, and why it did.
#[wasm_bindgen]
pub fn disconnected(reason: &str) -> String {
    let event = Event::from(LinkEvent::Disconnected(reason.into()));
    serde_json::json!(event).to_string()
}

/// The numbers of the desktop's link as JSON: `baud`, `hello_retry_ms`, `idle_ms` and its `idle_reason`, and Espressif's
/// USB vendor as `espressif_vid`.
#[wasm_bindgen(js_name = linkRules)]
pub fn link_rules() -> String {
    serde_json::json!({
        "baud": BAUD,
        "hello_retry_ms": HELLO_RETRY.as_millis(),
        "idle_ms": CONNECTION_IDLE.as_millis(),
        "idle_reason": idle_reason(),
        "espressif_vid": ESPRESSIF_VID,
    })
    .to_string()
}

/// Bytes from the port in any split; whole valid frames out, noise dropped until the next magic pair.
#[wasm_bindgen]
#[derive(Default)]
pub struct Decoder {
    inner: proto::Decoder,
}

#[wasm_bindgen]
impl Decoder {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a read; refuses one the buffer cannot hold, so drain with [`Decoder::next_frame`] first.
    pub fn push(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        if self.inner.push(bytes) {
            Ok(())
        } else {
            Err(refusal(
                "decoder-full",
                format!("{} bytes do not fit; read the frames first", bytes.len()),
            ))
        }
    }

    /// The next whole frame as JSON, or undefined while more bytes are needed.
    #[wasm_bindgen(js_name = nextFrame)]
    pub fn next_frame(&mut self) -> Option<String> {
        self.inner.next_frame().map(|frame| frame_json(&frame))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_round_trips_through_its_json() {
        let json = r#"{"SetLed":{"red":1,"green":2,"blue":3,"blink_ms":400}}"#;
        let bytes = encode_json(7, json).unwrap();
        let mut decoder = proto::Decoder::new();
        assert!(decoder.push(&bytes));
        let frame = decoder.next_frame().unwrap();
        let got: serde_json::Value = serde_json::from_str(&frame_json(&frame)).unwrap();
        let want: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(
            (got["sequence"].as_u64(), &got["message"]),
            (Some(7), &want)
        );
    }

    #[test]
    fn the_exported_decoder_reads_frames_from_any_split() {
        let bytes = encode(9, r#"{"Ping":{"id":42}}"#).unwrap();
        let mut decoder = Decoder::new();
        for byte in [b"noise".as_slice(), &bytes[..3], &bytes[3..]] {
            decoder.push(byte).unwrap();
        }
        let got: serde_json::Value = serde_json::from_str(&decoder.next_frame().unwrap()).unwrap();
        assert_eq!(got["message"]["Ping"]["id"], 42);
        assert_eq!(decoder.next_frame(), None);
        assert_eq!(crc16(b"123456789"), 0x29B1);
        assert_eq!(protocol_version(), 1);
    }

    /// What a page reads of the frame that carries `message`.
    fn event_of(message: &str) -> serde_json::Value {
        let mut decoder = Decoder::new();
        decoder.push(&encode_json(0, message).unwrap()).unwrap();
        let frame: serde_json::Value =
            serde_json::from_str(&decoder.next_frame().unwrap()).unwrap();
        frame["event"].clone()
    }

    #[test]
    fn a_board_sent_frame_carries_the_apps_event() {
        let button = event_of(r#"{"Button":{"pressed":true,"count":3}}"#);
        let unset = serde_json::Value::Null;
        assert_eq!(
            button,
            serde_json::json!({
                "kind": "button", "text": unset, "firmware": unset, "protocol": unset, "mac": unset,
                "uptime_ms": unset, "free_heap": unset, "temperature_centi_c": unset, "flag": true,
                "detection_count": unset, "value": 3, "score_permille": unset,
            })
        );
        let ended: serde_json::Value = serde_json::from_str(&disconnected("gone")).unwrap();
        assert_eq!(
            (&ended["kind"], &ended["text"]),
            (&"disconnected".into(), &"gone".into())
        );
        let echoed = event_of(r#"{"Ping":{"id":5}}"#);
        assert_eq!(echoed, unset, "a host-bound message is no event");
    }

    #[test]
    fn the_link_rules_are_the_desktops_numbers() {
        let rules: serde_json::Value = serde_json::from_str(&link_rules()).unwrap();
        assert_eq!(
            rules,
            serde_json::json!({
                "baud": 115_200, "hello_retry_ms": 500, "idle_ms": 6000,
                "idle_reason": "no frames for 6 s; is the board still running?", "espressif_vid": 0x303A,
            })
        );
    }

    #[test]
    fn an_unknown_variant_is_unreadable() {
        assert_eq!(
            encode_json(1, r#"{"Launch":{}}"#).unwrap_err().0,
            "message-unreadable"
        );
    }
}
