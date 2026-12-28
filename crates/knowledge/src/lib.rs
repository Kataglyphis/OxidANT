//! An index over folders the user names: *look* lists names, *read* takes in the text, a question finds the passages.
//! The folders are only ever read; the index is one SQLite file on this computer's own disk. See `docs/knowledge.md`.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

mod error;
pub mod extract;
pub mod files;
pub mod kinds;
mod place;
mod read;
#[cfg(test)]
mod read_tests;
mod sources;
mod store;
#[cfg(test)]
mod tests;
mod walk;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use kataglyphis_text::CancelToken;
use rusqlite::Connection;

pub use error::KnowledgeError;
pub use kinds::{Kind, State};
pub use place::default_dir;
pub use read::{Ended, Pace, ReadReport};
pub use sources::{FileRef, NewSource, Source, SourceStatus, StateCount};
pub use store::{Page, Reading, SettleReport};
pub use walk::{Held, LookReport, Missing};

/// The numbers a walk and a reading keep to; an app uses the defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// A larger file is counted, not read.
    pub max_file_bytes: u64,
    /// A folder with more documents than this, subfolders included, is proposed to stand apart.
    pub crowded_folder: usize,
    /// This many missing files are believed without asking, even in a small source.
    pub missing_unasked: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_file_bytes: 256 << 20,
            crowded_folder: 10_000,
            missing_unasked: 100,
        }
    }
}

/// One running job, as the thread beside it sees it: how far it is, and the way to stop it.
#[derive(Debug, Default)]
pub struct Control {
    cancel: CancelToken,
    seen: AtomicU64,
    answers: AtomicUsize,
}

/// An answer in the making; a reading stands aside until it is dropped.
pub struct Answering<'a>(&'a AtomicUsize);

impl Drop for Answering<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Control {
    pub fn stop(&self) {
        self.cancel.cancel();
    }

    pub fn is_stopped(&self) -> bool {
        self.cancel.is_cancelled()
    }

    /// The files this job has handled so far.
    pub fn seen(&self) -> u64 {
        self.seen.load(Ordering::Relaxed)
    }

    /// Asks a running reading to leave the processor to an answer: reading beside it halves the model's speed.
    pub fn answering(&self) -> Answering<'_> {
        self.answers.fetch_add(1, Ordering::SeqCst);
        Answering(&self.answers)
    }

    pub(crate) fn is_answering(&self) -> bool {
        self.answers.load(Ordering::SeqCst) > 0
    }

    fn add_seen(&self, files: usize) {
        self.seen.fetch_add(files as u64, Ordering::Relaxed);
    }
}

/// Turns one file's name and bytes into text; it calls the last argument after every page.
type Parse = dyn Fn(&str, Vec<u8>, &dyn Fn()) -> Reading + Send + Sync;

/// The index and the folders it knows.
pub struct Knowledge {
    dir: PathBuf,
    /// The one connection that writes; a job holds it per batch, so the app's own changes get in between.
    writer: Mutex<Connection>,
    files: Arc<dyn files::Files>,
    limits: Limits,
    pace: Pace,
    /// [`extract::extract`]; the tests put parsers that hang and panic here.
    parse: Arc<Parse>,
}

impl Knowledge {
    /// Opens or creates the index in `dir`, which must lie on this computer's own disk.
    pub fn open(dir: &Path) -> Result<Self, KnowledgeError> {
        Self::open_with(
            dir,
            Arc::new(files::Disk),
            Limits::default(),
            Pace::default(),
        )
    }

    /// [`Knowledge::open`] with another way to reach files, other limits and another pace.
    pub fn open_with(
        dir: &Path,
        files: Arc<dyn files::Files>,
        limits: Limits,
        pace: Pace,
    ) -> Result<Self, KnowledgeError> {
        std::fs::create_dir_all(dir).map_err(|e| {
            KnowledgeError::IndexUnusable(format!("{} cannot be created: {e}", dir.display()))
        })?;
        if place::is_on_network(dir) {
            return Err(KnowledgeError::IndexOnNetwork);
        }
        Ok(Self {
            writer: Mutex::new(store::open(&dir.join(store::INDEX_FILE))?),
            dir: dir.to_path_buf(),
            files,
            limits,
            pace,
            parse: Arc::new(extract::extract),
        })
    }

    /// Where the index lies.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// A connection for reading beside the writer.
    fn reader(&self) -> Result<Connection, KnowledgeError> {
        store::open_reader(&self.dir.join(store::INDEX_FILE))
    }

    // A panic in one job leaves a transaction that rolled back, not a broken connection.
    fn writer(&self) -> MutexGuard<'_, Connection> {
        self.writer.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
