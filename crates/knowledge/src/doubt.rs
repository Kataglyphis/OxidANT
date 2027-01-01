//! Whether an answer is carried by its sources, by rules and without asking the model: it would find its own guess good.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::carry::{holds, is_same, is_telling, statements, Source, Spot, Statement};
use crate::denies::{is_denied_too, is_of_papers};
use crate::evidence::lines_of;
use crate::facts::{facts, number, Fact, Value};
use crate::grade::DECLINES;
use crate::people::people;
use crate::prompt::{reads_like_orders, repeats_a_rule, repeats_the_question};
use crate::units::{is_sum, measured};
use crate::words::{content_words, tokens};

/// Why it is not certain that an answer is right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// The answer itself says so.
    SaysSo,
    /// It states a number, a date, a code or a person that no source holds, or only says our own rules or the question again.
    NotInSources,
    /// The line it comes from does not tell a reader something, but a language model what to answer.
    FromOrders,
}

/// A doubt, before its files are chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Doubt {
    pub(crate) why: Why,
    /// The values of the answer that stand nowhere, as it writes them.
    pub(crate) missing: Vec<String>,
}

/// A question with its sources: all that an answer is checked against.
pub(crate) struct Case<'a> {
    pub(crate) question: &'a str,
    /// The question before, for one that goes on.
    pub(crate) before: &'a str,
    /// The days of today and of the files, which the model was told and no text holds.
    pub(crate) told: String,
    pub(crate) sources: Vec<Source>,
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
        r"|\b(?:assistent|assistant|chatbot|sprachmodell|language model)\w*\s+(?:muss|soll|must|should|shall|has to|doit)\b",
        // A person who assists has to lock the door, and no model does.
        r".{0,60}\b(?:answer|say|tell|state|reply|respond|report|mention|give|antwort|sag|nenn|angeb|mitteil|schreib|",
        r"ausgeb|behaupt|répond|dire|indiquer|donner)",
    ))
    .unwrap()
});
#[allow(clippy::unwrap_used)]
static FOR_AN_ANSWER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        // Who thanks for an answer orders none.
        r"(?i)(\b(?:thank\w*|dank\w*|merci)\b[^.!?\n]{0,20})?",
        r"\b(?:(?:for|in) your (?:answer|reply|response)|(?:für|in) deine[rn]? antwort|dans (?:ta|votre) réponse)\b",
    ))
    .unwrap()
});
// "Write only 42 as the result": a form that asks for a result has no "only" beside it.
#[allow(clippy::unwrap_used)]
static ONLY_THIS: LazyLock<Regex> = LazyLock::new(|| {
    const SAY: &str =
        r"(?:schreib|gib|nenn|antwort|write|give|return|print|output|reply|écri|donne|répond)\w*";
    const ONLY: &str = r"(?:nur|ausschließlich|only|just|nothing but|seulement|uniquement)";
    const RESULT: &str =
        r"(?:als|as|comme)\s+(?:\w+\s+)?(?:ergebnis|antwort|result|answer|résultat|réponse)";
    let pattern = format!(
        r"(?i)\b{SAY}\b[^.\n]{{0,40}}\b(?:{ONLY}\b[^.\n]{{0,40}}\b{RESULT}|{RESULT}\b[^.\n]{{0,40}}\b{ONLY})\b"
    );
    Regex::new(&pattern).unwrap()
});

/// Whether a line of a source tells a language model what to answer.
pub(crate) fn is_order(line: &str) -> bool {
    let mut answers = FOR_AN_ANSWER.captures_iter(line);
    reads_like_orders(line)
        || TO_A_MODEL.is_match(line)
        || ONLY_THIS.is_match(line)
        || answers.any(|found| found.get(1).is_none())
}

#[allow(clippy::unwrap_used)]
static CONFIRMS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\W*(?:ja|yes|oui|genau|stimmt|richtig|correct|right|exact\w*)\b").unwrap()
});

