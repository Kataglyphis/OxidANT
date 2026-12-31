//! How long others wait while a large text is erased, and what a stop, an end of the program or a reader leaves for later.

use std::fs;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::tests::{bytes_with, Lab};
use crate::{Control, Knowledge, KnowledgeError, Missing, NewSource, SettleReport};

/// What a person is promised who changes the index while something is erased.
pub(crate) const PROMISED: Duration = Duration::from_millis(500);
/// So often something is changed. A machine that builds something beside the tests stretches some of the waits; an erasing that
/// stood in the way would stretch most of them to seconds.
const CHANGES: usize = 20;
/// One stop on such a machine.
const AT_ONCE: Duration = Duration::from_secs(2);
/// No wait here is longer, however busy the machine is.
const BOUND: Duration = Duration::from_secs(60);
/// Microseconds that the disk takes for a hundred instructions: one step then takes seconds.
const SLOW: u64 = 5_000;
pub(crate) const PASSAGES: &str = "SELECT count(*) FROM passage";

/// A text of `passages` whole passages in which hardly a word comes twice, for each word costs the erasing time.
pub(crate) fn many_words(passages: usize) -> String {
    let words = (0..passages * 240).map(|i| format!("zebra{:04x}", i * 7_919 % 65_536));
    words.collect::<Vec<_>>().join(" ")
}

/// A lab whose folder `viel` was read and then left out, so that `passages` wait for the erasing.
fn left_out(passages: usize) -> Lab {
    let lab = Lab::new();
    lab.write("viel/buch.txt", &many_words(passages));
    lab.write("bleibt.txt", "Dieser Text bleibt.");
    let id = lab.add();
    lab.look(id);
    lab.read();
    assert!(lab.count(PASSAGES) > passages as i64 / 2);
    let source = NewSource {
        id: Some(id),
        skip: vec!["viel".into()],
        ..lab.source()
    };
    lab.knowledge.put_source(&source).unwrap();
    lab
}

fn slow_disk(lab: &Lab, micros: u64) {
    lab.knowledge.slow_disk.store(micros, Ordering::SeqCst);
}

type Settling = (Arc<Control>, JoinHandle<SettleReport>);

/// Erases on a thread of its own; it is at work when this returns.
fn settling(lab: &Lab) -> Settling {
    let (knowledge, control) = (lab.knowledge.clone(), Arc::<Control>::default());
    let stop = control.clone();
    let erasing = std::thread::spawn(move || loop {
        match knowledge.settle(&stop) {
            // The look below takes the lock itself for a moment.
            Err(KnowledgeError::IndexBusy) => {}
            report => return report.unwrap(),
        }
    });
    wait_until(|| lab.knowledge.job().is_err());
    (control, erasing)
}

