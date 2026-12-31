//! What a page tells beside an answer: the lines it comes from, or that it is not certain and which files fit best.

use std::collections::HashSet;
use std::ops::Range;

use crate::answer::{AnswerFilter, Ask};
use crate::carry::{Source, Spot};
use crate::days;
use crate::doubt::{declining, Case, Doubt, Why};
use crate::evidence::{lines_with, shown, Evidence};
use crate::prompt::{day, orders, today};
use crate::query::{Found, Place};
use crate::tell::Voice;

/// Files a person looks at when the answer is not certain.
const BEST_FILES: usize = 3;

/// An answer nobody should take for certain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsure {
    pub why: Why,
    /// The numbers, dates and people of the answer that stand in no source, as it writes them.
    pub missing: Vec<String>,
    /// The numbers of the places that fit best, the best first, each of another file.
    pub places: Vec<u32>,
    /// What to show in place of the answer: that it was not found for certain, and those files. A guess is not in it.
    pub text: String,
}

fn source(place: &Place) -> Source {
    let out: Vec<Range<usize>> = orders(&place.text);
    Source::of(&place.file.path.replace('/', " / "), &place.text, &out)
}

/// The day a place is about, for an order in time.
fn day_of(place: &Place) -> [u32; 3] {
    let path = &place.file.path;
    let name = path.rsplit('/').next().unwrap_or(path);
    let written = days::in_name(name).or_else(|| days::in_text(&place.text));
    written
        .unwrap_or_else(|| days::Day::of_time(place.file.mtime_ns))
        .last()
}

fn evidence(places: &[Place], sources: &[Source], spots: &[Spot]) -> Vec<Evidence> {
    let of_place = |(at, place): (usize, &Place)| {
        let lines = spots.iter().filter(|spot| spot.source == at);
        let lines = lines.map(|spot| sources[at].lines[spot.line].range.clone());
        shown(at, &place.text, &place.excerpt, lines.collect())
    };
    places.iter().enumerate().filter_map(of_place).collect()
}

/// The lines of the places in which the words of a counted list stand; a name alone marks nothing.
pub(crate) fn told(found: &Found) -> Vec<Evidence> {
    let sources: Vec<Source> = found.places.iter().map(source).collect();
    let spots = lines_with(&found.aim.by_text, &sources);
    evidence(&found.places, &sources, &spots)
}

/// Checks the words of a model against the first `shown` places. An answer in doubt has no lines: they would vouch for it.
pub(crate) fn check(
    ask: &Ask,
    found: &Found,
    shown: usize,
    answer: &str,
) -> (Vec<Evidence>, Option<Unsure>) {
    let places = &found.places[..shown.min(found.places.len())];
    let days_told = places.iter().map(|place| place.file.mtime_ns);
    let days_told: Vec<String> = days_told.chain([today()]).map(day).collect();
    let before = ask.before.as_ref().map(|turn| turn.question.as_str());
    let case = Case {
        question: &ask.question,
        before: before.unwrap_or_default(),
        need: found.aim.need,
        told: days_told.join(" "),
        sources: places.iter().map(source).collect(),
        days: places.iter().map(day_of).collect(),
    };
    let (spots, doubt) = case.judge(answer);
    match doubt {
        None => (evidence(places, &case.sources, &spots), None),
        Some(doubt) => {
            let own = match doubt.why {
                // With a number that stands nowhere its words are a guess too.
                Why::SaysSo if doubt.missing.is_empty() => declining(answer),
                _ => String::new(),
            };
            let own = Some(own).filter(|own| case.is_free_of_guesses(own));
            let unsure = unsure(ask, found, places, &own.unwrap_or_default(), doubt);
            (Vec::new(), Some(unsure))
        }
    }
}

/// `own` is what the answer itself says of not finding it.
fn unsure(ask: &Ask, found: &Found, places: &[Place], own: &str, doubt: Doubt) -> Unsure {
    let mut files = HashSet::new();
    let ranking = doubt.rival.into_iter().chain(0..places.len());
    let best: Vec<usize> = ranking
        .filter(|at| files.insert(places[*at].file.id))
        .take(BEST_FILES)
        .collect();
    let voice = Voice::of(ask, found);
    let mut filter = AnswerFilter::new(places.len());
    let text = filter.push(&found.not_certain(voice, own, &best)) + &filter.end();
    Unsure {
        why: doubt.why,
        missing: doubt.missing,
        places: best
            .into_iter()
            .filter_map(|at| u32::try_from(at + 1).ok())
            .collect(),
        text,
    }
}
