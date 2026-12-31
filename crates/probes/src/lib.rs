//! Timing spans of the camera pipeline for debug and profile builds. The root `Cargo.toml` keeps debug
//! assertions on for this crate in `--profile profile`; elsewhere [`span`] is an empty value and [`drain`] is empty.

#![forbid(unsafe_code)]
// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]

/// A stage of one camera frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The appsink's sample copied into a frame.
    Capture,
    /// The frame copied into the app's texture.
    Display,
    /// The frame resized and normalised into the model's input.
    Preprocess,
    /// The model's run.
    Model,
    /// The model's rows decoded and filtered.
    Postprocess,
    /// The result handed to the hooks, the history and the listener.
    Publish,
}

/// One stage of one frame, in microseconds on [`clock_us`]'s clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub stage: Stage,
    pub start_us: f64,
    pub duration_us: f64,
    pub frame: u64,
}

pub use imp::{clock_us, drain, set_frame, set_recording, span, Guard, ENABLED, MARKER};

/// Runs `work` for one frame on a thread that serves other callers too, and gives the thread back as it was.
pub fn in_frame<T>(frame: u64, work: impl FnOnce() -> T) -> T {
    let before = imp::replace_frame(Some(frame));
    let done = work();
    imp::replace_frame(before);
    done
}

// wasm32 has no `Instant`, so the web build records nothing either.
#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
mod imp {
    use super::{Span, Stage};
    use std::cell::Cell;
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
    use std::time::Instant;

    pub const ENABLED: bool = true;

    /// What a release binary must not hold; the app's `check-no-profiling.sh` looks for it.
    pub const MARKER: &str = "omni-profiling-rust-probes-v1";

    /// The page drains twice a second, and 30 frames a second make a few hundred spans in that.
    const CAPACITY: usize = 4096;

    static RECORDING: AtomicBool = AtomicBool::new(false);
    static SPANS: Mutex<VecDeque<Span>> = Mutex::new(VecDeque::new());

    thread_local! {
        static FRAME: Cell<Option<u64>> = const { Cell::new(None) };
    }

    /// Microseconds on this process's monotonic clock, which a reader aligns with its own.
    pub fn clock_us() -> f64 {
        static EPOCH: OnceLock<Instant> = OnceLock::new();
        EPOCH.get_or_init(Instant::now).elapsed().as_secs_f64() * 1e6
    }

    /// Starts or stops recording; a start forgets what an earlier recording left.
    pub fn set_recording(on: bool) {
        if on {
            spans().clear();
        }
        RECORDING.store(on, Ordering::Release);
    }

    /// The frame this thread's next spans belong to.
    pub fn set_frame(frame: u64) {
        FRAME.set(Some(frame));
    }

    /// Sets this thread's frame and returns the one before.
    pub fn replace_frame(frame: Option<u64>) -> Option<u64> {
        FRAME.replace(frame)
    }

    /// Times from now until the guard drops. It keeps nothing while not recording, nor on a thread without a camera
    /// frame: another page's detection runs the same code.
    #[must_use]
    pub fn span(stage: Stage) -> Guard {
        Guard {
            stage,
            start_us: RECORDING.load(Ordering::Acquire).then(clock_us),
        }
    }

    /// Takes every span recorded since the last call.
    pub fn drain() -> Vec<Span> {
        spans().drain(..).collect()
    }

    pub struct Guard {
        stage: Stage,
        start_us: Option<f64>,
    }

    impl Drop for Guard {
        fn drop(&mut self) {
            let (Some(start_us), Some(frame)) = (self.start_us, FRAME.get()) else {
                return;
            };
            let span = Span {
                stage: self.stage,
                start_us,
                duration_us: clock_us() - start_us,
                frame,
            };
            let mut spans = spans();
            if spans.len() == CAPACITY {
                spans.pop_front();
            }
            spans.push_back(span);
        }
    }

    fn spans() -> MutexGuard<'static, VecDeque<Span>> {
        SPANS.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(not(all(debug_assertions, not(target_arch = "wasm32"))))]
mod imp {
    use super::{Span, Stage};

    pub const ENABLED: bool = false;
    pub const MARKER: &str = "";

    pub struct Guard;

    pub fn clock_us() -> f64 {
        0.0
    }

    pub fn set_recording(_on: bool) {}

    pub fn set_frame(_frame: u64) {}

    pub fn replace_frame(_frame: Option<u64>) -> Option<u64> {
        None
    }

    #[must_use]
    pub fn span(_stage: Stage) -> Guard {
        Guard
    }

    pub fn drain() -> Vec<Span> {
        Vec::new()
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;

    fn time(stage: Stage) {
        let _span = span(stage);
    }

    // One test: the recorder is shared by the whole process.
    #[test]
    fn spans_are_kept_only_while_recording_and_name_their_frame() {
        assert!(ENABLED && !MARKER.is_empty());
        time(Stage::Model);
        assert!(drain().is_empty());

        set_recording(true);
        time(Stage::Model);
        assert!(drain().is_empty(), "a span without a camera frame");
        in_frame(3, || time(Stage::Model));
        time(Stage::Model);
        let frames: Vec<_> = drain().iter().map(|span| span.frame).collect();
        assert_eq!(frames, [3], "the frame ends with its work");
        set_frame(7);
        time(Stage::Preprocess);
        let spans = drain();
        assert_eq!(spans.len(), 1);
        assert_eq!((spans[0].stage, spans[0].frame), (Stage::Preprocess, 7));
        assert!(spans[0].duration_us >= 0.0 && spans[0].start_us <= clock_us());

        for frame in 0..5000 {
            set_frame(frame);
            time(Stage::Capture);
        }
        let spans = drain();
        assert_eq!((spans.len(), spans[0].frame), (4096, 5000 - 4096));

        let other = std::thread::spawn(|| {
            set_frame(99);
            time(Stage::Display);
        });
        other.join().expect("the other thread");
        assert_eq!(drain()[0].frame, 99);

        set_recording(false);
        time(Stage::Publish);
        assert!(drain().is_empty());
    }
}

#[cfg(all(test, not(debug_assertions)))]
mod release_tests {
    use super::*;

    #[test]
    fn a_release_build_records_nothing() {
        assert!(!ENABLED && MARKER.is_empty());
        set_recording(true);
        set_frame(1);
        in_frame(2, || {
            let _span = span(Stage::Model);
        });
        assert!(drain().is_empty());
        assert_eq!(clock_us(), 0.0);
    }
}
