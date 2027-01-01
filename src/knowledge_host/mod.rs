//! The app's open index of its user's files: what `crate::api::knowledge` does on Linux and Windows. Jobs and questions
//! have threads of their own; the rest answers from the index at once, beside whatever a job writes.

mod flat;
mod jobs;
mod question;
#[cfg(test)]
mod tests;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, Once, PoisonError, RwLock};
use std::time::Duration;

use kataglyphis_knowledge::{
    Ended, Knowledge, KnowledgeError, LocalEmbedder, Missing, NewSource, Source,
};
use kataglyphis_text::endpoint::Endpoint;
use kataglyphis_text::CancelToken;

use crate::api::knowledge::{
    KnowledgeFailure, KnowledgeFailureKind, KnowledgeFile, KnowledgeFolder, KnowledgeFound,
    KnowledgeJobKind, KnowledgeJobState, KnowledgeMeaning, KnowledgeMeaningModel, KnowledgeModel,
    KnowledgePage, KnowledgeQuestion, KnowledgeSource, KnowledgeUnread, KnowledgeUnreadReason,
};
use crate::api::text::TextSource;
use crate::api::text_models::{enabled::entry, TextModelEntry};

use flat::{failure, refused};
use jobs::{Jobs, Running, Watcher};
use question::Listener;

/// The wait before the next try: for a folder that went away, and for an erasing that was cut.
const PAUSE: Duration = Duration::from_secs(60);

/// A server that is busy with somebody else may keep a request for minutes, and a page waits to know which model answers.
const MODEL_WAIT: Duration = Duration::from_secs(10);

type Answer<T> = Result<T, KnowledgeFailure>;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the app asked to open; the same again is no new index.
#[derive(Clone, PartialEq, Eq)]
struct Asked {
    dir: PathBuf,
    meaning: Option<KnowledgeMeaningModel>,
}

/// An open index with its one job and its one question.
struct Host {
    asked: Asked,
    knowledge: Arc<Knowledge>,
    jobs: Jobs,
    /// Ends the question that is being answered.
    question: Mutex<CancelToken>,
    pause: Duration,
}

impl Host {
    fn open(asked: Asked) -> Result<Self, KnowledgeError> {
        let mut knowledge = Knowledge::open(&asked.dir)?;
        if let Some(meaning) = &asked.meaning {
            knowledge = knowledge.with_meaning(embedder(meaning)?);
        }
        Ok(Self::over(asked, knowledge, PAUSE))
    }

    fn over(asked: Asked, knowledge: Knowledge, pause: Duration) -> Self {
        let knowledge = Arc::new(knowledge);
        let jobs = Jobs::new(knowledge.clone(), pause);
        // The app may have ended before it erased what the user had taken out.
        if knowledge.is_unsettled().unwrap_or(false) {
            jobs.erase();
        }
        Self {
            asked,
            jobs,
            knowledge,
            question: Mutex::default(),
            pause,
        }
    }

    fn source(&self, id: u32) -> Answer<Source> {
        let known = self.knowledge.sources().map_err(|e| failure(&e))?;
        let source = known.into_iter().find(|source| source.id == id);
        source.ok_or(refused(KnowledgeFailureKind::NoSuchSource))
    }

    /// The app knows its sources by number, so no name has to travel with a failure.
    fn by_number<T>(&self, put: Result<T, KnowledgeError>) -> Answer<T> {
        put.map_err(|e| {
            let known = self.knowledge.sources().unwrap_or_default();
            let meant = match &e {
                KnowledgeError::NameTaken(name) | KnowledgeError::SourceOverlaps(name) => {
                    known.iter().find(|source| source.name == *name)
                }
                _ => None,
            };
            KnowledgeFailure {
                source: meant.map(|source| source.id),
                ..failure(&e)
            }
        })
    }

    fn put_source(&self, source: &NewSource) -> Answer<u32> {
        self.by_number(self.knowledge.put_source(source))
    }

