//! flutter_rust_bridge surface for questions about the user's own files (`kataglyphis_knowledge`), see
//! docs/knowledge.md § For a host. Linux and Windows have it; elsewhere every call says `Unsupported`.

use flutter_rust_bridge::frb;

use super::text::{TextFailureKind, TextFinishReason, TextSource};
use super::text_models::TextModelEntry;
use crate::frb_generated::StreamSink;

/// Why a call was refused, or a job or an answer ended; the app words each. None of them holds the name of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeFailureKind {
    /// This target keeps no index of files.
    Unsupported,
    /// `knowledge_open` comes first.
    NotOpen,
    /// A job of this app runs: `knowledge_stop` ends it, and `knowledge_watch` tells when it has ended.
    JobRunning,
    /// Another program looks, reads or writes in this index.
    IndexBusy,
    /// Damaged, no index, or one of a newer version.
    IndexUnusable,
    IndexInsideSource,
    /// The index must lie on this computer's own disk.
    IndexOnNetwork,
    /// A wrong path, or a share that is not connected.
    FolderMissing,
    /// `KnowledgeFailure.source` names the source this folder holds or lies in.
    SourceOverlaps,
    /// `KnowledgeFailure.source` names the source that is called so.
    NameTaken,
    NoSuchSource,
    /// The file was taken out, or read anew since the answer that named it.
    NoSuchFile,
    /// The source was changed or taken out while the job looked at it.
    SourceChanged,
    DiskFull,
    Storage,
    /// Questions about files go only to a model on this computer; nothing was sent.
    NotThisComputer,
    /// No model for meaning was given to `knowledge_open`.
    NoMeaning,
    /// Another model, or another version of it, understood the index: `knowledge_understand(again: true)` starts over.
    MeaningChanged,
    /// The model for meaning failed again and again; what it understood is kept.
    MeaningFails,
    /// The search by meaning has nothing yet.
    NothingUnderstood,
    /// The question leaves no room for a source in the model's context.
    NothingFits,
    /// `KnowledgeFailure.text` says what the model's failure was.
    Model,
    /// A fault in this library.
    Internal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeFailure {
    pub kind: KnowledgeFailureKind,
    pub source: Option<u32>,
    pub text: Option<TextFailureKind>,
    pub http_status: Option<u16>,
}

/// A model on this computer that turns text into points, for the search by meaning: one in this app, or one in a server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeMeaningModel {
    /// The server's address, empty for a model in this app.
    pub base_url: String,
    /// The name its server knows it by, or that of its entry in `knowledge_meaning_catalog`.
    pub model: String,
    /// The folder a download of that entry gave: with it the model runs in this app.
    pub model_dir: Option<String>,
}

/// What a file is, by its name alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeFileKind {
    Pdf,
    Office,
    Text,
    Mail,
    Book,
    /// Tables and logs as plain text.
    Data,
    Photo,
    Sound,
    Film,
    Other,
}

/// What became of a file. Only `Read` can be found by its text, every other one by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeFileState {
    Waiting,
    Read,
    /// Opened, and there is no text in it.
    Empty,
    /// Pages without text, which only a reader of pictures could read.
    Scan,
    /// Photos, sound and film, which nothing reads yet.
    Later,
    Unsupported,
    TooLarge,
    /// It asks for a password.
    Locked,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnowledgeCount {
    pub kind: KnowledgeFileKind,
    pub state: KnowledgeFileState,
    pub files: u32,
    pub bytes: u64,
}

/// Why the last look kept files it did not see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeDoubtKind {
    /// The folder is empty now: a share that is not connected looks the same.
    NothingFound,
    /// `missing` of `known` files are gone; `knowledge_look(accept_missing: true)` believes it.
    ManyMissing,
    /// The look was stopped, so it says nothing about the rest.
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnowledgeDoubt {
    pub kind: KnowledgeDoubtKind,
    pub missing: u32,
    pub known: u32,
}

