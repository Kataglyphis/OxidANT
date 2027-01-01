//! *Read*: opens every waiting file once, takes its text in, and survives files that hang, crash or vanish.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fs::File;
use std::io::{self, Read, Seek, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use rusqlite::{params, Connection, Transaction};
use sha2::{Digest, Sha256};

use crate::extract::without_text;
use crate::files::{nanoseconds, Files};
use crate::intake::{self, LongText, Taken};
use crate::kinds::State;
use crate::patience::unless;
use crate::sources;
use crate::store::Reading;
use crate::{Busy, Control, Knowledge, KnowledgeError, Parse};

/// Beside the index: the files being read right now. What stands there after a start killed the program.
const IN_PROGRESS_FILE: &str = "in_progress";
/// A file that was being read when the program died this often is not tried again.
const MAX_ATTEMPTS: i64 = 3;
/// Letters and invoices come before books, wherever they lie.
const SMALL_FILE_BYTES: u64 = 5 << 20;
const FILES_PER_COMMIT: usize = 200;
const TEXT_PER_COMMIT: usize = 32 << 20;
const COMMIT_EVERY: Duration = Duration::from_secs(5);
/// So long one transaction may hold the index. Who comes in the middle waits for the end of a step and for the commit.
const TURN: Duration = Duration::from_millis(200);
/// So long a stopped reading still writes what it has.
pub(crate) const LAST_WORDS: Duration = Duration::from_millis(200);
const TICK: Duration = Duration::from_millis(50);
/// This many files in a row that will not open raise the question whether the folder is still there.
const FAILURES_IN_A_ROW: u32 = 3;
/// Threads that wait for a dead share cost only memory, but not without end.
const MAX_NETWORK_THREADS: usize = 8;
const TOO_SLOW: &str = "too_slow";
pub(crate) const DENIED: &str = "denied";
/// PDF objects nest; the default of 2 MB is little for a file made to nest deeply.
const STACK_BYTES: usize = 16 << 20;

/// The times and numbers a reading keeps to; an app uses the defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pace {
    /// Files read and points made side by side; `0` takes half the processors, at most four.
    pub workers: usize,
    /// A parser without a finished page for this long is given up.
    pub page_limit: Duration,
    /// A file whose bytes stop coming for this long is given up and stays waiting.
    pub network_limit: Duration,
    /// So many parsers hanging at once end the reading: something is wrong beyond one file.
    pub stuck_limit: usize,
    /// A file changed this recently may still be uploading.
    pub settle_time: Duration,
    /// The wait before a model for meaning that failed is asked again; each further one is twice as long.
    pub model_wait: Duration,
    /// The longest a question waits for the model for meaning; then its words alone must do.
    pub question_wait: Duration,
    /// All steps of a question together. They take milliseconds; an index of a whole archive on a cold disk needs more.
    pub steps_time: Duration,
}

impl Pace {
    pub(crate) fn threads(&self) -> usize {
        match self.workers {
            0 => std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 4)),
            workers => workers,
        }
    }
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            workers: 0,
            page_limit: Duration::from_secs(10),
            network_limit: Duration::from_secs(60),
            stuck_limit: 3,
            settle_time: Duration::from_secs(120),
            model_wait: Duration::from_secs(5),
            // Enough to load a small model that was put aside.
            question_wait: Duration::from_secs(10),
            steps_time: Duration::from_secs(3),
        }
    }
}

/// Why a reading came to its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ended {
    /// Nothing waits any more, except what the report names.
    #[default]
    Done,
    Stopped,
    /// Too many files hang at once; a new start of the program frees them.
    Stuck,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReadReport {
    /// Files whose text or state is now in the index.
    pub files: u64,
    /// Among them those whose content the index knew already.
    pub known: u64,
    pub errors: u64,
    pub pages: u64,
    /// Files that would not open, changed meanwhile or are still being written; they stay waiting.
    pub left_waiting: u64,
    /// Sources whose folder went away: read again when it is back, nothing was marked as broken.
    pub unreachable: Vec<u32>,
    /// Sources the user changed meanwhile; the next reading takes their new settings.
    pub changed: Vec<u32>,
    pub ended: Ended,
}

