//! Waiting for what nobody can interrupt: a request to a busy server, a folder of a share that sleeps.

use std::panic::resume_unwind;
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::thread::{Builder, JoinHandle};
use std::time::Duration;

use crate::KnowledgeError;

/// How soon a wait sees that it is over.
pub(crate) const LOOK_AGAIN: Duration = Duration::from_millis(50);

pub(crate) fn spawn(
    name: &str,
    work: impl FnOnce() + Send + 'static,
) -> Result<JoinHandle<()>, KnowledgeError> {
    let thread = Builder::new().name(name.into()).spawn(work);
    thread.map_err(|e| KnowledgeError::Storage(format!("no thread: {e}")))
}

/// The end of a thread that has nothing left to do; its panic goes on in this one.
pub(crate) fn join(thread: JoinHandle<()>) {
    if let Err(panic) = thread.join() {
        resume_unwind(panic);
    }
}

/// What `work` gives, or `None` as soon as `is_over`: then it ends by itself on its own thread, and nobody hears of it.
pub(crate) fn unless<T: Send + 'static>(
    is_over: impl Fn() -> bool,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<Option<T>, KnowledgeError> {
    if is_over() {
        return Ok(None);
    }
    let (out, done) = channel();
    let worker = spawn("knowledge-wait", move || drop(out.send(work())))?;
    loop {
        match done.recv_timeout(LOOK_AGAIN) {
            Ok(done) => return Ok(Some(done)),
            Err(RecvTimeoutError::Timeout) if is_over() => return Ok(None),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                join(worker);
                return Ok(None);
            }
        }
    }
}
