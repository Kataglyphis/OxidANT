//! A reading against files that hang, crash, vanish or are still being written.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tempfile::TempDir;

use crate::extract::extract;
use crate::files::{Disk, Entry, Files};
use crate::{
    Control, Ended, Knowledge, Limits, Missing, NewSource, Pace, Parse, ReadReport, State,
};

/// The real folders with the faults of a network share.
#[derive(Default)]
struct Share {
    opened: Mutex<Vec<String>>,
    /// Everything below this folder is gone, after this many more files.
    cut: Mutex<Option<(PathBuf, usize)>>,
    denied: AtomicBool,
    /// Bytes stop coming for files whose name holds this word, until `released`.
    stalls: Mutex<Option<&'static str>>,
    released: Arc<AtomicBool>,
}

struct Stalled(Arc<AtomicBool>);

impl Read for Stalled {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        wait_for(&self.0);
        Err(io::ErrorKind::TimedOut.into())
    }
}

fn wait_for(flag: &AtomicBool) {
    let start = Instant::now();
    while !flag.load(Ordering::SeqCst) && start.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(5));
    }
}

impl Files for Share {
    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>> {
        match &*self.cut.lock().unwrap() {
            Some((gone, 0)) if folder.starts_with(gone) => Err(io::ErrorKind::NotFound.into()),
            _ => Disk.list(folder),
        }
    }

    fn open(&self, file: &Path) -> io::Result<Box<dyn Read + Send>> {
        if let Some((gone, left)) = &mut *self.cut.lock().unwrap() {
            if file.starts_with(&*gone) {
                if *left == 0 {
                    return Err(io::ErrorKind::NotFound.into());
                }
                *left -= 1;
            }
        }
        if self.denied.load(Ordering::SeqCst) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let name = file.file_name().unwrap().to_str().unwrap().to_string();
        let stalls = self
            .stalls
            .lock()
            .unwrap()
            .is_some_and(|word| name.contains(word));
        self.opened.lock().unwrap().push(name);
        if stalls {
            return Ok(Box::new(Stalled(self.released.clone())));
        }
        Disk.open(file)
    }
}

struct Lab {
    knowledge: Knowledge,
    share: Arc<Share>,
    dir: TempDir,
}

/// Limits no busy build machine reaches, for the tests in which nothing hangs.
fn patient() -> Pace {
    Pace {
        workers: 1,
        page_limit: Duration::from_secs(60),
        network_limit: Duration::from_secs(60),
        stuck_limit: 3,
        settle_time: Duration::ZERO,
        ..Pace::default()
    }
}

const GIVEN_UP_AFTER: Duration = Duration::from_secs(3);
const LONGER: Duration = Duration::from_secs(4);

/// For the tests that wait until a file is given up. Only its parsing: a busy disk may hold up any file.
fn quick() -> Pace {
    Pace {
        page_limit: GIVEN_UP_AFTER,
        ..patient()
    }
}