/// One file to read.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Task {
    id: i64,
    source: u32,
    path: String,
    size: u64,
    mtime_ns: i64,
}

enum Outcome {
    /// The bytes' hash, and the text unless the index knew the hash.
    Read([u8; 32], Option<Reading>),
    /// Never opened, stopped in the middle, or not as long as the walk saw it.
    Unreachable,
    /// The operating system refuses it.
    Denied,
}

struct Finished {
    worker: u64,
    outcome: Outcome,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// The file's bytes come over the network.
    Loading,
    Parsing,
    Ended,
}

/// What the supervisor sees of one worker; the worker reports every step here.
struct Pulse {
    phase: Phase,
    since: Instant,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn report(pulse: &Mutex<Pulse>, phase: Phase) {
    *lock(pulse) = Pulse {
        phase,
        since: Instant::now(),
    };
}

/// The files being read, on disk, so that a crash names its culprits and a normal end names nobody.
pub(crate) struct Marks {
    /// Stays open and keeps its length: writing it anew took 7 ms a file on Windows, longer than reading a letter.
    file: File,
    length: usize,
    ids: Vec<i64>,
}

impl Marks {
    /// The list for a new reading, and what the last one left behind.
    fn open(path: &Path) -> io::Result<(Self, Vec<i64>)> {
        let mut options = File::options();
        let mut file = options
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        let mut text = Vec::new();
        file.read_to_end(&mut text)?;
        let left = String::from_utf8_lossy(&text);
        let left = left.lines().filter_map(|line| line.parse().ok()).collect();
        let marks = Self {
            file,
            length: text.len(),
            ids: Vec::new(),
        };
        Ok((marks, left))
    }

    fn write(&mut self) -> Result<(), KnowledgeError> {
        let mut lines: String = self.ids.iter().map(|id| format!("{id}\n")).collect();
        let written = if lines.is_empty() {
            self.length = 0;
            self.file.set_len(0)
        } else {
            // Blank lines cover what stood there before.
            self.length = self.length.max(lines.len());
            lines.extend(std::iter::repeat_n('\n', self.length - lines.len()));
            let start = self.file.seek(io::SeekFrom::Start(0));
            start.and_then(|_| self.file.write_all(lines.as_bytes()))
        };
        written.map_err(marks_failed)
    }

    pub(crate) fn add(&mut self, id: i64) -> Result<(), KnowledgeError> {
        self.ids.push(id);
        self.write()
    }

    pub(crate) fn remove(&mut self, ids: &[i64]) -> Result<(), KnowledgeError> {
        self.ids.retain(|id| !ids.contains(id));
        self.write()
    }

    fn clear(&mut self) -> Result<(), KnowledgeError> {
        self.ids.clear();
        self.write()
    }
}

fn marks_failed(e: io::Error) -> KnowledgeError {
    KnowledgeError::Storage(format!("{IN_PROGRESS_FILE}: {e}"))
}

/// Whether the index holds a text with this hash.
type Knows = dyn Fn(&[u8; 32]) -> bool + Send + Sync;

/// Everything a worker needs; it owns it, because a hanging one outlives the reading.
#[derive(Clone)]
struct Desk {
    files: Arc<dyn Files>,
    known: Arc<Knows>,
    control: Arc<Control>,
    answers: Busy,
    parse: Arc<Parse>,
    max_file_bytes: u64,
}

impl Desk {
    fn load(&self, root: &Path, task: &Task, pulse: &Mutex<Pulse>) -> io::Result<Vec<u8>> {
        let mut path = root.to_path_buf();
        path.extend(task.path.split('/'));
        let mut source = self.files.open(&path)?.take(self.max_file_bytes + 1);
        let mut bytes = Vec::with_capacity(usize::try_from(task.size).unwrap_or(0));
        let mut chunk = vec![0; 1 << 18];
        loop {
            let read = source.read(&mut chunk)?;
            if read == 0 {
                return Ok(bytes);
            }
            bytes.extend_from_slice(&chunk[..read]);
            report(pulse, Phase::Loading);
        }
    }

