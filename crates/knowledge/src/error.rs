//! Why the index refuses; the kind is what an app words, the text is for a log.

use std::fmt;

use kataglyphis_text::TextError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeError {
    /// Another program looks or reads right now.
    IndexBusy,
    /// Not our database, a damaged one, or one from a newer version.
    IndexUnusable(String),
    /// The index would lie inside a folder it indexes.
    IndexInsideSource,
    /// SQLite's shared files do not work over a network.
    IndexOnNetwork,
    /// The folder is not there: a wrong path, or a share that is not connected.
    SourceMissing(String),
    /// The folder holds another source's folder, or lies in it.
    SourceOverlaps(String),
    /// Two sources of one name could not be told apart under an answer.
    NameTaken(String),
    NoSuchSource(u32),
    NoSuchFile(u32),
    /// The source was changed or removed while a job worked on it.
    SourceChanged,
    DiskFull,
    Storage(String),
    /// Questions about files go only to a model on this computer; this address is none, or it passes them on.
    NotThisComputer(String),
    /// No model for meaning was named.
    NoMeaning,
    /// The index holds the points of this other model; [`crate::Knowledge::forget_meaning`] makes room for new ones.
    OtherMeaning(String),
    /// This model or the way it is asked is not the one of the index any more; the same call makes room.
    MeaningChanged(String),
    /// The model for meaning failed again and again, at last with this reason.
    MeaningFails(String),
    /// A search by meaning was wanted before the first passage has a point.
    NothingUnderstood,
    /// A file of questions or results cannot be used, for this reason.
    BadQuestions(String),
    /// A file would lie in the folder of this source, which is only ever read.
    InsideSource(String),
    /// Not one source fits beside the question into the model's context.
    NothingFits,
    Model(TextError),
}

impl fmt::Display for KnowledgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IndexBusy => write!(f, "another program is using the index"),
            Self::IndexUnusable(m) => write!(f, "the index cannot be used: {m}"),
            Self::IndexInsideSource => write!(f, "the index lies inside the folder"),
            Self::IndexOnNetwork => write!(f, "the index must lie on this computer's own disk"),
            Self::SourceMissing(root) => write!(f, "{root} cannot be reached"),
            Self::SourceOverlaps(name) => write!(f, "the folder overlaps the source {name:?}"),
            Self::NameTaken(name) => write!(f, "a source is already called {name:?}"),
            Self::NoSuchSource(id) => write!(f, "there is no source {id}"),
            Self::NoSuchFile(id) => write!(f, "there is no file {id}"),
            Self::SourceChanged => write!(f, "the source was changed meanwhile"),
            Self::DiskFull => write!(f, "the disk is full"),
            Self::Storage(m) => write!(f, "the index failed: {m}"),
            Self::NotThisComputer(m) => write!(f, "the model does not run on this computer: {m}"),
            Self::NoMeaning => write!(f, "no model for meaning is set"),
            Self::OtherMeaning(m) => write!(
                f,
                "the index was understood by another model, {m}: name that one, or start over with `understand --again`"
            ),
            Self::MeaningChanged(m) => write!(
                f,
                "{m}, or the way it is asked, has changed since it understood the index: start over with `understand --again`"
            ),
            Self::MeaningFails(m) => write!(
                f,
                "the model for meaning keeps failing, and what it understood is kept: see to its server and start \
                 `understand` again ({m})"
            ),
            Self::NothingUnderstood => {
                write!(f, "no passage was understood yet: start `understand` first")
            }
            Self::BadQuestions(m) => write!(f, "the questions cannot be used: {m}"),
            Self::InsideSource(name) => write!(
                f,
                "the file would lie in the source {name:?}, where it would be found itself"
            ),
            Self::NothingFits => write!(f, "the question leaves no room for a source"),
            Self::Model(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for KnowledgeError {}

impl From<TextError> for KnowledgeError {
    fn from(e: TextError) -> Self {
        Self::Model(e)
    }
}

impl From<rusqlite::Error> for KnowledgeError {
    fn from(e: rusqlite::Error) -> Self {
        use rusqlite::ErrorCode;
        match e.sqlite_error_code() {
            Some(ErrorCode::DiskFull) => Self::DiskFull,
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Self::IndexBusy,
            Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => {
                Self::IndexUnusable(e.to_string())
            }
            _ => Self::Storage(e.to_string()),
        }
    }
}
