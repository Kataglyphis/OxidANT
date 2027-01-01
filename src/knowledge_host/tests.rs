//! What the app sees when two things happen at once, a folder or a server goes away, or the app itself ends.

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use kataglyphis_knowledge::files::{Disk, Entry, Files};
use kataglyphis_knowledge::{Limits, Pace};
use kataglyphis_text::TextError;
use serde_json::{json, Value};
use tempfile::TempDir;

use super::*;
use crate::api::knowledge::{
    KnowledgeEvent, KnowledgeEventKind, KnowledgeFileState, KnowledgeJob, KnowledgeLanguage,
    KnowledgeMeaningState, KnowledgeTurn,
};
use crate::api::text::{with_local_model, with_text_backend, TextFailureKind, TextFinishReason};

// The text crate's scripted server; its other helpers stay unused here.
#[path = "../../crates/text/tests/common/mod.rs"]
mod common;
mod ends;
mod evidence;
mod settings;
mod steps;

use common::{chat_stream, FakeServer};

/// No wait here is longer, however busy the machine is.
const BOUND: Duration = Duration::from_secs(60);
/// A user is promised three seconds; a machine that builds something beside the tests gets more.
const AT_ONCE: Duration = Duration::from_secs(10);
/// The folder of the program that [`another_app`] is.
const APP_DIR: &str = "OXIDANT_TEST_KNOWLEDGE_DIR";
const SECRET: &str = "Geheimnis aus einer Datei";

/// The real folders, but each file opens only while there is a pass for it.
struct Gate {
    passes: AtomicUsize,
    asked: AtomicUsize,
    /// So many folders are still listed; then the share sleeps.
    lists: AtomicUsize,
    asleep: AtomicUsize,
    /// The system refuses every file.
    refuses: AtomicBool,
}

impl Gate {
    fn new(passes: usize) -> Arc<Self> {
        Arc::new(Self {
            passes: AtomicUsize::new(passes),
            asked: AtomicUsize::default(),
            lists: AtomicUsize::new(usize::MAX),
            asleep: AtomicUsize::default(),
            refuses: AtomicBool::default(),
        })
    }
}

/// Takes one of `passes`; `false` when there is none.
fn take(passes: &AtomicUsize) -> bool {
    let (may, all) = (|passes: usize| passes.checked_sub(1), Ordering::SeqCst);
    passes.try_update(all, all, may).is_ok()
}

impl Files for Gate {
    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>> {
        assert!(!folder.ends_with("faellt um"), "{SECRET}");
        if !take(&self.lists) {
            self.asleep.fetch_add(1, Ordering::SeqCst);
            while !take(&self.lists) {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        Disk.list(folder)
    }

    fn open(&self, file: &Path) -> io::Result<Box<dyn Read + Send>> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        wait_until(|| take(&self.passes));
        let file = Disk.open(file)?;
        if self.refuses.load(Ordering::SeqCst) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(file)
    }
}

fn wait_until(is_so: impl Fn() -> bool) {
    let start = Instant::now();
    while !is_so() {
        assert!(start.elapsed() < BOUND, "it never came to that");
        std::thread::sleep(Duration::from_millis(5));
    }
}

struct Lab {
    host: Arc<Host>,
    gate: Arc<Gate>,
    dir: Arc<TempDir>,
}

impl Lab {
    fn new() -> Self {
        Self::at(Arc::new(tempfile::tempdir().unwrap()), None)
    }