    fn read(&self, root: &Path, task: &Task, pulse: &Mutex<Pulse>) -> Outcome {
        let bytes = match self.load(root, task, pulse) {
            Ok(bytes) if bytes.len() as u64 == task.size => bytes,
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => return Outcome::Denied,
            Ok(_) | Err(_) => return Outcome::Unreachable,
        };
        let hash: [u8; 32] = Sha256::digest(&bytes).into();
        if (self.known)(&hash) {
            return Outcome::Read(hash, None);
        }
        report(pulse, Phase::Parsing);
        let page_done = || {
            // The answer's model needs the processor; standing aside for it is no hanging.
            while self.answers.any() && !self.control.is_stopped() {
                report(pulse, Phase::Parsing);
                std::thread::sleep(TICK);
            }
            report(pulse, Phase::Parsing);
        };
        let name = task.path.rsplit('/').next().unwrap_or(&task.path);
        let reading = catch_unwind(AssertUnwindSafe(|| (self.parse)(name, bytes, &page_done)))
            .unwrap_or_else(|_| without_text(State::Error, "the reader panicked".into()));
        Outcome::Read(hash, Some(reading))
    }
}

/// One thread with its file.
struct Worker {
    task: Task,
    pulse: Arc<Mutex<Pulse>>,
}

/// A thread that was given up but still runs; nobody can end it from outside.
struct Stuck {
    file: i64,
    network: bool,
    pulse: Arc<Mutex<Pulse>>,
}

struct Crew {
    desk: Desk,
    out: Sender<Finished>,
    results: Receiver<Finished>,
    working: HashMap<u64, Worker>,
    stuck: Vec<Stuck>,
    next: u64,
}

impl Crew {
    fn new(desk: Desk) -> Self {
        let (out, results) = channel();
        Self {
            desk,
            out,
            results,
            working: HashMap::new(),
            stuck: Vec::new(),
            next: 0,
        }
    }

    /// Starts a thread for one file; that costs far less than the file does.
    fn start(&mut self, root: &Path, task: Task) -> Result<(), KnowledgeError> {
        self.next += 1;
        let worker = self.next;
        let pulse = Arc::new(Mutex::new(Pulse {
            phase: Phase::Loading,
            since: Instant::now(),
        }));
        let (desk, out, seen) = (self.desk.clone(), self.out.clone(), pulse.clone());
        let (root, file) = (root.to_path_buf(), task.clone());
        std::thread::Builder::new()
            .name("knowledge-read".into())
            .stack_size(STACK_BYTES)
            .spawn(move || {
                let outcome = desk.read(&root, &file, &seen);
                // Nobody listens after the reading ended, and then nobody needs it.
                let _ = out.send(Finished { worker, outcome });
                report(&seen, Phase::Ended);
            })
            .map_err(|e| KnowledgeError::Storage(format!("no thread: {e}")))?;
        self.working.insert(worker, Worker { task, pulse });
        Ok(())
    }

    /// Takes the files of threads that stopped moving; each comes with whether the network is to blame.
    fn give_up_hanging(&mut self, pace: &Pace) -> Vec<(Task, bool)> {
        self.stuck
            .retain(|stuck| lock(&stuck.pulse).phase != Phase::Ended);
        let hangs = |worker: &Worker| {
            let pulse = lock(&worker.pulse);
            match pulse.phase {
                Phase::Ended => false,
                Phase::Loading => pulse.since.elapsed() >= pace.network_limit,
                Phase::Parsing => pulse.since.elapsed() >= pace.page_limit,
            }
        };
        let hanging: Vec<u64> = self
            .working
            .iter()
            .filter_map(|(id, worker)| hangs(worker).then_some(*id))
            .collect();
        let given_up = hanging.iter().filter_map(|id| self.working.remove(id));
        given_up
            .map(|Worker { task, pulse }| {
                let network = lock(&pulse).phase == Phase::Loading;
                self.stuck.push(Stuck {
                    file: task.id,
                    network,
                    pulse,
                });
                (task, network)
            })
            .collect()
    }