    fn change_source(&self, id: u32, change: impl Fn(&mut NewSource)) -> Answer<()> {
        self.by_number(self.knowledge.change_source(id, change))
    }

    fn approve(&self, id: u32, skip: &[String], apart: &[String]) -> Answer<()> {
        // What is left out now is erased after the next job, for a reading follows.
        self.change_source(id, |source| {
            source.skip = skip.to_vec();
            source.apart = apart.to_vec();
            source.approved = true;
        })
    }

    fn remove_source(&self, id: u32) -> Answer<()> {
        let removed = self.knowledge.remove_source(id);
        removed.map_err(|e| failure(&e))?;
        self.jobs.erase();
        Ok(())
    }

    fn look(&self, id: u32, missing: Missing) -> Answer<()> {
        self.source(id)?;
        let knowledge = self.knowledge.clone();
        self.jobs
            .start(KnowledgeJobKind::Look, Some(id), move |job| {
                let report = knowledge.look(id, missing, &job.control)?;
                job.progress().unreadable = report.unreadable_count;
                Ok(job.ended())
            })
    }

    fn read(&self) -> Answer<()> {
        let (knowledge, pause) = (self.knowledge.clone(), self.pause);
        self.jobs.start(KnowledgeJobKind::Read, None, move |job| {
            read_all(&knowledge, job, pause)
        })
    }

    fn understand(&self, again: bool) -> Answer<()> {
        if self.asked.meaning.is_none() {
            return Err(refused(KnowledgeFailureKind::NoMeaning));
        }
        let knowledge = self.knowledge.clone();
        self.jobs
            .start(KnowledgeJobKind::Understand, None, move |job| {
                // First of all, or the model would work for hours on a folder that the user took out.
                match knowledge.settle(&job.control) {
                    Ok(_) | Err(KnowledgeError::IndexBusy) => {}
                    Err(e) => return Err(e),
                }
                if again {
                    knowledge.forget_meaning(&job.control)?;
                }
                let before = knowledge.meaning()?;
                {
                    let mut progress = job.progress();
                    progress.before = before.understood + before.failed.values().sum::<u64>();
                    progress.total = Some(before.passages);
                }
                knowledge.understand(&job.control)?;
                Ok(job.ended())
            })
    }
}

/// The model for meaning the app asked for: in this program with a folder, else in a server on this computer.
fn embedder(meaning: &KnowledgeMeaningModel) -> Result<LocalEmbedder, KnowledgeError> {
    if let Some(folder) = &meaning.model_dir {
        return LocalEmbedder::inside(&meaning.model, Path::new(folder));
    }
    let mut endpoint = Endpoint::new(&meaning.base_url);
    endpoint.model = Some(meaning.model.clone());
    LocalEmbedder::server(endpoint)
}

/// Reads until nothing waits. A folder that went away is asked for again after `pause`, for a share comes back with its
/// computer; a source the user changed meanwhile is read with its new settings at once.
fn read_all(
    knowledge: &Knowledge,
    job: &Running,
    pause: Duration,
) -> Result<KnowledgeJobState, KnowledgeError> {
    let (mut is_first, mut was_away) = (true, false);
    loop {
        let total = job.control.seen() + knowledge.waiting(&job.control)?;
        job.progress().total = Some(total);
        let report = match knowledge.read(&job.control) {
            // Another program took its turn between two rounds; the next one comes.
            Err(KnowledgeError::IndexBusy) if !is_first => {
                if !job.rest(pause) {
                    return Ok(KnowledgeJobState::Stopped);
                }
                continue;
            }
            report => report?,
        };
        is_first = false;
        job.progress().left_waiting = report.left_waiting;
        let all_there = report.unreachable.is_empty();
        // A folder that came back during the round left files behind; once a round reads none, they wait for another reason.
        let goes_on = report.left_waiting > 0 && (report.files > 0 || was_away);
        was_away = !all_there;
        job.miss(report.unreachable);
        match report.ended {
            Ended::Stopped => return Ok(KnowledgeJobState::Stopped),
            Ended::Stuck => return Ok(KnowledgeJobState::Stuck),
            Ended::Done if !report.changed.is_empty() || (all_there && goes_on) => {}
            Ended::Done if all_there => return Ok(KnowledgeJobState::Done),
            Ended::Done => {
                if !job.rest(pause) {
                    return Ok(KnowledgeJobState::Stopped);
                }
            }
        }
    }
}