/// A folder the user added, with its files by kind and state.
#[derive(Clone, Debug, PartialEq)]
pub struct KnowledgeSource {
    pub id: u32,
    pub name: String,
    pub root: String,
    /// Folders below the root nothing is found from.
    pub skip: Vec<String>,
    /// Folders whose files stand behind the papers in an answer.
    pub apart: Vec<String>,
    pub approved: bool,
    /// Milliseconds since 1970; empty before the first whole look.
    pub looked_at_ms: Option<f64>,
    /// Folders with so many documents that they are better approved `apart`; empty text is the whole source.
    pub crowded: Vec<String>,
    pub doubt: Option<KnowledgeDoubt>,
    pub counts: Vec<KnowledgeCount>,
}

/// A folder of a source with everything below it, to choose the parts to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeFolder {
    /// Relative to the source, as `knowledge_approve` takes it.
    pub path: String,
    pub files: u32,
    pub documents: u32,
    pub bytes: u64,
}

/// Why nothing, or not everything, of a file is found by its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeUnreadReason {
    Waiting,
    Empty,
    Scan,
    /// Read, but some of its pages are only pictures.
    SomePages,
    Later,
    Unsupported,
    TooLarge,
    Locked,
    TooSlow,
    /// The operating system refuses it; the next reading tries again.
    Denied,
    /// The app ended over it three times.
    Crashed,
    Broken,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnowledgeUnread {
    pub reason: KnowledgeUnreadReason,
    pub kind: KnowledgeFileKind,
    pub files: u32,
    pub bytes: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KnowledgeFile {
    pub id: u32,
    /// The name of its source.
    pub source: String,
    /// Below the source, with forward slashes.
    pub path: String,
    pub full_path: String,
    pub kind: KnowledgeFileKind,
    pub state: KnowledgeFileState,
    pub bytes: u64,
    pub modified_ms: f64,
    /// True: the system's program for it may open it. False, for a program, a web page or a macro file: show its folder,
    /// and its text with `knowledge_page`, but never open it.
    pub may_open: bool,
}

/// One passage; the first of a list is `[1]` in the answer.
#[derive(Clone, Debug, PartialEq)]
pub struct KnowledgePlace {
    pub file: KnowledgeFile,
    /// Empty where the format has no pages.
    pub page: Option<u32>,
    /// With `passage` for `knowledge_page`, which shows more than the excerpt.
    pub content: u32,
    pub passage: u32,
    /// Plain text out of the file: show it, never render it.
    pub excerpt: String,
    /// So many other files have the same content.
    pub also: u32,
}

/// What a step after the first search did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeStepKind {
    /// Searched again, with other words or only in a folder or a time.
    Search,
    /// Counted the files that fit; the program writes the answer.
    Count,
    /// Listed the files that fit, the oldest first.
    List,
    /// Put the newest file first.
    Newest,
    /// Put the oldest file first.
    Oldest,
    /// Gives the model more of a file than its excerpt.
    ReadOn,
}

/// One step after the first search, for a line that says what happens. The app words it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeStep {
    pub kind: KnowledgeStepKind,
    /// What it looked for: a folder, words and years out of the question.
    pub about: String,
    /// The files it went through; 0 where that says nothing.
    pub files: u32,
    /// `ReadOn`: the number of the place it read on in.
    pub place: Option<u32>,
}

#[frb]
#[derive(Clone, Debug, PartialEq)]
pub struct KnowledgeFound {
    pub places: Vec<KnowledgePlace>,
    /// Files whose name fits and that are not among the places.
    pub by_name: Vec<KnowledgeFile>,
    /// Files with a fitting passage that gives orders to a model; no model sees them.
    pub withheld: Vec<KnowledgeFile>,
    /// Why this search knew words only although a model for meaning is set.
    pub words_only: Option<KnowledgeFailure>,
    /// The search by meaning still runs; its `Sources` event will replace this one.
    pub preliminary: bool,
    /// The steps that led to these places, at most two, the last one last; empty after the first search.
    #[frb(default = "const []")]
    pub steps: Vec<KnowledgeStep>,
    /// Files whose name fits and whose text is not known, the best first; the answer names them too.
    #[frb(default = "const []")]
    pub unread: Vec<KnowledgeFile>,
    /// So many files fit a question for a number or a list; the places may hold only the first of them.
    pub counted: Option<u32>,
}