    fn stuck(&self, network: bool) -> usize {
        self.stuck
            .iter()
            .filter(|stuck| stuck.network == network)
            .count()
    }
}

/// A file whose bytes were read.
struct Bytes {
    task: Task,
    hash: [u8; 32],
    pages: u64,
    failed: bool,
}

/// Results that wait for their transaction.
#[derive(Default)]
struct Batch {
    results: VecDeque<(Bytes, Option<Reading>)>,
    failed: VecDeque<(Task, &'static str)>,
    /// A long text whose first pieces are written.
    begun: Option<(Bytes, LongText)>,
    text: usize,
}

impl Batch {
    fn len(&self) -> usize {
        self.results.len() + self.failed.len() + usize::from(self.begun.is_some())
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// A source while it is read.
struct Origin {
    root: PathBuf,
    revision: i64,
    /// Files in a row that would not open.
    failures: u32,
    /// Nothing more is taken from it in this reading.
    closed: bool,
}

/// One reading: who works, and what is not written yet.
struct Shift<'a> {
    knowledge: &'a Knowledge,
    origins: HashMap<u32, Origin>,
    crew: Crew,
    marks: Marks,
    batch: Batch,
    committed: Instant,
    /// The second try: one file at a time, and this time a slow one is an error.
    alone: bool,
    report: ReadReport,
}

impl Shift<'_> {
    /// Not while an answer is written, nor while the user wants the computer for something else.
    fn may_begin(&self) -> bool {
        !self.crew.desk.answers.any() && !self.crew.desk.control.is_paused()
    }

    /// Reads `tasks` with up to `workers` threads until they are through or something ends it.
    fn work(&mut self, mut tasks: VecDeque<Task>, workers: usize) -> Result<Ended, KnowledgeError> {
        let control = self.crew.desk.control.clone();
        loop {
            if control.is_stopped() {
                return Ok(Ended::Stopped);
            }
            while self.crew.working.len() < workers && self.may_begin() {
                let Some(task) = tasks.pop_front() else { break };
                self.begin(task)?;
            }
            if self.crew.working.is_empty() && tasks.is_empty() {
                self.look_for_folders()?;
                // The next list starts when this one is safe, so a crash there blames nobody here.
                self.commit()?;
                return Ok(match control.is_stopped() {
                    true => Ended::Stopped,
                    false => Ended::Done,
                });
            }
            if let Ok(finished) = self.crew.results.recv_timeout(TICK) {
                self.take(finished)?;
            }
            for (task, network) in self.crew.give_up_hanging(&self.knowledge.pace) {
                if network {
                    self.leave_waiting(&task)?;
                } else {
                    self.batch.failed.push_back((task, TOO_SLOW));
                }
            }
            if self.crew.stuck(false) >= self.knowledge.pace.stuck_limit {
                return Ok(Ended::Stuck);
            }
            // A paused reading may end with the program at any time, and shall owe nothing then.
            let rests = control.is_paused() && self.crew.working.is_empty();
            if rests
                || self.batch.len() >= FILES_PER_COMMIT
                || self.batch.text >= TEXT_PER_COMMIT
                || self.committed.elapsed() >= COMMIT_EVERY
            {
                self.commit()?;
            }
        }
    }

    fn begin(&mut self, task: Task) -> Result<(), KnowledgeError> {
        let origin = self
            .origins
            .get(&task.source)
            .filter(|origin| !origin.closed);
        let Some(root) = origin.map(|origin| origin.root.clone()) else {
            self.report.left_waiting += 1;
            return Ok(());
        };
        if self.crew.stuck.iter().any(|stuck| stuck.file == task.id) {
            // Its first try still hangs; a second one would only hang beside it.
            self.batch.failed.push_back((task, TOO_SLOW));
            return Ok(());
        }
        self.marks.add(task.id)?;
        self.crew.start(&root, task)
    }

    fn take(&mut self, finished: Finished) -> Result<(), KnowledgeError> {
        // A worker that was given up may still answer; its file was judged already.
        let Some(Worker { task, .. }) = self.crew.working.remove(&finished.worker) else {
            return Ok(());
        };
        match finished.outcome {
            Outcome::Unreachable => return self.leave_waiting(&task),
            Outcome::Denied => self.batch.failed.push_back((task.clone(), DENIED)),
            Outcome::Read(hash, reading) => {
                let pages = reading.iter().flat_map(|reading| &reading.pages);
                self.batch.text += pages.clone().map(|page| page.text.len()).sum::<usize>();
                let read = Bytes {
                    task: task.clone(),
                    hash,
                    pages: pages.count() as u64,
                    failed: reading.as_ref().is_some_and(|r| r.state == State::Error),
                };
                self.batch.results.push_back((read, reading));
            }
        }
        if let Some(origin) = self.origins.get_mut(&task.source) {
            origin.failures = 0;
        }
        Ok(())
    }