    /// An app over the index in `dir`.
    fn at(dir: Arc<TempDir>, meaning: Option<String>) -> Self {
        let gate = Gate::new(usize::MAX);
        let host = host_over(dir.path(), gate.clone(), meaning);
        let host = Arc::new(host);
        Self { host, gate, dir }
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn add(&self, folder: &str) -> u32 {
        let root = self.dir.path().join(folder);
        let source = NewSource {
            root: root.to_str().unwrap().into(),
            ..NewSource::default()
        };
        let id = self.host.put_source(&source).unwrap();
        self.host.look(id, Missing::Ask).unwrap();
        assert_eq!(self.end().state, KnowledgeJobState::Done);
        self.host.approve(id, &[], &[]).unwrap();
        id
    }

    fn watch(&self) -> Receiver<KnowledgeJob> {
        let (out, events) = channel();
        self.host
            .jobs
            .watch(Box::new(move |job| out.send(job.clone()).is_ok()));
        events
    }

    /// The last word of the job that runs, or of the one that ran.
    fn end(&self) -> KnowledgeJob {
        let events = self.watch();
        let mut last = None;
        while let Ok(job) = events.recv_timeout(BOUND) {
            last = Some(job);
        }
        last.expect("no job ever ran")
    }

    fn read(&self) -> KnowledgeJob {
        self.host.read().unwrap();
        self.end()
    }

    fn read_state(&self) -> KnowledgeJobState {
        self.read().state
    }

    /// Files that are read, and files in every other state.
    fn counts(&self) -> (u32, u32) {
        let sources = self.host.knowledge.status().unwrap().into_iter();
        let counts = sources.flat_map(|status| flat::source(status).counts);
        counts.fold((0, 0), |(read, other), count| match count.state {
            KnowledgeFileState::Read => (read + count.files, other),
            _ => (read, other + count.files),
        })
    }

    fn paths(&self, question: &str) -> Vec<String> {
        let found = self.host.knowledge.find(question, None).unwrap();
        let places = found.places.into_iter();
        places.map(|place| place.file.path).collect()
    }

    fn ask(&self, text: &str, model: TextSource) -> Receiver<KnowledgeEvent> {
        self.ask_all(question(text), model)
    }

    fn ask_all(&self, question: KnowledgeQuestion, model: TextSource) -> Receiver<KnowledgeEvent> {
        let (out, events) = channel();
        let listener = Box::new(move |event| out.send(event).is_ok());
        self.host.clone().ask(question, model, listener);
        events
    }
}

/// The files of a test were written a moment ago, and one worker makes their order certain.
fn host_over(dir: &Path, files: Arc<dyn Files>, meaning: Option<String>) -> Host {
    let pace = Pace {
        workers: 1,
        settle_time: Duration::ZERO,
        question_wait: Duration::from_secs(2),
        ..Pace::default()
    };
    let index = dir.join("index");
    let mut knowledge = Knowledge::open_with(&index, files, Limits::default(), pace).unwrap();
    let meaning = meaning.map(|base_url| KnowledgeMeaningModel {
        base_url,
        model: "punkte".into(),
        model_dir: None,
    });
    if let Some(meaning) = &meaning {
        knowledge = knowledge.with_meaning(super::embedder(meaning).unwrap());
    }
    let asked = Asked {
        dir: index,
        meaning,
    };
    Host::over(asked, knowledge, Duration::from_millis(100))
}

fn question(text: &str) -> KnowledgeQuestion {
    KnowledgeQuestion {
        question: text.into(),
        before: None,
        language: KnowledgeLanguage::German,
        context_tokens: None,
        max_new_tokens: None,
    }
}

fn server(base_url: &str) -> TextSource {
    TextSource {
        model_dir: None,
        provider: "cpu".into(),
        base_url: Some(base_url.into()),
        backend: None,
        backends_path: None,
        model: Some("klein".into()),
        api_key: None,
    }
}

/// A model server that is no Ollama and answers one question.
fn model(pieces: &[&str]) -> FakeServer {
    FakeServer::script(vec![
        (404, "text/plain".into(), "no such page".into()),
        (
            200,
            "text/event-stream".into(),
            chat_stream(pieces, "stop", 321),
        ),
    ])
}

fn next(events: &Receiver<KnowledgeEvent>) -> KnowledgeEvent {
    events.recv_timeout(BOUND).expect("no more events")
}

fn kinds(events: &Receiver<KnowledgeEvent>) -> Vec<KnowledgeEventKind> {
    let events = std::iter::from_fn(|| events.recv_timeout(BOUND).ok());
    events.map(|event| event.kind).collect()
}

enum Reply {
    Whole(u16, Value),
    /// These lines of a stream, and then nothing for as long as the test lives.
    Open(String),
}

/// A server on this computer that answers each request as `reply` says, one after the other.
fn serve(reply: impl Fn(&str, &Value) -> Reply + Send + 'static) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let mut open = Vec::new();
        for mut stream in listener.incoming().flatten() {
            let (head, body) = request(&stream);
            let _ = match reply(&head, &body) {
                Reply::Whole(status, body) => {
                    let body = body.to_string();
                    let length = body.len();
                    write!(
                        stream,
                        "HTTP/1.1 {status} x\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
                    )
                }
                Reply::Open(lines) => {
                    open.push(stream.try_clone().unwrap());
                    write!(
                        stream,
                        "HTTP/1.1 200 x\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n{lines}"
                    )
                }
            };
        }
    });
    url
}

