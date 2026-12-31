//! The replay cases with the native answers, as JSON on stdout: `scripts/linux/esp32-protocol-web.mjs` feeds the same
//! inputs to the wasm module in node and wants every byte and frame the same. See docs/testing.md.

use kataglyphis_esp32_proto::{Decoder, MAGIC};
use kataglyphis_esp32_proto_web::{disconnected, encode_json, frame_json, link_rules};
use serde_json::{json, Value};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Every variant, each at its fields' smallest and largest values.
fn messages() -> Vec<String> {
    let info = |v: u32, chip: &str| {
        let b = (v & 0xff) as u8;
        format!(
            r#"{{"protocol":{},"firmware_major":{b},"firmware_minor":{b},"firmware_patch":{b},"chip":"{chip}","mac":[{b},1,2,3,4,{b}],"uptime_ms":{v}}}"#,
            v & 0xffff
        )
    };
    let mut out = Vec::new();
    for (small, v) in [(true, 0u32), (false, u32::MAX)] {
        let w = v & 0xffff;
        let b = v & 0xff;
        let t = if small { -32768 } else { 32767 };
        out.extend([
            format!(r#"{{"HostHello":{{"version":{w}}}}}"#),
            format!(r#"{{"Hello":{}}}"#, info(v, if small { "Esp32S3" } else { "Other" })),
            format!(r#"{{"Ping":{{"id":{v}}}}}"#),
            format!(r#"{{"Pong":{{"id":{v}}}}}"#),
            format!(
                r#"{{"Telemetry":{{"uptime_ms":{v},"free_heap":{v},"temperature_centi_c":{t},"flags":{b},"detection_count":{w}}}}}"#
            ),
            format!(r#"{{"SetLed":{{"red":{b},"green":{b},"blue":{b},"blink_ms":{w}}}}}"#),
            format!(r#"{{"Detection":{{"count":{w},"score_permille":{w}}}}}"#),
            format!(r#"{{"CameraDetection":{{"count":{w},"score_permille":{w}}}}}"#),
            format!(r#"{{"SetTelemetryPeriod":{{"ms":{w}}}}}"#),
            format!(r#"{{"Button":{{"pressed":{small},"count":{v}}}}}"#),
            format!(r#"{{"Ack":{{"command":{b}}}}}"#),
            format!(r#"{{"Error":{{"code":{b}}}}}"#),
        ]);
    }
    out
}

/// `stream` cut into reads of 1, 2, 3, ... bytes, cycling, as a serial port delivers them.
fn reads(stream: &[u8], cycle: usize) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let (mut at, mut size) = (0, 1);
    while at < stream.len() {
        let end = (at + size).min(stream.len());
        out.push(stream[at..end].to_vec());
        at = end;
        size = size % cycle + 1;
    }
    out
}

fn decoded(chunks: &[Vec<u8>]) -> Vec<String> {
    let mut decoder = Decoder::new();
    let mut frames = Vec::new();
    for chunk in chunks {
        assert!(decoder.push(chunk), "a read the decoder cannot hold");
        while let Some(frame) = decoder.next_frame() {
            frames.push(frame_json(&frame));
        }
    }
    frames
}

fn main() {
    let mut encode = Vec::new();
    let mut frames = Vec::new();
    for (i, message) in messages().iter().enumerate() {
        let sequence = [0u16, 1, 0x1234, u16::MAX][i % 4];
        let frame = encode_json(sequence, message).expect("every case encodes");
        encode.push(json!({ "sequence": sequence, "message": message, "frame": hex(&frame) }));
        frames.push(frame);
    }

    // Boot noise, every frame, a lone magic byte, a flipped bit and a stale header between them, and a cut-off tail.
    let mut stream = b"ESP-ROM:esp32s3 boot\r\n".to_vec();
    for (i, frame) in frames.iter().enumerate() {
        stream.extend_from_slice(frame);
        match i % 3 {
            0 => stream.push(MAGIC[0]),
            1 => {
                let mut broken = frame.clone();
                let at = broken.len() - 3;
                broken[at] ^= 0x10;
                stream.extend_from_slice(&broken);
            }
            _ => stream.extend_from_slice(&frame[..5]),
        }
    }
    stream.extend_from_slice(&frames[0][..frames[0].len() - 1]);
    let decode: Vec<Value> = [1usize, 7, 64]
        .iter()
        .map(|&cycle| {
            let chunks = reads(&stream, cycle);
            let out = decoded(&chunks);
            json!({ "chunks": chunks.iter().map(|c| hex(c)).collect::<Vec<_>>(), "frames": out })
        })
        .collect();

    let crc: Vec<Value> = [&b""[..], b"123456789", &frames[0][2..frames[0].len() - 2]]
        .iter()
        .map(|bytes| json!({ "bytes": hex(bytes), "crc": kataglyphis_esp32_proto::crc16(bytes) }))
        .collect();

    let refusals: Vec<Value> = [r#"{"Launch":{}}"#, r#"{"Ping":{"id":-1}}"#, "not json"]
        .iter()
        .map(
            |message| json!({ "message": message, "kind": encode_json(0, message).unwrap_err().0 }),
        )
        .collect();

    let report = json!({
        "encode": encode, "decode": decode, "crc": crc, "refusals": refusals,
        "link_rules": link_rules(), "disconnected": disconnected("the port closed"),
    });
    println!("{report}");
}