    /// The file is not to blame. After some in a row the folder is asked whether it is still there.
    fn leave_waiting(&mut self, task: &Task) -> Result<(), KnowledgeError> {
        self.report.left_waiting += 1;
        self.marks.remove(&[task.id])?;
        let too_many = self.crew.stuck(true) >= MAX_NETWORK_THREADS;
        let Some(origin) = self.origins.get_mut(&task.source) else {
            return Ok(());
        };
        origin.failures += 1;
        if origin.failures < FAILURES_IN_A_ROW && !too_many {
            return Ok(());
        }
        self.look_for_folder(task.source, too_many)
    }

    /// At the end of a list even one file that would not open raises the question.
    fn look_for_folders(&mut self) -> Result<(), KnowledgeError> {
        let origins = self.origins.iter();
        let doubted = origins.filter_map(|(id, origin)| (origin.failures > 0).then_some(*id));
        let mut doubted: Vec<u32> = doubted.collect();
        doubted.sort_unstable();
        let mut doubted = doubted.into_iter();
        doubted.try_for_each(|id| self.look_for_folder(id, false))
    }

    /// Takes nothing more from a source whose folder went away. A stop does not wait for a share that sleeps.
    fn look_for_folder(&mut self, id: u32, is_away: bool) -> Result<(), KnowledgeError> {
        let origin = self.origins.get_mut(&id);
        let Some(origin) = origin.filter(|origin| !origin.closed) else {
            return Ok(());
        };
        origin.failures = 0;
        let (files, root) = (self.knowledge.files.clone(), origin.root.clone());
        let is_stopped = || self.crew.desk.control.is_stopped();
        if is_away || unless(is_stopped, move || files.list(&root).is_err())? == Some(true) {
            origin.closed = true;
            self.report.unreachable.push(id);
        }
        Ok(())
    }

    /// Writes what was read. Who wants to change something goes first, and a stop waits only a moment: what is not written
    /// then is read again another time.
    fn commit(&mut self) -> Result<(), KnowledgeError> {
        self.committed = Instant::now();
        let mut batch = std::mem::take(&mut self.batch);
        while !batch.is_empty() {
            if self.is_stopped() && self.committed.elapsed() > LAST_WORDS {
                break;
            }
            self.write_some(&mut batch)?;
        }
        Ok(())
    }

    fn is_stopped(&self) -> bool {
        self.crew.desk.control.is_stopped()
    }

    /// Writes of `batch` as much as goes in during one turn, or before somebody waits.
    fn write_some(&mut self, batch: &mut Batch) -> Result<(), KnowledgeError> {
        let (knowledge, before) = (self.knowledge, self.report.files);
        let mut done = Vec::new();
        {
            let mut db = knowledge.batch_writer();
            let tx = db.transaction()?;
            self.close_changed(&tx)?;
            let start = Instant::now();
            let is_over = || start.elapsed() > TURN || knowledge.changes.any();
            loop {
                done.extend(self.write_one(&tx, batch)?);
                if batch.is_empty() || is_over() || self.is_stopped() {
                    break;
                }
            }
            tx.commit()?;
        }
        // A file that still waits, for its second try too, counts when it is through.
        let control = self.crew.desk.control.clone();
        control.add_seen(self.report.files - before);
        // Only now: a crash before the commit must find these files named.
        self.marks.remove(&done)?;
        knowledge.move_side_file_after_a_batch(|| control.is_stopped())
    }

