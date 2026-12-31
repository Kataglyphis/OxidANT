//! The lines an answer comes from, for a person to check at one glance. A wrong mark is worse than none.

use std::collections::HashSet;
use std::ops::Range;

use crate::carry::{
    carriers, holds, is_same, is_telling, says, Carrier, News, Source, Spot, Statement, Words,
};
use crate::facts::{facts, Fact};
use crate::query::{cut, EXCERPT_CHARS};
use crate::words::{tokens, word_term, Term};

/// Marked lines of one source; more of them show a reader nothing.
const LINES: usize = 3;
/// Lines one sentence may come from.
const OF_A_STATEMENT: usize = 3;
/// Two lines this close to each other in their score are equally likely.
const CLOSE: f64 = 0.25;
/// So much stands before a marked line when another part of the source has to be shown.
const LEAD_CHARS: usize = 200;

/// Where in a source an answer stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    /// The number of the place, as an answer names it.
    pub place: u32,
    /// What to show of the place: its own excerpt, or another part of it when the lines stand outside that one.
    pub excerpt: String,
    /// Whole rows, lines or sentences of `excerpt` in bytes, in its order.
    pub lines: Vec<Range<usize>>,
}

/// The lines `statement` comes from, the surest first; empty when that is not sure.
pub(crate) fn lines_of(statement: &Statement, question: &str, sources: &[Source]) -> Vec<Spot> {
    let mut news = News::of(statement, question, sources);
    let mut found: Vec<Spot> = Vec::new();
    let named = |spot: &Spot, news: &News| {
        // "Adlerhorst 867" at the foot of a page of "Adlerhorst 867.pdf" is no answer.
        let line = &sources[spot.source].lines[spot.line];
        let mut held = news.values.iter().filter(|fact| line.states(fact));
        held.all(|fact| {
            sources[spot.source]
                .head_facts
                .iter()
                .any(|own| is_same(fact, own))
        })
    };
    let mut only_named = Vec::new();
    while !news.values.is_empty() && found.len() < OF_A_STATEMENT {
        let mut carriers = carriers(sources, &news, &statement.cited);
        carriers.retain(|one| one.values() > 0);
        let spots = surest(&carriers, &found, &news, sources);
        if spots.is_empty() {
            break;
        }
        let spots: Vec<Spot> = spots.into_iter().map(|one| one.spot).collect();
        only_named.extend(spots.iter().filter(|spot| named(spot, &news)));
        let line = |spot: &Spot| &sources[spot.source].lines[spot.line];
        news.values
            .retain(|fact| !spots.iter().any(|spot| line(spot).states(fact)));
        found.extend(spots);
    }
    let said = facts(&format!("{question} {}", statement.text));
    news.values.clear();
    let by_words = carriers(sources, &news, &statement.cited);
    let line = surest(&by_words, &found, &news, sources)
        .into_iter()
        .filter(|one| {
            let line = &sources[one.spot.source].lines[one.spot.line];
            // Beside a value only a line that says most of the rest, and nothing of another day or amount.
            let is_said =
                |fact: &Fact| !is_telling(fact) || said.iter().any(|own| is_same(own, fact));
            found.is_empty() || says_most(one, &news) && line.facts.iter().all(is_said)
        });
    let line: Vec<Spot> = line.map(|one| one.spot).collect();
    found.extend(line);
    if only_named.len() < found.len() {
        found.retain(|spot| !only_named.contains(spot));
    }
    found
}

/// The best of `carriers` that is not `found` yet; none when another one is as good or too little speaks for it.
fn surest<'a>(
    carriers: &'a [Carrier],
    found: &[Spot],
    news: &News,
    sources: &[Source],
) -> Vec<&'a Carrier> {
    let mut fresh = carriers.iter().filter(|one| !found.contains(&one.spot));
    let Some(first) = fresh.next() else {
        return Vec::new();
    };
    let rest: Vec<&Carrier> = fresh.filter(|other| first.competes(other)).collect();
    if !is_sure(first, rest.is_empty(), sources, news) {
        return Vec::new();
    }
    let is_tie = |other: &&Carrier| {
        first.score() - other.score() < CLOSE && !says_the_same(sources, first.spot, other.spot)
    };
    let ties = rest.into_iter().filter(is_tie);
    let all: Vec<&Carrier> = std::iter::once(first).chain(ties).collect();
    // The same amount in two lines of one paper: no rule knows which one is meant, so a person gets to see both.
    let is_one_paper = |other: &&Carrier| other.spot.source == first.spot.source;
    let is_shown = first.telling > 0 && all.len() <= LINES && all.iter().all(is_one_paper);
    if all.len() == 1 || is_shown {
        all
    } else {
        Vec::new()
    }
}

