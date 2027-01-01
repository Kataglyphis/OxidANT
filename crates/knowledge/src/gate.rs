//! How a job of many hours keeps out of the way: it waits while somebody asks something, and goes behind everything else
//! on the computer.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use kataglyphis_text::CancelToken;

use crate::{Busy, Control, Knowledge};

/// How long a job that stands aside for an answer waits before it looks again.
pub(crate) const LOOK_AGAIN: Duration = Duration::from_millis(200);

/// What a job asks before each step, from any of its threads.
#[derive(Clone)]
pub(crate) struct Gate {
    /// So many threads may work at once.
    pub(crate) workers: usize,
    answers: Busy,
    paused: Arc<AtomicBool>,
    stop: CancelToken,
}

impl Gate {
    pub(crate) fn new(knowledge: &Knowledge, control: &Control) -> Self {
        Self {
            workers: knowledge.pace.threads(),
            answers: knowledge.answers.clone(),
            paused: control.paused.clone(),
            stop: control.cancel.clone(),
        }
    }

    /// Stands aside in a pause and while an answer is written; `false` once the user stops the job.
    pub(crate) fn may_go_on(&self) -> bool {
        let waits = || self.answers.any() || self.paused.load(Ordering::SeqCst);
        while waits() && !self.stop.is_cancelled() {
            std::thread::sleep(LOOK_AGAIN);
        }
        !self.stop.is_cancelled()
    }
}

/// Puts this thread behind every other work on the computer; where the system refuses, it stays as it was.
#[cfg(windows)]
pub(crate) fn be_modest() {
    use windows_sys::Win32::System::Threading::{
        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
    };
    // SAFETY: the handle stands for this very thread and has to be closed by nobody.
    unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
}

/// Puts this thread behind every other work on the computer; where the system refuses, it stays as it was.
#[cfg(target_os = "linux")]
pub(crate) fn be_modest() {
    /// As `nice` without a number.
    const NICE: i32 = 10;
    // SAFETY: only numbers go in. On Linux 0 means this thread, not the whole program.
    unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, NICE) };
}

#[cfg(not(any(windows, target_os = "linux")))]
pub(crate) fn be_modest() {}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(windows)]
    fn a_modest_thread_goes_behind_the_others() {
        use windows_sys::Win32::System::Threading::{
            GetCurrentThread, GetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
        };
        let modest = std::thread::spawn(|| {
            super::be_modest();
            // SAFETY: as in `be_modest`.
            unsafe { GetThreadPriority(GetCurrentThread()) }
        });
        assert_eq!(modest.join().unwrap(), THREAD_PRIORITY_BELOW_NORMAL);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn a_modest_thread_goes_behind_the_others_and_leaves_them_alone() {
        // SAFETY: only numbers go in.
        let nice = || unsafe { libc::getpriority(libc::PRIO_PROCESS, 0) };
        let before = nice();
        let modest = std::thread::spawn(move || {
            super::be_modest();
            nice()
        });
        assert_eq!(modest.join().unwrap(), 10.max(before));
        assert_eq!(nice(), before);
    }
}