    /// Writes the next file of `batch`, or a piece of a long one; returns the file once it is through.
    fn write_one(
        &mut self,
        tx: &Transaction<'_>,
        batch: &mut Batch,
    ) -> Result<Option<i64>, KnowledgeError> {
        if let Some((task, why)) = batch.failed.pop_front() {
            if self.is_open(&task) {
                self.fail(tx, &task, why)?;
            }
            return Ok(Some(task.id));
        }
        if let Some((read, mut text)) = batch.begun.take() {
            // Of a source that changed meanwhile it stays half and due, so the next erasing takes it out again.
            if self.is_open(&read.task) {
                if !text.go_on(tx, read.task.id, &read.hash)? {
                    batch.begun = Some((read, text));
                    return Ok(None);
                }
                self.count(&read);
            }
            return Ok(Some(read.task.id));
        }
        let Some((read, reading)) = batch.results.pop_front() else {
            return Ok(None);
        };
        let file = read.task.id;
        if self.is_open(&read.task) {
            match intake::take_in(tx, file, &read.hash, reading)? {
                Taken::New => self.count(&read),
                Taken::Known => {
                    self.report.known += 1;
                    self.report.files += 1;
                }
                Taken::TextNeeded => self.report.left_waiting += 1,
                Taken::Begun(text) => {
                    batch.begun = Some((read, text));
                    return Ok(None);
                }
            }
        }
        Ok(Some(file))
    }

    fn count(&mut self, read: &Bytes) {
        self.report.files += 1;
        self.report.pages += read.pages;
        self.report.errors += u64::from(read.failed);
    }

    /// A text of a folder that was skipped a moment ago must not come in.
    fn close_changed(&mut self, tx: &Transaction<'_>) -> Result<(), KnowledgeError> {
        for (id, origin) in &mut self.origins {
            let now = match sources::one(tx, *id) {
                Ok(source) => Some(source.revision),
                Err(KnowledgeError::NoSuchSource(_)) => None,
                Err(e) => return Err(e),
            };
            if now != Some(origin.revision) && !self.report.changed.contains(id) {
                origin.closed = true;
                self.report.changed.push(*id);
            }
        }
        Ok(())
    }

    /// Results of a folder that went away still count; only a changed source loses them.
    fn is_open(&mut self, task: &Task) -> bool {
        let open = !self.report.changed.contains(&task.source);
        self.report.left_waiting += u64::from(!open);
        open
    }

    fn fail(&mut self, tx: &Transaction<'_>, task: &Task, why: &str) -> Result<(), KnowledgeError> {
        if why == TOO_SLOW && !self.alone {
            // Beside others it may have been the computer; the second try has it to itself.
            tx.prepare_cached("UPDATE file SET attempts = max(attempts, 1) WHERE id = ?1")?
                .execute([task.id])?;
            return Ok(());
        }
        tx.prepare_cached("UPDATE file SET state = 'error', detail = ?2 WHERE id = ?1")?
            .execute(params![task.id, why])?;
        self.report.files += 1;
        self.report.errors += 1;
        Ok(())
    }
}

/// Waiting files of all approved sources, in the order the user profits most: small papers from the newest on, large
/// ones, mass folders. `alone` lists those that were being read when the program died, or took too long.
fn waiting(db: &Connection, alone: bool) -> Result<VecDeque<Task>, KnowledgeError> {
    let mut rows = db.prepare_cached(
        "SELECT f.id, f.source_id, f.path, f.size, f.mtime_ns
         FROM source s JOIN file f ON f.source_id = s.id AND f.state = 'waiting'
         WHERE s.approved = 1 AND s.removed = 0 AND (f.attempts > 0) = ?1
         ORDER BY f.apart, f.size > ?2, f.mtime_ns DESC, f.id",
    )?;
    let found = rows.query_map(params![alone, SMALL_FILE_BYTES], |row| {
        Ok(Task {
            id: row.get(0)?,
            source: row.get(1)?,
            path: row.get(2)?,
            size: row.get(3)?,
            mtime_ns: row.get(4)?,
        })
    })?;
    Ok(found.collect::<Result<_, _>>()?)
}

impl Knowledge {
    /// Reads every waiting file of the sources the user approved. Call it again for what the report leaves.
    pub fn read(&self, control: &Arc<Control>) -> Result<ReadReport, KnowledgeError> {
        // Without unwinding the first bad file would end the program, and the next start would meet it again.
        if cfg!(panic = "abort") {
            let why = "built with panic = abort, which cannot read files";
            return Err(KnowledgeError::Storage(why.into()));
        }
        let _job = self.job()?;
        let marks = self.count_crashes()?;
        let desk = Desk {
            files: self.files.clone(),
            known: self.known_hashes()?,
            control: control.clone(),
            answers: self.answers.clone(),
            parse: self.parse.clone(),
            max_file_bytes: self.limits.max_file_bytes,
        };
        let origins = self.sources()?.into_iter().map(|source| {
            let origin = Origin {
                root: PathBuf::from(source.root),
                revision: source.revision,
                failures: 0,
                closed: false,
            };
            (source.id, origin)
        });
        let mut shift = Shift {
            knowledge: self,
            origins: origins.collect(),
            crew: Crew::new(desk),
            marks,
            batch: Batch::default(),
            committed: Instant::now(),
            alone: false,
            report: ReadReport::default(),
        };
        let ended = self.read_lists(&mut shift);
        // Whatever ended it: what was read is kept, and files that were merely open are nobody's fault.
        let kept = shift.commit();
        let cleared = shift.marks.clear();
        shift.report.ended = ended?;
        kept.and(cleared)?;
        Ok(shift.report)
    }

