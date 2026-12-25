//! A run in flight ends when it is asked to, and the detector it ran on goes on working.
#![cfg(any(target_os = "linux", windows))]

mod common;
#[path = "common/endless.rs"]
mod endless;

use std::io::Write as _;
use std::time::{Duration, Instant};

use kataglyphis_core::detection::Detection;
use kataglyphis_inference::person_detection::{PersonDetector, RunStopped, RunStopper};

use endless::{endless_model, CLASS, SIDE};

/// Generous, for QEMU: the endless model would run for centuries.
const PATIENCE: Duration = Duration::from_secs(60);

fn run(detector: &mut PersonDetector, gray: u8) -> anyhow::Result<Vec<Detection>> {
    let frame = [gray, gray, gray, 255].repeat((SIDE * SIDE) as usize);
    detector.infer_rgba(&frame, SIDE, SIDE, 0.5, None)
}

/// Waits for a run to start, then ends it.
fn stop_the_run(stopper: &RunStopper) {
    let deadline = Instant::now() + PATIENCE;
    while !stopper.runs() {
        assert!(Instant::now() < deadline, "no run started");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(stopper.stop(), "a run was in flight");
}

/// A detector on the endless model; `test` keeps the files of tests that run at once apart.
fn endless_detector(stopper: &RunStopper, test: &str) -> PersonDetector {
    let dir = std::env::temp_dir().join(format!("oxidant-{test}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let detector = PersonDetector::on_device(endless_model(&dir).to_str().unwrap(), "cpu");
    std::fs::remove_dir_all(&dir).unwrap();
    detector.unwrap().stopped_by(stopper)
}

#[test]
fn a_run_in_flight_is_ended_and_the_next_one_on_the_same_detector_works() {
    let stopper = RunStopper::default();
    let mut detector = endless_detector(&stopper, "ended");
    // Twice: the second stop must reach the second run, not the options of the first.
    for _ in 0..2 {
        let error = std::thread::scope(|scope| {
            let bright = scope.spawn(|| run(&mut detector, 255));
            stop_the_run(&stopper);
            let deadline = Instant::now() + PATIENCE;
            while !bright.is_finished() {
                // The process ends here, since the scope would wait for the run for good; eprintln would be captured.
                if Instant::now() > deadline {
                    let _ = writeln!(std::io::stderr(), "the run went on after its stop");
                    std::process::exit(1);
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            bright.join().unwrap().unwrap_err()
        });
        assert!(error.is::<RunStopped>(), "{error:#}");
        let found = run(&mut detector, 0).unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].class_id, CLASS);
    }
}

#[test]
fn a_stop_without_a_run_says_so_and_leaves_the_next_run_alone() {
    let stopper = RunStopper::default();
    let mut detector = endless_detector(&stopper, "idle");
    assert!(!stopper.runs() && !stopper.stop(), "nothing runs yet");
    assert_eq!(run(&mut detector, 0).unwrap().len(), 1);
    assert!(!stopper.stop(), "the run has ended");
    assert_eq!(run(&mut detector, 0).unwrap().len(), 1);
}

#[test]
fn a_run_that_fails_by_itself_is_not_called_stopped() {
    let mut detector = endless_detector(&RunStopper::default(), "failing");
    let error = detector.infer_rgba(&[0; 4], SIDE, SIDE, 0.5, None);
    assert!(!error.unwrap_err().is::<RunStopped>());
}

/// Hundreds of operators to stop between, on `KATAGLYPHIS_ORT_DEVICE` where a GPU host names one.
#[test]
fn the_real_model_finds_both_cats_after_a_run_that_was_stopped() {
    let Some(model) = common::model() else { return };
    let (photo, w, h) = common::photo();
    let stopper = RunStopper::default();
    let device = std::env::var("KATAGLYPHIS_ORT_DEVICE").unwrap_or("cpu".into());
    let mut detector = PersonDetector::on_device(&model, &device)
        .unwrap()
        .stopped_by(&stopper);
    std::thread::scope(|scope| {
        let running = scope.spawn(|| detector.infer_rgba(&photo, w, h, 0.25, None));
        stop_the_run(&stopper);
        let stopped = Instant::now();
        // The stop may meet the last operator, after which the run ends well.
        if let Err(error) = running.join().unwrap() {
            assert!(error.is::<RunStopped>(), "{error:#}");
            eprintln!(
                "{device}: the run ended {:?} after its stop",
                stopped.elapsed()
            );
        }
    });
    let found = detector.infer_rgba(&photo, w, h, 0.25, None).unwrap();
    common::assert_both_cats(&found, h, w);
}
