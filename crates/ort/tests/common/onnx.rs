//! ONNX models written out by hand, a protobuf field at a time, for tests that need one of their own.
#![allow(dead_code)]

pub const FLOAT: u64 = 1;
pub const INT64: u64 = 7;
pub const BOOL: u64 = 9;

/// A side whose length the model leaves open.
pub const DYNAMIC: u64 = u64::MAX;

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
pub fn number(id: u64, value: u64) -> Vec<u8> {
    [varint(id << 3), varint(value)].concat()
}

/// Protobuf's field `id` with bytes: a string, a packed list or a message.
pub fn bytes(id: u64, value: &[u8]) -> Vec<u8> {
    [
        varint(id << 3 | 2),
        varint(value.len() as u64),
        value.to_vec(),
    ]
    .concat()
}

/// ONNX's `NodeProto`; `attributes` are whole fields.
pub fn node(op: &str, inputs: &[&str], outputs: &[&str], attributes: &[Vec<u8>]) -> Vec<u8> {
    let inputs = inputs.iter().flat_map(|name| bytes(1, name.as_bytes()));
    let outputs = outputs.iter().flat_map(|name| bytes(2, name.as_bytes()));
    inputs
        .chain(outputs)
        .chain(bytes(4, op.as_bytes()))
        .chain(attributes.concat())
        .collect()
}

/// An integer attribute of a node.
pub fn int(name: &str, value: u64) -> Vec<u8> {
    let attribute = [bytes(1, name.as_bytes()), number(3, value), number(20, 2)];
    bytes(5, &attribute.concat())
}

/// ONNX's `ValueInfoProto`: a tensor's name, element type and shape, [`DYNAMIC`] sides among it.
pub fn value(name: &str, element: u64, shape: &[u64]) -> Vec<u8> {
    let dims: Vec<u8> = shape
        .iter()
        .flat_map(|&d| match d {
            DYNAMIC => bytes(1, &[]),
            d => bytes(1, &number(1, d)),
        })
        .collect();
    let tensor = [number(1, element), bytes(2, &dims)].concat();
    [bytes(1, name.as_bytes()), bytes(2, &bytes(1, &tensor))].concat()
}

/// ONNX's `TensorProto`, its numbers as raw little-endian bytes.
pub fn constant(name: &str, element: u64, shape: &[u64], raw: &[u8]) -> Vec<u8> {
    let dims = shape.iter().flat_map(|&d| number(1, d));
    dims.chain(number(2, element))
        .chain(bytes(8, name.as_bytes()))
        .chain(bytes(9, raw))
        .collect()
}

/// The file: IR version 8 and operator set 13, which every ONNX Runtime the project loads knows, and `more` whole fields.
pub fn file(graph: &[u8], more: &[u8]) -> Vec<u8> {
    let set = bytes(8, &number(2, 13));
    [&number(1, 8), &bytes(7, graph), &set, more].concat()
}