/// The text of the page a place stands on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgePage {
    /// Empty where the format has no pages: then the text is the passage with the ones beside it.
    pub page: Option<u32>,
    /// Plain text out of the file: show it, never render it.
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeJobKind {
    /// Counts a source's files; opens none.
    Look,
    Read,
    /// Gives each passage its point for the search by meaning.
    Understand,
    /// Erases the text of what was taken out; any other job may start and end it.
    Tidy,
}

/// The first three may change into each other; the others are the end of a job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeJobState {
    Running,
    Paused,
    /// Only files of the folders in `missing` are left; the reading tries again every minute until it is stopped.
    FolderMissing,
    Done,
    Stopped,
    /// Too many files hang at once; the reading goes on after a restart of the app.
    Stuck,
    Failed,
}

/// How far a job is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeJob {
    pub job: KnowledgeJobKind,
    /// The source a `Look` looks at.
    pub source: Option<u32>,
    pub state: KnowledgeJobState,
    /// Files, or passages for an `Understand`.
    pub handled: u32,
    /// Empty for a `Look`, which cannot know it.
    pub total: Option<u32>,
    /// A guess by the number of files; empty in the first seconds and while the job rests.
    pub seconds_left: Option<u32>,
    /// The sources whose folder went away during a reading.
    pub missing: Vec<u32>,
    /// Files that would not open or were still being written; look and read again for them.
    pub left_waiting: u32,
    /// Folders a look could not list; what is known of them is kept.
    pub unreadable_folders: u32,
    pub failure: Option<KnowledgeFailure>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeMeaningState {
    /// `knowledge_open` got no model for it.
    Off,
    /// Passages still wait for `knowledge_understand`; the search uses those that are done.
    Making,
    Ready,
    /// The index was understood by the model `model`, not by the one that is set, or by the same one in an older way:
    /// `knowledge_understand(again: true)` starts over.
    OtherModel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeMeaning {
    pub state: KnowledgeMeaningState,
    /// The model that understood the index, empty before the first passage.
    pub model: Option<String>,
    pub passages: u32,
    /// After a renaming a file's passages wait again; the search uses their old points until then.
    pub understood: u32,
    /// Passages the model gave no point for; the words still find them.
    pub failed: u32,
}

/// The model that would answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeModel {
    pub name: String,
    /// In this app, not in a server on this computer.
    pub in_process: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeLanguage {
    /// The language of the question.
    Auto,
    German,
    English,
}

/// The question before and its answer.
#[frb]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeTurn {
    pub question: String,
    pub answer: String,
    /// The questions before it, the oldest first, for a chain of them: "And before that?". Three are plenty.
    #[frb(default = "const []")]
    pub earlier: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeQuestion {
    pub question: String,
    /// For a question that goes on: "And when does it end?".
    pub before: Option<KnowledgeTurn>,
    pub language: KnowledgeLanguage,
    /// What the model can hold, the answer included. When empty: 2048 for a model in the app on the processor, else 4096.
    pub context_tokens: Option<u32>,
    /// 300 when empty.
    pub max_new_tokens: Option<u32>,
}

/// `Sources` comes first, and each later one replaces it: `[1]` is the first place of the last. Then the answer comes in
/// `Piece`s; `Done` or `Failed` is the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeEventKind {
    Sources,
    Piece,
    Done,
    Failed,
}

/// A stretch of a text as Dart counts it, in UTF-16 units: `excerpt.substring(start, end)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnowledgeMark {
    pub start: u32,
    pub end: u32,
}

/// Where in a place an answer stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeEvidence {
    /// The number of the place, as an answer names it: 1 is the first.
    pub place: u32,
    /// What to show in place of the excerpt of the place: the same text, unless the lines stand outside it.
    pub excerpt: String,
    /// Whole rows, lines or sentences of `excerpt`, in its order: one to three.
    pub marks: Vec<KnowledgeMark>,
}

