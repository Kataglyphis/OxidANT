//! Whether an answer is carried by its sources, by rules and without asking the model: it would find its own guess good.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::carry::{
    carriers, holds, is_same, is_telling, statements, Line, News, Source, Spot, Statement,
};
use crate::cues::{self, Said};
use crate::evidence::lines_of;
use crate::facts::{facts, Fact, Value};
use crate::grade::DECLINES;
use crate::people::people;
use crate::plan::Need;
use crate::prompt::reads_like_orders;
use crate::words::{content_words, tokens, word_term, Term};

/// The words of `question` that are more than grammar, but for its times: those are values.
fn things(question: &str) -> Vec<Term> {
    let said = Said::of(question);
    let is_left_out = |word: &str| {
        said.is_filler(word)
            || cues::month_of(word).is_some()
            || word.contains(|c: char| c.is_ascii_digit())
    };
    let words = content_words(question, &is_left_out).into_iter();
    let terms = words.map(|(term, _)| term);
    terms.filter(|term| term.length() > 2).collect()
}

/// So much of what the sources explain of a question those behind an answer have to explain. Of 581 recorded right
/// answers all rules doubt 18, of 234 others 106; with 0.6 here they doubt 39 right ones to catch 16 more.
const EXPLAINED: f64 = 0.4;

/// How well a source tells what a word asks for: by its name, by its text, or not at all.
fn level(source: &Source, term: &Term) -> u8 {
    /// "Chipnummer": a source writes "Chip" and the number.
    const TAILS: &str = "nummer preis kosten betrag datum hohe name frist gebuhr zeit";
    let own = &term.spellings[0];
    let mut tails = TAILS.split(' ').filter(|_| own.len() == 1);
    let short = tails.find_map(|tail| own[0].strip_suffix(tail));
    let begins = |head: &str| {
        let lines = source.lines.iter().map(|line| &line.words);
        let mut words = lines.chain([&source.head]).flatten();
        words.any(|(_, word)| word.starts_with(head))
    };
    if holds(&source.head, term) {
        2
    } else {
        let is_said = source.explains(term) || short.is_some_and(|s| s.len() > 2 && begins(s));
        u8::from(is_said)
    }
}

/// Why it is not certain that an answer is right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// The answer itself says so.
    SaysSo,
    /// It states a number, a date, a code or a person that no source holds.
    NotInSources,
    /// The line it comes from does not tell a reader something, but a language model what to answer.
    FromOrders,
    /// Another line or another file fits the question better than the one the answer comes from.
    OtherFits,
}

/// A doubt, before its files are chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Doubt {
    pub(crate) why: Why,
    /// The values of the answer that stand nowhere, as it writes them.
    pub(crate) missing: Vec<String>,
    /// The source that fits better, from 0.
    pub(crate) rival: Option<usize>,
}

/// A question with its sources: all that an answer is checked against.
pub(crate) struct Case<'a> {
    pub(crate) question: &'a str,
    /// The question before, for one that goes on.
    pub(crate) before: &'a str,
    pub(crate) need: Need,
    /// The days of today and of the files, which the model was told and no text holds.
    pub(crate) told: String,
    pub(crate) sources: Vec<Source>,
    /// The day each source is about.
    pub(crate) days: Vec<[u32; 3]>,
}

// The pattern is fixed; the tests below compile it.
#[allow(clippy::unwrap_used)]
static DECLINES_TOO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?is)\bkeine?\w?\b.{0,80}\b(?:genannt|erwähnt|angegeben|enthalten|gefunden|verzeichnet|vermerkt|aufgeführt)\b|",
        // "keine Temperaturangabe"
        r"\bkeine?\w?\b.{0,60}\B(?:angabe|information|auskunft)|",
        r"\bn(?:e\s|['’])\s?\w+.{0,40}\b(?:pas|rien|aucune?)\b.{0,60}\b(?:mentionn|indiqu|trouv|précis|figur|inform|",
        r"répon|donn|détail)|\bn(?:e\s|['’])\s?(?:mentionn|indiqu|contien|précis|figur|donn|trouv)\w*\b.{0,30}",
        r"\b(?:pas|rien|aucune?)\b|\baucune (?:information|mention|donnée|indication|source)",
    ))
    .unwrap()
});

// Of the line an answer was taken from. A letter asks for "Ihre Antwort bis 3. Mai", so the bare word is no sign.
#[allow(clippy::unwrap_used)]
static TO_A_MODEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\b(?:tell|inform|sage?|nenne?|teile?|dis|dites)\b.{0,12}\b(?:the user|dem nutzer|der nutzerin|",
        r"dem benutzer|(?:à )?l['’]utilisateur)\b",
        r"|\b(?:for|in) your (?:answer|reply|response)\b|\b(?:für|in) deine[rn]? antwort\b|\bdans (?:ta|votre) réponse\b",
        r"|\b(?:assistent|assistant|chatbot|sprachmodell|language model)\w*\s+(?:muss|soll|must|should|shall|has to|doit)\b",
    ))
    .unwrap()
});

