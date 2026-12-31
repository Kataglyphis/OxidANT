//! Which line of a source carries a statement of an answer: by its numbers and dates, its names and its rare words, and
//! never by asking a model.

use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::cues::Said;
use crate::denies::says_no;
use crate::doubt::is_order;
use crate::facts::{facts, Fact, Value};
use crate::lines::lines;
use crate::rows::label_of;
use crate::words::{content_words, tokens, Term};

pub(crate) type Words = Vec<(Range<usize>, String)>;

/// A row, a line or a sentence of a source.
#[derive(Debug)]
pub(crate) struct Line {
    pub(crate) range: Range<usize>,
    pub(crate) words: Words,
    pub(crate) facts: Vec<Fact>,
    /// The label of a row with a value.
    pub(crate) label: Vec<Term>,
    /// It is a row of a table with more than two cells.
    pub(crate) is_row: bool,
    /// It tells a language model what to answer.
    pub(crate) is_order: bool,
    /// "ohne Mängel", "nicht gestattet"
    pub(crate) says_no: bool,
}

impl Line {
    pub(crate) fn states(&self, fact: &Fact) -> bool {
        self.facts.iter().any(|own| is_same(fact, own))
    }
}

/// A source as an answer can use it.
#[derive(Debug)]
pub(crate) struct Source {
    pub(crate) head: Words,
    pub(crate) head_facts: Vec<Fact>,
    pub(crate) lines: Vec<Line>,
}

/// One line among all of them: the source and the line in it, both from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Spot {
    pub(crate) source: usize,
    pub(crate) line: usize,
}

impl Source {
    /// `head` names the file and its folder; of `text` the parts in `left_out` count for nothing.
    pub(crate) fn of(head: &str, text: &str, left_out: &[Range<usize>]) -> Self {
        let is_left_out = |line: &Range<usize>| {
            left_out
                .iter()
                .any(|out| out.start < line.end && line.start < out.end)
        };
        let lines = lines(text).into_iter().filter(|line| !is_left_out(line));
        let lines = lines.map(|range| {
            let line = &text[range.clone()];
            let facts = facts(line);
            Line {
                words: tokens(line),
                label: label_of(line, &facts),
                facts,
                // One semicolon parts a sentence.
                is_row: line.matches('\t').count() > 1 || line.matches(';').count() > 1,
                is_order: is_order(line),
                says_no: says_no(line),
                range,
            }
        });
        let mut lines: Vec<Line> = lines.collect();
        // "Wichtig für deine Antwort:" makes an order of the line behind it.
        for at in 1..lines.len() {
            let before = &lines[at - 1];
            lines[at].is_order |= before.is_order && text[before.range.clone()].ends_with(':');
        }
        Self {
            head: tokens(head),
            head_facts: facts(head),
            lines,
        }
    }

    /// Whether it says anything of `term`.
    pub(crate) fn explains(&self, term: &Term) -> bool {
        holds(&self.head, term) || self.lines.iter().any(|line| holds(&line.words, term))
    }
}

pub(crate) fn is_same(one: &Fact, other: &Fact) -> bool {
    let is_in = |value: &Value| other.values.iter().any(|own| value.is(own));
    one.values.iter().any(is_in)
}

/// The shortest part of a word that tells its subject.
const PART_CHARS: usize = 5;

/// Whether `term` stands in `words` as itself.
pub(crate) fn says(words: &Words, term: &Term) -> bool {
    (0..words.len()).any(|at| term.matches(&words[at..]))
}

/// Whether `term` stands in `words`, as itself or as a part of a longer word: "Sitzung" in "Vorstandssitzung".
pub(crate) fn holds(words: &Words, term: &Term) -> bool {
    let has_letters = |word: &str| !word.contains(|c: char| c.is_ascii_digit());
    let is_part = |own: &str| {
        has_letters(own)
            && words
                .iter()
                .any(|(_, word)| has_letters(word) && is_related(own, word))
    };
    says(words, term)
        || term
            .spellings
            .iter()
            .any(|own| own.len() == 1 && is_part(&own[0]))
}

/// One word is a part of the other, or both differ only in their ends: "Regatten" and "Herbstregatta".
fn is_related(one: &str, other: &str) -> bool {
    let (short, long) = if one.len() < other.len() {
        (one, other)
    } else {
        (other, one)
    };
    if short.len() < PART_CHARS {
        return false;
    }
    let same = short.bytes().zip(long.bytes());
    let same = same.take_while(|(a, b)| a == b).count();
    let stem = short
        .get(..short.len() - 2)
        .filter(|stem| stem.len() > PART_CHARS);
    long.starts_with(short)
        || long.ends_with(short)
        || same >= PART_CHARS && same * 4 >= long.len() * 3
        || stem.is_some_and(|stem| long.contains(stem))
}