/// Why it is not certain that an answer is right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeUnsureReason {
    /// The answer itself says that it did not find it.
    SaysSo,
    /// It states a number, a date or a person that no source holds: `missing`.
    NotInSources,
    /// It comes from a line that tells a language model what to answer.
    FromOrders,
    /// Another line or file fits the question better than the one it comes from.
    OtherFits,
}

/// The answer was not found for certain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeUnsure {
    pub reason: KnowledgeUnsureReason,
    pub missing: Vec<String>,
    /// The numbers of the places that fit best, the best first, each of another file; at most three.
    pub places: Vec<u32>,
    /// Shown in place of the pieces, and given to the next question as the answer: it says so in the language of the
    /// question, names those places, and holds no guess.
    pub text: String,
}

/// A flattened stream event: `Sources` sets `found`, `Piece` sets `text`, `Done` the numbers, `Failed` the failure.
#[frb]
#[derive(Clone, Debug, PartialEq)]
pub struct KnowledgeEvent {
    pub kind: KnowledgeEventKind,
    pub found: Option<KnowledgeFound>,
    pub text: Option<String>,
    /// The numbers the answer names, in its order; 1 is the first of the places.
    pub cited: Vec<u32>,
    /// So many of the places the answer is made from; 0 when nothing was found, and then no model was asked.
    pub shown: u32,
    pub finish_reason: Option<TextFinishReason>,
    pub prompt_tokens: Option<u32>,
    pub completion_tokens: Option<u32>,
    pub failure: Option<KnowledgeFailure>,
    /// Of `Done`: the lines the answer comes from, also in places it does not name. A place that is not in it has none
    /// that is sure, and nothing is marked there.
    #[frb(default = "const []")]
    pub evidence: Vec<KnowledgeEvidence>,
    /// Of `Done`: set when the answer is not certain; `evidence` is empty then.
    pub unsure: Option<KnowledgeUnsure>,
}

/// Where the index lies unless the app wants it elsewhere: the folder the program `knowledge` uses too.
#[flutter_rust_bridge::frb(sync)]
pub fn knowledge_default_dir() -> Option<String> {
    enabled::default_dir()
}

/// Opens or creates the index in `dir`, on this computer's own disk; every other call needs it. The same call again
/// changes nothing, so a running job survives a hot restart. With `meaning` the search by meaning is on.
pub fn knowledge_open(
    dir: String,
    meaning: Option<KnowledgeMeaningModel>,
) -> Result<(), KnowledgeFailure> {
    enabled::open(dir, meaning)
}

pub fn knowledge_sources() -> Result<Vec<KnowledgeSource>, KnowledgeFailure> {
    enabled::sources()
}

/// Adds a folder; nothing of it is opened before it was approved. An empty `name` takes the folder's own.
pub fn knowledge_add_source(root: String, name: String) -> Result<u32, KnowledgeFailure> {
    enabled::add_source(root, name)
}

pub fn knowledge_rename_source(id: u32, name: String) -> Result<(), KnowledgeFailure> {
    enabled::rename_source(id, name)
}

/// Nothing of the source is found from now on; a `Tidy` job erases its text. The folder itself is never touched.
pub fn knowledge_remove_source(id: u32) -> Result<(), KnowledgeFailure> {
    enabled::remove_source(id)
}

/// The folders right below `below`, empty for the source itself, as the last look saw them. Skipped ones are not among
/// them: they stand in `KnowledgeSource.skip`.
pub fn knowledge_folders(id: u32, below: String) -> Result<Vec<KnowledgeFolder>, KnowledgeFailure> {
    enabled::folders(id, &below)
}

/// The user saw the count and wants the source read, without the folders in `skip`. Both lists replace the old ones: a
/// folder that is not in `skip` any more comes back with the next `knowledge_look`.
pub fn knowledge_approve(
    id: u32,
    skip: Vec<String>,
    apart: Vec<String>,
) -> Result<(), KnowledgeFailure> {
    enabled::approve(id, skip, apart)
}

