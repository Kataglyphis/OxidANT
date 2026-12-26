//! The detector on the labelled photos of resources/frames: how many cats it finds, and how many it sees where none is.

mod common;

use std::path::{Path, PathBuf};

use common::{model, CAT};
use kataglyphis_core::detection::Detection;
use kataglyphis_inference::person_detection::PersonDetector;

/// The service's lowest useful score; both budgets are counted at it.
const SCORE: f32 = 0.25;
/// COCO's usual overlap for "the same object".
const OVERLAP: f32 = 0.5;
/// DEIM-D-FINE-N found 30 of the 47 cats on both backends (2026-12-26); one less is another CPU's rounding of a 0.29 score.
const LEAST_FOUND: usize = 29;
/// It drew 16 false cat boxes there, 9 of them on foxes, a dog, a squirrel and a raccoon; one more is rounding too.
const MOST_FALSE: usize = 17;

type Box4 = [f32; 4];

struct Frame {
    file: String,
    cats: Vec<Box4>,
}

#[derive(Debug, Default, PartialEq)]
struct Tally {
    labelled: usize,
    found: usize,
    false_boxes: usize,
}

fn frames_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/frames")
}

/// Whether the lock names an archive; until the set is published it names none.
fn is_published(lock: &str) -> bool {
    lock.lines()
        .any(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
}

/// The unpacked set; `None` skips, unless it is published and CI demands it.
fn frame_set() -> Option<PathBuf> {
    let set = frames_dir().join("detection-frames");
    if set.join("manifest.json").is_file() {
        return Some(set);
    }
    let published = std::fs::read_to_string(frames_dir().join("frames.lock"))
        .is_ok_and(|lock| is_published(&lock));
    // The riscv64 lane emulates its CPU, where 50 photos on tract would take many minutes; it does not fetch them.
    let required = cfg!(not(target_arch = "riscv64"))
        && std::env::var("KATAGLYPHIS_REQUIRE_MODEL").as_deref() == Ok("1");
    assert!(
        !(published && required),
        "no photos in {}: scripts/linux/fetch-models.sh --frames fetches them",
        set.display()
    );
    eprintln!("SKIP: no photos in {}", set.display());
    None
}

fn frames(set: &Path) -> Vec<Frame> {
    let text = std::fs::read_to_string(set.join("manifest.json")).unwrap();
    let manifest: serde_json::Value = serde_json::from_str(&text).unwrap();
    let corner = |v: &serde_json::Value| v.as_f64().unwrap() as f32;
    let one = |frame: &serde_json::Value| Frame {
        file: frame["file"].as_str().unwrap().to_owned(),
        cats: frame["cats"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| std::array::from_fn(|i| corner(&b[i])))
            .collect(),
    };
    manifest["frames"]
        .as_array()
        .unwrap()
        .iter()
        .map(one)
        .collect()
}

fn overlap(a: Box4, b: Box4) -> f32 {
    let area = |r: Box4| (r[2] - r[0]).max(0.0) * (r[3] - r[1]).max(0.0);
    let shared = area([
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]);
    shared / (area(a) + area(b) - shared)
}

/// Each cat box, best score first, takes the labelled cat it covers best; one that covers none is false.
fn count(cats: &[Box4], found: &[Detection]) -> Tally {
    let mut boxes: Vec<_> = found
        .iter()
        .filter(|d| d.class_id == CAT && d.score >= SCORE)
        .collect();
    boxes.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut free = cats.to_vec();
    let mut tally = Tally {
        labelled: cats.len(),
        ..Tally::default()
    };
    for d in boxes {
        let here = [d.x1, d.y1, d.x2, d.y2];
        let best = (0..free.len())
            .max_by(|&i, &j| overlap(here, free[i]).total_cmp(&overlap(here, free[j])))
            .filter(|&i| overlap(here, free[i]) >= OVERLAP);
        match best {
            Some(i) => {
                free.swap_remove(i);
                tally.found += 1;
            }
            None => tally.false_boxes += 1,
        }
    }
    tally
}

/// Runs one backend over the set and prints each photo's row, so a missed budget shows where.
fn measure(backend: &str) -> Option<Tally> {
    let (path, set) = (model()?, frame_set()?);
    let mut detector = PersonDetector::with_backend(&path, Some(backend)).unwrap();
    assert_eq!(detector.backend_name(), backend);
    let mut sum = Tally::default();
    for frame in frames(&set) {
        let photo = image::open(set.join(&frame.file)).unwrap().to_rgba8();
        let (w, h) = photo.dimensions();
        let found = detector
            .infer_rgba(photo.as_raw(), w, h, SCORE, None)
            .unwrap();
        let one = count(&frame.cats, &found);
        let scores: Vec<_> = found
            .iter()
            .filter(|d| d.class_id == CAT)
            .map(|d| format!("{:.2}", d.score))
            .collect();
        println!(
            "{backend} {}: {}/{} cats, {} false, scores {scores:?}",
            frame.file, one.found, one.labelled, one.false_boxes
        );
        sum.labelled += one.labelled;
        sum.found += one.found;
        sum.false_boxes += one.false_boxes;
    }
    println!("{backend}: {sum:?}");
    Some(sum)
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn ort_stays_within_the_budget_on_the_labelled_photos() {
    if let Some(sum) = measure("ort") {
        assert_budget(&sum);
    }
}

#[test]
fn tract_stays_within_the_budget_on_the_labelled_photos() {
    if let Some(sum) = measure("tract") {
        assert_budget(&sum);
    }
}

fn assert_budget(sum: &Tally) {
    assert!(
        sum.found >= LEAST_FOUND && sum.false_boxes <= MOST_FALSE,
        "{sum:?}: the budget is {LEAST_FOUND} cats found or more, {MOST_FALSE} false boxes or fewer"
    );
}

#[test]
#[should_panic(expected = "the budget is")]
fn a_model_that_finds_two_cats_less_is_over_the_budget() {
    assert_budget(&Tally {
        labelled: 47,
        found: LEAST_FOUND - 1,
        false_boxes: 0,
    });
}

#[test]
#[should_panic(expected = "the budget is")]
fn a_model_that_sees_cats_everywhere_is_over_the_budget() {
    assert_budget(&Tally {
        labelled: 47,
        found: 47,
        false_boxes: MOST_FALSE + 1,
    });
}

fn cat(b: Box4, score: f32) -> Detection {
    Detection {
        x1: b[0],
        y1: b[1],
        x2: b[2],
        y2: b[3],
        score,
        class_id: CAT,
    }
}

#[test]
fn a_cat_counts_once_and_every_other_box_is_false() {
    let cats = [[0.0, 0.0, 100.0, 100.0], [200.0, 0.0, 300.0, 100.0]];
    let twice = [cat(cats[0], 0.9), cat([5.0, 5.0, 100.0, 100.0], 0.6)];
    let expected = |found, false_boxes| Tally {
        labelled: 2,
        found,
        false_boxes,
    };
    assert_eq!(count(&cats, &twice), expected(1, 1));
    // A third of the cat is not the cat.
    assert_eq!(
        count(&cats, &[cat([200.0, 0.0, 233.0, 100.0], 0.9)]),
        expected(0, 1)
    );
    let mut dog = cat(cats[0], 0.9);
    dog.class_id = common::DOG;
    assert_eq!(count(&cats, &[dog, cat(cats[1], 0.24)]), expected(0, 0));
}

#[test]
fn a_lock_of_comments_alone_is_an_unpublished_set() {
    assert!(!is_published("# header\n\n  # more\n"));
    assert!(is_published(
        "# header\nabc  detection-frames.tar.xz  https://example.invalid\n"
    ));
}
