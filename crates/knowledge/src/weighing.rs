//! One order for the pages of a shelf. What a page says, what its file is called and in which folder it lies count together,
//! and a rare word counts more than a common one: people name a folder after what is in it, and no page there repeats it.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

use rusqlite::{params, Connection};

use crate::days::in_name;
use crate::query::Hit;
use crate::words::{tokens, Term};
use crate::KnowledgeError;

/// A name is short and chosen, so a word in it says as much as two on the page; the folder's name is that of many files.
const IN_NAME: f64 = 2.0;
/// The two usual constants of BM25: how soon one more of a word says nothing new, and how much a long page is held back.
const SATURATION: f64 = 1.2;
const LENGTH_SHARE: f64 = 0.75;
/// What an older file of a series is worth beside the one after it.
const OLDER_SHARE: f64 = 0.5;

type Words = [(Range<usize>, String)];
/// The places of the files with a date in their name.
type ByDate = BTreeMap<[u32; 3], Vec<usize>>;

/// How many rows of `table` hold each term, counted up to `limit`: a common word stands on most of a million pages.
pub(crate) fn held_by(
    db: &Connection,
    table: &str,
    terms: &[Term],
    limit: i64,
) -> Result<Vec<i64>, KnowledgeError> {
    let mut count = db.prepare_cached(&format!(
        "SELECT count(*) FROM (SELECT 1 FROM {table} WHERE {table} MATCH ?1 LIMIT ?2)"
    ))?;
    let held = terms
        .iter()
        .map(|term| count.query_row(params![term.query(), limit], |row| row.get(0)));
    Ok(held.collect::<Result<_, _>>()?)
}

/// How much it says that something holds a word which so `few` of `all` hold.
pub(crate) fn worth(all: i64, few: i64) -> f64 {
    let (all, few) = (all as f64, few as f64);
    (1.0 + (all - few + 0.5).max(0.0) / (few + 0.5)).ln()
}

fn times(term: &Term, words: &Words) -> usize {
    let places = 0..words.len();
    places.filter(|at| term.matches(&words[*at..])).count()
}

/// `hits` with the one first whose page and path hold most of `terms`, each worth its `worths`. Names count `names` times as
/// much as usual. Each hit has its file, and of two hits of one page the first stays.
pub(crate) fn in_order(terms: &[Term], worths: &[f64], names: f64, hits: Vec<Hit>) -> Vec<Hit> {
    let mut seen = HashSet::new();
    let hits = hits.into_iter().filter(|hit| seen.insert(hit.passage));
    let pages: Vec<_> = hits.map(|hit| (tokens(&hit.text), hit)).collect();
    let words: usize = pages.iter().map(|(words, _)| words.len()).sum();
    let mean = words as f64 / pages.len().max(1) as f64;
    let scored = pages
        .into_iter()
        .map(|(words, hit)| Scored::of(hit, &words, terms, worths, names, mean));
    let mut scored: Vec<Scored> = scored.collect();
    // At equal worth the first search keeps its say.
    best_first(&mut scored);
    if names > 0.0 {
        newest_of_a_series(&mut scored);
        best_first(&mut scored);
    }
    scored.into_iter().map(|scored| scored.hit).collect()
}

/// The nearest pages in their order, but of a series the newest first, as [`newest_of_a_series`] has it: the bills of one name
/// lie equally near to a question, so chance would choose between them. A place is worth what it is in the order of a shelf,
/// by its `damping`. Each hit has its file.
pub(crate) fn newest_first(terms: &[Term], damping: f64, near: Vec<Hit>) -> Vec<Hit> {
    let alike = vec![1.0; terms.len()];
    let scored = near.into_iter().enumerate().map(|(place, hit)| {
        let words = tokens(&hit.text);
        Scored {
            worth: 1.0 / (damping + place as f64),
            ..Scored::of(hit, &words, terms, &alike, 1.0, 1.0)
        }
    });
    let mut scored: Vec<Scored> = scored.collect();
    newest_of_a_series(&mut scored);
    best_first(&mut scored);
    scored.into_iter().map(|scored| scored.hit).collect()
}

/// Stable: what is worth the same keeps its order.
fn best_first(scored: &mut [Scored]) {
    scored.sort_by(|a, b| b.worth.total_cmp(&a.worth));
}

struct Scored {
    worth: f64,
    /// Which of the terms it holds.
    holds: Vec<bool>,
    hit: Hit,
}

impl Scored {
    fn of(hit: Hit, words: &Words, terms: &[Term], worths: &[f64], names: f64, mean: f64) -> Self {
        let path = hit.file.as_ref().map_or("", |file| file.path.as_str());
        let (folders, name) = path.rsplit_once('/').unwrap_or(("", path));
        let (folders, name) = (tokens(folders), tokens(name));
        let length = 1.0 - LENGTH_SHARE + LENGTH_SHARE * words.len() as f64 / mean.max(1.0);
        let one = |(term, worth): (&Term, &f64)| {
            let is_named = |words: &Words| f64::from(u8::from(times(term, words) > 0));
            let by_name = names * (IN_NAME * is_named(&name) + is_named(&folders));
            let held = times(term, words) as f64 / length + by_name;
            worth * held * (SATURATION + 1.0) / (held + SATURATION)
        };
        let each: Vec<f64> = terms.iter().zip(worths).map(one).collect();
        Self {
            worth: each.iter().sum(),
            holds: each.iter().map(|worth| *worth > 0.0).collect(),
            hit,
        }
    }

