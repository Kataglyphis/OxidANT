//! The one running session of an API that Dart stops from its UI thread.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::Result;

/// How long a start waits for the session before; a model run stuck inside one operator holds its camera for good.
const RETIRE_PATIENCE: Duration = Duration::from_secs(10);

/// A session whose drop waits for its threads and devices.
pub(crate) trait Session: Send + 'static {
    /// Whether it ended by itself.
    fn is_finished(&self) -> bool;
    /// Asks it to end without waiting for that.
    fn request_stop(&self);
}

/// What [`SessionSlot::peek`] found.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Peek<R> {
    Idle,
    /// A start or a stop holds the slot.
    Busy,
    Live(R),
}

pub(crate) struct SessionSlot<S> {
    current: Mutex<Option<S>>,
    /// The thread that drops the session before; a start waits for it, since the camera is free only then.
    retiring: Mutex<Option<JoinHandle<()>>>,
    stops: AtomicU64,
    patience: Duration,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl<S: Session> SessionSlot<S> {
    pub(crate) const fn new() -> Self {
        Self::with_patience(RETIRE_PATIENCE)
    }

    const fn with_patience(patience: Duration) -> Self {
        Self {
            current: Mutex::new(None),
            retiring: Mutex::new(None),
            stops: AtomicU64::new(0),
            patience,
        }
    }

    /// Waits for the session before to let go of the camera, and says so when it does not in time.
    fn await_retired(&self) -> Result<()> {
        let Some(retired) = locked(&self.retiring).take() else {
            return Ok(());
        };
        let deadline = Instant::now() + self.patience;
        while !retired.is_finished() {
            if Instant::now() >= deadline {
                // Kept: the next start waits for the same session again.
                *locked(&self.retiring) = Some(retired);
                anyhow::bail!(
                    "the session before still holds the camera after {} s; try again once it has ended",
                    self.patience.as_secs()
                );
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = retired.join();
        Ok(())
    }

    /// Opens a session unless one runs; a stop that arrives while `open` works ends the new session at once.
    pub(crate) fn start(&self, open: impl FnOnce() -> Result<S>) -> Result<()> {
        let stops = self.stops.load(Ordering::Acquire);
        let mut current = locked(&self.current);
        // A session whose camera or model gave up has ended; only a live one is in the way.
        if current
            .as_ref()
            .is_some_and(|session| !session.is_finished())
        {
            anyhow::bail!("webcam inference is already running; stop it first");
        }
        *current = None;
        self.await_retired()?;
        let session = open()?;
        // A stop cannot wait for this lock, so it counted itself instead.
        if self.stops.load(Ordering::Acquire) == stops {
            *current = Some(session);
        } else {
            self.retire(session);
        }
        Ok(())
    }

    /// The live session through `look`, without waiting: a start that opens one holds the slot meanwhile.
    pub(crate) fn peek<R>(&self, look: impl FnOnce(&S) -> R) -> Peek<R> {
        let current = match self.current.try_lock() {
            Ok(current) => current,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return Peek::Busy,
        };
        match current.as_ref() {
            Some(session) if !session.is_finished() => Peek::Live(look(session)),
            _ => Peek::Idle,
        }
    }

    /// Never waits: for a model that loads, an inference that runs or a camera driver that closes.
    pub(crate) fn stop(&self) {
        self.stops.fetch_add(1, Ordering::AcqRel);
        let session = match self.current.try_lock() {
            Ok(mut current) => current.take(),
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner().take(),
            Err(TryLockError::WouldBlock) => None,
        };
        if let Some(session) = session {
            self.retire(session);
        }
    }

    fn retire(&self, session: S) {
        session.request_stop();
        let mut retiring = locked(&self.retiring);
        let before = retiring.take();
        // Without a thread the closure, and the session in it, is dropped here: the wait this avoids, but no leak.
        *retiring = std::thread::Builder::new()
            .name("session-retire".into())
            .spawn(move || {
                if let Some(before) = before {
                    let _ = before.join();
                }
                drop(session);
            })
            .ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    use std::sync::mpsc;
    use std::sync::Arc;

    /// A session whose drop waits until the test lets it go, as a camera driver that closes slowly.
    struct Slow {
        asked: Arc<AtomicBool>,
        finished: bool,
        release: mpsc::Receiver<()>,
        dropped: mpsc::Sender<&'static str>,
    }

    impl Session for Slow {
        fn is_finished(&self) -> bool {
            self.finished
        }

        fn request_stop(&self) {
            self.asked.store(true, Ordering::Release);
        }
    }

    impl Drop for Slow {
        fn drop(&mut self) {
            let _ = self.release.recv_timeout(Duration::from_secs(10));
            let _ = self.dropped.send("dropped");
        }
    }

    struct Handles {
        asked: Arc<AtomicBool>,
        release: mpsc::Sender<()>,
        dropped: mpsc::Receiver<&'static str>,
    }

    fn slow(finished: bool) -> (Slow, Handles) {
        let asked = Arc::new(AtomicBool::new(false));
        let (release, held) = mpsc::channel();
        let (dropped, seen) = mpsc::channel();
        let session = Slow {
            asked: asked.clone(),
            finished,
            release: held,
            dropped,
        };
        let handles = Handles {
            asked,
            release,
            dropped: seen,
        };
        (session, handles)
    }

    #[test]
    fn stop_asks_the_session_to_end_and_does_not_wait_for_it() {
        let slot = SessionSlot::new();
        let (session, handles) = slow(false);
        slot.start(|| Ok(session)).unwrap();
        let started = Instant::now();
        slot.stop();
        assert!(started.elapsed() < Duration::from_secs(1));
        assert!(handles.asked.load(Ordering::Acquire));
        assert!(
            handles.dropped.try_recv().is_err(),
            "the drop was waited for"
        );
        handles.release.send(()).unwrap();
        assert_eq!(
            handles.dropped.recv_timeout(Duration::from_secs(10)),
            Ok("dropped")
        );
        // An idle stop is a no-op.
        slot.stop();
    }

    #[test]
    fn a_start_waits_until_the_session_before_let_go_of_the_camera() {
        let slot = Arc::new(SessionSlot::new());
        let (first, first_handles) = slow(false);
        slot.start(|| Ok(first)).unwrap();
        slot.stop();
        let (second, second_handles) = slow(false);
        let (opened, seen) = mpsc::channel();
        let starter = {
            let slot = slot.clone();
            std::thread::spawn(move || {
                slot.start(|| {
                    opened.send(()).unwrap();
                    Ok(second)
                })
            })
        };
        assert!(
            seen.recv_timeout(Duration::from_millis(200)).is_err(),
            "the camera was opened while the session before still held it"
        );
        first_handles.release.send(()).unwrap();
        seen.recv_timeout(Duration::from_secs(10)).unwrap();
        starter.join().unwrap().unwrap();
        slot.stop();
        second_handles.release.send(()).unwrap();
    }

    #[test]
    fn a_start_gives_up_on_a_session_that_does_not_let_go_and_takes_the_camera_once_it_has() {
        let slot = SessionSlot::with_patience(Duration::from_millis(100));
        let (stuck, stuck_handles) = slow(false);
        slot.start(|| Ok(stuck)).unwrap();
        slot.stop();
        let started = Instant::now();
        let refused = slot.start(|| -> Result<Slow> { panic!("opened beside a held camera") });
        let error = refused.unwrap_err().to_string();
        assert!(
            error.contains("still holds the camera after 0 s"),
            "{error}"
        );
        assert!(started.elapsed() >= Duration::from_millis(100));
        assert!(started.elapsed() < Duration::from_secs(5));
        // The stuck session is still waited for: a second start is refused the same way.
        assert!(slot
            .start(|| -> Result<Slow> { panic!("opened beside a held camera") })
            .is_err());
        stuck_handles.release.send(()).unwrap();
        assert_eq!(
            stuck_handles.dropped.recv_timeout(Duration::from_secs(10)),
            Ok("dropped")
        );
        let (next, next_handles) = slow(false);
        next_handles.release.send(()).unwrap();
        slot.start(|| Ok(next)).unwrap();
        slot.stop();
    }

    #[test]
    fn a_look_tells_an_idle_slot_from_a_start_at_work_and_a_live_session() {
        let slot = SessionSlot::new();
        assert_eq!(slot.peek(|_: &Slow| ()), Peek::Idle);
        let (running, running_handles) = slow(false);
        slot.start(|| {
            assert_eq!(slot.peek(|_| ()), Peek::Busy);
            Ok(running)
        })
        .unwrap();
        assert_eq!(slot.peek(|session| session.finished), Peek::Live(false));
        running_handles.release.send(()).unwrap();
        slot.stop();
        assert_eq!(slot.peek(|_| ()), Peek::Idle);
        // One that ended by itself is still in the slot, and no live one.
        let (ended, ended_handles) = slow(true);
        ended_handles.release.send(()).unwrap();
        slot.start(|| Ok(ended)).unwrap();
        assert_eq!(slot.peek(|_| ()), Peek::Idle);
    }

    #[test]
    fn a_second_start_is_refused_while_a_session_runs_and_taken_once_it_ended() {
        let slot = SessionSlot::new();
        let (running, running_handles) = slow(false);
        slot.start(|| Ok(running)).unwrap();
        let refused = slot.start(|| -> Result<Slow> { panic!("opened beside a running session") });
        assert!(refused.unwrap_err().to_string().contains("already running"));
        slot.stop();
        running_handles.release.send(()).unwrap();

        let (ended, ended_handles) = slow(true);
        ended_handles.release.send(()).unwrap();
        slot.start(|| Ok(ended)).unwrap();
        let (next, next_handles) = slow(false);
        next_handles.release.send(()).unwrap();
        slot.start(|| Ok(next)).unwrap();
        assert_eq!(
            ended_handles.dropped.recv_timeout(Duration::from_secs(10)),
            Ok("dropped")
        );
        slot.stop();
    }

    #[test]
    fn a_look_sees_a_running_session_and_neither_an_ended_one_nor_an_empty_slot() {
        let slot = SessionSlot::new();
        assert!(matches!(slot.peek(|_| ()), Peek::Idle), "empty");
        for finished in [false, true] {
            let (session, handles) = slow(finished);
            handles.release.send(()).unwrap();
            slot.start(|| Ok(session)).unwrap();
            let seen = slot.peek(|session| session.finished);
            assert_eq!(matches!(seen, Peek::Live(false)), !finished);
            assert_eq!(matches!(seen, Peek::Idle), finished);
            slot.stop();
        }
    }

    #[test]
    fn a_stop_while_the_model_loads_returns_at_once_and_ends_the_new_session() {
        let slot = Arc::new(SessionSlot::new());
        let (session, handles) = slow(false);
        let (loading, seen) = mpsc::channel();
        let (go, wait) = mpsc::channel::<()>();
        let starter = {
            let slot = slot.clone();
            std::thread::spawn(move || {
                slot.start(|| {
                    loading.send(()).unwrap();
                    wait.recv_timeout(Duration::from_secs(10)).unwrap();
                    Ok(session)
                })
            })
        };
        seen.recv_timeout(Duration::from_secs(10)).unwrap();
        let started = Instant::now();
        slot.stop();
        assert!(started.elapsed() < Duration::from_secs(1));
        go.send(()).unwrap();
        starter.join().unwrap().unwrap();
        assert!(handles.asked.load(Ordering::Acquire));
        handles.release.send(()).unwrap();
        assert_eq!(
            handles.dropped.recv_timeout(Duration::from_secs(10)),
            Ok("dropped")
        );
    }
}