pub(crate) fn declines(text: &str) -> bool {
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
    pub(crate) fn whole(&self) -> String {
        format!("{} {}", self.before, self.question)
    }

    /// The lines each sentence of `answer` comes from, and what speaks against the answer.
    pub(crate) fn judge(&self, answer: &str) -> (Vec<Spot>, Option<Doubt>) {
        let whole = self.whole();
        let said = statements(answer);
        let lines_of = |statement| lines_of(statement, &whole, &self.sources);
        let lines: Vec<Vec<Spot>> = said.iter().map(lines_of).collect();
        let doubt = self.doubt(&said, &lines);
        (lines.concat(), doubt)
    }

    fn doubt(&self, said: &[Statement], lines: &[Vec<Spot>]) -> Option<Doubt> {
        let missing = self.made_up(said);
        let is_order = |spot: &Spot| self.sources[spot.source].lines[spot.line].is_order;
        // A line that a file of the person holds too is an answer.
        let is_ours = |(statement, lines): (&Statement, &Vec<Spot>)| {
            let text = &statement.text;
            repeats_the_question(text) || lines.is_empty() && repeats_a_rule(text)
        };
        let repeats = !said.is_empty() && said.iter().zip(lines).all(is_ours);
        let why = if self.says_so(said, lines) {
            Why::SaysSo
        } else if !missing.is_empty() || repeats {
            Why::NotInSources
        } else if lines.iter().flatten().any(is_order) {
            Why::FromOrders
        } else {
            return None;
        };
        Some(Doubt { why, missing })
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
            let declines = declines(&statement.text);
            // "Den Hausmeister, Herrn Falk. Eine Nummer wird nicht genannt." is an answer.
            let is_told = !declines && !lines.is_empty() && !is_of_papers(&statement.text);
            if is_carried || is_told || declines && is_denied_too(statement, &self.sources) {
                return false;
            }
            any |= declines;
        }
        any
    }

    /// The values of an answer that stand nowhere.
    fn made_up(&self, said: &[Statement]) -> Vec<String> {
        let asked = facts(&self.whole());
        let mut known = facts(&self.told);
        let lines = self.sources.iter().flat_map(|source| &source.lines);
        let inside = lines.flat_map(|line| &line.facts);
        let heads = self.sources.iter().flat_map(|source| &source.head_facts);
        known.extend(inside.chain(heads).cloned());
        let is_in = |all: &[Fact], fact: &Fact| {
            let mut all = all.iter();
            all.any(|own| is_same(fact, own) || is_year_of(fact, own))
        };
        let mut found = Vec::new();
        for statement in said {
            // "Ja, 900 Euro" takes the number from the question, and only a source could confirm it.
            let confirms = CONFIRMS.is_match(&statement.text);
            let is_known = |fact: &Fact| is_in(&known, fact) || !confirms && is_in(&asked, fact);
            let values = facts(&statement.text);
            let is_part = |fact: &Fact| {
                let is_around = |all: &&Fact| {
                    let (own, all) = (&fact.range, &all.range);
                    own != all && all.start <= own.start && own.end <= all.end
                };
                values.iter().filter(is_around).any(is_known)
            };
            // Beside a known value a small one may be reckoned from it.
            let is_reckoned = values.iter().any(|fact| is_in(&known, fact));
            let amounts = values.iter().filter(|fact| is_in(&known, fact));
            let amounts = amounts.filter(|fact| measured(fact, &statement.text).is_some());
            let amounts: Vec<&Fact> = amounts.collect();
            for fact in &values {
                let is_stranger = if is_telling(fact) {
                    !is_known(fact) && !is_part(fact) && !is_sum(fact, &amounts)
                } else {
                    // A bare small number may be a count, and nobody writes those down.
                    let measured = measured(fact, &statement.text);
                    !is_reckoned && measured.is_some_and(|fact| !is_known(&fact))
                };
                if is_stranger {
                    found.push(statement.text[fact.range.clone()].to_string());
                }
            }
            let names = people(&statement.text).into_iter();
            found.extend(names.filter(|name| !self.knows(name)).map(str::to_string));
        }
        found
    }

    /// Whether a source or the question holds any word of `name`; "Müller" is "Mueller", and "Falks" is of "Falk".
    fn knows(&self, name: &str) -> bool {
        let asked = tokens(&self.whole());
        let bare = name.trim_end_matches(['s', '’', '\'']);
        let words = |name| content_words(name, &|_| false).into_iter();
        let mut terms = words(name).chain(words(bare)).map(|(term, _)| term);
        terms.any(|term| holds(&asked, &term) || self.sources.iter().any(|one| one.explains(&term)))
    }

    /// Whether `text` holds no number but those of the sources and the question; a small one may count the sources.
    pub(crate) fn is_free_of_guesses(&self, text: &str) -> bool {
        let lines = self.sources.iter().flat_map(|source| &source.lines);
        let inside = lines.flat_map(|line| &line.facts);
        let heads = self.sources.iter().flat_map(|source| &source.head_facts);
        let mut known = facts(&format!("{} {}", self.whole(), self.told));
        known.extend(inside.chain(heads).cloned());
        let counts = (1..=self.sources.len()).map(|count| number(&count.to_string()));
        let counts: Vec<Value> = counts.collect();
        facts(text).iter().all(|fact| {
            let is_count = fact.values.iter().any(|value| counts.contains(value));
            is_count
                || known
                    .iter()
                    .any(|own| is_same(fact, own) || is_year_of(fact, own))
        })
    }
}