static HOST: RwLock<Option<Arc<Host>>> = RwLock::new(None);

/// The open index. The lock is held for a copy of the pointer only, so Dart's own thread may ask.
fn current() -> Option<Arc<Host>> {
    HOST.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Runs `work` on the open index.
fn with_host<T>(work: impl FnOnce(&Host) -> Answer<T>) -> Answer<T> {
    let host = current().ok_or(refused(KnowledgeFailureKind::NotOpen))?;
    guarded(|| work(&host))
}

/// A panic becomes a failure without its text, which may quote a file.
fn guarded<T>(work: impl FnOnce() -> Answer<T>) -> Answer<T> {
    catch_unwind(AssertUnwindSafe(work))
        .unwrap_or_else(|_| Err(refused(KnowledgeFailureKind::Internal)))
}

/// A question to the open index, with its failure flattened.
fn ask_index<T>(work: impl FnOnce(&Knowledge) -> Result<T, KnowledgeError>) -> Answer<T> {
    with_host(|host| work(&host.knowledge).map_err(|e| failure(&e)))
}

/// Whether a panic may quote a file: one in a thread of the crate or of `jobs`, or in the crate's own code on any other.
fn may_quote(thread: Option<&str>, source: &str) -> bool {
    thread.is_some_and(|name| name.starts_with("knowledge-"))
        || source.replace('\\', "/").contains("crates/knowledge/")
}

/// Prints only the place of such a panic, for what a program prints may end in a log.
fn keep_panics_quiet() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let others = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            let thread = std::thread::current();
            match panic.location() {
                Some(at) if may_quote(thread.name(), at.file()) => {
                    eprintln!("knowledge: panicked at {}:{}", at.file(), at.line());
                }
                _ => others(panic),
            }
        }));
    });
}

pub(crate) fn default_dir() -> Option<String> {
    Some(kataglyphis_knowledge::default_dir()?.to_str()?.into())
}

pub(crate) fn open(dir: String, meaning: Option<KnowledgeMeaningModel>) -> Answer<()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _turn = lock(&ONE_AT_A_TIME);
    keep_panics_quiet();
    let asked = Asked {
        dir: dir.into(),
        meaning,
    };
    if let Some(host) = current() {
        if host.asked == asked {
            return Ok(());
        }
        drop(host.jobs.make_room()?);
    }
    let host = guarded(|| Host::open(asked).map_err(|e| failure(&e)))?;
    let mut open = HOST.write().unwrap_or_else(PoisonError::into_inner);
    let before = open.replace(Arc::new(host));
    // Closing an index may take a moment, in which Dart's thread shall not wait for the lock.
    drop(open);
    if let Some(before) = before {
        close(before);
    }
    Ok(())
}

/// Ends what nobody can reach any more: a question, or a job that began this very moment. The page of the new index does
/// not wait for it, for SQLite brings its side file home when an index closes.
fn close(host: Arc<Host>) {
    lock(&host.question).cancel();
    host.jobs.stop();
    let closing = std::thread::Builder::new().name("knowledge-close".into());
    // Without a thread for it, it closes here.
    let _ = closing.spawn(move || drop(host));
}

pub(crate) fn sources() -> Answer<Vec<KnowledgeSource>> {
    let status = ask_index(Knowledge::status)?;
    Ok(status.into_iter().map(flat::source).collect())
}