    /// The name of its series, which is its path without the numbers, and the date in it.
    fn series(&self) -> Option<(String, [u32; 3])> {
        let path = &self.hit.file.as_ref()?.path;
        let day = in_name(path.rsplit('/').next()?)?;
        Some((path.replace(|c: char| c.is_ascii_digit(), ""), day.last()))
    }
}

/// Bills of one name differ by their date. Of those that hold the same words the newest gets the worth of the best, and each
/// older one [`OLDER_SHARE`] of the one after it: who names no year mostly means the last, and five bills in a row leave no
/// place for the contract. `scored` has the best first.
fn newest_of_a_series(scored: &mut [Scored]) {
    let mut series: HashMap<(String, &[bool]), ByDate> = HashMap::new();
    for (at, one) in scored.iter().enumerate() {
        if let Some((name, day)) = one.series() {
            let days = series.entry((name, &one.holds)).or_default();
            days.entry(day).or_default().push(at);
        }
    }
    let mut changed = Vec::new();
    for days in series.into_values().filter(|days| days.len() > 1) {
        let best = days.values().map(|places| scored[places[0]].worth);
        let mut worth = best.fold(0.0, f64::max);
        for places in days.into_values().rev() {
            let own = scored[places[0]].worth.max(f64::MIN_POSITIVE);
            changed.extend(
                places
                    .into_iter()
                    .map(|at| (at, scored[at].worth / own * worth)),
            );
            worth *= OLDER_SHARE;
        }
    }
    for (at, worth) in changed {
        scored[at].worth = worth;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::FileRef;
    use crate::words::terms;

    fn hit(passage: i64, path: &str, text: &str) -> Hit {
        Hit {
            passage,
            content: passage,
            page: None,
            text: text.into(),
            near: None,
            file: Some(FileRef::named(path)),
            whole: false,
        }
    }

    #[test]
    fn folder_name_and_page_count_together_and_a_rare_word_more() {
        let hits = || {
            vec![
                hit(1, "Post/Brief.txt", "Der Zaun ist neu, der Zaun ist gut."),
                hit(2, "Garten Seestraße/Zaun.txt", "Maße und Farbe."),
                hit(3, "Haus/Dach.txt", "Das Dach ist neu und dicht."),
            ]
        };
        let order = |names: f64, worths: &[f64]| {
            let hits = in_order(&terms("Zaun Seestraße Dach", None), worths, names, hits());
            hits.iter().map(|hit| hit.passage).collect::<Vec<_>>()
        };
        assert_eq!(order(1.0, &[1.0, 1.0, 1.0]), [2, 3, 1]);
        assert_eq!(order(1.0, &[1.0, 1.0, 3.0]), [3, 2, 1]);
        // Without the names only the pages speak.
        assert_eq!(order(0.0, &[1.0, 1.0, 1.0]), [1, 3, 2]);
        assert!(worth(1_000, 3) > 2.0 * worth(1_000, 200));
        assert!(worth(10, 10) > 0.0);
    }

    #[test]
    fn of_near_pages_the_newest_of_a_series_takes_the_best_place() {
        let paths = [
            "Strom/Rechnung 2022.txt",
            "Strom/Rechnung 2023.txt",
            "Strom/Vertrag.txt",
            "Strom/Rechnung 2024.txt",
            "Wasser/Rechnung 2025.txt",
        ];
        let order = |question: &str, texts: [&str; 5]| {
            let hits = (0..).zip(paths.iter().zip(texts));
            let hits = hits.map(|(at, (path, text))| hit(at, path, text));
            let hits = newest_first(&terms(question, None), 10.0, hits.collect());
            hits.iter().map(|hit| hit.passage).collect::<Vec<_>>()
        };
        let alike = ["Betrag"; 5];
        assert_eq!(order("Was zahlen wir?", alike), [3, 2, 4, 1, 0]);
        // A page that holds other words of the question is no later issue of the first.
        let only_the_first = ["Abschlag", "Betrag", "Betrag", "Betrag", "Betrag"];
        assert_eq!(order("Abschlag", only_the_first), [0, 3, 2, 4, 1]);
    }

    #[test]
    fn of_a_series_the_newest_comes_first_and_the_others_leave_a_place() {
        let paths = [
            "Zoo/Karte 2021.txt",
            "Zoo/Karte 2023.txt",
            "Zoo/Karte 2022.txt",
            "Zoo/Plan.txt",
        ];
        let text = |path: &str| match path {
            // The oldest says it most often.
            "Zoo/Karte 2021.txt" => "Karte, Karte, Karte für den Zoo",
            "Zoo/Plan.txt" => "Karte vom Zoo",
            _ => "Eine Karte",
        };
        let order = |question: &str| {
            let hits = (0..).zip(paths).map(|(at, path)| hit(at, path, text(path)));
            let terms = terms(question, None);
            let worths = vec![1.0; terms.len()];
            let hits = in_order(&terms, &worths, 1.0, hits.collect());
            let paths = hits.iter().map(|hit| paths[hit.passage as usize]);
            paths.collect::<Vec<_>>()
        };
        assert_eq!(order("Karte"), [paths[1], paths[3], paths[2], paths[0]]);
        // The year a question names is the one it means.
        assert_eq!(order("Karte 2022")[0], paths[2]);
    }
}
