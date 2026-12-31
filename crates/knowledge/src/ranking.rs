//! How the lists of a search become one. Every search uses the default; `measure` alone tries other weights, so that a
//! better one is known before it becomes the default.

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use crate::query::Hit;

/// The settings of a ranking. As text it names every one: a saved measurement must still say what it was when the default moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ranking {
    /// The weight of the passages with the question's words; 0 leaves them out.
    pub(crate) words: f64,
    /// The weight of the passages that say something like it.
    pub(crate) meaning: f64,
    /// The weight of the best page of each file whose name fits.
    pub(crate) names: f64,
    /// Documents per shelf that get in by their name. One moves every other page down by one place, two pushed out the answer.
    pub(crate) named: usize,
    /// A place in a list counts 1 / (this + place), so a passage high in two lists comes before the best of one.
    pub(crate) damping: f64,
}

impl Default for Ranking {
    fn default() -> Self {
        Self {
            words: 1.0,
            meaning: 1.0,
            names: 1.0,
            named: 1,
            damping: 10.0,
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
        for setting in text.split(',').filter(|setting| *setting != "default") {
            let wrong = || format!("{setting:?} is no setting of a ranking");
            let (key, value) = setting.split_once('=').ok_or_else(wrong)?;
            if key == "named" {
                ranking.named = value.parse().map_err(|_| wrong())?;
                continue;
            }
            let value = weight(value).ok_or_else(wrong)?;
            match key {
                "words" => ranking.words = value,
                "meaning" => ranking.meaning = value,
                "names" => ranking.names = value,
                "damping" if value > 0.0 => ranking.damping = value,
                _ => return Err(wrong()),
            }
        }
        Ok(ranking)
    }
}

impl fmt::Display for Ranking {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            words,
            meaning,
            names,
            named,
            damping,
        } = self;
        write!(
            f,
            "words={words},meaning={meaning},names={names},named={named},damping={damping}"
        )
    }
}

impl Ranking {
    /// What the words, the meaning and the names found on one shelf in one order, each list with its weight. A passage in
    /// two of them is shown as the first one has it, so what the words found is shown around them.
    pub(crate) fn fuse(&self, words: Vec<Hit>, meaning: Vec<Hit>, names: Vec<Hit>) -> Vec<Hit> {
        let lists = [
            (self.words, words),
            (self.meaning, meaning),
            (self.names, names),
        ];
        let mut fused: Vec<(f64, Hit)> = Vec::new();
        let mut known: HashMap<i64, usize> = HashMap::new();
        for (weight, list) in lists {
            for (rank, hit) in list.into_iter().enumerate() {
                let worth = weight / (self.damping + rank as f64);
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hits(passages: &[i64], near: Option<usize>) -> Vec<Hit> {
        let hit = |passage: &i64| Hit {
            passage: *passage,
            content: *passage,
            page: None,
            text: String::new(),
            near,
            file: None,
            whole: false,
        };
        passages.iter().map(hit).collect()
    }

    fn passages(hits: &[Hit]) -> Vec<i64> {
        hits.iter().map(|hit| hit.passage).collect()
    }

    #[test]
    fn a_ranking_reads_its_own_text() {
        for (text, whole) in [
            ("default", "words=1,meaning=1,names=1,named=1,damping=10"),
            (
                "names=off,damping=60",
                "words=1,meaning=1,names=0,named=1,damping=60",
            ),
            (
                "damping=3,words=2,names=0.25,named=2,meaning=0.5",
                "words=2,meaning=0.5,names=0.25,named=2,damping=3",
            ),
        ] {
            let ranking: Ranking = text.parse().unwrap();
            assert_eq!(ranking.to_string(), whole);
            assert_eq!(whole.parse(), Ok(ranking));
        }
        for wrong in [
            "",
            "names",
            "names=-1",
            "names=NaN",
            "names=turns",
            "named=1.5",
            "named=off",
            "words=inf",
            "damping=0",
            "damping=off",
            "colour=1",
        ] {
            assert!(wrong.parse::<Ranking>().is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_place_in_two_lists_counts_twice_and_a_low_one_counts_less() {
        let fuse = |ranking: &str| {
            let ranking: Ranking = ranking.parse().unwrap();
            let (words, meaning) = (hits(&[1, 2, 3, 4, 5], None), hits(&[6, 7, 5], Some(70)));
            ranking.fuse(words, meaning, Vec::new())
        };
        let mut fused = fuse("default");
        assert_eq!(passages(&fused), [5, 1, 6, 2, 7, 3, 4]);
        // Only what the words did not find is shown from its near stretch on.
        fused.retain(|hit| hit.near == Some(70));
        assert_eq!(passages(&fused), [6, 7]);
        // Undamped, the first place of one list is worth more than two low ones.
        assert_eq!(passages(&fuse("damping=0.1"))[..2], [1, 6]);
        assert_eq!(passages(&fuse("words=0.1"))[..3], [6, 7, 5]);
    }

    #[test]
    fn a_name_counts_as_much_as_a_word_and_a_near_meaning() {
        let order = |words: &[i64], meaning: &[i64], names: &[i64]| {
            let [words, meaning, names] = [words, meaning, names].map(|list| hits(list, None));
            passages(&Ranking::default().fuse(words, meaning, names))
        };
        assert_eq!(order(&[1], &[2], &[3]), [1, 2, 3]);
        assert_eq!(order(&[1, 2], &[3, 4], &[4, 2]), [4, 2, 1, 3]);
    }
}
