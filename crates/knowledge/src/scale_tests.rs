//! The search at the size of a whole family archive. It takes too long to run by itself; `docs/knowledge.md` has its figures.

use std::path::Path;
use std::time::Instant;

use rusqlite::{params, Connection};

use crate::meaning::{keep, Pointed};
use crate::meaning_tests::{point, Model};
use crate::{store, Knowledge};

const FILES: i64 = 800_000;
/// Letters of two passages, then books of many.
const PAPERS: i64 = 100_000;
const BOOKS: i64 = 20_000;
const PASSAGES: i64 = 3_000_000;
/// The most a passage gets.
const POINTS: usize = 3;
const NUMBERS: usize = 1_024;
/// It wants a title, so each point names the file it was made with.
const MODEL: &str = "embeddinggemma-2";
/// One passage of a thousand is about one of these.
const TOPICS: [&str; 4] = ["Auto", "Miete", "Impfung", "Urlaub"];
const WORDS_PER_PASSAGE: usize = 200;
const VOCABULARY: f64 = 100_000.0;

/// Repeatable numbers without a pattern.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn point(&mut self) -> Vec<f32> {
        let eight = (0..NUMBERS / 8).flat_map(|_| self.next().to_le_bytes());
        eight.map(|byte| f32::from(byte) - 127.5).collect()
    }

    /// As in a language, the second word is half as common as the first and the third a third.
    fn text(&mut self) -> String {
        let words = (0..WORDS_PER_PASSAGE).map(|_| {
            let share = self.next() as f64 / u64::MAX as f64;
            word(VOCABULARY.powf(share) as usize)
        });
        words.collect::<Vec<_>>().join(" ")
    }
}

/// The word at `rank` of the vocabulary, without an ending the search would cut off.
fn word(rank: usize) -> String {
    const LETTERS: &[u8] = b"bcdfghjklm";
    let digits = format!("{rank:06}");
    let letters = digits
        .bytes()
        .map(|digit| LETTERS[usize::from(digit - b'0')]);
    letters.map(char::from).collect()
}

fn content_of(passage: i64) -> i64 {
    if passage <= 2 * PAPERS {
        (passage + 1) / 2
    } else {
        PAPERS + 1 + (passage - 2 * PAPERS - 1) * BOOKS / (PASSAGES - 2 * PAPERS)
    }
}

/// Its only file, as `write_texts` calls it.
fn path_of(content: i64) -> String {
    let file = 5 * content;
    format!(
        "Archiv/Ordner {}/Aufnahme vom Sommer {file}.jpg",
        file % 5_000
    )
}

fn write_texts(db: &mut Connection, dice: &mut Dice) {
    let tx = db.transaction().unwrap();
    tx.execute_batch(&format!(
        "INSERT INTO source(name, kind, root, skip, apart, approved) VALUES ('Haus', 'folder', '/x', '[]', '[]', 1);
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {PAPERS} + {BOOKS})
         INSERT INTO content(id, sha256, reader, state, detail, pages, shelf)
            SELECT i, randomblob(32), 1, 'read', '', 1, iif(i <= {PAPERS}, 'paper', 'library') FROM n;
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {FILES})
         INSERT INTO file(source_id, path, size, mtime_ns, kind, state, apart, round, content_id)
            SELECT 1, 'Archiv/Ordner ' || (i % 5000) || '/Aufnahme vom Sommer ' || i || '.jpg', i, i, 'photo', 'read', 0, 1,
                iif(i % 5 = 0 AND i / 5 <= {PAPERS} + {BOOKS}, i / 5, NULL) FROM n;
         INSERT INTO file_name(rowid, name, folder) SELECT id, 'Aufnahme vom Sommer ' || id, 'Archiv' FROM file;"
    ))
    .unwrap();
    tx.commit().unwrap();
    for first in (1..=PASSAGES).step_by(20_000) {
        let tx = db.transaction().unwrap();
        for passage in first..first + 20_000 {
            let content = content_of(passage);
            tx.prepare_cached("INSERT INTO passage(id, content_id, page, part, origin) VALUES (?1, ?2, ?1, 0, 'text')")
                .unwrap()
                .execute(params![passage, content])
                .unwrap();
            let shelf = if content <= PAPERS {
                "paper"
            } else {
                "library"
            };
            tx.prepare_cached(&format!(
                "INSERT INTO {shelf}_text(rowid, text) VALUES (?1, ?2)"
            ))
            .unwrap()
            .execute(params![passage, dice.text()])
            .unwrap();
        }
        tx.commit().unwrap();
    }
}

