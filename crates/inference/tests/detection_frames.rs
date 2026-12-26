//! The detector on the labelled photos of tests/frames: how many cats it finds, and how many it sees where none is.

mod common;

use std::path::{Path, PathBuf};

use common::{model, CAT};
use kataglyphis_core::detection::Detection;
use kataglyphis_inference::person_detection::PersonDetector;

/// COCO's usual overlap for "the same object".
const OVERLAP: f32 = 0.5;
/// DEIM-D-FINE-N found 30 of 47 cats with 16 false boxes on both backends (2026-12-26); the slack is CPU rounding.
const DEFAULT: Budget = Budget {
    score: 0.25,
    least_found: 29,
    most_false: 17,
};
/// DEIM-D-FINE-M at its recommended score found 35 with 5 false boxes (2026-12-26), with the same slack.
const LARGER: Budget = Budget {
    score: 0.5,
    least_found: 34,
    most_false: 6,
};

struct Budget {
    score: f32,
    least_found: usize,
    most_false: usize,
}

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

/// The unpacked set; `None` skips, unless CI demands it.
fn frame_set() -> Option<PathBuf> {
    let set = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/frames/detection-frames");
    if set.join("manifest.json").is_file() {
        return Some(set);
    }
    // The riscv64 lane emulates its CPU, where 50 photos on tract would take many minutes; it does not fetch them.
    let required = cfg!(not(target_arch = "riscv64"))
        && std::env::var("KATAGLYPHIS_REQUIRE_MODEL").as_deref() == Ok("1");
    assert!(
        !required,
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
fn count(cats: &[Box4], found: &[Detection], score: f32) -> Tally {
    let mut boxes: Vec<_> = found
        .iter()
        .filter(|d| d.class_id == CAT && d.score >= score)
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
fn measure(model: &str, backend: &str, score: f32) -> Option<Tally> {
    let set = frame_set()?;
    let mut detector = PersonDetector::with_backend(model, Some(backend)).unwrap();
    assert_eq!(detector.backend_name(), backend);
    let mut sum = Tally::default();
    for frame in frames(&set) {
        let photo = image::open(set.join(&frame.file)).unwrap().to_rgba8();
        let (w, h) = photo.dimensions();
        let found = detector
            .infer_rgba(photo.as_raw(), w, h, score, None)
            .unwrap();
        let one = count(&frame.cats, &found, score);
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

fn check(model: Option<String>, backend: &str, budget: &Budget) {
    if let Some(sum) = model.and_then(|model| measure(&model, backend, budget.score)) {
        budget.assert_holds(&sum);
    }
}

/// The larger model, fetched on request alone, so its absence is never an error.
fn larger_model() -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("models/deim_dfine_m_coco.onnx");
    if !path.is_file() {
        eprintln!("SKIP: no larger model (scripts/linux/fetch-models.sh --detector-m fetches it)");
        return None;
    }
    Some(path.to_string_lossy().into_owned())
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn ort_stays_within_the_budget_on_the_labelled_photos() {
    check(model(), "ort", &DEFAULT);
}

#[test]
fn tract_stays_within_the_budget_on_the_labelled_photos() {
    check(model(), "tract", &DEFAULT);
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn the_larger_model_stays_within_its_budget_on_ort() {
    check(larger_model(), "ort", &LARGER);
}

#[test]
fn the_larger_model_stays_within_its_budget_on_tract() {
    check(larger_model(), "tract", &LARGER);
}

impl Budget {
    fn assert_holds(&self, sum: &Tally) {
        let (least, most) = (self.least_found, self.most_false);
        assert!(
            sum.found >= least && sum.false_boxes <= most,
            "{sum:?}: the budget is {least} cats found or more, {most} false boxes or fewer"
        );
    }
}

#[test]
#[should_panic(expected = "the budget is")]
fn a_model_that_finds_two_cats_less_is_over_the_budget() {
    DEFAULT.assert_holds(&Tally {
        labelled: 47,
        found: DEFAULT.least_found - 1,
        false_boxes: 0,
    });
}

#[test]
#[should_panic(expected = "the budget is")]
fn a_model_that_sees_cats_everywhere_is_over_the_budget() {
    DEFAULT.assert_holds(&Tally {
        labelled: 47,
        found: 47,
        false_boxes: DEFAULT.most_false + 1,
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
    assert_eq!(count(&cats, &twice, 0.25), expected(1, 1));
    // A third of the cat is not the cat.
    assert_eq!(
        count(&cats, &[cat([200.0, 0.0, 233.0, 100.0], 0.9)], 0.25),
        expected(0, 1)
    );
    let mut dog = cat(cats[0], 0.9);
    dog.class_id = common::DOG;
    assert_eq!(
        count(&cats, &[dog, cat(cats[1], 0.24)], 0.25),
        expected(0, 0)
    );
}
