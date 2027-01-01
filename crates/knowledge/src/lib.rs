//! An index over folders the user names: *look* lists names, *read* takes in the text, a question finds the passages.
//! The folders are only ever read; the index is one SQLite file on this computer's own disk. See `docs/knowledge.md`.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

mod answer;
#[cfg(test)]
mod ask_tests;
#[cfg(test)]
mod attack_tests;
mod awake;
mod browse;
#[cfg(test)]
mod browse_tests;
mod called;
mod carry;
mod check;
#[cfg(test)]
mod check_tests;
mod clock;
mod cues;
mod days;
mod denies;
mod digits;
mod doubt;
#[cfg(test)]
mod doubt_tests;
mod error;
mod evidence;
#[cfg(test)]
mod evidence_tests;
mod exam;
#[cfg(test)]
mod exam_tests;
pub mod extract;
mod facts;
pub mod files;
mod gate;
mod grade;
#[cfg(test)]
mod grade_tests;
#[cfg(test)]
mod household_tests;
mod inside;
#[cfg(test)]
mod inside_tests;
mod intake;
mod kin;
pub mod kinds;
mod lines;
mod local;
mod meaning;
#[cfg(test)]
mod meaning_tests;
mod measure;
#[cfg(test)]
mod measure_tests;
mod names;
mod patience;
mod people;
mod place;
mod plan;
mod prompt;
mod query;
mod questions;
mod ranking;
#[cfg(test)]
mod ranking_tests;
#[cfg(test)]
mod reach_tests;
mod read;
#[cfg(test)]
mod read_tests;
#[cfg(test)]
mod scale_tests;
mod settle;
#[cfg(test)]
mod settle_tests;
mod shelf;
mod side_file;
mod sources;
mod steps;
#[cfg(test)]
mod steps_tests;
mod store;
mod stretch;
mod tell;
#[cfg(test)]
mod tests;
mod title;
#[cfg(test)]
mod title_tests;
mod turns;
mod understand;
mod units;
#[cfg(test)]
mod waiting_tests;
mod walk;
mod weighing;
mod words;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use kataglyphis_text::CancelToken;
use rusqlite::Connection;

use side_file::SideFile;
use turns::Changes;

pub use answer::{Answered, Ask, AskEvent, Turn, ANSWER_TIME};
pub use awake::stay_awake;
pub use browse::{Folder, PageText, UnreadCount};
pub use check::Unsure;
pub use doubt::Why;
pub use error::KnowledgeError;
pub use evidence::Evidence;
pub use grade::{Expected, Graded, Miss};
pub use inside::meaning_catalog;
pub use kinds::{Kind, State, Unread};
pub use local::{LocalEmbedder, LocalModel};
pub use meaning::Meaning;
pub use measure::{Comparison, Measured, Outcome};
pub use place::default_dir;
pub use prompt::Language;
pub use query::{Found, Place};
pub use questions::{Author, Draw, Question, QuestionKind, Written};
pub use ranking::Ranking;
pub use read::{Ended, Pace, ReadReport};
pub use settle::SettleReport;
pub use sources::{FileRef, NewSource, Source, SourceStatus, StateCount};
pub use steps::{Step, StepKind};
pub use store::{Page, Reading};
pub use understand::Understood;
pub use walk::{Held, LookReport, Missing};

/// These write parts of documents into their log, ureq the prompt's bytes: a program with a logger keeps them off.
pub const LOG_TALKERS: [&str; 4] = ["pdf_oxide", "mail_parser", "ureq", "ureq_proto"];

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
    paused: Arc<AtomicBool>,
}

impl Control {
    pub fn stop(&self) {
        self.cancel.cancel();
    }

    pub fn is_stopped(&self) -> bool {
        self.cancel.is_cancelled()
    }

    /// A paused reading finishes the files it has open and begins no other; a paused walk goes on, it is short.
    pub fn pause(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    /// The files this job has handled so far.
    pub fn seen(&self) -> u64 {
        self.seen.load(Ordering::Relaxed)
    }

    fn add_seen(&self, files: u64) {
        self.seen.fetch_add(files, Ordering::Relaxed);
    }

    /// Whether files the system refused get their next try: once a job, for one that waits for a folder reads every minute.
    fn tries_denied(&self) -> bool {
        self.seen() == 0
    }
}

/// Turns one file's name and bytes into text; it calls the last argument after every page.
type Parse = dyn Fn(&str, Vec<u8>, &dyn Fn()) -> Reading + Send + Sync;

/// How many of something are at work just now, for a job that stands aside meanwhile.
#[derive(Debug, Clone, Default)]
pub(crate) struct Busy(Arc<AtomicUsize>);

/// One of them, until it is dropped.
#[must_use = "a job goes on as soon as this is dropped"]
#[derive(Debug)]
pub struct AtWork(Busy);

impl Busy {
    pub(crate) fn begin(&self) -> AtWork {
        self.0.fetch_add(1, Ordering::SeqCst);
        AtWork(self.clone())
    }

    pub(crate) fn any(&self) -> bool {
        self.0.load(Ordering::SeqCst) > 0
    }
}

impl Drop for AtWork {
    fn drop(&mut self) {
        self.0 .0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The index and the folders it knows.
pub struct Knowledge {
    dir: PathBuf,
    /// The connection for changes; a job holds it per batch. Only an erasing has its own ([`settle`]).
    writer: Mutex<Connection>,
    side_file: SideFile,
    /// Every job stands aside for them.
    changes: Arc<Changes>,
    files: Arc<dyn files::Files>,
    limits: Limits,
    pace: Pace,
    /// [`extract::extract`]; the tests put parsers that hang and panic here.
    parse: Arc<Parse>,
    /// A reading stands aside for them: beside it the model runs at half its speed.
    answers: Busy,
    embedder: Option<LocalEmbedder>,
    /// So many microseconds an erasing waits whenever it looks at the clock.
    #[cfg(test)]
    slow_disk: Arc<AtomicU64>,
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
        let mut writer = store::open(&dir.join(store::INDEX_FILE))?;
        let side_file = SideFile::default();
        side_file.follow(&mut writer)?;
        Ok(Self {
            writer: Mutex::new(writer),
            side_file,
            changes: Arc::new(Changes::new(dir)),
            dir: dir.to_path_buf(),
            files,
            limits,
            pace,
            parse: Arc::new(extract::extract),
            answers: Busy::default(),
            embedder: None,
            #[cfg(test)]
            slow_disk: Arc::default(),
        })
    }

    /// Lets a reading in this program stand aside from now on. [`Knowledge::ask`] does so itself; this is for the
    /// search and the loading of a model before it.
    pub fn stand_aside(&self) -> AtWork {
        self.answers.begin()
    }

    /// Where the index lies.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// A connection for reading beside the writer.
    fn reader(&self) -> Result<Connection, KnowledgeError> {
        store::open_reader(&self.index_file())
    }
}