impl Lab {
    fn new(pace: Pace) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let share = Arc::new(Share::default());
        let limits = Limits::default();
        let index = dir.path().join("index");
        let knowledge = Knowledge::open_with(&index, share.clone(), limits, pace).unwrap();
        Self {
            knowledge,
            share,
            dir,
        }
    }

    fn parsed_by(
        mut self,
        parse: impl Fn(&str, Vec<u8>, &dyn Fn()) -> crate::Reading + Send + Sync + 'static,
    ) -> Self {
        let parse: Arc<Parse> = Arc::new(parse);
        self.knowledge.parse = parse;
        self
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Files whose dates fall in the order given, the first being the newest.
    fn write_all(&self, paths: &[&str]) {
        for (age, path) in paths.iter().enumerate() {
            self.write(path, &format!("Text von {path}"));
            let file = fs::File::options()
                .write(true)
                .open(self.dir.path().join(path))
                .unwrap();
            let date =
                std::time::SystemTime::now() - Duration::from_secs(1_000 + age as u64 * 1_000);
            file.set_modified(date).unwrap();
        }
    }

    fn add(&self, folder: &str) -> u32 {
        self.add_as(NewSource {
            root: self.dir.path().join(folder).to_str().unwrap().into(),
            approved: true,
            ..NewSource::default()
        })
    }

    fn add_as(&self, source: NewSource) -> u32 {
        let id = self.knowledge.put_source(&source).unwrap();
        self.knowledge
            .look(id, Missing::Ask, &Control::default())
            .unwrap();
        id
    }

    fn read(&self) -> ReadReport {
        self.knowledge.read(&Arc::default()).unwrap()
    }

    fn states(&self) -> BTreeMap<State, u64> {
        let mut states = BTreeMap::new();
        for source in self.knowledge.status().unwrap() {
            for count in source.counts {
                *states.entry(count.state).or_default() += count.files;
            }
        }
        states
    }

    fn in_progress(&self) -> String {
        fs::read_to_string(self.dir.path().join("index/in_progress")).unwrap()
    }

    fn id_of(&self, path: &str) -> i64 {
        let db = self.knowledge.writer();
        db.query_row("SELECT id FROM file WHERE path = ?1", [path], |row| {
            row.get(0)
        })
        .unwrap()
    }
}

impl Drop for Lab {
    // Hanging threads end with their test.
    fn drop(&mut self) {
        self.share.released.store(true, Ordering::SeqCst);
    }
}

#[test]
fn nothing_is_read_before_it_is_approved() {
    let lab = Lab::new(patient());
    lab.write_all(&["a/x.txt"]);
    let id = lab.add_as(NewSource {
        root: lab.dir.path().join("a").to_str().unwrap().into(),
        ..NewSource::default()
    });
    assert_eq!(lab.read(), ReadReport::default());
    assert!(lab.share.opened.lock().unwrap().is_empty());
    let approved = NewSource {
        id: Some(id),
        root: lab.dir.path().join("a").to_str().unwrap().into(),
        approved: true,
        ..NewSource::default()
    };
    lab.knowledge.put_source(&approved).unwrap();
    assert_eq!(lab.read().files, 1);
}

#[test]
fn papers_of_every_source_come_before_books_and_mass_folders() {
    let lab = Lab::new(patient());
    lab.write_all(&["a/massen/m1.txt", "a/alt.txt", "b/neu.txt", "b/uralt.txt"]);
    lab.write("a/bild.jpg", "kein Text");
    lab.write("b/buch.txt", &"x ".repeat(3 << 20));
    let root = lab.dir.path().join("a");
    lab.add_as(NewSource {
        root: root.to_str().unwrap().into(),
        apart: vec!["massen".into()],
        approved: true,
        ..NewSource::default()
    });
    lab.add("b");
    let report = lab.read();
    assert_eq!(
        (report.files, report.errors, report.ended),
        (5, 0, Ended::Done)
    );
    let opened = lab.share.opened.lock().unwrap().clone();
    assert_eq!(
        opened,
        ["alt.txt", "neu.txt", "uralt.txt", "buch.txt", "m1.txt"]
    );
}

#[test]
fn one_content_is_parsed_once() {
    let parsed = Arc::new(AtomicUsize::new(0));
    let count = parsed.clone();
    let lab = Lab::new(patient()).parsed_by(move |name, bytes, done| {
        count.fetch_add(1, Ordering::SeqCst);
        extract(name, bytes, done)
    });
    lab.write("a/x.txt", "Rechnung");
    lab.add("a");
    lab.read();
    lab.write("b/y.txt", "Rechnung");
    lab.add("b");
    let report = lab.read();
    assert_eq!((report.files, report.known), (1, 1));
    assert_eq!(parsed.load(Ordering::SeqCst), 1);
}