/// In batches as `understand` writes them, so the pages lie as mixed in the file as they will.
fn write_points(db: &mut Connection, dice: &mut Dice, model: &crate::meaning::MeaningModel) {
    for first in (1..=PASSAGES).step_by(2_000) {
        let tx = db.transaction().unwrap();
        for first in (first..first + 2_000).step_by(16) {
            let batch = (first..(first + 16).min(PASSAGES + 1)).map(|passage| Pointed {
                passage,
                content: content_of(passage),
                path: Some(path_of(content_of(passage))),
                points: (0..POINTS)
                    .map(|at| match passage % 1_000 {
                        0 => (
                            at * 400,
                            point(TOPICS[(passage / 1_000) as usize % 4], NUMBERS),
                        ),
                        _ => (at * 400, dice.point()),
                    })
                    .collect(),
            });
            keep(&tx, model, &batch.collect::<Vec<_>>()).unwrap();
        }
        tx.commit().unwrap();
    }
}

/// Takes the index out of the memory, as a start of the computer does. The system may keep a part of it.
fn forget_in_memory(file: &Path) {
    let mut of = std::ffi::OsString::from("of=");
    of.push(file);
    let mut dd = std::process::Command::new("dd");
    dd.arg(of)
        .args(["oflag=nocache", "conv=notrunc,fdatasync", "count=0"]);
    assert!(dd.output().unwrap().status.success());
}

#[test]
#[ignore = "writes 25 GB and takes half an hour; run it alone and in a release build"]
fn a_search_among_three_million_passages() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(store::INDEX_FILE);
    let mut db = store::open(&file).unwrap();
    // Only the order of the pages in the file counts here.
    db.pragma_update(None, "synchronous", "OFF").unwrap();
    let mut dice = Dice(88_172_645_463_325_252);
    let start = Instant::now();
    write_texts(&mut db, &mut dice);
    eprintln!("texts written in {:?}", start.elapsed());
    let server = Model::start();
    server.manner().numbers = NUMBERS;
    let model = server.embedder(MODEL).model().unwrap();
    write_points(&mut db, &mut dice, &model);
    eprintln!("points written in {:?}", start.elapsed());
    db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .unwrap();
    drop(db);
    eprintln!("{} MB", file.metadata().unwrap().len() >> 20);

    let words = Knowledge::open(dir.path()).unwrap();
    let both = Knowledge::open(dir.path())
        .unwrap()
        .with_meaning(server.embedder(MODEL));
    let time = |what: &str, work: &dyn Fn()| {
        let start = Instant::now();
        work();
        eprintln!("  {what}: {:?}", start.elapsed());
    };
    for round in 0..8 {
        let is_cold = round % 4 == 0;
        if is_cold {
            forget_in_memory(&file);
        }
        eprintln!("round {round}, cold {is_cold}");
        // A word on every fourth page, one on every fiftieth and a rare one.
        let asked = [60, 900, 20_000].map(|rank| word(rank + round)).join(" ");
        let asked = format!("{asked} {}?", TOPICS[round % 4]);
        let search = || {
            let found = both.find(&asked, None).unwrap();
            assert_eq!((found.words_only, found.places.len()), (None, 5));
        };
        time("a new question", &search);
        time("the same again", &search);
        time("the same by words alone", &|| {
            words.find(&asked, None).unwrap();
        });
        // It looks at the path of every text.
        time("how much is understood", &|| {
            let meaning = both.meaning().unwrap();
            assert_eq!(meaning.understood, PASSAGES.unsigned_abs());
        });
    }
}
