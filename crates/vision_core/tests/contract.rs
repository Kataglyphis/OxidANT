//! ModelANT's `contracts/inference-v1.json`, the cases every detector of the family replays, on their raw bytes.

use kataglyphis_vision_core::preprocess::LETTERBOX_FILL_VALUE;
use kataglyphis_vision_core::{
    decode, parse_yolo_like_detections, preprocess_frame_into, DecodeOptions, Detection, Frame,
    ImageMapping, OutputLayout, PixelFormat, ResizeMode,
};
use serde_json::Value;
use sha2::{Digest, Sha256};

fn contract() -> Value {
    let text = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../third_party/ModelANT/contracts/inference-v1.json"
    ));
    let contract: Value = serde_json::from_str(text).unwrap();
    assert_eq!(contract["schema_version"], 1);
    contract
}

fn size(item: &Value, key: &str) -> usize {
    item[key].as_u64().unwrap() as usize
}

fn format_of(item: &Value) -> PixelFormat {
    match item["pixel_format"].as_str().unwrap() {
        "RGB" => PixelFormat::Rgb,
        "BGR" => PixelFormat::Bgr,
        "RGBA" => PixelFormat::Rgba,
        other => panic!("{}: no such pixel format {other}", item["name"]),
    }
}

/// The case's bytes as the camera hands them over, stride and offset included, through the production entry point.
fn preprocessed(item: &Value, data: &[u8], format: PixelFormat) -> (Vec<f32>, ImageMapping) {
    let frame = Frame {
        data,
        format,
        width: size(item, "width") as u32,
        height: size(item, "height") as u32,
        row_stride_bytes: size(item, "row_stride_bytes"),
        plane_offset_bytes: size(item, "plane_offset_bytes"),
    };
    let mode = if item["mode"] == "letterbox" {
        ResizeMode::Letterbox
    } else {
        ResizeMode::Stretch
    };
    let mut output = Vec::new();
    let (input_w, input_h) = (
        size(item, "input_width") as u32,
        size(item, "input_height") as u32,
    );
    let mapping = preprocess_frame_into(&frame, input_w, input_h, mode, &mut output).unwrap();
    (output, mapping)
}

fn assert_mapping(item: &Value, mapping: ImageMapping) {
    for (actual, key) in [
        (mapping.scale_x, "scale_x"),
        (mapping.scale_y, "scale_y"),
        (mapping.pad_x, "pad_x"),
        (mapping.pad_y, "pad_y"),
    ] {
        let expected = item["mapping"][key].as_f64().unwrap() as f32;
        assert!((actual - expected).abs() < 1e-6, "{} {key}", item["name"]);
    }
}