#[test]
fn a_panicking_reader_becomes_an_error_and_the_next_file_is_read() {
    let lab = Lab::new(patient()).parsed_by(|name, bytes, done| {
        assert!(!name.contains("boese"), "a parser fell over");
        extract(name, bytes, done)
    });
    lab.write_all(&["a/boese.txt", "a/gut.txt"]);
    let id = lab.add("a");
    let report = lab.read();
    assert_eq!((report.files, report.errors), (2, 1));
    assert_eq!(
        lab.states(),
        BTreeMap::from([(State::Read, 1), (State::Error, 1)])
    );
    let problems = lab.knowledge.problems(id).unwrap();
    assert_eq!(
        problems,
        BTreeMap::from([("the reader panicked".into(), 1)])
    );
    assert_eq!(lab.read().files, 0, "an error is not read again");
}

/// A parser that hangs on names holding `haengt` until the test ends.
fn hanging(lab: Lab) -> Lab {
    let released = lab.share.released.clone();
    lab.parsed_by(move |name, bytes, done| {
        if name.contains("haengt") {
            wait_for(&released);
        }
        extract(name, bytes, done)
    })
}

#[test]
fn a_hanging_file_costs_only_itself() {
    let lab = hanging(Lab::new(quick()));
    lab.write_all(&["a/haengt.txt", "a/b.txt", "a/c.txt"]);
    let id = lab.add("a");
    let report = lab.read();
    assert_eq!(
        (report.ended, report.files, report.errors),
        (Ended::Done, 3, 1)
    );
    assert_eq!(
        lab.knowledge.problems(id).unwrap(),
        BTreeMap::from([("too_slow".into(), 1)])
    );
    assert_eq!(lab.in_progress(), "");
}

#[test]
fn a_slow_file_gets_a_second_try_alone() {
    let tries = Arc::new(AtomicUsize::new(0));
    let count = tries.clone();
    let lab = Lab::new(quick()).parsed_by(move |name, bytes, done| {
        match name {
            "langsam.txt" if count.fetch_add(1, Ordering::SeqCst) == 0 => {
                std::thread::sleep(LONGER);
            }
            // Long, but every page shows that it moves; meanwhile the first try comes to its end.
            "lang.txt" => (0..15).for_each(|_| {
                std::thread::sleep(GIVEN_UP_AFTER / 10);
                done();
            }),
            _ => {}
        }
        extract(name, bytes, done)
    });
    lab.write_all(&["a/langsam.txt", "a/lang.txt"]);
    lab.add("a");
    let report = lab.read();
    assert_eq!(
        (report.files, report.errors, report.ended),
        (2, 0, Ended::Done)
    );
    assert_eq!(tries.load(Ordering::SeqCst), 2);
}

#[test]
fn many_hanging_files_end_the_reading_and_blame_nobody_else() {
    let lab = hanging(Lab::new(quick()));
    lab.write_all(&[
        "a/gut.txt",
        "a/haengt1.txt",
        "a/haengt2.txt",
        "a/haengt3.txt",
        "a/spaet.txt",
    ]);
    lab.add("a");
    let report = lab.read();
    assert_eq!(
        (report.ended, report.files, report.errors),
        (Ended::Stuck, 1, 0)
    );
    assert_eq!(
        lab.states(),
        BTreeMap::from([(State::Read, 1), (State::Waiting, 4)])
    );
    assert_eq!(lab.in_progress(), "");
}

#[test]
fn a_file_being_read_is_named_until_its_text_is_safe() {
    let seen = Arc::new(Mutex::new(String::new()));
    let note = seen.clone();
    let path = Arc::new(Mutex::new(PathBuf::new()));
    let marks = path.clone();
    let lab = Lab::new(patient()).parsed_by(move |name, bytes, done| {
        *note.lock().unwrap() = fs::read_to_string(&*marks.lock().unwrap()).unwrap();
        extract(name, bytes, done)
    });
    *path.lock().unwrap() = lab.dir.path().join("index/in_progress");
    lab.write_all(&["a/x.txt"]);
    lab.add("a");
    lab.read();
    assert_eq!(*seen.lock().unwrap(), format!("{}\n", lab.id_of("x.txt")));
    assert_eq!(lab.in_progress(), "");
}

