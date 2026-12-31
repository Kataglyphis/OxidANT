//! An answer that says no, told from one that did not find anything: "Es wurden keine Mängel gefunden" is what a paper
//! says, "Es wurde keine Angabe gefunden" is not.

use std::sync::LazyLock;

use regex::Regex;

use crate::carry::{holds, Source, Statement};
use crate::cues::Said;
use crate::doubt::declines;
use crate::words::{content_words, Term};

// The patterns are fixed; the tests below compile them.
#[allow(clippy::unwrap_used)]
fn pattern(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}

/// What only somebody says who looked for it in papers.
static OF_PAPERS: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        r"(?i)\b(?:quellen?|dateie?n?|dokument\w*|unterlagen?|auszüge?n?|textstellen?|\w*angaben?|\w*information\w*|auskunft|aussage|",
        r"hinweise?|genannt|erwähnt|angegeben|vermerkt|aufgeführt|ersichtlich|hervor|entnehmen|beantwort\w*|bekannt|",
        r"sources?|files?|documents?|passages?|mention\w*|stated?|states|provided?|specif\w*|records?|answer\w*|",
        r"fichiers?|précis\w*|indiqu\w*|indication\w*|mentionn\w*|répon\w*|donnée?s?)\b",
    ))
});
static NO: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        r"(?i)\b(?:kein\w*|nicht|nichts|nie|niemand|ohne|weder|no|not|none|never|nothing|without|cannot|",
        r"aucune?|pas|rien|jamais|sans)\b|n['’]t\b",
    ))
});

static REASON: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?i),?\s(?:as|since|because|according to|da|weil|denn|wie|laut|gemäß|car|comme|selon|puisque)\s",
    )
});

pub(crate) fn says_no(text: &str) -> bool {
    NO.is_match(text)
}

/// Whether `text` speaks of the papers and not of what stands in them.
pub(crate) fn is_of_papers(text: &str) -> bool {
    OF_PAPERS.is_match(text)
}

/// Whether `text` says no to a thing, and not that a paper is silent about it.
fn is_of_the_matter(text: &str) -> bool {
    says_no(text) && !is_of_papers(text)
}

/// "Smoking is not allowed" of "Smoking is not allowed, as the house rules state"; all of `text` when its reason is that
/// nothing was found.
fn without_reason(text: &str) -> &str {
    let reason = REASON.find(text).map(|found| text.split_at(found.start()));
    let told = reason.filter(|(_, reason)| !declines(reason));
    told.map_or(text, |(told, _)| told)
}

/// Whether a line of a source says no to the same thing as `statement`.
pub(crate) fn is_denied_too(statement: &Statement, sources: &[Source]) -> bool {
    if !is_of_the_matter(without_reason(&statement.text)) {
        return false;
    }
    let said = Said::of(&statement.text);
    let words = content_words(&statement.text, &|word| said.is_filler(word)).into_iter();
    let terms: Vec<Term> = words
        .map(|(term, _)| term)
        .filter(|term| term.length() > 3)
        .collect();
    let mut lines = sources.iter().flat_map(|source| &source.lines);
    lines.any(|line| line.says_no && terms.iter().any(|term| holds(&line.words, term)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_no_of_the_matter_is_told_from_a_paper_that_is_silent() {
        for text in [
            "Nein, es wurden keine Mängel gefunden.",
            "Zur Wohnung gibt es keinen Parkplatz.",
            "Pets are not allowed in the flat.",
            "Il n'y a pas de parking.",
        ] {
            assert!(is_of_the_matter(text), "{text}");
        }
        for text in [
            "Es wurden keine Angaben gefunden.",
            "Die Telefonnummer wird nicht genannt.",
            "The phone number is not mentioned.",
            "Ce n'est pas indiqué dans les fichiers.",
            "Der Parkplatz gehört zur Wohnung.",
        ] {
            assert!(!is_of_the_matter(text), "{text}");
        }
    }
}