    fn read_lists(&self, shift: &mut Shift<'_>) -> Result<Ended, KnowledgeError> {
        // Rights may have been given since the last time.
        if shift.crew.desk.control.tries_denied() {
            self.batch_writer().execute(
                "UPDATE file SET state = 'waiting', detail = '' WHERE state = 'error' AND detail = ?1",
                [DENIED],
            )?;
        }
        let tasks = waiting(&self.reader()?, false)?;
        let now = nanoseconds(SystemTime::now());
        let settle = i64::try_from(self.pace.settle_time.as_nanos()).unwrap_or(i64::MAX);
        // A camera with a wrong clock writes dates that lie ahead; such a file would never grow old enough.
        let uploading = |task: &Task| (now.saturating_sub(settle)..=now).contains(&task.mtime_ns);
        let (fresh, tasks): (VecDeque<Task>, VecDeque<Task>) =
            tasks.into_iter().partition(uploading);
        shift.report.left_waiting += fresh.len() as u64;
        let ended = shift.work(tasks, self.pace.threads())?;
        if ended != Ended::Done {
            return Ok(ended);
        }
        shift.alone = true;
        let again = waiting(&self.reader()?, true)?;
        shift.work(again, 1)
    }

    /// Counts a crash against every file the last run left open, and starts with an empty list.
    pub(crate) fn count_crashes(&self) -> Result<Marks, KnowledgeError> {
        let (mut marks, left) =
            Marks::open(&self.dir.join(IN_PROGRESS_FILE)).map_err(marks_failed)?;
        let mut db = self.batch_writer();
        let tx = db.transaction()?;
        for id in left {
            tx.execute(
                "UPDATE file SET attempts = attempts + 1 WHERE id = ?1 AND state = 'waiting'",
                [id],
            )?;
            tx.execute(
                "UPDATE file SET state = 'error', detail = 'crashed'
                 WHERE id = ?1 AND state = 'waiting' AND attempts >= ?2",
                params![id, MAX_ATTEMPTS],
            )?;
        }
        tx.commit()?;
        marks.clear()?;
        Ok(marks)
    }

    /// A look-up for the workers with a connection of its own, so they do not wait for the writer.
    fn known_hashes(&self) -> Result<Arc<Knows>, KnowledgeError> {
        let db = Mutex::new(self.reader()?);
        Ok(Arc::new(move |hash| {
            lock(&db)
                .prepare_cached("SELECT 1 FROM content WHERE sha256 = ?1")
                .and_then(|mut rows| rows.exists([hash]))
                .unwrap_or(false)
        }))
    }

    /// Files of a source that gave no text, counted by reason.
    pub fn problems(&self, id: u32) -> Result<BTreeMap<String, u64>, KnowledgeError> {
        let db = self.reader()?;
        let mut rows = db.prepare(
            "SELECT detail, count(*) FROM file WHERE source_id = ?1 AND state = 'error' GROUP BY detail",
        )?;
        let found = rows.query_map([id], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(found.collect::<Result<_, _>>()?)
    }
}
