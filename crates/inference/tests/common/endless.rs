//! A model whose run on a bright frame lasts for ages and on a dark one no time, written out by hand: a test of ending a
//! run must not hope to catch a real model in the middle of one.

use std::path::{Path, PathBuf};

/// The side of the model's square input.
pub const SIDE: u32 = 32;

/// The class of the one box the model finds in a dark frame.
pub const CLASS: i64 = 15;

/// Trips of a loop that takes well under a microsecond each: centuries.
const FOR_AGES: i64 = 1 << 60;

const FLOAT: u64 = 1;
const INT64: u64 = 7;
const BOOL: u64 = 9;

/// The model as a file in `dir`.
pub fn endless_model(dir: &Path) -> PathBuf {
    let path = dir.join("endless.onnx");
    std::fs::write(&path, model()).unwrap();
    path
}

fn varint(mut value: u64) -> Vec<u8> {
    let mut bytes = Vec::new();
    while value >= 0x80 {
        bytes.push(value as u8 | 0x80);
        value >>= 7;
    }
    bytes.push(value as u8);
    bytes
}

/// Protobuf's field `id` with a number.
fn number(id: u64, value: u64) -> Vec<u8> {
    [varint(id << 3), varint(value)].concat()
}

/// Protobuf's field `id` with bytes: a string, a packed list or a message.
fn bytes(id: u64, value: &[u8]) -> Vec<u8> {
    [
        varint(id << 3 | 2),
        varint(value.len() as u64),
        value.to_vec(),
    ]
    .concat()
}

/// ONNX's `NodeProto`; `attributes` are whole fields.
fn node(op: &str, inputs: &[&str], outputs: &[&str], attributes: &[Vec<u8>]) -> Vec<u8> {
    let inputs = inputs.iter().flat_map(|name| bytes(1, name.as_bytes()));
    let outputs = outputs.iter().flat_map(|name| bytes(2, name.as_bytes()));
    inputs
        .chain(outputs)
        .chain(bytes(4, op.as_bytes()))
        .chain(attributes.concat())
        .collect()
}

/// An integer attribute of a node.
fn int(name: &str, value: u64) -> Vec<u8> {
    let attribute = [bytes(1, name.as_bytes()), number(3, value), number(20, 2)];
    bytes(5, &attribute.concat())
}

/// ONNX's `ValueInfoProto`: a tensor's name, element type and shape.
fn value(name: &str, element: u64, shape: &[u64]) -> Vec<u8> {
    let dims: Vec<u8> = shape
        .iter()
        .flat_map(|&d| bytes(1, &number(1, d)))
        .collect();
    let tensor = [number(1, element), bytes(2, &dims)].concat();
    [bytes(1, name.as_bytes()), bytes(2, &bytes(1, &tensor))].concat()
}

/// ONNX's `TensorProto`, its numbers as raw little-endian bytes.
fn constant(name: &str, element: u64, shape: &[u64], raw: &[u8]) -> Vec<u8> {
    let dims = shape.iter().flat_map(|&d| number(1, d));
    dims.chain(number(2, element))
        .chain(bytes(8, name.as_bytes()))
        .chain(bytes(9, raw))
        .collect()
}

/// The loop's body: it turns the box's sign and asks for the next trip.
fn body() -> Vec<u8> {
    [
        bytes(1, &node("Identity", &["go"], &["go_on"], &[])),
        bytes(1, &node("Neg", &["box"], &["turned"], &[])),
        bytes(2, b"body"),
        bytes(11, &value("trip", INT64, &[])),
        bytes(11, &value("go", BOOL, &[])),
        bytes(11, &value("box", FLOAT, &[1, 1, 6])),
        bytes(12, &value("go_on", BOOL, &[])),
        bytes(12, &value("turned", FLOAT, &[1, 1, 6])),
    ]
    .concat()
}

fn model() -> Vec<u8> {
    let found: Vec<u8> = [4.0, 4.0, 20.0, 20.0, 0.9, CLASS as f32]
        .iter()
        .flat_map(|v: &f32| v.to_le_bytes())
        .collect();
    let side = u64::from(SIDE);
    let body = [bytes(1, b"body"), bytes(6, &body()), number(20, 5)].concat();
    let graph = [
        bytes(
            1,
            &node(
                "ReduceMax",
                &["images"],
                &["brightest"],
                &[int("keepdims", 0)],
            ),
        ),
        bytes(
            1,
            &node("Greater", &["brightest", "half"], &["bright"], &[]),
        ),
        bytes(1, &node("Cast", &["bright"], &["one"], &[int("to", INT64)])),
        bytes(1, &node("Mul", &["one", "ages"], &["trips"], &[])),
        bytes(
            1,
            &node(
                "Loop",
                &["trips", "", "found"],
                &["output0"],
                &[bytes(5, &body)],
            ),
        ),
        bytes(2, b"endless"),
        bytes(5, &constant("half", FLOAT, &[], &0.5f32.to_le_bytes())),
        bytes(5, &constant("ages", INT64, &[], &FOR_AGES.to_le_bytes())),
        bytes(5, &constant("found", FLOAT, &[1, 1, 6], &found)),
        bytes(11, &value("images", FLOAT, &[1, 3, side, side])),
        bytes(12, &value("output0", FLOAT, &[1, 1, 6])),
    ]
    .concat();
    // IR version 8 and operator set 13, which every ONNX Runtime the project loads knows.
    [number(1, 8), bytes(7, &graph), bytes(8, &number(2, 13))].concat()
}
