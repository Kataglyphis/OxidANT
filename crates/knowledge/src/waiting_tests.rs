//! Who waits for whom while a job writes: a person's change goes first, and a long text goes in by pieces.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::files::{Entry, EntryKind, Files};

use crate::read::LAST_WORDS;
use crate::settle_tests::{many_words, wait_until, PASSAGES, PROMISED};
use crate::tests::{bytes_with, Lab};
use crate::{Control, Ended, Knowledge, Limits, Missing, NewSource, Pace, ReadReport};

/// A lab with one long text that waits to be read, and the number of its source.
fn long_text() -> (Lab, u32) {
    let lab = Lab::new();
    lab.write("viel/buch.txt", &many_words(800));
    let id = lab.add();
    lab.look(id);
    (lab, id)
}

/// Reads on a thread of its own while `meanwhile` runs.
fn reading(lab: &Lab, control: &Arc<Control>, meanwhile: impl FnOnce()) -> ReadReport {
    std::thread::scope(|scope| {
        let reading = scope.spawn(|| lab.knowledge.read(control).unwrap());
        meanwhile();
        reading.join().unwrap()
    })
}

#[test]
fn a_change_in_another_program_goes_before_a_batch_of_a_job() {
    let lab = Lab::new();
    let second = Knowledge::open(lab.knowledge.dir()).unwrap();
    assert!(!lab.knowledge.changes.any());
    std::thread::scope(|scope| {
        let change = second.writer();
        wait_until(|| lab.knowledge.changes.any());
        let batch = scope.spawn(|| drop(lab.knowledge.batch_writer()));
        std::thread::sleep(PROMISED);
        assert!(!batch.is_finished(), "the job did not wait");
        drop(change);
        batch.join().unwrap();
    });
    wait_until(|| !lab.knowledge.changes.any());
}

#[test]
fn a_commit_never_brings_the_side_file_home() {
    let lab = Lab::new();
    let length = || fs::metadata(lab.knowledge.index_file()).unwrap().len();
    let before = length();
    let much = "CREATE TABLE much AS WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 3000)
        SELECT randomblob(3000) FROM n";
    lab.knowledge.batch_writer().execute_batch(much).unwrap();
    assert_eq!(length(), before);
    let after_a_batch = || lab.knowledge.move_side_file_after_a_batch(|| false);
    after_a_batch().unwrap();
    assert!(length() > before);
}

#[test]
fn a_change_gets_in_while_a_long_text_goes_in() {
    let (lab, _) = long_text();
    let other = lab.dir().join("zweiter");
    fs::create_dir(&other).unwrap();
    let other = NewSource {
        root: other.to_str().unwrap().into(),
        ..NewSource::default()
    };
    let other = lab.knowledge.put_source(&other).unwrap();
    let mut seen = Vec::new();
    let report = reading(&lab, &Arc::default(), || {
        let start = std::time::Instant::now();
        while lab.count(PASSAGES) == 0 {
            assert!(start.elapsed() < Duration::from_secs(60));
        }
        for i in 0..5 {
            let rename = |source: &mut NewSource| source.name = format!("Ordner {i}");
            lab.knowledge.change_source(other, rename).unwrap();
            seen.push(lab.count(PASSAGES));
        }
    });
    let all = lab.count(PASSAGES);
    assert!(seen[0] < all, "{seen:?} of {all}");
    assert_eq!(report.files, 1);
}