#[test]
fn a_shorter_list_of_open_files_names_none_of_the_longer_one() {
    let lab = Lab::new(patient());
    let left = || -> Vec<i64> {
        let text = fs::read_to_string(lab.dir.path().join("index/in_progress")).unwrap();
        text.lines().filter_map(|line| line.parse().ok()).collect()
    };
    let mut marks = lab.knowledge.count_crashes().unwrap();
    for id in [123_456, 7, 98_765] {
        marks.add(id).unwrap();
    }
    assert_eq!(left(), [123_456, 7, 98_765]);
    marks.remove(&[123_456, 98_765]).unwrap();
    assert_eq!(left(), [7]);
    marks.add(12).unwrap();
    assert_eq!(left(), [7, 12]);
    marks.remove(&[7, 12]).unwrap();
    assert_eq!(lab.in_progress(), "");
}

#[test]
fn a_file_that_kills_the_program_is_given_up_and_its_neighbours_are_not() {
    let lab = Lab::new(patient());
    lab.write_all(&["a/killer.txt", "a/nachbar.txt"]);
    let id = lab.add("a");
    let crash = |names: &[&str]| {
        let lines: String = names
            .iter()
            .map(|name| format!("{}\n", lab.id_of(name)))
            .collect();
        fs::write(lab.dir.path().join("index/in_progress"), lines).unwrap();
        drop(lab.knowledge.count_crashes().unwrap());
    };
    // Both were open the first time; the second time each was read alone.
    crash(&["killer.txt", "nachbar.txt"]);
    crash(&["killer.txt"]);
    assert_eq!(lab.states(), BTreeMap::from([(State::Waiting, 2)]));
    crash(&["killer.txt"]);
    assert_eq!(
        lab.knowledge.problems(id).unwrap(),
        BTreeMap::from([("crashed".into(), 1)])
    );
    let report = lab.read();
    assert_eq!((report.files, report.errors), (1, 0));
    let attempts = "SELECT attempts FROM file WHERE path = 'nachbar.txt'";
    let attempts: i64 = lab
        .knowledge
        .writer()
        .query_row(attempts, [], |row| row.get(0))
        .unwrap();
    assert_eq!(attempts, 0);
}

#[test]
fn stopping_keeps_what_was_read_and_marks_nothing() {
    let control = Arc::new(Control::default());
    let stop = control.clone();
    let lab = Lab::new(patient()).parsed_by(move |name, bytes, done| {
        if name == "b.txt" {
            stop.stop();
            std::thread::sleep(Duration::from_millis(200));
        }
        extract(name, bytes, done)
    });
    lab.write_all(&["a/a.txt", "a/b.txt", "a/c.txt"]);
    lab.add("a");
    let report = lab.knowledge.read(&control).unwrap();
    assert_eq!((report.ended, report.files), (Ended::Stopped, 1));
    assert_eq!(
        lab.states(),
        BTreeMap::from([(State::Read, 1), (State::Waiting, 2)])
    );
    assert_eq!(lab.in_progress(), "");
}

