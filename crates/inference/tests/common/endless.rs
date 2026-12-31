//! A model whose run on a bright frame lasts for ages and on a dark one no time, written out by hand: a test of ending a
//! run must not hope to catch a real model in the middle of one.

#[path = "../../../ort/tests/common/onnx.rs"]
mod onnx;

use std::path::{Path, PathBuf};

use onnx::{bytes, constant, file, int, node, number, value, BOOL, FLOAT, INT64};

/// The side of the model's square input.
pub const SIDE: u32 = 32;

/// The class of the one box the model finds in a dark frame.
pub const CLASS: i64 = 15;

/// Trips of a loop that takes well under a microsecond each: centuries.
const FOR_AGES: i64 = 1 << 60;

/// The model as a file in `dir`.
pub fn endless_model(dir: &Path) -> PathBuf {
    let path = dir.join("endless.onnx");
    std::fs::write(&path, model()).unwrap();
    path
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
    file(&graph, &[])
}