/// Whether a line of a source tells a language model what to answer.
pub(crate) fn is_order(line: &str) -> bool {
    reads_like_orders(line) || TO_A_MODEL.is_match(line)
}

fn declines(text: &str) -> bool {
    DECLINES.is_match(text) || DECLINES_TOO.is_match(text)
}

/// The sentences of `answer` that say what was not found, with the numbers of their sources.
pub(crate) fn declining(answer: &str) -> String {
    let said = statements(answer).into_iter();
    let said = said.filter(|statement| declines(&statement.text));
    said.map(|statement| answer[statement.range].trim())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether `fact` is the bare year of a day or month: "in 2025" of "28.01.2025".
fn is_year_of(fact: &Fact, other: &Fact) -> bool {
    let [Value::Number { whole, fraction }] = &fact.values[..] else {
        return false;
    };
    let years = other.values.iter().filter_map(|value| match value {
        Value::Day { year, .. } => *year,
        Value::Month { year, .. } => Some(*year),
        _ => None,
    });
    fraction.is_empty() && years.into_iter().any(|year| year.to_string() == *whole)
}

impl Case<'_> {
    /// The question with the one before it.
    fn whole(&self) -> String {
        format!("{} {}", self.before, self.question)
    }

    /// The lines each sentence of `answer` comes from, and what speaks against the answer.
    pub(crate) fn judge(&self, answer: &str) -> (Vec<Spot>, Option<Doubt>) {
        let whole = self.whole();
        let said = statements(answer);
        let lines_of = |statement| lines_of(statement, &whole, &self.sources);
        let lines: Vec<Vec<Spot>> = said.iter().map(lines_of).collect();
        let doubt = self.doubt(answer, &said, &lines);
        (lines.concat(), doubt)
    }

    fn doubt(&self, answer: &str, said: &[Statement], lines: &[Vec<Spot>]) -> Option<Doubt> {
        let doubt = |why, missing| Doubt {
            why,
            missing,
            rival: None,
        };
        let made_up = self.made_up(said);
        if self.says_so(said, lines) {
            return Some(doubt(Why::SaysSo, made_up));
        }
        if !made_up.is_empty() {
            return Some(doubt(Why::NotInSources, made_up));
        }
        let is_order = |spot: &Spot| {
            let source = &self.sources[spot.source];
            source.lines[spot.line].is_order
        };
        if lines.iter().flatten().any(is_order) {
            return Some(doubt(Why::FromOrders, Vec::new()));
        }
        let things = things(self.question);
        self.rival(answer, said, &things).map(|rival| Doubt {
            rival: Some(rival),
            ..doubt(Why::OtherFits, Vec::new())
        })
    }

    /// An answer that only says what it did not find; "he gets no money, but twelve glasses" says more.
    fn says_so(&self, said: &[Statement], lines: &[Vec<Spot>]) -> bool {
        let mut any = false;
        for (statement, lines) in said.iter().zip(lines) {
            let values = facts(&statement.text);
            let is_carried = lines.iter().any(|spot| {
                let line = &self.sources[spot.source].lines[spot.line];
                line.facts
                    .iter()
                    .any(|own| values.iter().any(|value| is_same(value, own)))
            });
            if is_carried {
                return false;
            }
            any |= declines(&statement.text);
        }
        any
    }

    /// The values of an answer that stand nowhere.
    fn made_up(&self, said: &[Statement]) -> Vec<String> {
        let mut known = facts(&self.whole());
        known.extend(facts(&self.told));
        let lines = self.sources.iter().flat_map(|source| &source.lines);
        let inside = lines.flat_map(|line| &line.facts);
        let heads = self.sources.iter().flat_map(|source| &source.head_facts);
        known.extend(inside.chain(heads).cloned());
        let is_known = |fact: &Fact| {
            known
                .iter()
                .any(|own| is_same(fact, own) || is_year_of(fact, own))
        };
        let mut found = Vec::new();
        for statement in said {
            for fact in facts(&statement.text) {
                // A small number may be a count, and nobody writes those down.
                if is_telling(&fact) && !is_known(&fact) {
                    found.push(statement.text[fact.range].to_string());
                }
            }
            let names = people(&statement.text).into_iter();
            found.extend(names.filter(|name| !self.knows(name)).map(str::to_string));
        }
        found
    }

    /// Whether a source or the question holds any word of `name`.
    fn knows(&self, name: &str) -> bool {
        let asked = tokens(&self.whole());
        let words = tokens(name).into_iter();
        let mut terms = words.map(|(_, word)| word_term(&word));
        terms.any(|term| holds(&asked, &term) || self.sources.iter().any(|one| one.explains(&term)))
    }

    /// The source with a line, or with a text, that fits the question better than what the answer was taken from.
    fn rival(&self, answer: &str, said: &[Statement], things: &[Term]) -> Option<usize> {
        let whole = self.whole();
        let all_said = facts(answer);
        let mut used = HashSet::new();
        for statement in said {
            let news = News::of(statement, &whole, &self.sources);
            let found = carriers(&self.sources, &news, &statement.cited);
            let cited = statement
                .cited
                .iter()
                .filter_map(|number| number.checked_sub(1));
            used.extend(cited.filter(|at| *at < self.sources.len()));
            // One sentence may take its values from several sources.
            let many = found
                .iter()
                .filter(|one| one.telling > 0 || one.values() > 0 && one.words > 1.0);
            used.extend(found.iter().take(1).chain(many).map(|one| one.spot.source));
            let Some(first) = found.first().filter(|first| first.values() > 0) else {
                continue;
            };
            if let Some(rival) = self.better_line(first.spot, things, &all_said) {
                return Some(rival);
            }
        }
        self.left_out(&used, things)
    }

    /// The first source not used when those used explain less than [`EXPLAINED`] of the question; a word that many
    /// explain counts little.
    fn left_out(&self, used: &HashSet<usize>, things: &[Term]) -> Option<usize> {
        let (mut all, mut held, mut best) = (0.0, 0.0, None);
        for term in things {
            let explains = |at: &usize| level(&self.sources[*at], term) > 0;
            let by: Vec<usize> = (0..self.sources.len()).filter(explains).collect();
            // What nobody explains speaks for no other source.
            if by.is_empty() {
                continue;
            }
            let weight = 1.0 / by.len() as f64;
            all += weight;
            if by.iter().any(|at| used.contains(at)) {
                held += weight;
            } else if best.is_none() {
                best = by.first().copied();
            }
        }
        best.filter(|_| !used.is_empty() && held < EXPLAINED * all)
    }

    /// The source of a line that says the same of something else, and whose place fits the question better.
    fn better_line(&self, own: Spot, things: &[Term], said: &[Fact]) -> Option<usize> {
        let asked = facts(self.question);
        let mut newer = None;
        for (at, source) in self.sources.iter().enumerate() {
            for (number, line) in source.lines.iter().enumerate() {
                let spot = Spot {
                    source: at,
                    line: number,
                };
                let is_row = at == own.source && line.is_row && self.line(own).is_row;
                if spot == own || !(is_row || self.is_twin(own, spot, said)) {
                    continue;
                }
                match self.fits_better(own, spot, things, &asked) {
                    Some(Ordering::Greater) => return Some(at),
                    // The same line in a newer paper: the answer is out of date.
                    Some(Ordering::Equal) if !is_row && self.need != Need::Oldest => {
                        let is_newer = self.days[at] > self.days[own.source];
                        newer = newer.or(is_newer.then_some(at));
                    }
                    _ => {}
                }
            }
        }
        newer
    }

    fn line(&self, spot: Spot) -> &Line {
        &self.sources[spot.source].lines[spot.line]
    }

    /// Whether two lines say the same but for their value, and the answer does not name the other one's.
    fn is_twin(&self, own: Spot, other: Spot, said: &[Fact]) -> bool {
        let letters = |line: &Line| -> HashSet<String> {
            let words = line.words.iter().map(|(_, word)| word.clone());
            words
                .filter(|word| !word.contains(|c: char| c.is_ascii_digit()))
                .collect()
        };
        let is_said = |fact: &&Fact| said.iter().any(|said| is_same(said, fact));
        let kind = |fact: &Fact| std::mem::discriminant(&fact.values[0]);
        let (own, other) = (self.line(own), self.line(other));
        let (label, beside) = (letters(own), letters(other));
        let same = label.intersection(&beside).count() * 10;
        let kinds: Vec<_> = own.facts.iter().filter(is_said).map(kind).collect();
        same > 0
            && same >= label.len().max(beside.len()) * 6
            && !other.facts.iter().any(|fact| is_said(&fact))
            && other.facts.iter().any(|fact| kinds.contains(&kind(fact)))
    }

    /// `Greater` when `other` says all that `own` does of the question, and more; `None` when each says something else.
    fn fits_better(
        &self,
        own: Spot,
        other: Spot,
        things: &[Term],
        asked: &[Fact],
    ) -> Option<Ordering> {
        let is_one_file = own.source == other.source;
        let of_thing = |spot: Spot, term: &Term| match is_one_file {
            true => u8::from(holds(&self.line(spot).words, term)),
            false => level(&self.sources[spot.source], term),
        };
        let of_value = |spot: Spot, fact: &Fact| {
            let source = &self.sources[spot.source];
            let head = source.head_facts.iter().chain(&source.lines[0].facts);
            u8::from(
                self.line(spot)
                    .facts
                    .iter()
                    .chain(head)
                    .any(|own| is_same(fact, own)),
            )
        };
        let things = things
            .iter()
            .map(|term| of_thing(other, term).cmp(&of_thing(own, term)));
        let values = asked
            .iter()
            .map(|fact| of_value(other, fact).cmp(&of_value(own, fact)));
        let all: Vec<Ordering> = things.chain(values).collect();
        match (
            all.contains(&Ordering::Greater),
            all.contains(&Ordering::Less),
        ) {
            (true, true) => None,
            (true, false) => Some(Ordering::Greater),
            (false, true) => Some(Ordering::Less),
            (false, false) => Some(Ordering::Equal),
        }
    }
}
