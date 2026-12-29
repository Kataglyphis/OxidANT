//! How the lists of a search become one. Every search uses the default; `measure` alone tries the others, so that a
//! better one is known before it becomes the default.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::str::FromStr;

use crate::query::Hit;

/// What the files whose name fits are worth among the passages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Names {
    /// They take turns with the passages: six contracts of one name must not push out the letter that answers.
    Turns,
    /// They get the places no passage takes.
    Free,
    /// They are a third list beside words and meaning; 0 leaves them out.
    Weight(f64),
}

/// The settings of a ranking. As text it names what differs from the default, as in `names=off,damping=60`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ranking {
    /// The weight of the passages with the question's words; 0 leaves them out.
    pub(crate) words: f64,
    /// The weight of the passages that say something like it.
    pub(crate) meaning: f64,
    pub(crate) names: Names,
    /// A place in a list counts 1 / (this + place), so a passage high in both lists comes before the best of one.
    pub(crate) damping: f64,
    /// The lists are merged per document, and each document shows one page before any shows a second.
    pub(crate) documents: bool,
    /// A page gets one score for each word of the question, not one for each spelling of it.
    pub(crate) one_score_per_word: bool,
}

impl Default for Ranking {
    fn default() -> Self {
        Self {
            words: 1.0,
            meaning: 1.0,
            names: Names::Turns,
            damping: 10.0,
            documents: false,
            one_score_per_word: false,
        }
    }
}

/// A weight, or `off` for none.
fn weight(value: &str) -> Option<f64> {
    if value == "off" {
        return Some(0.0);
    }
    let weight: f64 = value.parse().ok()?;
    (weight.is_finite() && weight >= 0.0).then_some(weight)
}

impl FromStr for Ranking {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let mut ranking = Self::default();
        let mut names = None;
        for setting in text.split(',').filter(|setting| *setting != "default") {
            let wrong = || format!("{setting:?} is no setting of a ranking");
            let (key, value) = setting.split_once('=').ok_or_else(wrong)?;
            match (key, value) {
                ("words", _) => ranking.words = weight(value).ok_or_else(wrong)?,
                ("meaning", _) => ranking.meaning = weight(value).ok_or_else(wrong)?,
                ("names", "turns") => names = Some(Names::Turns),
                ("names", "free") => names = Some(Names::Free),
                ("names", _) => names = Some(Names::Weight(weight(value).ok_or_else(wrong)?)),
                ("damping", _) => {
                    let damping = weight(value).filter(|damping| *damping > 0.0);
                    ranking.damping = damping.ok_or_else(wrong)?;
                }
                ("merge", "passages") => ranking.documents = false,
                ("merge", "documents") => ranking.documents = true,
                ("score", "spelling") => ranking.one_score_per_word = false,
                ("score", "word") => ranking.one_score_per_word = true,
                _ => return Err(wrong()),
            }
        }
        ranking.names = match names {
            Some(Names::Turns | Names::Free) if ranking.documents => {
                return Err("merge=documents needs a weight for the names, as in names=0.5".into());
            }
            Some(names) => names,
            None if ranking.documents => Names::Weight(1.0),
            None => Names::Turns,
        };
        Ok(ranking)
    }
}

impl fmt::Display for Ranking {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let default = Self::default();
        let mut settings = Vec::new();
        for (key, own, usual) in [
            ("words", self.words, default.words),
            ("meaning", self.meaning, default.meaning),
            ("damping", self.damping, default.damping),
        ] {
            if own != usual {
                settings.push(format!("{key}={own}"));
            }
        }
        match self.names {
            Names::Turns => {}
            Names::Free => settings.push("names=free".into()),
            Names::Weight(weight) => settings.push(format!("names={weight}")),
        }
        if self.documents {
            settings.push("merge=documents".into());
        }
        if self.one_score_per_word {
            settings.push("score=word".into());
        }
        if settings.is_empty() {
            settings.push("default".into());
        }
        f.write_str(&settings.join(","))
    }
}

impl Ranking {
    fn worth(&self, weight: f64, rank: usize) -> f64 {
        weight / (self.damping + rank as f64)
    }

    /// Several rankings of one shelf's passages as one, each with its weight. A passage in two of them is shown as the
    /// first one has it, so what the words found is shown around them.
    pub(crate) fn fuse<const LISTS: usize>(&self, lists: [(f64, Vec<Hit>); LISTS]) -> Vec<Hit> {
        let mut fused: Vec<(f64, Hit)> = Vec::new();
        let mut known: HashMap<i64, usize> = HashMap::new();
        for (weight, list) in lists {
            for (rank, hit) in list.into_iter().enumerate() {
                let worth = self.worth(weight, rank);
                match known.get(&hit.passage) {
                    Some(at) => {
                        let (sum, known) = &mut fused[*at];
                        *sum += worth;
                        known.file = known.file.take().or(hit.file);
                    }
                    None => {
                        known.insert(hit.passage, fused.len());
                        fused.push((worth, hit));
                    }
                }
            }
        }
        // Stable: at equal worth the hit with the question's words stays first.
        fused.sort_by(|(a, _), (b, _)| b.total_cmp(a));
        fused.into_iter().map(|(_, hit)| hit).collect()
    }