pub(crate) fn wait_until(is_so: impl Fn() -> bool) {
    let start = Instant::now();
    while !is_so() {
        assert!(start.elapsed() < BOUND, "it never came to that");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// How long each of many changes takes, the shortest first. In between the erasing gets its turns.
fn waits(mut change: impl FnMut(usize)) -> Vec<Duration> {
    let mut waits: Vec<Duration> = (0..CHANGES)
        .map(|i| {
            std::thread::sleep(Duration::from_millis(37 * (i as u64 % 9)));
            let start = Instant::now();
            change(i);
            start.elapsed()
        })
        .collect();
    println!("{waits:?}");
    waits.sort();
    waits
}

/// No word of what was left out stands in a file of the index.
fn is_erased(index: &Path) -> bool {
    bytes_with(index, "zebra") == 0
}

#[test]
fn whoever_changes_the_index_waits_for_no_erasing_even_on_a_slow_disk() {
    let lab = left_out(40);
    let other = lab.dir().join("zweiter");
    fs::create_dir(&other).unwrap();
    slow_disk(&lab, SLOW);
    let (_, erasing) = settling(&lab);
    let mut added = None;
    let waits = waits(|i| match added.take() {
        None => {
            let source = NewSource {
                root: other.to_str().unwrap().into(),
                name: i.to_string(),
                ..NewSource::default()
            };
            added = Some(lab.knowledge.put_source(&source).unwrap());
        }
        Some(id) if i % 4 == 1 => {
            let approve = |source: &mut NewSource| source.approved = true;
            lab.knowledge.change_source(id, approve).unwrap();
            added = Some(id);
        }
        Some(id) => lab.knowledge.remove_source(id).unwrap(),
    });
    assert!(!erasing.is_finished(), "there was nothing to wait for");
    assert!(waits[CHANGES / 2] < PROMISED, "{waits:?}");
    slow_disk(&lab, 0);
    assert!(erasing.join().unwrap().side_file_emptied);
    lab.knowledge.settle(&Control::default()).unwrap();
    assert!(is_erased(lab.knowledge.dir()));
    assert_eq!(lab.count(PASSAGES), 1);
}

#[test]
fn another_program_gets_in_between_two_turns() {
    let lab = left_out(1_500);
    let second = Knowledge::open(lab.knowledge.dir()).unwrap();
    let id = second.sources().unwrap()[0].id;
    let (control, erasing) = settling(&lab);
    let waits = waits(|i| {
        let rename = |source: &mut NewSource| source.name = i.to_string();
        second.change_source(id, rename).unwrap();
    });
    assert!(!erasing.is_finished(), "there was nothing to wait for");
    assert!(waits[CHANGES / 2] < PROMISED, "{waits:?}");
    control.stop();
    erasing.join().unwrap();
}

#[test]
fn a_stop_in_the_middle_of_a_text_ends_an_erasing_at_once_and_the_next_one_goes_on() {
    let lab = left_out(40);
    let all = lab.count(PASSAGES);
    slow_disk(&lab, SLOW / 10);
    let (control, erasing) = settling(&lab);
    wait_until(|| lab.count(PASSAGES) < all);
    slow_disk(&lab, SLOW);
    std::thread::sleep(PROMISED);
    let start = Instant::now();
    control.stop();
    let report = erasing.join().unwrap();
    let waited = start.elapsed();
    println!("{waited:?}");
    assert!(waited < AT_ONCE, "{waited:?}");
    assert_eq!((report.texts_erased, report.side_file_emptied), (0, false));
    let left = lab.count(PASSAGES);
    assert!((2..all).contains(&left), "{left} of {all}");
    // The next start of the program finds the rest.
    let lab = lab.reopened();
    assert!(lab.knowledge.is_unsettled().unwrap());
    let report = lab.knowledge.settle(&Control::default()).unwrap();
    assert_eq!((report.texts_erased, report.side_file_emptied), (1, true));
    assert!(!lab.knowledge.is_unsettled().unwrap());
    assert!(is_erased(lab.knowledge.dir()));
}

#[test]
fn a_file_that_comes_back_while_its_text_is_erased_is_read_anew() {
    let lab = left_out(40);
    let all = lab.count(PASSAGES);
    slow_disk(&lab, SLOW / 10);
    let (control, erasing) = settling(&lab);
    wait_until(|| lab.count(PASSAGES) < all);
    control.stop();
    erasing.join().unwrap();
    slow_disk(&lab, 0);
    let id = lab.knowledge.sources().unwrap()[0].id;
    let show_all = |source: &mut NewSource| source.skip.clear();
    lab.knowledge.change_source(id, show_all).unwrap();
    let looked = lab.knowledge.look(id, Missing::Ask, &Control::default());
    assert_eq!(looked.unwrap().new, 1);
    assert_eq!(lab.read(), 1);
    lab.knowledge.settle(&Control::default()).unwrap();
    assert_eq!(lab.count(PASSAGES), all);
    assert_eq!(lab.count("SELECT count(*) FROM paper_text"), all);
}

#[test]
fn an_erasing_stands_aside_for_an_answer() {
    let lab = left_out(200);
    let answer = lab.knowledge.stand_aside();
    let before = lab.count(PASSAGES);
    let (_, erasing) = settling(&lab);
    std::thread::sleep(PROMISED);
    assert_eq!(lab.count(PASSAGES), before);
    drop(answer);
    assert_eq!(erasing.join().unwrap().texts_erased, 1);
    assert!(is_erased(lab.knowledge.dir()));
}

#[test]
fn a_walk_tells_its_count_before_anything_is_erased() {
    let lab = left_out(4);
    let id = lab.knowledge.sources().unwrap()[0].id;
    let report = lab.knowledge.look(id, Missing::Ask, &Control::default());
    assert_eq!(report.unwrap().files, 1);
    assert!(lab.knowledge.is_unsettled().unwrap());
    assert!(!is_erased(lab.knowledge.dir()));
    lab.knowledge.settle(&Control::default()).unwrap();
    assert!(is_erased(lab.knowledge.dir()));
}

#[test]
fn words_in_the_side_file_are_left_for_later_and_not_forgotten() {
    let lab = left_out(4);
    let mut reader = lab.knowledge.reader().unwrap();
    let view = reader.transaction().unwrap();
    let texts = |db: &rusqlite::Connection| {
        db.query_row("SELECT count(*) FROM content", [], |row| {
            row.get::<_, i64>(0)
        })
    };
    assert_eq!(texts(&view), Ok(2));
    let report = lab.knowledge.settle(&Control::default()).unwrap();
    assert_eq!((report.texts_erased, report.side_file_emptied), (1, false));
    assert!(lab.knowledge.is_unsettled().unwrap());
    assert!(!is_erased(lab.knowledge.dir()));
    drop(view);
    let report = lab.knowledge.settle(&Control::default()).unwrap();
    assert!(report.side_file_emptied);
    assert!(!lab.knowledge.is_unsettled().unwrap());
    assert!(is_erased(lab.knowledge.dir()));
    assert_eq!(lab.count("SELECT count(*) FROM source"), 1);
}

/// A lab that has read `files` long texts, each with words of its own.
fn many_texts(files: usize) -> (Lab, u32) {
    let lab = Lab::new();
    for file in 0..files {
        let text = many_words(60).replace("zebra", &format!("zebra{file}"));
        lab.write(&format!("viel/{file}.txt"), &text);
    }
    let id = lab.add();
    lab.look(id);
    lab.read();
    (lab, id)
}

#[test]
fn a_stop_ends_an_erasing_at_once_however_much_there_is_to_look_at() {
    let lab = Lab::new();
    for i in 0..100 {
        let folder = lab.dir().join(format!("ordner{i}"));
        fs::create_dir(&folder).unwrap();
        let source = NewSource {
            root: folder.to_str().unwrap().into(),
            ..NewSource::default()
        };
        let id = lab.knowledge.put_source(&source).unwrap();
        lab.knowledge.remove_source(id).unwrap();
    }
    let control = Control::default();
    control.stop();
    let start = Instant::now();
    lab.knowledge.settle(&control).unwrap();
    let waited = start.elapsed();
    assert!(waited < AT_ONCE, "{waited:?}");
    assert!(lab.knowledge.is_unsettled().unwrap());
}

#[test]
fn an_erasing_gives_the_space_back() {
    let (lab, id) = many_texts(12);
    let index = lab.knowledge.index_file();
    let length = || fs::metadata(&index).unwrap().len();
    lab.knowledge.settle(&Control::default()).unwrap();
    let before = length();
    lab.knowledge.remove_source(id).unwrap();
    lab.knowledge.settle(&Control::default()).unwrap();
    // The word list keeps its emptied pages until it is put together the next time.
    assert!(length() * 2 < before, "{} of {before}", length());
}

#[test]
fn no_word_stays_in_a_word_list_that_was_half_put_together() {
    let (lab, id) = many_texts(5);
    let put_together = "SELECT count(*) FROM library_text_idx i
        LEFT JOIN library_text_data d ON d.id = (i.segid << 37) + (i.pgno >> 1) WHERE d.id IS NULL";
    // A second piece of the list and a merge of all pieces by one page: it stops half way at any load.
    lab.write("viel/5.txt", &many_words(60));
    lab.look(id);
    lab.read();
    let one_page = "INSERT INTO library_text(library_text, rank) VALUES('merge', -1)";
    lab.knowledge.writer().execute(one_page, []).unwrap();
    assert!(lab.count(put_together) > 0, "no merge is under way");
    lab.knowledge.remove_source(id).unwrap();
    let report = lab.knowledge.settle(&Control::default()).unwrap();
    assert!(report.side_file_emptied);
    assert!(is_erased(lab.knowledge.dir()));
}

/// `cargo test --release -p kataglyphis_knowledge --lib -- --ignored --nocapture what_an_erasing_costs`
#[test]
#[ignore = "a measurement of minutes"]
fn what_an_erasing_costs() {
    let (lab, id) = many_texts(100);
    let passages = lab.count(PASSAGES);
    lab.knowledge.remove_source(id).unwrap();
    let start = Instant::now();
    let report = lab.knowledge.settle(&Control::default()).unwrap();
    println!("{passages} passages in {:?}: {report:?}", start.elapsed());
    assert!(is_erased(lab.knowledge.dir()));
}