#[test]
fn a_pause_finishes_what_is_open_and_owes_nothing_if_the_program_ends_in_it() {
    let control = Arc::new(Control::default());
    let pause = control.clone();
    let lab = Lab::new(patient()).parsed_by(move |name, bytes, done| {
        if name == "a.txt" {
            pause.pause(true);
        }
        extract(name, bytes, done)
    });
    lab.write_all(&["a/a.txt", "a/b.txt", "a/c.txt"]);
    lab.add("a");
    std::thread::scope(|scope| {
        let reading = scope.spawn(|| lab.knowledge.read(&control).unwrap());
        let start = Instant::now();
        // Long before the next batch is due.
        while control.seen() == 0 && start.elapsed() < Duration::from_secs(4) {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(300));
        let (states, in_progress) = (lab.states(), lab.in_progress());
        // Before the assertions, for the scope waits for the reading.
        control.pause(false);
        let report = reading.join().unwrap();
        let paused = [(State::Waiting, 2), (State::Read, 1)];
        assert_eq!(states, BTreeMap::from(paused));
        assert_eq!(in_progress, "");
        assert_eq!((report.ended, report.files), (Ended::Done, 3));
    });
}

#[test]
fn a_paused_reading_can_be_stopped() {
    let control = Arc::new(Control::default());
    control.pause(true);
    let lab = Lab::new(patient());
    lab.write_all(&["a/a.txt"]);
    lab.add("a");
    std::thread::scope(|scope| {
        let reading = scope.spawn(|| lab.knowledge.read(&control).unwrap());
        std::thread::sleep(Duration::from_millis(100));
        control.stop();
        assert_eq!(reading.join().unwrap().ended, Ended::Stopped);
    });
    assert_eq!(lab.states(), BTreeMap::from([(State::Waiting, 1)]));
}

#[test]
fn a_share_that_vanishes_leaves_the_rest_waiting_and_the_other_source_goes_on() {
    let lab = Lab::new(patient());
    let names: Vec<String> = (0..12).map(|i| format!("a/{i}.txt")).collect();
    lab.write_all(&names.iter().map(String::as_str).collect::<Vec<_>>());
    lab.write("b/bleibt.txt", "Brief");
    let id = lab.add("a");
    lab.add("b");
    *lab.share.cut.lock().unwrap() = Some((lab.dir.path().join("a"), 4));
    let report = lab.read();
    assert_eq!(
        (report.files, report.errors, report.left_waiting),
        (5, 0, 8)
    );
    assert_eq!(
        (report.unreachable.as_slice(), report.ended),
        (&[id][..], Ended::Done)
    );
    *lab.share.cut.lock().unwrap() = None;
    assert_eq!(lab.read().files, 8);
    assert_eq!(lab.states(), BTreeMap::from([(State::Read, 13)]));
}

#[test]
fn bytes_that_stop_coming_leave_the_file_waiting() {
    let lab = Lab::new(Pace {
        network_limit: GIVEN_UP_AFTER,
        ..patient()
    });
    lab.write_all(&["a/stockt.txt", "a/gut.txt"]);
    lab.add("a");
    *lab.share.stalls.lock().unwrap() = Some("stockt");
    let report = lab.read();
    assert_eq!(
        (report.files, report.errors, report.left_waiting),
        (1, 0, 1)
    );
    *lab.share.stalls.lock().unwrap() = None;
    assert_eq!(lab.read().files, 1);
}

#[test]
fn a_denied_file_is_tried_again_the_next_time() {
    let lab = Lab::new(patient());
    lab.write_all(&["a/x.txt"]);
    let id = lab.add("a");
    lab.share.denied.store(true, Ordering::SeqCst);
    assert_eq!(lab.read().errors, 1);
    assert_eq!(
        lab.knowledge.problems(id).unwrap(),
        BTreeMap::from([("denied".into(), 1)])
    );
    lab.share.denied.store(false, Ordering::SeqCst);
    let report = lab.read();
    assert_eq!((report.files, report.errors), (1, 0));
}