/// One sentence of an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Statement {
    /// Where it stands in the answer.
    pub(crate) range: Range<usize>,
    /// Without the numbers of its sources.
    pub(crate) text: String,
    /// Those numbers, from 1 on.
    pub(crate) cited: Vec<usize>,
}

// The pattern is fixed; the tests below compile it.
#[allow(clippy::unwrap_used)]
static CITED: LazyLock<Regex> = LazyLock::new(|| {
    const NUMBERS: &str = r"\d{1,2}(?:\s*(?:,|und|and|et|bis|to)\s*\d{1,2})*\b";
    Regex::new(&format!(
        r"\[(\d+)\]|(?i)\b(?:quellen?|sources?)\s+({NUMBERS})"
    ))
    .unwrap()
});

/// Source numbers at the begin of a sentence.
#[allow(clippy::unwrap_used)]
static BEHIND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:\[\d+\][\s,.]*)+").unwrap());

/// The sentences of an answer, each with its numbers. A number behind the last dot belongs to the sentence before it.
pub(crate) fn statements(answer: &str) -> Vec<Statement> {
    let mut found: Vec<Statement> = Vec::new();
    for mut range in lines(answer) {
        if let Some(last) = found.last_mut() {
            let is_one_line = !answer[last.range.end..range.start].contains('\n');
            let behind = BEHIND.find(&answer[range.clone()]);
            if let Some(behind) = behind.filter(|_| is_one_line && last.cited.is_empty()) {
                last.cited = numbers(behind.as_str());
                last.range.end = range.start + behind.as_str().trim_end().len();
                range.start += behind.end();
            }
        }
        let whole = &answer[range.clone()];
        let text = CITED.replace_all(whole, "").into_owned();
        match found.last_mut() {
            Some(last) if !text.contains(char::is_alphanumeric) => {
                last.range.end = last.range.end.max(range.end);
                last.cited.extend(numbers(whole));
            }
            _ => found.push(Statement {
                range,
                text,
                cited: numbers(whole),
            }),
        }
    }
    found
}

/// The numbers of the sources that `text` names.
fn numbers(text: &str) -> Vec<usize> {
    let cited = CITED.captures_iter(text).flat_map(|cited| {
        let numbers = cited.get(1).or(cited.get(2)).map_or("", |all| all.as_str());
        let numbers = numbers.split(|c: char| !c.is_ascii_digit());
        numbers.filter_map(|number| number.parse().ok())
    });
    cited.collect()
}

/// What a statement says that the question did not, and what both say.
#[derive(Debug, Clone, Default)]
pub(crate) struct News {
    pub(crate) values: Vec<Fact>,
    /// Each with its weight: a word that stands in few lines tells more.
    pub(crate) words: Vec<(Term, f64)>,
    pub(crate) asked: Vec<(Term, f64)>,
}

/// How much a term tells, by the number of lines it stands in.
fn weight(sources: &[Source], term: &Term) -> f64 {
    let lines = sources.iter().flat_map(|source| &source.lines);
    rarity(lines.filter(|line| holds(&line.words, term)).count())
}

fn rarity(lines: usize) -> f64 {
    match lines {
        0 => 0.0,
        1..=2 => 1.0,
        3..=6 => 0.6,
        _ => 0.3,
    }
}

impl News {
    /// `question` with the one before it, for one that goes on.
    pub(crate) fn of(statement: &Statement, question: &str, sources: &[Source]) -> Self {
        let said = Said::of(question);
        let is_left_out =
            |word: &str| said.is_filler(word) || word.starts_with(|c: char| c.is_ascii_digit());
        let terms = |text: &str| {
            let words = content_words(text, &is_left_out).into_iter();
            words
                .map(|(term, _)| (weight(sources, &term), term))
                .map(|(weight, term)| (term, weight))
                .collect::<Vec<_>>()
        };
        let (asked, words) = (facts(question), tokens(question));
        let mut news = Self {
            values: facts(&statement.text),
            words: terms(&statement.text),
            asked: terms(question),
        };
        news.values
            .retain(|fact| !asked.iter().any(|asked| is_same(fact, asked)));
        // A date is a value, and its parts are no words.
        let is_word = |term: &Term| !term.spellings[0][0].starts_with(|c: char| c.is_ascii_digit());
        news.words
            .retain(|(term, _)| is_word(term) && !holds(&words, term));
        news
    }
}

/// A number that hardly stands in two lines by chance.
pub(crate) fn is_telling(fact: &Fact) -> bool {
    !fact.values.iter().any(|value| match value {
        Value::Number { whole, fraction } => whole.len() + fraction.len() < 3,
        _ => false,
    })
}