fn request(stream: &TcpStream) -> (String, Value) {
    let mut reader = BufReader::new(stream);
    let (mut head, mut length) = (String::new(), 0);
    while !head.ends_with("\r\n\r\n") {
        let from = head.len();
        if reader.read_line(&mut head).unwrap_or(0) == 0 {
            break;
        }
        if let Some(value) = head[from..].to_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    (head, serde_json::from_slice(&body).unwrap_or_default())
}

/// A model that says one word and then thinks on.
fn slow_model() -> String {
    serve(|head, _| {
        if head.starts_with("POST /api/show ") {
            return Reply::Whole(404, Value::Null);
        }
        let delta = json!({"choices": [{"delta": {"content": "Er "}, "finish_reason": null}]});
        Reply::Open(format!("data: {delta}\n\n"))
    })
}

/// A server that takes requests and never says a word.
fn silent() -> String {
    serve(|_, _| Reply::Open(String::new()))
}

/// A model for meaning to which everything means the same, until `is_silent`.
fn points(is_silent: Arc<AtomicBool>) -> String {
    serve(move |head, body| match is_silent.load(Ordering::SeqCst) {
        true => Reply::Open(String::new()),
        false => one_point(head, body),
    })
}

/// The same point for every text.
fn one_point(head: &str, body: &Value) -> Reply {
    let Some(texts) = body["input"].as_array() else {
        let is_show = head.starts_with("POST /api/show ");
        let reply = if is_show {
            json!({})
        } else {
            json!({ "models": [] })
        };
        return Reply::Whole(200, reply);
    };
    let points = (0..texts.len()).map(|at| json!({"index": at, "embedding": vec![1.0; 64]}));
    Reply::Whole(200, json!({ "data": points.collect::<Vec<_>>() }))
}

const LETTER: (&str, &str) = ("a/Strom.txt", "Der Stromvertrag endet am 31.12.2027.");
const WHEN: &str = "Wann endet der Stromvertrag?";

fn with_letter() -> Lab {
    let lab = Lab::new();
    lab.write(LETTER.0, LETTER.1);
    lab.add("a");
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    lab
}

#[test]
fn a_job_tells_how_far_it_is_and_its_end_also_to_a_page_opened_later() {
    let lab = Lab::new();
    for name in ["a/1.txt", "a/2.txt", "a/3.txt"] {
        lab.write(name, name);
    }
    lab.add("a");
    assert_eq!(lab.counts(), (0, 3), "nothing is opened before that");
    assert_eq!(lab.gate.asked.load(Ordering::SeqCst), 0);
    lab.gate.passes.store(1, Ordering::SeqCst);
    lab.host.read().unwrap();
    wait_until(|| lab.gate.asked.load(Ordering::SeqCst) == 2);
    let events = lab.watch();
    let now = events.recv_timeout(BOUND).unwrap();
    assert_eq!(
        (now.job, now.state, now.total),
        (KnowledgeJobKind::Read, KnowledgeJobState::Running, Some(3))
    );
    lab.gate.passes.store(usize::MAX, Ordering::SeqCst);
    let events: Vec<KnowledgeJob> = events.iter().collect();
    let end = events.last().unwrap();
    assert_eq!((end.state, end.handled), (KnowledgeJobState::Done, 3));
    assert_eq!((end.left_waiting, end.failure.as_ref()), (0, None));
    let later: Vec<KnowledgeJob> = lab.watch().iter().collect();
    assert_eq!(later.iter().collect::<Vec<_>>(), [end]);
    assert_eq!(lab.counts(), (3, 0));
}

#[test]
fn a_question_during_a_reading_is_answered_and_the_reading_goes_on() {
    let lab = with_letter();
    lab.write("b/1.txt", "eins");
    lab.write("b/2.txt", "zwei");
    lab.add("b");
    let asked = lab.gate.asked.load(Ordering::SeqCst);
    lab.gate.passes.store(0, Ordering::SeqCst);
    lab.host.read().unwrap();
    wait_until(|| lab.gate.asked.load(Ordering::SeqCst) > asked);
    let model = model(&["Er endet am 31.12.2027 [1", "]."]);
    let events = lab.ask(WHEN, server(&model.base_url));
    let sources = next(&events).found.unwrap();
    assert_eq!(sources.places[0].file.path, "Strom.txt");
    assert!(!sources.preliminary && sources.words_only.is_none());
    let mut answer = String::new();
    let done = loop {
        let event = next(&events);
        match event.kind {
            KnowledgeEventKind::Piece => answer += &event.text.unwrap(),
            _ => break event,
        }
    };
    assert_eq!(answer, "Er endet am 31.12.2027 [1].");
    assert_eq!(
        (done.kind, done.cited, done.shown),
        (KnowledgeEventKind::Done, vec![1], 1)
    );
    assert_eq!(done.finish_reason, Some(TextFinishReason::Stop));
    assert_eq!(done.prompt_tokens, Some(321));
    let now = lab.watch().recv_timeout(BOUND).unwrap();
    assert_eq!(now.state, KnowledgeJobState::Running);
    lab.gate.passes.store(usize::MAX, Ordering::SeqCst);
    assert_eq!(lab.end().state, KnowledgeJobState::Done);
    assert_eq!(lab.counts(), (3, 0));
}

#[test]
fn a_second_job_and_a_second_program_are_told_apart() {
    let lab = with_letter();
    lab.write("b/1.txt", "eins");
    let b = lab.add("b");
    // The program `knowledge` over the same index.
    let other = Lab::at(lab.dir.clone(), None);
    lab.gate.passes.store(0, Ordering::SeqCst);
    let asked = lab.gate.asked.load(Ordering::SeqCst);
    lab.host.read().unwrap();
    wait_until(|| lab.gate.asked.load(Ordering::SeqCst) > asked);
    let refused = Err(refused(KnowledgeFailureKind::JobRunning));
    assert_eq!(lab.host.look(b, Missing::Ask), refused);
    assert_eq!(lab.host.read(), refused);
    let failed = other.read();
    let why = failed.failure.map(|failure| failure.kind);
    assert_eq!(failed.state, KnowledgeJobState::Failed);
    assert_eq!(why, Some(KnowledgeFailureKind::IndexBusy));
    // What needs no job works in both, a change of the settings too.
    assert_eq!(other.paths(WHEN), ["Strom.txt"]);
    other
        .host
        .change_source(b, |source| source.name = "Zwei".into())
        .unwrap();
    assert_eq!(lab.host.source(b).unwrap().name, "Zwei");
    lab.gate.passes.store(usize::MAX, Ordering::SeqCst);
    assert_eq!(lab.end().state, KnowledgeJobState::Done);
    assert_eq!(other.read_state(), KnowledgeJobState::Done);
    assert_eq!(other.counts(), (2, 0));
}

#[test]
fn a_folder_that_goes_away_is_waited_for_and_read_when_it_is_back() {
    let lab = Lab::new();
    for name in ["1", "2", "3", "4", "5"] {
        lab.write(&format!("a/{name}.txt"), name);
    }
    let id = lab.add("a");
    let (there, away) = (lab.dir.path().join("a"), lab.dir.path().join("weg"));
    lab.gate.passes.store(1, Ordering::SeqCst);
    lab.host.read().unwrap();
    wait_until(|| lab.gate.asked.load(Ordering::SeqCst) == 2);
    fs::rename(&there, &away).unwrap();
    lab.gate.passes.store(usize::MAX, Ordering::SeqCst);
    let events = lab.watch();
    let missing = std::iter::from_fn(|| events.recv_timeout(BOUND).ok())
        .find(|job| job.state == KnowledgeJobState::FolderMissing)
        .expect("the folder was not missed");
    assert_eq!(missing.missing, [id]);
    assert_eq!(lab.counts(), (1, 4), "none of them is an error");
    fs::rename(&away, &there).unwrap();
    let end = lab.end();
    assert_eq!((end.state, end.handled), (KnowledgeJobState::Done, 5));
    assert_eq!(end.missing, [0; 0]);
    assert_eq!(lab.counts(), (5, 0));
}

#[test]
fn a_reading_that_waits_for_a_folder_can_be_stopped() {
    let lab = Lab::new();
    for name in ["1", "2", "3"] {
        lab.write(&format!("a/{name}.txt"), name);
    }
    lab.add("a");
    fs::rename(lab.dir.path().join("a"), lab.dir.path().join("weg")).unwrap();
    lab.host.read().unwrap();
    let events = lab.watch();
    let mut states = std::iter::from_fn(|| events.recv_timeout(BOUND).ok()).map(|job| job.state);
    assert!(states.any(|state| state == KnowledgeJobState::FolderMissing));
    lab.host.jobs.stop();
    assert_eq!(states.last(), Some(KnowledgeJobState::Stopped));
    assert_eq!(lab.counts(), (0, 3));
}

#[test]
fn a_pause_rests_a_reading_and_a_stop_keeps_what_was_read() {
    let lab = Lab::new();
    for name in ["1", "2", "3"] {
        lab.write(&format!("a/{name}.txt"), name);
    }
    lab.add("a");
    lab.gate.passes.store(0, Ordering::SeqCst);
    lab.host.read().unwrap();
    wait_until(|| lab.gate.asked.load(Ordering::SeqCst) == 1);
    lab.host.jobs.pause(true);
    lab.gate.passes.store(usize::MAX, Ordering::SeqCst);
    let events = lab.watch();
    let paused = events.iter().find(|job| job.handled == 1).unwrap();
    assert_eq!(paused.state, KnowledgeJobState::Paused);
    assert_eq!(paused.seconds_left, None);
    assert_eq!(lab.counts(), (1, 2));
    lab.host.jobs.stop();
    assert_eq!(lab.end().state, KnowledgeJobState::Stopped);
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    assert_eq!(lab.counts(), (3, 0));
}

#[test]
fn a_part_that_is_left_out_during_a_reading_stays_out_and_the_rest_is_read() {
    let lab = Lab::new();
    for name in ["a/1.txt", "a/privat/2.txt", "a/privat/3.txt"] {
        lab.write(name, "Tagebuch vom Montag");
    }
    let id = lab.add("a");
    lab.gate.passes.store(0, Ordering::SeqCst);
    lab.host.read().unwrap();
    wait_until(|| lab.gate.asked.load(Ordering::SeqCst) == 1);
    lab.host.approve(id, &["privat".into()], &[]).unwrap();
    lab.host
        .change_source(id, |source| source.name = "Neu".into())
        .unwrap();
    lab.gate.passes.store(usize::MAX, Ordering::SeqCst);
    assert_eq!(lab.end().state, KnowledgeJobState::Done);
    assert_eq!(lab.counts(), (1, 0));
    assert_eq!(lab.paths("Tagebuch"), ["1.txt"]);
}

/// How often `word` stands in the files of the index.
fn traces(lab: &Lab, word: &str) -> usize {
    let files = fs::read_dir(lab.dir.path().join("index")).unwrap();
    let bytes = files.map(|file| fs::read(file.unwrap().path()).unwrap_or_default());
    let word = word.as_bytes();
    let count = |bytes: Vec<u8>| bytes.windows(word.len()).filter(|w| *w == word).count();
    bytes.map(count).sum()
}

#[test]
fn a_source_that_is_taken_out_leaves_no_word_in_the_index() {
    let lab = with_letter();
    let id = lab.host.knowledge.sources().unwrap()[0].id;
    lab.write("b/1.txt", "eins");
    let b = lab.add("b");
    assert!(traces(&lab, "Stromvertrag") > 0);
    lab.host.remove_source(id).unwrap();
    assert_eq!(lab.paths(WHEN), [""; 0]);
    let end = lab.end();
    assert_eq!(
        (end.job, end.state),
        (KnowledgeJobKind::Tidy, KnowledgeJobState::Done)
    );
    assert_eq!(traces(&lab, "Stromvertrag"), 0);
    let gone = Err(refused(KnowledgeFailureKind::NoSuchSource));
    assert_eq!(lab.host.look(id, Missing::Ask), gone);
    assert!(lab.dir.path().join(LETTER.0).exists());
    // A next job never waits for the erasing, which goes on after it by itself.
    lab.host.remove_source(b).unwrap();
    lab.host.read().unwrap();
    assert_eq!(lab.end().job, KnowledgeJobKind::Read);
    wait_until(|| traces(&lab, "eins") == 0);
}

#[test]
fn a_job_that_falls_over_makes_room_for_the_next() {
    let lab = with_letter();
    let id = lab.host.knowledge.sources().unwrap()[0].id;
    lab.write("a/faellt um/x.txt", "x");
    lab.host.look(id, Missing::Ask).unwrap();
    let end = lab.end();
    assert_eq!(end.state, KnowledgeJobState::Failed);
    let why = end.failure.unwrap();
    assert_eq!(why, refused(KnowledgeFailureKind::Internal));
    fs::remove_dir_all(lab.dir.path().join("a/faellt um")).unwrap();
    lab.host.look(id, Missing::Ask).unwrap();
    assert_eq!(lab.end().state, KnowledgeJobState::Done);
}

/// A chat that runs and so holds the turn of the model in this process, until the sender says a word or is gone.
fn chat() -> (Sender<()>, JoinHandle<()>) {
    let (turn, take_turn) = (channel(), channel());
    let chat = std::thread::spawn(move || {
        with_text_backend(&server("http://127.0.0.1:9"), |_| {
            turn.0.send(()).unwrap();
            let _ = take_turn.1.recv_timeout(BOUND);
        })
        .unwrap();
    });
    turn.1.recv_timeout(BOUND).unwrap();
    (take_turn.0, chat)
}

fn in_process() -> TextSource {
    TextSource {
        model_dir: Some("/no/such/model".into()),
        ..server("")
    }
}

#[test]
fn a_reading_stands_aside_while_a_question_waits_for_its_model() {
    let lab = with_letter();
    for name in ["b/1.txt", "b/2.txt", "b/3.txt"] {
        lab.write(name, name);
    }
    lab.add("b");
    let asked = || lab.gate.asked.load(Ordering::SeqCst);
    let before = asked();
    lab.gate.passes.store(0, Ordering::SeqCst);
    lab.host.read().unwrap();
    wait_until(|| asked() == before + 1);
    let (turn, chat) = chat();
    let events = lab.ask(WHEN, in_process());
    assert_eq!(next(&events).kind, KnowledgeEventKind::Sources);
    lab.gate.passes.store(usize::MAX, Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(asked(), before + 1, "it began another file");
    lock(&lab.host.question).cancel();
    assert_eq!(kinds(&events), [KnowledgeEventKind::Done]);
    assert_eq!(lab.end().state, KnowledgeJobState::Done);
    assert_eq!(lab.counts(), (4, 0));
    drop(turn);
    chat.join().unwrap();
}

#[test]
fn sources_come_at_once_however_slow_the_model_is_and_a_stop_ends_the_wait() {
    let lab = with_letter();
    let (turn, chat) = chat();
    for model in [server(&silent()), server(&slow_model()), in_process()] {
        let start = Instant::now();
        let events = lab.ask(WHEN, model);
        assert_eq!(next(&events).kind, KnowledgeEventKind::Sources);
        assert!(start.elapsed() < AT_ONCE, "{:?}", start.elapsed());
        std::thread::sleep(Duration::from_millis(300));
        let start = Instant::now();
        lock(&lab.host.question).cancel();
        let last = events.iter().last().unwrap();
        assert!(start.elapsed() < AT_ONCE, "{:?}", start.elapsed());
        assert_eq!(last.kind, KnowledgeEventKind::Done);
        assert_eq!(last.finish_reason, Some(TextFinishReason::Cancelled));
    }
    drop(turn);
    chat.join().unwrap();
}

#[test]
fn a_new_question_ends_the_one_before_it() {
    let lab = with_letter();
    let first = lab.ask(WHEN, server(&slow_model()));
    assert_eq!(next(&first).kind, KnowledgeEventKind::Sources);
    assert_eq!(next(&first).kind, KnowledgeEventKind::Piece);
    let answers = model(&["Am 31.12.2027 [1]."]);
    let second = lab.ask(WHEN, server(&answers.base_url));
    let first = first.iter().last().unwrap();
    assert_eq!(first.finish_reason, Some(TextFinishReason::Cancelled));
    let second = second.iter().last().unwrap();
    assert_eq!(second.finish_reason, Some(TextFinishReason::Stop));
}

#[test]
fn a_model_elsewhere_is_refused_after_the_sources() {
    let lab = with_letter();
    let hands_on = serve(|_, _| Reply::Whole(200, json!({"remote_host": "https://a.example"})));
    // 192.0.2.0/24 is for documentation only: nobody answers there, so a request would take its time.
    for base_url in ["http://192.0.2.1:9", &hands_on] {
        let model = super::model(&server(base_url));
        let refused = refused(KnowledgeFailureKind::NotThisComputer);
        assert_eq!(model, Err(refused.clone()));
        let events = lab.ask(WHEN, server(base_url));
        assert_eq!(next(&events).kind, KnowledgeEventKind::Sources);
        let last = next(&events);
        assert_eq!(last.kind, KnowledgeEventKind::Failed);
        assert_eq!(last.failure, Some(refused));
    }
    let here = FakeServer::answer(404, "text/plain", "no such page");
    let model = super::model(&server(&here.base_url)).unwrap();
    assert_eq!((model.name.as_str(), model.in_process), ("klein", false));
    let nowhere = TextSource {
        model_dir: Some("/no/such/model".into()),
        ..server("")
    };
    let why = super::model(&nowhere).unwrap_err();
    assert_eq!(why.text, Some(TextFailureKind::ModelLoadFailed));
}

#[test]
fn a_question_nothing_fits_asks_no_model() {
    let lab = with_letter();
    // A request to it would fail.
    let nobody = server("http://127.0.0.1:9");
    let events = lab.ask("Wer gewann die Weltmeisterschaft?", nobody);
    assert_eq!(next(&events).found.unwrap().places, []);
    let done = next(&events);
    assert_eq!((done.kind, done.shown), (KnowledgeEventKind::Done, 0));
}

#[test]
fn a_question_goes_on_from_the_one_before() {
    let lab = with_letter();
    let model = model(&["Ja [1]."]);
    let goes_on = KnowledgeQuestion {
        before: Some(KnowledgeTurn {
            question: "Was kostet der Stromvertrag?".into(),
            answer: "Das steht dort nicht.".into(),
            earlier: Vec::new(),
        }),
        ..question("Und wann endet er?")
    };
    let events = lab.ask_all(goes_on, server(&model.base_url));
    let found = next(&events).found.unwrap();
    assert_eq!(found.places[0].file.path, "Strom.txt");
    assert_eq!(kinds(&events).last(), Some(&KnowledgeEventKind::Done));
    model.request();
    assert!(model.request().contains("Was kostet der Stromvertrag?"));
}

#[test]
fn a_search_by_meaning_is_made_used_and_never_waited_for_in_vain() {
    let is_silent = Arc::new(AtomicBool::new(false));
    let lab = Lab::at(
        Arc::new(tempfile::tempdir().unwrap()),
        Some(points(is_silent.clone())),
    );
    let state = || flat::meaning(lab.host.knowledge.meaning().unwrap());
    lab.write(LETTER.0, LETTER.1);
    let id = lab.add("a");
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    assert_eq!(state().state, KnowledgeMeaningState::Making);
    let other_words = "Bis zu welchem Tag zahlen wir den Versorger?";
    assert_eq!(lab.paths(other_words), [""; 0]);
    lab.host.understand(false).unwrap();
    let end = lab.end();
    assert_eq!(
        (end.job, end.state, end.handled, end.total),
        (
            KnowledgeJobKind::Understand,
            KnowledgeJobState::Done,
            1,
            Some(1)
        )
    );
    assert_eq!(state().state, KnowledgeMeaningState::Ready);
    assert_eq!(lab.paths(other_words), ["Strom.txt"]);
    // What comes later is counted on top of what was done.
    lab.write("a/Gas.txt", "Der Gasvertrag läuft weiter.");
    lab.host.look(id, Missing::Ask).unwrap();
    assert_eq!(lab.end().state, KnowledgeJobState::Done);
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    lab.host.understand(false).unwrap();
    let end = lab.end();
    assert_eq!((end.handled, end.total), (2, Some(2)));
    // From now on it takes every request and says nothing.
    is_silent.store(true, Ordering::SeqCst);
    let answers = model(&["Am 31.12.2027 [1]."]);
    let start = Instant::now();
    let events = lab.ask(WHEN, server(&answers.base_url));
    let first = next(&events).found.unwrap();
    assert!(start.elapsed() < AT_ONCE, "{:?}", start.elapsed());
    assert!(first.preliminary);
    assert_eq!(first.places[0].file.path, "Strom.txt");
    let second = next(&events).found.unwrap();
    assert!(!second.preliminary);
    let why = second.words_only.unwrap();
    assert_eq!(why.text, Some(TextFailureKind::EndpointTimedOut));
    assert_eq!(kinds(&events).last(), Some(&KnowledgeEventKind::Done));
    // Nobody waits for the model of a question that was stopped.
    let events = lab.ask(WHEN, server(&silent()));
    assert!(next(&events).found.unwrap().preliminary);
    lock(&lab.host.question).cancel();
    let last = events.iter().last().unwrap();
    assert_eq!(last.finish_reason, Some(TextFinishReason::Cancelled));
}

/// A model for meaning in the folder `folder` of a test.
fn in_folder(model: &str, folder: &Path) -> KnowledgeMeaningModel {
    KnowledgeMeaningModel {
        base_url: String::new(),
        model: model.into(),
        model_dir: Some(folder.to_str().unwrap().into()),
    }
}

#[test]
fn a_model_in_a_folder_runs_in_this_app_and_a_broken_one_fails_with_a_reason() {
    let dir = Arc::new(tempfile::tempdir().unwrap());
    // The index has a text already.
    let lab = Lab::at(dir.clone(), None);
    lab.write(LETTER.0, LETTER.1);
    lab.add("a");
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    drop(lab);
    let entry = super::meaning_catalog().remove(0);
    let folder = dir.path().join(&entry.name);
    fs::create_dir(&folder).unwrap();
    let open = |model: &str| {
        Host::open(Asked {
            dir: dir.path().join("index"),
            meaning: Some(in_folder(model, &folder)),
        })
    };
    let host = open(&entry.name).unwrap();
    let state = flat::meaning(host.knowledge.meaning().unwrap());
    assert_eq!(state.state, KnowledgeMeaningState::Making);
    host.understand(false).unwrap();
    let gate = Gate::new(usize::MAX);
    let host = Arc::new(host);
    let end = Lab {
        host,
        gate,
        dir: dir.clone(),
    }
    .end();
    assert_eq!(end.state, KnowledgeJobState::Failed);
    let why = end.failure.unwrap();
    assert_eq!(why.kind, KnowledgeFailureKind::Model);
    assert_eq!(why.text, Some(TextFailureKind::ModelLoadFailed));
    let unknown = open("a-model-that-talks").map(drop).unwrap_err();
    assert_eq!(flat::failure(&unknown).kind, KnowledgeFailureKind::Model);
}

#[test]
fn the_model_for_meaning_is_fetched_like_the_others_and_offered_apart_from_them() {
    let entry = super::meaning_catalog().remove(0);
    assert_eq!(entry.name, "embeddinggemma_2-cpu");
    let talk = crate::api::text_models::text_model_catalog();
    assert!(!talk.is_empty() && !talk.contains(&entry));
    let root = tempfile::tempdir().unwrap();
    let installed = || {
        let root = root.path().to_str().unwrap().to_owned();
        crate::api::text_models::text_model_installed(entry.clone(), root)
    };
    assert_eq!(installed(), None);
    let folder = root.path().join(&entry.name);
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("model.onnx"), "x").unwrap();
    let stamp = format!("{} 1", entry.sha256);
    fs::write(folder.join(".assetant-sha256"), stamp).unwrap();
    assert_eq!(installed(), folder.to_str().map(Into::into));
}

#[test]
fn the_state_of_the_search_by_meaning_has_four_values() {
    let state = |model: Option<&str>, asked: Option<&str>, understood, failed: u64| {
        let meaning = kataglyphis_knowledge::Meaning {
            model: model.map(Into::into),
            asked: asked.map(Into::into),
            passages: 10,
            understood,
            failed: [("NaN".to_string(), failed)].into(),
            is_outdated: false,
        };
        let older = kataglyphis_knowledge::Meaning {
            is_outdated: true,
            ..meaning.clone()
        };
        // Points of the same model made in an older way have to be made anew too, whatever there is of them.
        if model.is_some() && asked.is_some() {
            let older = flat::meaning(older).state;
            assert_eq!(older, KnowledgeMeaningState::OtherModel);
        }
        flat::meaning(meaning).state
    };
    use KnowledgeMeaningState as S;
    assert_eq!(state(Some("m"), None, 10, 0), S::Off);
    assert_eq!(state(None, Some("m"), 0, 0), S::Making);
    assert_eq!(state(Some("m"), Some("m"), 8, 1), S::Making);
    assert_eq!(state(Some("m"), Some("m"), 8, 2), S::Ready);
    assert_eq!(state(Some("m"), Some("n"), 10, 0), S::OtherModel);
}

/// This test's program again, as an app that does only what `test` does over `dir`.
fn another_app(test: &str, dir: &Path) -> Command {
    let mut app = Command::new(std::env::current_exe().unwrap());
    app.args(["--exact", "--nocapture"])
        .arg(format!("knowledge_host::tests::{test}"))
        .env(APP_DIR, dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    app
}

/// Only [`an_app_that_ends_in_the_middle_goes_on_where_it_was`] gives it something to do.
#[test]
fn app_that_reads_until_it_is_killed() {
    let Some(dir) = std::env::var_os(APP_DIR) else {
        return;
    };
    let gate = Gate::new(3);
    let host = host_over(&PathBuf::from(dir), gate.clone(), None);
    host.read().unwrap();
    wait_until(|| gate.asked.load(Ordering::SeqCst) == 4);
    println!("in the middle");
    std::thread::sleep(BOUND);
}

#[test]
fn an_app_that_ends_in_the_middle_goes_on_where_it_was() {
    let lab = Lab::new();
    for i in 0..8 {
        lab.write(&format!("a/{i}.txt"), &format!("Brief {i}"));
    }
    lab.add("a");
    let mut app = another_app("app_that_reads_until_it_is_killed", lab.dir.path())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(app.stdout.take().unwrap()).lines();
    assert!(lines.any(|line| line.unwrap().contains("in the middle")));
    let failed = lab.read();
    assert_eq!(failed.state, KnowledgeJobState::Failed, "it reads there");
    app.kill().unwrap();
    app.wait().unwrap();
    let end = lab.read();
    assert_eq!((end.state, end.left_waiting), (KnowledgeJobState::Done, 0));
    assert_eq!(lab.counts(), (8, 0));
}

/// Only [`a_panic_over_a_file_prints_no_word_of_it`] gives it something to do.
#[test]
fn app_whose_reader_falls_over() {
    if std::env::var_os(APP_DIR).is_none() {
        return;
    }
    keep_panics_quiet();
    let reader = std::thread::Builder::new().name("knowledge-read".into());
    let reader = reader.spawn(|| panic!("{SECRET}")).unwrap();
    assert!(reader.join().is_err());
}

#[test]
fn a_panic_over_a_file_prints_no_word_of_it() {
    let app = another_app("app_whose_reader_falls_over", Path::new("."));
    let printed = { app }.output().unwrap();
    let said = String::from_utf8_lossy(&printed.stderr).into_owned();
    assert!(printed.status.success(), "{said}");
    assert!(said.contains("knowledge: panicked at "), "{said}");
    assert!(!said.contains(SECRET), "{said}");
    assert!(may_quote(None, "crates\\knowledge\\src\\query.rs"));
    assert!(!may_quote(Some("main"), "crates/knowledge_cli/src/ask.rs"));
}

#[test]
fn a_failure_names_the_source_by_its_number_and_nothing_else() {
    let lab = with_letter();
    let id = lab.host.knowledge.sources().unwrap()[0].id;
    lab.write("b/1.txt", "eins");
    let source = |folder: &str, name: &str| NewSource {
        root: lab.dir.path().join(folder).to_str().unwrap().into(),
        name: name.into(),
        ..NewSource::default()
    };
    let put = |folder: &str, name: &str| lab.host.put_source(&source(folder, name)).unwrap_err();
    let named = |kind| KnowledgeFailure {
        source: Some(id),
        ..refused(kind)
    };
    use KnowledgeFailureKind as K;
    assert_eq!(put("b", "a"), named(K::NameTaken));
    assert_eq!(put("a", "neu"), named(K::SourceOverlaps));
    assert_eq!(put("nirgends", ""), refused(K::FolderMissing));
    assert_eq!(put("index", ""), refused(K::IndexInsideSource));
}

#[test]
fn every_error_has_its_kind_and_keeps_its_text_to_itself() {
    use KnowledgeError as E;
    use KnowledgeFailureKind as K;
    let secret = || SECRET.to_string();
    let cases = [
        (E::IndexBusy, K::IndexBusy),
        (E::IndexUnusable(secret()), K::IndexUnusable),
        (E::IndexInsideSource, K::IndexInsideSource),
        (E::IndexOnNetwork, K::IndexOnNetwork),
        (E::SourceMissing(secret()), K::FolderMissing),
        (E::SourceOverlaps(secret()), K::SourceOverlaps),
        (E::NameTaken(secret()), K::NameTaken),
        (E::NoSuchSource(7), K::NoSuchSource),
        (E::NoSuchFile(7), K::NoSuchFile),
        (E::SourceChanged, K::SourceChanged),
        (E::DiskFull, K::DiskFull),
        (E::Storage(secret()), K::Storage),
        (E::NotThisComputer(secret()), K::NotThisComputer),
        (E::NoMeaning, K::NoMeaning),
        (E::OtherMeaning(secret()), K::MeaningChanged),
        (E::MeaningChanged(secret()), K::MeaningChanged),
        (E::MeaningFails(secret()), K::MeaningFails),
        (E::NothingUnderstood, K::NothingUnderstood),
        (E::BadQuestions(secret()), K::Internal),
        (E::InsideSource(secret()), K::Internal),
        (E::NothingFits, K::NothingFits),
        (E::Model(TextError::EncodeFailed(secret())), K::Model),
    ];
    for (error, kind) in cases {
        let failure = failure(&error);
        assert_eq!(failure.kind, kind);
        assert!(!format!("{failure:?}").contains(SECRET));
    }
    let status = failure(&E::Model(TextError::EndpointStatus(503, secret())));
    assert_eq!(status.http_status, Some(503));
    assert_eq!(status.text, Some(TextFailureKind::EndpointStatus));
}

/// The only test of the one index the bridge itself holds.
#[test]
fn the_app_has_one_open_index_and_changes_it_only_between_jobs() {
    let not_open = refused(KnowledgeFailureKind::NotOpen);
    assert_eq!(super::sources(), Err(not_open.clone()));
    assert_eq!(super::read(), Err(not_open.clone()));
    let (out, events) = channel();
    let listener = Box::new(move |event| out.send(event).is_ok());
    super::ask(question(WHEN), server(""), listener);
    let events: Vec<KnowledgeEvent> = events.iter().collect();
    assert_eq!(events, [flat::failed(not_open)]);
    let dir = tempfile::tempdir().unwrap();
    let index = |name: &str| dir.path().join(name).to_str().unwrap().to_string();
    fs::create_dir(dir.path().join("a")).unwrap();
    fs::write(dir.path().join("a/b.txt"), "Ein Brief.").unwrap();
    super::open(index("eins"), None).unwrap();
    let id = super::add_source(index("a"), "Haus".into()).unwrap();
    super::look(id, false).unwrap();
    let host = current().unwrap();
    // The same again is no new index, so a hot restart of the app ends no job.
    super::open(index("eins"), None).unwrap();
    assert!(Arc::ptr_eq(&host, &current().unwrap()));
    wait_until(|| host.jobs.make_room().is_ok());
    assert_eq!(super::folders(id, ""), Ok(Vec::new()));
    super::rename_source(id, "Neu".into()).unwrap();
    super::approve(id, vec![], vec![]).unwrap();
    let source = &super::sources().unwrap()[0];
    assert_eq!((source.name.as_str(), source.approved), ("Neu", true));
    assert!(source.looked_at_ms.is_some());
    // It was written a moment ago, and might still be growing.
    super::read().unwrap();
    let (out, jobs) = channel();
    super::watch(Box::new(move |job| out.send(job.clone()).is_ok()));
    let end = jobs.iter().last().unwrap();
    assert_eq!((end.state, end.left_waiting), (KnowledgeJobState::Done, 1));
    let waits = &super::unread(id).unwrap()[0];
    assert_eq!(waits.reason, KnowledgeUnreadReason::Waiting);
    let file = &super::unread_files(id, waits.reason, 5).unwrap()[0];
    assert_eq!(super::file(file.id).as_ref(), Ok(file));
    assert!(file.may_open && file.full_path.ends_with("b.txt"));
    assert_eq!(super::find("Brief", None).unwrap().places, []);
    let no_page = refused(KnowledgeFailureKind::NoSuchFile);
    assert_eq!(super::page(file.id, 1, 1), Err(no_page));
    assert_eq!(super::meaning().unwrap().state, KnowledgeMeaningState::Off);
    let no_model = refused(KnowledgeFailureKind::NoMeaning);
    assert_eq!(super::understand(false), Err(no_model));
    super::ask_stop();
    super::pause(true);
    super::stop();
    super::remove_source(id).unwrap();
    let asked = CancelToken::default();
    *lock(&host.question) = asked.clone();
    super::open(index("zwei"), None).unwrap();
    assert!(asked.is_cancelled());
    assert_eq!(super::sources(), Ok(Vec::new()));
}

#[test]
fn a_running_job_keeps_the_index_it_works_on() {
    let lab = Lab::new();
    lab.write("a/1.txt", "eins");
    lab.add("a");
    lab.gate.passes.store(0, Ordering::SeqCst);
    lab.host.read().unwrap();
    let busy = lab.host.jobs.make_room().map(drop);
    assert_eq!(busy, Err(refused(KnowledgeFailureKind::JobRunning)));
    lab.gate.passes.store(usize::MAX, Ordering::SeqCst);
    assert_eq!(lab.end().state, KnowledgeJobState::Done);
    assert!(lab.host.jobs.make_room().is_ok());
}

#[test]
fn a_model_in_the_app_on_the_processor_reads_half_as_much_at_once() {
    let room = |model: &TextSource, asked_for| {
        let question = KnowledgeQuestion {
            context_tokens: asked_for,
            ..question("Wann endet der Vertrag?")
        };
        question::ask_of(&question, model).context_tokens
    };
    let inside = |provider: &str| TextSource {
        model_dir: Some("modell".into()),
        provider: provider.into(),
        ..server("http://127.0.0.1:9")
    };
    assert_eq!(room(&inside("cpu"), None), 2_048);
    assert_eq!(room(&inside("cpu"), Some(8_192)), 8_192);
    assert_eq!(room(&inside("dml"), None), 4_096);
    // A server names the processor too, and says nothing about its own.
    assert_eq!(room(&server("http://127.0.0.1:9"), None), 4_096);
}
