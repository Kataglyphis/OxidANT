//! An answer from a file that is about something else than what was asked, or about a later time.

use crate::carry::{is_same, Source, Spot, Statement};
use crate::doubt::{level, Case};
use crate::facts::{facts, Fact, Value};
use crate::units::is_amount;
use crate::words::Term;

fn years<'a>(facts: impl Iterator<Item = &'a Fact> + 'a) -> impl Iterator<Item = u32> + 'a {
    facts.flat_map(|fact| fact.values.iter().filter_map(Value::year))
}

fn all_facts(source: &Source) -> impl Iterator<Item = &Fact> {
    let lines = source.lines.iter().flat_map(|line| &line.facts);
    source.head_facts.iter().chain(lines)
}

impl Case<'_> {
    /// Whether the question names a year, and all that the answer comes from tells of later ones only. An older paper
    /// may still hold: a contract does.
    pub(crate) fn is_of_later_years(&self, lines: &[Vec<Spot>]) -> bool {
        let mut asked = facts(self.question);
        asked.retain(|fact| !is_amount(&self.question[fact.range.end..]));
        let Some(asked) = years(asked.iter()).max() else {
            return false;
        };
        let is_later = |spot: &Spot| {
            let first = years(all_facts(&self.sources[spot.source])).min();
            first.is_some_and(|first| first > asked)
        };
        let mut spots = lines.iter().flatten().peekable();
        spots.peek().is_some() && spots.all(is_later)
    }

    /// The sources that are parts of the same file as `at`, itself among them.
    pub(crate) fn of_one_file(&self, at: usize) -> impl Iterator<Item = usize> + '_ {
        let words = |at: usize| self.sources[at].head.iter().map(|(_, word)| word);
        (0..self.sources.len()).filter(move |other| words(*other).eq(words(at)))
    }

    /// The source a sentence names, when its value stands in none of those it names, but in a file that says less of
    /// what was asked.
    pub(crate) fn taken_elsewhere(
        &self,
        said: &[Statement],
        lines: &[Vec<Spot>],
        things: &[Term],
    ) -> Option<usize> {
        let asked = facts(&self.whole());
        let levels = |at: usize| -> Vec<u8> {
            let levels = things.iter().map(|term| level(&self.sources[at], term));
            levels.collect()
        };
        for (statement, spots) in said.iter().zip(lines) {
            let named = statement.cited.iter().filter_map(|at| at.checked_sub(1));
            let named = named.filter(|at| *at < self.sources.len());
            let named: Vec<usize> = named.flat_map(|at| self.of_one_file(at)).collect();
            let mut values = facts(&statement.text);
            values.retain(|fact| !asked.iter().any(|own| is_same(fact, own)));
            let is_said = |own: &Fact| values.iter().any(|fact| is_same(fact, own));
            if named
                .iter()
                .any(|at| all_facts(&self.sources[*at]).any(is_said))
            {
                continue;
            }
            for spot in spots
                .iter()
                .filter(|spot| self.line(**spot).facts.iter().any(is_said))
            {
                let own = levels(spot.source);
                let fits = |at: &&usize| {
                    let other = levels(**at);
                    other != own && other.iter().zip(&own).all(|(other, own)| other >= own)
                };
                if let Some(at) = named.iter().find(fits) {
                    return Some(*at);
                }
            }
        }
        None
    }
}