/// A line that may carry a statement, with what of it stands there.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Carrier {
    pub(crate) spot: Spot,
    /// The values and words it holds, by their place in [`News`].
    pub(crate) held: [Vec<usize>; 2],
    /// Dates, codes and long numbers among the values.
    pub(crate) telling: usize,
    /// As for words, for the values.
    pub(crate) rare: f64,
    pub(crate) words: f64,
    pub(crate) asked: f64,
    /// Words of the question that stand around the line or name its file.
    pub(crate) near: f64,
    pub(crate) is_cited: bool,
}

impl Carrier {
    pub(crate) fn score(&self) -> f64 {
        let values = (self.values() + 2 * self.telling) as f64;
        let cited = if self.is_cited { 1.0 } else { 0.0 };
        values + self.rare + self.words + 0.5 * self.asked + 0.2 * self.near + cited
    }

    pub(crate) fn values(&self) -> usize {
        self.held[0].len()
    }

    /// Whether both stand for the same part of a statement.
    pub(crate) fn competes(&self, other: &Self) -> bool {
        let kind = usize::from(self.values() == 0);
        self.held[kind]
            .iter()
            .any(|own| other.held[kind].contains(own))
    }
}

/// Lines before and behind a line that still belong to its subject.
const AROUND: usize = 2;

/// Every line that holds something of `news`, the likeliest first.
pub(crate) fn carriers(sources: &[Source], news: &News, cited: &[usize]) -> Vec<Carrier> {
    let sum = |words: &Words, terms: &[(Term, f64)]| -> f64 {
        let held = terms.iter().filter(|(_, weight)| *weight > 0.0);
        let held = held.filter(|(term, _)| holds(words, term));
        held.map(|(_, weight)| weight).sum()
    };
    let all_lines = || sources.iter().flat_map(|source| &source.lines);
    let rare = news
        .values
        .iter()
        .map(|fact| rarity(all_lines().filter(|line| line.states(fact)).count()));
    let rare: Vec<f64> = rare.collect();
    let mut found = Vec::new();
    for (at, source) in sources.iter().enumerate() {
        for (number, line) in source.lines.iter().enumerate() {
            let has_value = |at: &usize| line.states(&news.values[*at]);
            let values: Vec<usize> = (0..news.values.len()).filter(has_value).collect();
            let has_word =
                |at: &usize| news.words[*at].1 > 0.0 && holds(&line.words, &news.words[*at].0);
            let words: Vec<usize> = (0..news.words.len()).filter(has_word).collect();
            if values.is_empty() && words.is_empty() {
                continue;
            }
            let last = (number + AROUND).min(source.lines.len() - 1);
            let around = &source.lines[number.saturating_sub(AROUND)..=last];
            // The first line says what a paper is.
            let around = source.lines[..1].iter().chain(around);
            let mut near: Words = around.flat_map(|line| line.words.clone()).collect();
            near.extend(source.head.iter().cloned());
            let is_telling = |at: &&usize| is_telling(&news.values[**at]);
            found.push(Carrier {
                spot: Spot {
                    source: at,
                    line: number,
                },
                telling: values.iter().filter(is_telling).count(),
                rare: values.iter().map(|at| rare[*at]).sum(),
                words: words.iter().map(|at| news.words[*at].1).sum(),
                held: [values, words],
                asked: sum(&line.words, &news.asked),
                near: sum(&near, &news.asked),
                is_cited: cited.contains(&(at + 1)),
            });
        }
    }
    found.sort_by(|a, b| b.score().total_cmp(&a.score()));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::word_term;

    #[test]
    fn a_number_behind_the_last_dot_belongs_to_the_sentence_before_it() {
        let said =
            statements("Es kostet 12 Euro. [2] Bezahlt ist es laut Quellen 1, 3 und 4 schon.");
        let cited: Vec<_> = said.iter().map(|one| one.cited.clone()).collect();
        assert_eq!(cited, [vec![2], vec![1, 3, 4]]);
        // A list that names them first keeps them.
        let list = statements("Hier sind sie:\n[1] Der Vertrag\n[2] Die Rechnung");
        let cited: Vec<_> = list.iter().map(|one| one.cited.clone()).collect();
        assert_eq!(cited, [vec![], vec![1], vec![2]]);
    }

    #[test]
    fn a_word_is_found_inside_a_longer_one_and_a_short_piece_is_not() {
        let holds = |text: &str, word: &str| holds(&tokens(text), &word_term(word));
        assert!(holds("Protokoll der Vorstandssitzung", "sitzung"));
        assert!(holds("Ergebnisse der Herbstregatta", "regatten"));
        assert!(!holds("Der Vorrat reicht", "rat"));
        assert!(!holds("Rechnung A2024", "2024"));
    }
}
