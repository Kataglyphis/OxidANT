//! Ends a model run nobody waits for any more, from another thread.

use std::thread::JoinHandle;
use std::time::Duration;

#[cfg(any(target_os = "linux", target_os = "android", windows))]
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, MutexGuard,
};

/// Ends the run in flight of the detector it was given to ([`super::PersonDetector::stopped_by`]); the next run is a new one.
/// ONNX Runtime looks for the request between two operators: a run stuck inside one goes on, and so does one on tract.
#[derive(Clone, Default)]
pub struct RunStopper {
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    running: Arc<Mutex<Option<Arc<InFlight>>>>,
}

/// The error of a run that [`RunStopper::stop`] ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunStopped;

impl std::fmt::Display for RunStopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the model run was stopped")
    }
}

impl std::error::Error for RunStopped {}

/// One run's own options, so a stop that comes late cannot reach the run after it.
#[cfg(any(target_os = "linux", target_os = "android", windows))]
struct InFlight {
    options: ort::session::RunOptions,
    stopped: AtomicBool,
}

impl RunStopper {
    /// Asks the run in flight to end and does not wait for it; `false` when none is.
    pub fn stop(&self) -> bool {
        #[cfg(any(target_os = "linux", target_os = "android", windows))]
        if let Some(run) = self.in_flight().as_ref() {
            run.stopped.store(true, Ordering::Release);
            if let Err(err) = run.options.terminate() {
                log::warn!("ONNX Runtime does not take the request to end a run: {err}");
            }
            return true;
        }
        false
    }

    /// Whether a run is in flight, which [`Self::stop`] would end.
    pub fn runs(&self) -> bool {
        #[cfg(any(target_os = "linux", target_os = "android", windows))]
        return self.in_flight().is_some();
        #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
        false
    }

    /// Waits for `worker` and ends every run it still starts meanwhile.
    pub fn join(&self, worker: JoinHandle<()>) -> std::thread::Result<()> {
        while !worker.is_finished() {
            self.stop();
            std::thread::sleep(Duration::from_millis(10));
        }
        worker.join()
    }

    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    fn in_flight(&self) -> MutexGuard<'_, Option<Arc<InFlight>>> {
        self.running
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// `run` with the options [`Self::stop`] reaches while it lasts; [`RunStopped`] when it failed after a stop.
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    pub(super) fn during<T>(
        &self,
        run: impl FnOnce(&ort::session::RunOptions) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let mine = Arc::new(InFlight {
            options: ort::session::RunOptions::new()?,
            stopped: AtomicBool::new(false),
        });
        *self.in_flight() = Some(mine.clone());
        let result = run(&mine.options);
        *self.in_flight() = None;
        match result {
            Err(_) if mine.stopped.load(Ordering::Acquire) => Err(RunStopped.into()),
            result => result,
        }
    }
}