#[test]
fn a_file_still_being_written_waits() {
    let lab = Lab::new(Pace {
        settle_time: Duration::from_secs(500),
        ..patient()
    });
    lab.write_all(&["a/fertig.txt"]);
    lab.write("a/laedt.txt", "halb");
    lab.write("a/zukunft.txt", "falsche Uhr");
    let future = fs::File::options()
        .write(true)
        .open(lab.dir.path().join("a/zukunft.txt"));
    let date = std::time::SystemTime::now() + Duration::from_secs(90_000);
    future.unwrap().set_modified(date).unwrap();
    lab.add("a");
    let report = lab.read();
    assert_eq!((report.files, report.left_waiting), (2, 1));
    assert!(!lab
        .share
        .opened
        .lock()
        .unwrap()
        .contains(&"laedt.txt".to_string()));
}

#[test]
fn a_file_that_grew_since_the_walk_waits_for_the_next_one() {
    let lab = Lab::new(patient());
    lab.write_all(&["a/x.txt"]);
    let id = lab.add("a");
    lab.write("a/x.txt", "ein ganz anderer, viel laengerer Text");
    let report = lab.read();
    assert_eq!(
        (report.files, report.errors, report.left_waiting),
        (0, 0, 1)
    );
    lab.knowledge
        .look(id, Missing::Ask, &Control::default())
        .unwrap();
    assert_eq!(lab.read().files, 1);
}

#[test]
fn reading_waits_while_an_answer_runs_and_does_not_count_as_hanging() {
    let control = Arc::new(Control::default());
    let lab = Lab::new(quick());
    lab.write_all(&["a/x.txt"]);
    lab.add("a");
    let answer = lab.knowledge.answers.begin();
    std::thread::scope(|scope| {
        let reading = scope.spawn(|| lab.knowledge.read(&control).unwrap());
        std::thread::sleep(LONGER);
        assert!(lab.share.opened.lock().unwrap().is_empty());
        drop(answer);
        let report = reading.join().unwrap();
        assert_eq!((report.files, report.errors), (1, 0));
    });
}

#[test]
fn an_answer_in_the_middle_of_a_file_is_no_hanging_either() {
    let control = Arc::new(Control::default());
    let (begun, asked) = (
        Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
    );
    let (say, wait) = (begun.clone(), asked.clone());
    let lab = Lab::new(quick()).parsed_by(move |name, bytes, done| {
        say.store(true, Ordering::SeqCst);
        wait_for(&wait);
        done();
        extract(name, bytes, done)
    });
    lab.write_all(&["a/x.txt"]);
    lab.add("a");
    std::thread::scope(|scope| {
        let reading = scope.spawn(|| lab.knowledge.read(&control).unwrap());
        wait_for(&begun);
        let answer = lab.knowledge.answers.begin();
        asked.store(true, Ordering::SeqCst);
        std::thread::sleep(LONGER);
        drop(answer);
        let report = reading.join().unwrap();
        assert_eq!((report.files, report.errors), (1, 0));
    });
}

#[test]
fn a_source_changed_while_it_is_read_takes_nothing_more_in() {
    let (begun, changed) = (
        Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
    );
    let (say, wait) = (begun.clone(), changed.clone());
    let lab = Lab::new(patient()).parsed_by(move |name, bytes, done| {
        say.store(true, Ordering::SeqCst);
        wait_for(&wait);
        extract(name, bytes, done)
    });
    lab.write_all(&["a/privat/x.txt"]);
    let id = lab.add("a");
    std::thread::scope(|scope| {
        let reading = scope.spawn(|| lab.read());
        wait_for(&begun);
        let source = NewSource {
            id: Some(id),
            root: lab.dir.path().join("a").to_str().unwrap().into(),
            skip: vec!["privat".into()],
            approved: true,
            ..NewSource::default()
        };
        lab.knowledge.put_source(&source).unwrap();
        changed.store(true, Ordering::SeqCst);
        let report = reading.join().unwrap();
        assert_eq!((report.files, report.changed.as_slice()), (0, &[id][..]));
    });
    let texts = "SELECT count(*) FROM content";
    let texts: i64 = lab
        .knowledge
        .writer()
        .query_row(texts, [], |row| row.get(0))
        .unwrap();
    assert_eq!(texts, 0);
}
