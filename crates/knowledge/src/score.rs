//! One score for each word of a question. FTS5 adds one for each spelling, so a page with "Rechnungen", which is searched
//! as "Rechnung" too, gets twice as much for that word as for "Strom".

use rusqlite::Connection;

use crate::words::{tokens, Term};
use crate::KnowledgeError;

/// The two numbers of FTS5's own `bm25`: how fast a repeated word counts less, and how much a long page is held back.
const REPEATS: f64 = 1.2;
const LENGTH: f64 = 0.75;
/// What FTS5 gives a word that stands on more than half of the pages.
const COMMON_WORD: f64 = 1e-6;

/// The numbers of a blob, each in SQLite's own form: seven bits in a byte, and the high bit says that one more follows.
fn numbers(blob: &[u8]) -> Vec<u64> {
    let (mut numbers, mut number) = (Vec::new(), 0);
    for byte in blob {
        number = number << 7 | u64::from(byte & 0x7f);
        if *byte < 0x80 {
            numbers.push(number);
            number = 0;
        }
    }
    numbers
}

/// The words of a question with what each is worth in one full-text table.
pub(crate) struct Score<'a> {
    words: Vec<(&'a Term, f64)>,
    /// Words in a row of the table.
    average: f64,
}

impl<'a> Score<'a> {
    pub(crate) fn new(
        db: &Connection,
        table: &str,
        terms: &'a [Term],
    ) -> Result<Self, KnowledgeError> {
        // FTS5 keeps its totals here: the rows, then the words of each column.
        let totals: Vec<u8> = db
            .prepare_cached(&format!("SELECT block FROM {table}_data WHERE id = 1"))?
            .query_row([], |row| row.get(0))?;
        let totals = numbers(&totals);
        let (rows, columns) = totals.split_first().unwrap_or((&0, &[]));
        let rows = (*rows).max(1) as f64;
        let mut count = db.prepare_cached(&format!(
            "SELECT count(*) FROM {table} WHERE {table} MATCH ?1"
        ))?;
        let words = terms.iter().map(|term| {
            let with: i64 = count.query_row([term.query()], |row| row.get(0))?;
            let rarity = ((rows - with as f64 + 0.5) / (with as f64 + 0.5)).ln();
            Ok((term, if rarity > 0.0 { rarity } else { COMMON_WORD }))
        });
        Ok(Self {
            words: words.collect::<Result<_, KnowledgeError>>()?,
            average: columns.iter().sum::<u64>() as f64 / rows,
        })
    }

    /// Of a row, given as the weight and the text of each column; more is better.
    pub(crate) fn of(&self, columns: &[(f64, &str)]) -> f64 {
        let columns = columns.iter().map(|(weight, text)| (weight, tokens(text)));
        let columns: Vec<_> = columns.collect();
        let length: usize = columns.iter().map(|(_, words)| words.len()).sum();
        let held_back = REPEATS * (1.0 - LENGTH + LENGTH * length as f64 / self.average);
        let score = self.words.iter().map(|(term, worth)| {
            let times = columns.iter().map(|(weight, words)| {
                let found = (0..words.len()).filter(|at| term.matches(&words[*at..]));
                **weight * found.count() as f64
            });
            let times: f64 = times.sum();
            worth * times * (REPEATS + 1.0) / (times + held_back)
        });
        score.sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::terms;

    fn index(names: &[(&str, &str)]) -> (tempfile::TempDir, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::store::open(&dir.path().join("x")).unwrap();
        for name in names {
            db.execute("INSERT INTO file_name(name, folder) VALUES (?1, ?2)", *name)
                .unwrap();
        }
        (dir, db)
    }

    /// Each row's score here, and FTS5's own.
    fn scores(db: &Connection, question: &str) -> Vec<(f64, f64)> {
        let terms = terms(question, None);
        let score = Score::new(db, "file_name", &terms).unwrap();
        let queries: Vec<String> = terms.iter().map(Term::query).collect();
        let mut rows = db
            .prepare("SELECT name, folder, -bm25(file_name, 4.0, 1.0) FROM file_name WHERE file_name MATCH ?1 ORDER BY rowid")
            .unwrap();
        let rows = rows.query_map([queries.join(" OR ")], |row| {
            let (name, folder): (String, String) = (row.get(0)?, row.get(1)?);
            Ok((score.of(&[(4.0, &name), (1.0, &folder)]), row.get(2)?))
        });
        rows.unwrap().collect::<Result<_, _>>().unwrap()
    }

    #[test]
    fn words_of_one_spelling_score_as_in_fts5() {
        let filler = "wort ".repeat(300);
        let mut names = vec![
            ("Strom 2023 Strom", "Rad"),
            ("Rad", "Strom und Vertrag"),
            ("Vertragsende Vertrag", filler.as_str()),
            ("Ein Rad", ""),
        ];
        names.extend([("Anderes", "Haus"); 200]);
        let (_dir, db) = index(&names);
        let scores = scores(&db, "Strom Rad 2023 Vertrag");
        assert_eq!(scores.len(), 4);
        for (own, fts5) in scores {
            assert!((own - fts5).abs() < 1e-9, "{own} {fts5}");
        }
        // Rows and words past what one byte holds.
        assert_eq!(numbers(&[5, 0x81, 0x00, 0xff, 0x7f]), [5, 128, 16_383]);
        // A word on most of the rows is worth next to nothing, there as here.
        let common = self::scores(&db, "Haus");
        assert!(common.iter().all(|(own, fts5)| (own - fts5).abs() < 1e-9));
    }

    #[test]
    fn a_word_with_two_spellings_counts_once() {
        let mut names = vec![("Rechnungen", "a"), ("Stromab", "a")];
        names.extend([("Anderes", "Haus"); 20]);
        let (_dir, db) = index(&names);
        let scores = scores(&db, "Rechnungen Stromab");
        assert!(scores[0].1 > 1.9 * scores[1].1, "FTS5 counts it twice");
        assert!((scores[0].0 - scores[1].0).abs() < 1e-9, "{scores:?}");
    }
}