/// Starts counting a source's files and returns; `knowledge_watch` tells the rest, `knowledge_sources` the result.
pub fn knowledge_look(id: u32, accept_missing: bool) -> Result<(), KnowledgeFailure> {
    enabled::look(id, accept_missing)
}

/// Starts reading what waits in the approved sources and returns. After a restart of the app it goes on where it was.
pub fn knowledge_read() -> Result<(), KnowledgeFailure> {
    enabled::read()
}

/// Starts giving each passage its point and returns. `again` tries failed ones again, and starts over after a change
/// of the model.
pub fn knowledge_understand(again: bool) -> Result<(), KnowledgeFailure> {
    enabled::understand(again)
}

/// Streams how far the running job is, from its present state to its end; without one only how the last job ended.
/// A job goes on when nobody watches.
pub fn knowledge_watch(sink: StreamSink<KnowledgeJob>) -> Result<(), String> {
    enabled::watch(Box::new(move |job| sink.add(job.clone()).is_ok()));
    Ok(())
}

/// Lets a reading or an understanding rest, or go on. Files already open are finished.
#[flutter_rust_bridge::frb(sync)]
pub fn knowledge_pause(paused: bool) {
    enabled::pause(paused);
}

/// Ends the running job soon; what it did is kept. Before the app exits, call this and wait for `knowledge_watch`.
#[flutter_rust_bridge::frb(sync)]
pub fn knowledge_stop() {
    enabled::stop();
}

/// What is not read, by reason and kind.
pub fn knowledge_unread(id: u32) -> Result<Vec<KnowledgeUnread>, KnowledgeFailure> {
    enabled::unread(id)
}

/// The first `most` of these files, by their path.
pub fn knowledge_unread_files(
    id: u32,
    reason: KnowledgeUnreadReason,
    most: u32,
) -> Result<Vec<KnowledgeFile>, KnowledgeFailure> {
    enabled::unread_files(id, reason, most)
}

/// Streams the sources, then the answer of the model `model` names; `Done` or `Failed` is the last. The model must run on
/// this computer. A new question ends the one before it. It returns at once, so a stop right after it finds the question.
/// A page that goes away calls `knowledge_ask_stop`: a closed stream alone ends the answer only at its next word.
#[flutter_rust_bridge::frb(sync)]
pub fn knowledge_ask(
    question: KnowledgeQuestion,
    model: TextSource,
    sink: StreamSink<KnowledgeEvent>,
) {
    enabled::ask(
        question,
        model,
        Box::new(move |event| sink.add(event).is_ok()),
    );
}

/// Ends the running answer; its `Done` says `Cancelled`.
#[flutter_rust_bridge::frb(sync)]
pub fn knowledge_ask_stop() {
    enabled::ask_stop();
}

/// What a question finds, without a model that answers it. `before` is the question before, for one that goes on.
pub fn knowledge_find(
    question: String,
    before: Option<String>,
) -> Result<KnowledgeFound, KnowledgeFailure> {
    enabled::find(&question, before.as_deref())
}

/// The page a place stands on, by the three numbers of the place. `NoSuchFile`: the file was read anew since.
pub fn knowledge_page(
    file: u32,
    content: u32,
    passage: u32,
) -> Result<KnowledgePage, KnowledgeFailure> {
    enabled::page(file, content, passage)
}

/// One file as it is known now; ask before opening it.
pub fn knowledge_file(id: u32) -> Result<KnowledgeFile, KnowledgeFailure> {
    enabled::file(id)
}

/// The models for the search by meaning this build can fetch and run, none where it can run none. The calls for a
/// language model take such an entry too: `text_model_download`, `_cancel`, `_installed` and `_size`.
#[flutter_rust_bridge::frb(sync)]
pub fn knowledge_meaning_catalog() -> Vec<TextModelEntry> {
    enabled::meaning_catalog()
}

pub fn knowledge_meaning() -> Result<KnowledgeMeaning, KnowledgeFailure> {
    enabled::meaning()
}