    /// `pages`, the best first, in the order of their documents: every document's best page before the second of any.
    /// A document's place in a list is that of its first entry there.
    pub(crate) fn by_document(&self, pages: Vec<Hit>, lists: [(f64, Vec<i64>); 3]) -> Vec<Hit> {
        let mut worth: HashMap<i64, f64> = HashMap::new();
        for (weight, documents) in lists {
            let mut seen = HashSet::new();
            let once = documents
                .into_iter()
                .filter(|content| seen.insert(*content));
            for (rank, content) in once.enumerate() {
                *worth.entry(content).or_default() += self.worth(weight, rank);
            }
        }
        let mut shown: HashMap<i64, usize> = HashMap::new();
        let mut pages: Vec<(usize, f64, Hit)> = pages
            .into_iter()
            .map(|page| {
                let turn = shown.entry(page.content).or_default();
                *turn += 1;
                let worth = worth.get(&page.content).copied().unwrap_or_default();
                (*turn, worth, page)
            })
            .collect();
        pages.sort_by(|(turn_a, a, _), (turn_b, b, _)| turn_a.cmp(turn_b).then(b.total_cmp(a)));
        pages.into_iter().map(|(_, _, page)| page).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(passage: i64, content: i64, near: Option<usize>) -> Hit {
        Hit {
            passage,
            content,
            page: None,
            text: String::new(),
            near,
            file: None,
        }
    }

    fn passages(hits: &[Hit]) -> Vec<i64> {
        hits.iter().map(|hit| hit.passage).collect()
    }

    #[test]
    fn a_ranking_reads_its_own_text() {
        for text in [
            "default",
            "names=0",
            "names=free",
            "names=0.5",
            "words=0",
            "meaning=0,damping=60",
            "names=1,merge=documents",
            "words=2,meaning=0.5,damping=3,names=0.25,merge=documents,score=word",
        ] {
            let ranking: Ranking = text.parse().unwrap();
            assert_eq!(ranking.to_string(), text);
        }
        let same = |a: &str, b: &str| assert_eq!(a.parse::<Ranking>(), b.parse());
        same("names=off", "names=0");
        same("merge=documents", "names=1,merge=documents");
        same(
            "words=1,merge=passages,score=spelling,names=turns",
            "default",
        );
        for wrong in [
            "",
            "names",
            "names=-1",
            "names=NaN",
            "words=inf",
            "damping=0",
            "damping=off",
            "merge=pages",
            "colour=red",
            "names=turns,merge=documents",
            "merge=documents,names=free",
        ] {
            assert!(wrong.parse::<Ranking>().is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_place_in_both_lists_counts_twice_and_a_low_one_counts_less() {
        let words = || [1, 2, 3, 4, 5].map(|passage| hit(passage, passage, None));
        let meaning = || [6, 7, 5].map(|passage| hit(passage, passage, Some(70)));
        let fuse = |ranking: &str, weights: [f64; 2]| {
            let ranking: Ranking = ranking.parse().unwrap();
            let lists = [(weights[0], words().into()), (weights[1], meaning().into())];
            ranking.fuse(lists)
        };
        let mut fused = fuse("default", [1.0, 1.0]);
        assert_eq!(passages(&fused), [5, 1, 6, 2, 7, 3, 4]);
        // Only what the words did not find is shown from its near stretch on.
        fused.retain(|hit| hit.near == Some(70));
        assert_eq!(passages(&fused), [6, 7]);
        // Undamped, the first place of one list is worth more than two low ones.
        assert_eq!(passages(&fuse("damping=0.1", [1.0, 1.0]))[..2], [1, 6]);
        assert_eq!(passages(&fuse("default", [0.1, 1.0]))[..3], [6, 7, 5]);
    }

    #[test]
    fn a_document_shows_one_page_before_any_shows_a_second() {
        // Document 10 holds the three best pages; 30 stands second in two lists, 20 is only named.
        let pages = [(5, 20), (1, 10), (2, 10), (3, 10), (4, 30)];
        let pages = pages.map(|(passage, content)| hit(passage, content, None));
        let ranking: Ranking = "merge=documents".parse().unwrap();
        let lists = [
            (1.0, vec![10, 10, 10, 30]),
            (1.0, vec![10, 30]),
            (0.5, vec![20]),
        ];
        let order = passages(&ranking.by_document(pages.into(), lists));
        assert_eq!(order, [1, 4, 5, 2, 3]);
        // Behind three pages of another document, 30 is still the second document.
        let undamped: Ranking = "merge=documents,damping=0.01".parse().unwrap();
        let pages = [(4, 30), (5, 20)].map(|(passage, content)| hit(passage, content, None));
        let lists = [
            (1.0, vec![10, 10, 10, 30]),
            (1.0, Vec::new()),
            (1.0, vec![40, 50, 20]),
        ];
        assert_eq!(passages(&undamped.by_document(pages.into(), lists)), [4, 5]);
    }
}
