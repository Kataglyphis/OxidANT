//! Who goes first at the index: a person's change before the work of a job, in this program and in any other.

use std::fs::File;
use std::io;
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use rusqlite::Connection;

use crate::{AtWork, Busy, Knowledge};

/// Whoever changes the index has a share of this file, so a job in another program sees that somebody waits.
const CHANGE_FILE: &str = "change.lock";
/// To ask the system for the file takes as long as a step of the work that is to be interrupted.
const ASK_EVERY: Duration = Duration::from_millis(10);
/// How soon a job sees that the index is free again.
const LOOK_AGAIN: Duration = Duration::from_millis(5);
/// A program that was halted in the middle of a change keeps no job waiting for ever.
const LONGEST_WAIT: Duration = Duration::from_secs(5);

/// The changes people make just now or wait for.
#[derive(Debug)]
pub(crate) struct Changes {
    here: Busy,
    path: PathBuf,
    /// `None` where the system refuses it; then nobody sees the changes of another program.
    file: Option<File>,
    /// When the file was asked for last, and whether somebody had a share of it.
    elsewhere: Mutex<Option<(Instant, bool)>>,
}

fn open(path: &Path) -> io::Result<File> {
    let mut options = File::options();
    options.create(true).truncate(false).write(true).open(path)
}

impl Changes {
    pub(crate) fn new(dir: &Path) -> Self {
        let path = dir.join(CHANGE_FILE);
        Self {
            here: Busy::default(),
            file: open(&path).ok(),
            path,
            elsewhere: Mutex::default(),
        }
    }

    fn begin(&self) -> Change {
        let here = self.here.begin();
        let share = open(&self.path).ok();
        let share = share.filter(|file| file.lock_shared().is_ok());
        Change {
            _here: here,
            _share: share,
        }
    }

    pub(crate) fn any(&self) -> bool {
        self.here.any() || self.any_elsewhere()
    }

    fn any_elsewhere(&self) -> bool {
        let Some(file) = &self.file else {
            return false;
        };
        let mut last = self
            .elsewhere
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some((_, any)) = last.filter(|(asked, _)| asked.elapsed() < ASK_EVERY) {
            return any;
        }
        let any = file.try_lock().is_err();
        if !any {
            let _ = file.unlock();
        }
        *last = Some((Instant::now(), any));
        any
    }
}

/// One of them, until it is dropped.
struct Change {
    _here: AtWork,
    _share: Option<File>,
}

/// The connection for changes, and the sign for every job that somebody wants the index.
pub(crate) struct Writing<'a> {
    db: MutexGuard<'a, Connection>,
    _change: Change,
}

impl Deref for Writing<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.db
    }
}

impl DerefMut for Writing<'_> {
    fn deref_mut(&mut self) -> &mut Connection {
        &mut self.db
    }
}

impl Knowledge {
    /// The connection for a change by a person, which goes before every job.
    pub(crate) fn writer(&self) -> Writing<'_> {
        let change = self.changes.begin();
        Writing {
            db: self.connection(),
            _change: change,
        }
    }

    /// The connection for a batch of a job. The lock alone is not fair: the job that let it go a moment ago would get it.
    pub(crate) fn batch_writer(&self) -> MutexGuard<'_, Connection> {
        let start = Instant::now();
        while self.changes.any() && start.elapsed() < LONGEST_WAIT {
            std::thread::sleep(LOOK_AGAIN);
        }
        self.connection()
    }

    // A panic in one job leaves a transaction that rolled back, not a broken connection.
    fn connection(&self) -> MutexGuard<'_, Connection> {
        self.writer.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