pub(crate) fn add_source(root: String, name: String) -> Answer<u32> {
    let source = NewSource {
        root,
        name,
        ..NewSource::default()
    };
    with_host(|host| host.put_source(&source))
}

pub(crate) fn rename_source(id: u32, name: String) -> Answer<()> {
    with_host(|host| host.change_source(id, |source| source.name.clone_from(&name)))
}

pub(crate) fn remove_source(id: u32) -> Answer<()> {
    with_host(|host| host.remove_source(id))
}

pub(crate) fn folders(id: u32, below: &str) -> Answer<Vec<KnowledgeFolder>> {
    let folders = ask_index(|knowledge| knowledge.folders(id, below))?;
    Ok(folders.into_iter().map(flat::folder).collect())
}

pub(crate) fn approve(id: u32, skip: Vec<String>, apart: Vec<String>) -> Answer<()> {
    with_host(|host| host.approve(id, &skip, &apart))
}

pub(crate) fn look(id: u32, accept_missing: bool) -> Answer<()> {
    let missing = if accept_missing {
        Missing::Forget
    } else {
        Missing::Ask
    };
    with_host(|host| host.look(id, missing))
}

pub(crate) fn read() -> Answer<()> {
    with_host(Host::read)
}

pub(crate) fn understand(again: bool) -> Answer<()> {
    with_host(|host| host.understand(again))
}

pub(crate) fn watch(watcher: Watcher) {
    if let Some(host) = current() {
        host.jobs.watch(watcher);
    }
}

pub(crate) fn pause(paused: bool) {
    if let Some(host) = current() {
        host.jobs.pause(paused);
    }
}

pub(crate) fn stop() {
    if let Some(host) = current() {
        host.jobs.stop();
    }
}

pub(crate) fn unread(id: u32) -> Answer<Vec<KnowledgeUnread>> {
    let unread = ask_index(|knowledge| knowledge.unread(id))?;
    Ok(unread.into_iter().map(flat::unread).collect())
}

pub(crate) fn unread_files(
    id: u32,
    reason: KnowledgeUnreadReason,
    most: u32,
) -> Answer<Vec<KnowledgeFile>> {
    let files = ask_index(|knowledge| knowledge.unread_files(id, flat::why(reason), most))?;
    Ok(files.into_iter().map(flat::file).collect())
}

pub(crate) fn ask(question: KnowledgeQuestion, model: TextSource, listener: Listener) {
    if let Some(host) = current() {
        host.ask(question, model, listener);
    } else {
        listener(flat::failed(refused(KnowledgeFailureKind::NotOpen)));
    }
}

pub(crate) fn ask_stop() {
    if let Some(host) = current() {
        lock(&host.question).cancel();
    }
}

pub(crate) fn find(question: &str, before: Option<&str>) -> Answer<KnowledgeFound> {
    let found = ask_index(|knowledge| knowledge.find(question, before))?;
    Ok(flat::found(found, false))
}

pub(crate) fn page(file: u32, content: u32, passage: u32) -> Answer<KnowledgePage> {
    let page = ask_index(|knowledge| knowledge.page_text(file, content.into(), passage.into()))?;
    Ok(KnowledgePage {
        page: page.page,
        text: page.text,
    })
}

pub(crate) fn file(id: u32) -> Answer<KnowledgeFile> {
    ask_index(|knowledge| knowledge.file(id)).map(flat::file)
}

pub(crate) fn meaning_catalog() -> Vec<TextModelEntry> {
    let models = kataglyphis_knowledge::meaning_catalog();
    models.into_iter().map(entry).collect()
}

pub(crate) fn meaning() -> Answer<KnowledgeMeaning> {
    ask_index(Knowledge::meaning).map(flat::meaning)
}

/// Needs no open index: the app may ask as soon as the user chooses a model.
pub(crate) fn model(source: &TextSource) -> Answer<KnowledgeModel> {
    guarded(|| question::model(source, MODEL_WAIT).map_err(|e| failure(&e)))
}