/// The model that would answer, or why `knowledge_ask` would refuse it; no word of a question or a file is sent.
pub fn knowledge_model(model: TextSource) -> Result<KnowledgeModel, KnowledgeFailure> {
    enabled::model(&model)
}

#[cfg(any(target_os = "linux", windows))]
use crate::knowledge_host as enabled;

/// The index needs the chain's GenAI libraries and a disk of its own; the web and Android have neither for it.
#[cfg(not(any(target_os = "linux", windows)))]
mod enabled {
    use super::*;

    const UNSUPPORTED: KnowledgeFailure = KnowledgeFailure {
        kind: KnowledgeFailureKind::Unsupported,
        source: None,
        text: None,
        http_status: None,
    };

    type Refused<T> = Result<T, KnowledgeFailure>;

    pub(super) fn default_dir() -> Option<String> {
        None
    }

    pub(super) fn open(_: String, _: Option<KnowledgeMeaningModel>) -> Refused<()> {
        Err(UNSUPPORTED)
    }

    pub(super) fn sources() -> Refused<Vec<KnowledgeSource>> {
        Err(UNSUPPORTED)
    }

    pub(super) fn add_source(_: String, _: String) -> Refused<u32> {
        Err(UNSUPPORTED)
    }

    pub(super) fn rename_source(_: u32, _: String) -> Refused<()> {
        Err(UNSUPPORTED)
    }

    pub(super) fn remove_source(_: u32) -> Refused<()> {
        Err(UNSUPPORTED)
    }

    pub(super) fn folders(_: u32, _: &str) -> Refused<Vec<KnowledgeFolder>> {
        Err(UNSUPPORTED)
    }

    pub(super) fn approve(_: u32, _: Vec<String>, _: Vec<String>) -> Refused<()> {
        Err(UNSUPPORTED)
    }

    pub(super) fn look(_: u32, _: bool) -> Refused<()> {
        Err(UNSUPPORTED)
    }

    pub(super) fn read() -> Refused<()> {
        Err(UNSUPPORTED)
    }

    pub(super) fn understand(_: bool) -> Refused<()> {
        Err(UNSUPPORTED)
    }

    pub(super) fn watch(_: Box<dyn Fn(&KnowledgeJob) -> bool + Send>) {}

    pub(super) fn pause(_: bool) {}

    pub(super) fn stop() {}

    pub(super) fn unread(_: u32) -> Refused<Vec<KnowledgeUnread>> {
        Err(UNSUPPORTED)
    }

    pub(super) fn unread_files(
        _: u32,
        _: KnowledgeUnreadReason,
        _: u32,
    ) -> Refused<Vec<KnowledgeFile>> {
        Err(UNSUPPORTED)
    }

    pub(super) fn ask(
        _: KnowledgeQuestion,
        _: TextSource,
        listener: Box<dyn Fn(KnowledgeEvent) -> bool + Send + Sync>,
    ) {
        listener(KnowledgeEvent {
            kind: KnowledgeEventKind::Failed,
            found: None,
            text: None,
            cited: Vec::new(),
            shown: 0,
            finish_reason: None,
            prompt_tokens: None,
            completion_tokens: None,
            failure: Some(UNSUPPORTED),
            evidence: Vec::new(),
            unsure: None,
        });
    }

    pub(super) fn ask_stop() {}

    pub(super) fn find(_: &str, _: Option<&str>) -> Refused<KnowledgeFound> {
        Err(UNSUPPORTED)
    }

    pub(super) fn page(_: u32, _: u32, _: u32) -> Refused<KnowledgePage> {
        Err(UNSUPPORTED)
    }

    pub(super) fn file(_: u32) -> Refused<KnowledgeFile> {
        Err(UNSUPPORTED)
    }

    pub(super) fn meaning_catalog() -> Vec<TextModelEntry> {
        Vec::new()
    }

    pub(super) fn meaning() -> Refused<KnowledgeMeaning> {
        Err(UNSUPPORTED)
    }

    pub(super) fn model(_: &TextSource) -> Refused<KnowledgeModel> {
        Err(UNSUPPORTED)
    }
}