#[test]
fn a_long_text_that_was_cut_is_not_known_and_is_read_anew() {
    let (lab, _) = long_text();
    let control = Arc::<Control>::default();
    let report = reading(&lab, &control, || {
        // Held for longer than a stopped job goes on, so even a fast disk takes in one piece more and not all.
        let begun = || {
            let db = lab.knowledge.writer();
            let passages: i64 = db.query_row(PASSAGES, [], |row| row.get(0)).unwrap();
            if passages > 0 {
                std::thread::sleep(LAST_WORDS * 2);
                control.stop();
            }
            passages > 0
        };
        while !begun() {}
    });
    assert_eq!((report.ended, report.files), (Ended::Stopped, 0));
    let half = lab.count(PASSAGES);
    assert!(lab
        .knowledge
        .find("zebra0000", None)
        .unwrap()
        .places
        .is_empty());
    // The program ends here; the next one finds what is left.
    let lab = lab.reopened();
    assert!(lab.knowledge.is_unsettled().unwrap());
    assert_eq!(lab.read(), 1);
    let whole = lab.count(PASSAGES) - half;
    assert!(half < whole, "{half} of {whole}");
    lab.knowledge.settle(&Control::default()).unwrap();
    assert_eq!(lab.count(PASSAGES), whole);
    assert_eq!(lab.count("SELECT count(*) FROM library_text"), whole);
    assert_eq!(lab.count("SELECT count(*) FROM content WHERE due = 1"), 0);
    assert!(!lab
        .knowledge
        .find("zebra0000", None)
        .unwrap()
        .places
        .is_empty());
}

#[test]
fn a_folder_that_is_taken_out_in_the_middle_of_its_text_leaves_no_word() {
    let (lab, id) = long_text();
    let report = reading(&lab, &Arc::default(), || {
        wait_until(|| lab.count(PASSAGES) > 0);
        lab.knowledge.remove_source(id).unwrap();
    });
    assert_eq!((report.changed, report.files), (vec![id], 0));
    // Nothing went through its files, however many they are.
    assert_eq!(
        lab.count("SELECT count(*) FROM file WHERE state = 'gone'"),
        0
    );
    lab.knowledge.settle(&Control::default()).unwrap();
    assert_eq!(lab.count("SELECT count(*) FROM file"), 0);
    assert_eq!(bytes_with(lab.knowledge.dir(), "zebra"), 0);
}

/// One folder with so many files, which nobody can open.
struct Crowd(AtomicUsize);

impl Files for Crowd {
    fn list(&self, _: &Path) -> io::Result<Vec<Entry>> {
        let entry = |i| Entry {
            name: OsString::from(format!("Rechnung {i}.pdf")),
            kind: EntryKind::File,
            size: 1_000,
            mtime_ns: 1_700_000_000_000_000_000,
        };
        Ok((0..self.0.load(Ordering::SeqCst)).map(entry).collect())
    }

    fn open(&self, _: &Path) -> io::Result<Box<dyn Read + Send>> {
        Err(io::ErrorKind::NotFound.into())
    }
}

#[test]
fn a_change_gets_in_while_one_large_folder_is_counted() {
    const FILES: i64 = 6_000;
    let dir = tempfile::tempdir().unwrap();
    let crowd = Arc::new(Crowd(AtomicUsize::new(FILES as usize)));
    let (limits, pace) = (Limits::default(), Pace::default());
    let knowledge =
        Knowledge::open_with(&dir.path().join("index"), crowd.clone(), limits, pace).unwrap();
    let source = NewSource {
        root: dir.path().join("viele").to_str().unwrap().into(),
        ..NewSource::default()
    };
    let id = knowledge.put_source(&source).unwrap();
    // Whether others see the look before it is through.
    let is_seen_in_the_middle = |sql: &str| {
        std::thread::scope(|scope| {
            let look = || knowledge.look(id, Missing::Forget, &Control::default());
            let (look, db) = (scope.spawn(look), knowledge.reader().unwrap());
            let mut is_seen = false;
            while !look.is_finished() {
                let count: i64 = db.query_row(sql, [], |row| row.get(0)).unwrap();
                is_seen |= (1..FILES - 1).contains(&count);
            }
            look.join().unwrap().unwrap();
            is_seen
        })
    };
    assert!(is_seen_in_the_middle("SELECT count(*) FROM file"));
    crowd.0.store(1, Ordering::SeqCst);
    let gone = "SELECT count(*) FROM file WHERE state = 'gone'";
    assert!(is_seen_in_the_middle(gone));
}