#[test]
fn the_tensor_cases_replay_on_their_raw_bytes() {
    let contract = contract();
    let fill = contract["letterbox_fill"].as_f64().unwrap() as f32;
    assert_eq!(fill.to_bits(), LETTERBOX_FILL_VALUE.to_bits());
    let cases = contract["cases"].as_array().unwrap();
    assert!(cases.len() >= 4, "the tensor cases shrank: {}", cases.len());
    for item in cases {
        let data: Vec<u8> = item["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_u64().unwrap() as u8)
            .collect();
        let (output, mapping) = preprocessed(item, &data, format_of(item));
        let expected = item["expected_nchw"].as_array().unwrap();
        assert_eq!(output.len(), expected.len(), "{}", item["name"]);
        for (actual, expected) in output.iter().zip(expected) {
            let expected = expected.as_f64().unwrap() as f32;
            assert!((actual - expected).abs() < 1e-6, "{}", item["name"]);
        }
        assert_mapping(item, mapping);
    }
}

/// digest_cases.frame: each byte from x, y and the channel, 171 in every padding and offset byte.
fn digest_frame(item: &Value) -> Vec<u8> {
    let channels = item["pixel_format"].as_str().unwrap().len();
    let (offset, stride) = (
        size(item, "plane_offset_bytes"),
        size(item, "row_stride_bytes"),
    );
    let mut data = vec![171_u8; offset + stride * size(item, "height")];
    for y in 0..size(item, "height") {
        for x in 0..size(item, "width") {
            for c in 0..channels {
                data[offset + y * stride + x * channels + c] =
                    ((7 * x + 13 * y + 61 * c) % 256) as u8;
            }
        }
    }
    data
}

fn sha256(output: &[f32]) -> String {
    let mut digest = Sha256::new();
    for value in output {
        digest.update(value.to_le_bytes());
    }
    digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn assert_digest(item: &Value, output: &[f32], label: &str) {
    let (width, height) = (size(item, "input_width"), size(item, "input_height"));
    for sample in item["samples"].as_array().unwrap() {
        let at = |i: usize| sample[i].as_u64().unwrap() as usize;
        let value = output[at(0) * width * height + at(1) * width + at(2)];
        let expected = sample[3].as_f64().unwrap() as f32;
        assert_eq!(
            value.to_bits(),
            expected.to_bits(),
            "{} {label} {sample}",
            item["name"]
        );
    }
    assert_eq!(
        sha256(output),
        item["expected_sha256"].as_str().unwrap(),
        "{} {label}",
        item["name"]
    );
}

/// ModelANT's full-size frames (hub CON288 (e)): the tensor bit for bit, by its samples and its SHA-256.
#[test]
fn full_size_frames_match_their_digest_bit_for_bit() {
    let contract = contract();
    let cases = contract["digest_cases"]["cases"].as_array().unwrap();
    assert!(cases.len() >= 4, "the digest cases shrank: {}", cases.len());
    for item in cases {
        let (output, mapping) = preprocessed(item, &digest_frame(item), format_of(item));
        assert_digest(item, &output, "as written");
        assert_mapping(item, mapping);
    }
}

/// The RGB frames with red and blue swapped in every pixel, read as BGR: the same tensor, bit for bit.
#[test]
fn a_bgr_frame_gives_the_digest_of_its_rgb_twin() {
    let contract = contract();
    for item in contract["digest_cases"]["cases"].as_array().unwrap() {
        if format_of(item) != PixelFormat::Rgb {
            continue;
        }
        let mut data = digest_frame(item);
        let (offset, stride) = (
            size(item, "plane_offset_bytes"),
            size(item, "row_stride_bytes"),
        );
        for y in 0..size(item, "height") {
            for x in 0..size(item, "width") {
                let at = offset + y * stride + x * 3;
                data.swap(at, at + 2);
            }
        }
        let (output, _) = preprocessed(item, &data, PixelFormat::Bgr);
        assert_digest(item, &output, "as BGR");
    }
}

/// A row's number; JSON has no NaN or infinity, so the contract spells them as strings that `f32` parses.
fn number(value: &Value) -> f32 {
    match value.as_str() {
        Some(text) => text.parse().unwrap(),
        None => value.as_f64().unwrap() as f32,
    }
}

fn case_mapping(case: &Value) -> ImageMapping {
    let map = |key: &str| case["mapping"][key].as_f64().unwrap() as f32;
    ImageMapping {
        src_w: size(case, "width") as u32,
        src_h: size(case, "height") as u32,
        scale_x: map("scale_x"),
        scale_y: map("scale_y"),
        pad_x: map("pad_x"),
        pad_y: map("pad_y"),
    }
}

#[test]
fn the_decode_cases_replay_with_the_contracts_class_count() {
    let contract = contract();
    let decode = &contract["decode"];
    assert_eq!(decode["layout"], "xyxy_score_class");
    assert_eq!(decode["order"], "row");
    let range = &contract["output"]["class_range"];
    let class_count = (range[1].as_u64().unwrap() - range[0].as_u64().unwrap() + 1) as usize;
    let cases = decode["cases"].as_array().unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let (shape, data) = matrix(&case["rows"], 6);
        let threshold = case["score_threshold"].as_f64().unwrap() as f32;
        let mapping = case_mapping(case);
        let rows =
            parse_yolo_like_detections(&shape, &data, threshold, mapping, false, class_count);
        let options = DecodeOptions {
            layout: OutputLayout::XyxyScoreClass,
            score_threshold: threshold,
            // End-to-end rows are never suppressed, so the strictest threshold changes nothing.
            iou_threshold: 0.0,
            class_count,
        };
        assert_eq!(rows, self::decode(&shape, &data, &options, mapping));
        assert_found(decode, case, &rows.unwrap());
    }
}

/// `rows` as a `[1, rows, values]` output; `values` for a case without rows.
fn matrix(rows: &Value, values: usize) -> ([usize; 3], Vec<f32>) {
    let rows = rows.as_array().unwrap();
    let values = rows
        .first()
        .map_or(values, |row| row.as_array().unwrap().len());
    let data = rows
        .iter()
        .flat_map(|row| row.as_array().unwrap().iter().map(number))
        .collect();
    ([1, rows.len(), values], data)
}

/// `found` against a case's `expected`, entry by entry in the contract's order, within `section`'s tolerances.
fn assert_found(section: &Value, case: &Value, found: &[Detection]) {
    let name = &case["name"];
    let tolerance = |key: &str| section[key].as_f64().unwrap() as f32;
    let expected = case["expected"].as_array().unwrap();
    assert_eq!(found.len(), expected.len(), "{name}: {found:?}");
    for (found, expected) in found.iter().zip(expected) {
        let class = expected["class"].as_i64().unwrap();
        assert_eq!(found.class_id, class, "{name}");
        let score = expected["score"].as_f64().unwrap() as f32;
        let off = (found.score - score).abs();
        assert!(off <= tolerance("score_tolerance"), "{name}: {found:?}");
        let corners = [found.x1, found.y1, found.x2, found.y2];
        for (corner, expected) in corners.iter().zip(expected["box"].as_array().unwrap()) {
            let off = (corner - expected.as_f64().unwrap() as f32).abs();
            assert!(
                off <= tolerance("coordinate_tolerance"),
                "{name}: {corners:?}"
            );
        }
    }
}

#[test]
fn the_raw_head_cases_replay_with_their_suppression() {
    let contract = contract();
    let raw = &contract["raw_decode"];
    assert_eq!(raw["order"], "score");
    let cases = raw["cases"].as_array().unwrap();
    assert!(cases.len() >= 7, "the raw cases shrank: {}", cases.len());
    let mut layouts = std::collections::HashSet::new();
    for case in cases {
        let named = case["layout"].as_str().unwrap();
        let layout = OutputLayout::from_metadata(named).unwrap();
        layouts.insert(named);
        let (shape, data) = matrix(&case["output"], 0);
        let class_count = match layout {
            OutputLayout::CxcywhScoresByAnchor => shape[1] - 4,
            _ => shape[2] - 5,
        };
        let options = DecodeOptions {
            layout,
            score_threshold: case["score_threshold"].as_f64().unwrap() as f32,
            iou_threshold: raw["iou_threshold"].as_f64().unwrap() as f32,
            class_count,
        };
        let found = decode(&shape, &data, &options, case_mapping(case)).unwrap();
        assert_found(raw, case, &found);
    }
    assert_eq!(layouts.len(), 2, "both raw layouts have cases");
}