fn says_the_same(sources: &[Source], one: Spot, other: Spot) -> bool {
    let words = |spot: Spot| {
        let line = &sources[spot.source].lines[spot.line];
        line.words.iter().map(|(_, word)| word.as_str())
    };
    words(one).eq(words(other))
}

/// Whether a line holds half of the words of a statement, and at least two.
fn says_most(line: &Carrier, news: &News) -> bool {
    let all: f64 = news.words.iter().map(|(_, weight)| weight).sum();
    line.words >= 2.0 && line.words * 2.0 >= all
}

/// Whether enough of a statement stands in a line.
fn is_sure(line: &Carrier, is_alone: bool, sources: &[Source], news: &News) -> bool {
    let beside = line.words + line.asked;
    if line.telling > 0 {
        return is_alone || beside > 0.0 || line.near > 0.0;
    }
    if line.values() > 0 {
        return beside > 0.0 && line.rare + beside >= 1.0;
    }
    let own = &sources[line.spot.source].lines[line.spot.line].words;
    let said = |(_, word): &&(Range<usize>, String)| {
        let terms = news.words.iter().chain(&news.asked);
        let word = vec![(0..0, word.clone())];
        terms.into_iter().any(|(term, _)| holds(&word, term))
    };
    // "Name: Öztürk, Selin" says little else than the answer.
    let is_all_said = own.iter().filter(said).count() * 2 >= own.len();
    says_most(line, news)
        || line.words >= 1.0 && (line.asked >= 1.0 || line.is_cited && is_all_said)
}

/// The first line of each place that holds all `words` a list was made by, as the question writes them.
pub(crate) fn lines_with(words: &[String], sources: &[Source]) -> Vec<Spot> {
    let folded = words.iter().flat_map(|word| tokens(word));
    let terms: Vec<Term> = folded.map(|(_, word)| word_term(&word)).collect();
    if terms.is_empty() {
        return Vec::new();
    }
    let first = |(at, source): (usize, &Source)| {
        let position = |has: &dyn Fn(&Words, &Term) -> bool| {
            let mut lines = source.lines.iter();
            lines.position(|line| terms.iter().all(|term| has(&line.words, term)))
        };
        // The line with "Garten" itself, and only without one that with "Kindergarten".
        let line = position(&says).or_else(|| position(&holds))?;
        Some(Spot { source: at, line })
    };
    sources.iter().enumerate().filter_map(first).collect()
}

/// The part of a place its page shows, with the lines in it.
pub(crate) fn shown(
    place: usize,
    text: &str,
    excerpt: &str,
    mut lines: Vec<Range<usize>>,
) -> Option<Evidence> {
    let mut seen = HashSet::new();
    lines.retain(|line| seen.insert(line.start));
    lines.truncate(LINES);
    lines.sort_by_key(|line| line.start);
    let first = lines.first()?.start;
    let is_whole = |excerpt: &str| within(text, excerpt, &lines).len() == lines.len();
    let excerpt = if is_whole(excerpt) {
        excerpt.to_owned()
    } else {
        cut(text, lead(text, first), EXCERPT_CHARS)
    };
    let lines = within(text, &excerpt, &lines);
    let evidence = Evidence {
        place: u32::try_from(place + 1).ok()?,
        excerpt,
        lines,
    };
    (!evidence.lines.is_empty()).then_some(evidence)
}

/// A little before byte `at`, where a line begins.
fn lead(text: &str, at: usize) -> usize {
    let from = text.floor_char_boundary(at.saturating_sub(LEAD_CHARS));
    text[from..at].find('\n').map_or(from, |end| from + end + 1)
}

/// `lines` of `text` as they stand in its `excerpt`; one that is cut is left out.
fn within(text: &str, excerpt: &str, lines: &[Range<usize>]) -> Vec<Range<usize>> {
    let before = if excerpt.starts_with("… ") && !text.starts_with("… ") {
        "… ".len()
    } else {
        0
    };
    let part = &excerpt[before..];
    let part = match part.strip_suffix(" …") {
        Some(cut) if !text.ends_with(part) => cut,
        _ => part,
    };
    let Some(from) = text.find(part) else {
        return Vec::new();
    };
    let inside = |line: &&Range<usize>| line.start >= from && line.end <= from + part.len();
    let moved = |line: &Range<usize>| line.start - from + before..line.end - from + before;
    lines.iter().filter(inside).map(moved).collect()
}
