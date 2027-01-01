//! What a session keeps of the computer's memory. Alone in its program, for other tests would change the numbers.
#![cfg(any(target_os = "linux", windows))]

#[path = "common/onnx.rs"]
mod onnx;

use kataglyphis_ort::device::Device;
use kataglyphis_ort::session::{Input, ModelSession, Settings};
use onnx::{bytes, file, int, node, value, DYNAMIC, FLOAT};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

const SETTINGS: Settings = Settings {
    intra_threads: 1,
    inter_threads: None,
    spin: false,
    parallel: false,
    memory_pattern: false,
    profile: None,
};
/// A run with so many numbers makes a table of 256 MB in between.
const SIDE: usize = 8_192;

/// The middle of every number times every number.
fn table(path: &std::path::Path) {
    let graph = [
        bytes(1, &node("Mul", &["down", "across"], &["table"], &[])),
        bytes(
            1,
            &node("ReduceMean", &["table"], &["middle"], &[int("keepdims", 1)]),
        ),
        bytes(2, b"table"),
        bytes(11, &value("down", FLOAT, &[DYNAMIC, 1])),
        bytes(11, &value("across", FLOAT, &[1, DYNAMIC])),
        bytes(12, &value("middle", FLOAT, &[1, 1])),
    ];
    std::fs::write(path, file(&graph.concat(), &[])).unwrap();
}

/// The megabytes this program holds.
fn held() -> u64 {
    let (pid, mut system) = (Pid::from_u32(std::process::id()), System::new().unwrap());
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        false,
        ProcessRefreshKind::nothing().with_memory(),
    );
    system.process(pid).unwrap().memory() >> 20
}

#[test]
fn a_large_run_gives_its_memory_back_and_a_usual_one_keeps_it() {
    let path = std::env::temp_dir().join(format!("oxidant-memory-{}.onnx", std::process::id()));
    table(&path);
    let session = ModelSession::load(&path, Device::Cpu, &SETTINGS).unwrap();
    std::fs::remove_file(&path).unwrap();
    let ones = vec![1.0; SIDE];
    let run = |side: usize, is_large: bool| {
        let input = |name, shape| Input {
            name,
            values: &ones[..side],
            shape,
        };
        let (down, across) = ([side, 1], [1, side]);
        let inputs = [input("down", &down), input("across", &across)];
        let outputs = match is_large {
            true => session.run_large(&inputs),
            false => session.run(&inputs),
        };
        assert_eq!(outputs.unwrap().get(0).unwrap().1, [1.0]);
    };
    // ONNX Runtime never gives back the first piece of memory it took.
    run(8, false);
    let before = held();
    run(SIDE, false);
    let kept = held().saturating_sub(before);
    assert!(kept > 200, "{kept} MB: the run is too small to show it");
    run(SIDE, true);
    let left = held().saturating_sub(before);
    assert!(left < 50, "{left} MB");
}
