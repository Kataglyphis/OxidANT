//! From a question to search words: what to leave out, how else a word, an amount or a date may be spelled.

use std::collections::HashSet;
use std::ops::Range;

use rusqlite::Connection;

use crate::kin;
use crate::shelf::Shelf;
use unicode_normalization::char::{decompose_canonical, is_combining_mark};

/// Shorter words match only themselves: "Rad" is not to find "Radio".
const PREFIX_CHARS: usize = 4;
/// What an ending may leave over, so that "Kosten" does not turn into "Kost".
const STEM_CHARS: usize = 5;
pub(crate) const ENDINGS: [&str; 8] = ["ern", "en", "er", "es", "em", "e", "n", "s"];

/// Words that say nothing about a document, without umlauts as [`fold`] writes them.
const FILLER_DE: &str = "aber alle allem allen aller alles als also am an auch auf aus bei beim bin bis bist bitte da \
    damit dann das dass dein deine dem den denn der des dich die dies diese diesem diesen dieser dieses dir doch dort \
    du durch ein eine einem einen einer eines er es etwas euch euer fur gab gebe geben gib gibt habe haben hat hatte \
    hatten hier ich ihm ihn ihnen ihr ihre ihrem ihren ihrer im in ins ist ja jede jedem jeden jeder jedes kann kannst \
    kein keine konnen konnte konntest laut mal man mein meine meinem meinen meiner meines mich mir mit muss mussen nach \
    nicht noch nun nur ob oder ohne sag sage sagen schon sehr sein seine seinem seinen seiner sich sie sind so soll \
    sollen sollte steht stehen such suche suchen finde finden findest um und uns unser unsere unserem unseren unserer \
    unter vom von vor war waren warum was welche welchem welchen welcher welches wem wen wenn wer werde werden wessen \
    weshalb wie wieso will wir wird wo wofur woher wohin womit worum wurde wurden wann zeig zeige zeigen zu zum zur \
    uber datei dateien dokument dokumente unterlagen";
const FILLER_EN: &str = "a about all am an and any are as at be been but by can could did do does for from had has \
    have he her his how i if in into is it its me my no not of on or our please she should show so some tell than \
    that the their them then there these they this those to was we were what when where which who whom whose why will \
    with would you your find search give file files document documents go goes going gone went get gets got up out off down";

/// `c` as the index sees it: small and without its accent.
fn folded(c: char, out: &mut String) {
    if c.is_ascii() {
        out.push(c.to_ascii_lowercase());
        return;
    }
    for small in c.to_lowercase() {
        decompose_canonical(small, |part| {
            if !is_combining_mark(part) {
                out.push(part);
            }
        });
    }
}

pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    text.chars().for_each(|c| folded(c, &mut out));
    out
}

/// The words of a text as the index cuts them, each with its place in `text`.
pub fn tokens(text: &str) -> Vec<(Range<usize>, String)> {
    let mut found: Vec<(Range<usize>, String)> = Vec::new();
    let mut open = false;
    for (at, c) in text.char_indices() {
        if !(c.is_alphanumeric() || (open && is_combining_mark(c))) {
            open = false;
            continue;
        }
        if !open {
            found.push((at..at, String::new()));
            open = true;
        }
        if let Some((range, word)) = found.last_mut() {
            range.end = at + c.len_utf8();
            folded(c, word);
        }
    }
    found
}

/// One thing a question asks for, in every spelling a document may use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    /// Each a run of words as [`tokens`] cuts them; the first is the question's own.
    pub spellings: Vec<Vec<String>>,
    /// Longer words count too: "Vertrag" finds "Vertragsende".
    pub prefix: bool,
    /// Names of the same thing in other words or languages.
    pub kin: Vec<Vec<String>>,
    /// Its everyday names, which may mean something else, and whether they may begin a longer word: "Train" for a "Zug" is not to
    /// find the "Training".
    pub(crate) wide: Vec<(Vec<String>, bool)>,
}

impl Term {
    fn new(prefix: bool, spellings: impl IntoIterator<Item = String>) -> Self {
        let mut unique: Vec<Vec<String>> = Vec::new();
        for spelling in spellings {
            let words: Vec<String> = spelling.split(' ').map(str::to_string).collect();
            if !unique.contains(&words) {
                unique.push(words);
            }
        }
        Self {
            spellings: unique,
            prefix,
            kin: Vec::new(),
            wide: Vec::new(),
        }
    }

    /// Every run of words that counts, and whether its last word may go on.
    fn runs(&self) -> impl Iterator<Item = (&Vec<String>, bool)> {
        let own = self.spellings.iter().map(|words| (words, self.prefix));
        let own = own.chain(self.kin.iter().map(|words| (words, is_long(words))));
        own.chain(self.wide.iter().map(|(words, goes_on)| (words, *goes_on)))
    }

    /// The term in FTS5's language. Only letters and digits get here, so a question cannot speak that language itself.
    pub fn query(&self) -> String {
        let star = |goes_on: bool| if goes_on { "*" } else { "" };
        let runs = self.runs();
        let runs = runs.map(|(words, goes_on)| format!("\"{}\"{}", words.join(" "), star(goes_on)));
        runs.collect::<Vec<_>>().join(" OR ")
    }

    /// [`Self::query`] for whole words with the ending of a plural: a "Trainingsplan" knows no "train".
    fn whole(&self) -> String {
        let own = self.spellings.iter().map(|words| (words.clone(), false));
        let runs = own
            .flat_map(with_plurals)
            .chain(self.kin.iter().map(|words| (words.clone(), is_long(words))));
        let runs = runs.map(|(words, goes_on)| {
            format!("\"{}\"{}", words.join(" "), if goes_on { "*" } else { "" })
        });
        runs.collect::<Vec<_>>().join(" OR ")
    }

    /// Whether the term stands at the start of `words`.
    pub fn matches(&self, words: &[(Range<usize>, String)]) -> bool {
        self.runs().any(|(spelling, goes_on)| {
            let last = spelling.len() - 1;
            words.len() > last
                && spelling
                    .iter()
                    .zip(words)
                    .enumerate()
                    .all(|(i, (term, (_, word)))| {
                        word == term || (goes_on && i == last && word.starts_with(term.as_str()))
                    })
        })
    }

    pub fn length(&self) -> usize {
        self.spellings[0]
            .iter()
            .map(|word| word.chars().count())
            .sum()
    }
}

/// Gives a word that no name and no text holds its everyday names, so that "van" finds a "Transporter". What the files do
/// hold says itself what is meant.
pub(crate) fn widen(db: &Connection, terms: &mut [&mut Term]) -> rusqlite::Result<()> {
    for last in 0..terms.len() {
        let own = |term: &&mut Term| term.spellings[0].join(" ");
        // The longest name counts; its last word is the thing: a "parking space" is a space.
        for first in (last + 1).saturating_sub(kin::MOST_WORDS)..=last {
            let run: Vec<String> = terms[first..=last].iter().map(own).collect();
            let run = run.join(" ");
            let Some(names) = kin::everyday(&run) else {
                continue;
            };
            let query = match first == last {
                true => terms[last].whole(),
                false => format!("\"{run}\""),
            };
            if !is_held(db, &query)? {
                let term = &mut *terms[last];
                let new = names.into_iter();
                let new = new.filter(|(name, _)| !term.kin.contains(name));
                term.wide = new.flat_map(with_plurals).collect();
            }
            break;
        }
    }
    Ok(())
}

/// A name as one and as several are called in the three languages. One that may go on has its plurals already.
fn with_plurals((name, goes_on): (Vec<String>, bool)) -> impl Iterator<Item = (Vec<String>, bool)> {
    let ends = ["", "s", "e", "n", "en"].into_iter();
    ends.take(if goes_on { 1 } else { 5 }).map(move |end| {
        let mut name = name.clone();
        name.last_mut().into_iter().for_each(|last| *last += end);
        (name, goes_on)
    })
}

/// Whether anything in the index holds what `query` asks for.
fn is_held(db: &Connection, query: &str) -> rusqlite::Result<bool> {
    let tables = Shelf::BOTH
        .map(Shelf::table)
        .into_iter()
        .chain(["file_name"]);
    for table in tables {
        let sql = format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE {table} MATCH ?1)");
        if db
            .prepare_cached(&sql)?
            .query_row([query], |row| row.get(0))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// A short word of another language begins too many of this one: "bill" and "billig".
fn is_long(words: &[String]) -> bool {
    const KIN_CHARS: usize = 5;
    words.last().is_some_and(|last| last.len() >= KIN_CHARS)
}

/// Whether a question names too little to stand alone, as "Und wann endet er?" does.
pub fn goes_on(question: &str) -> bool {
    content_terms(question).len() <= 1
}

/// What a question asks for. Without a content word of its own, as in "Und wann endet er?", it goes on about `before`.
pub fn terms(question: &str, before: Option<&str>) -> Vec<Term> {
    let mut terms = content_terms(question);
    if let (true, Some(before)) = (goes_on(question), before) {
        for term in content_terms(before) {
            if !terms.contains(&term) {
                terms.push(term);
            }
        }
    }
    if terms.is_empty() {
        let mut seen = HashSet::new();
        let words = tokens(question).into_iter().map(|(_, word)| word);
        let words = words.filter(|word| seen.insert(word.clone()));
        terms = words.map(|word| word_term(&word)).collect();
    }
    terms
}

pub(crate) fn is_filler(word: &str) -> bool {
    FILLER_DE
        .split(' ')
        .chain(FILLER_EN.split(' '))
        .any(|filler| filler == word)
}

fn content_terms(question: &str) -> Vec<Term> {
    let words = content_words(question, &is_filler);
    words.into_iter().map(|(term, _)| term).collect()
}

/// The terms of a question without the words `is_left_out` names, each as the question writes it.
pub(crate) fn content_words(
    question: &str,
    is_left_out: &dyn Fn(&str) -> bool,
) -> Vec<(Term, String)> {
    let chunks: Vec<&str> = question
        .split_whitespace()
        .map(|chunk| chunk.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|chunk| !chunk.is_empty())
        .collect();
    let mut terms: Vec<(Term, String)> = Vec::new();
    let mut add = |term: Term, written: String| {
        if terms.iter().all(|(known, _)| *known != term) {
            terms.push((term, written));
        }
    };
    let (german, english) = languages(question);
    let is_english = english > german;
    // The word right before, for "lawn mower" is a "lawnmower" too.
    let mut before: Option<(usize, String)> = None;
    let mut at = 0;
    while at < chunks.len() {
        if let Some(date) = written_date(&chunks[at..]) {
            add(date, chunks[at..at + 3].join(" "));
            at += 3;
            continue;
        }
        if let Some((term, count)) = named_in_words(&chunks[at..]) {
            add(term, chunks[at..at + count].join(" "));
            at += count;
            continue;
        }
        let chunk = chunks[at];
        at += 1;
        if let Some(number) = numeric_date(chunk).or_else(|| amount(chunk)) {
            add(number, chunk.into());
            continue;
        }
        for (range, word) in tokens(chunk) {
            let is_number = word.chars().all(|c| c.is_ascii_digit());
            if is_left_out(&word) || (word.chars().count() < 2 && !is_number) {
                continue;
            }
            // The umlaut is gone from the folded word, and some documents write it out.
            let written = &chunk[range];
            let written_out = written_out(written);
            let mut term = match is_english {
                true => english_term(&word),
                false => word_term(&word),
            };
            if let Some(other) = written_out.filter(|other| *other != word) {
                term.spellings.push(vec![other]);
            }
            term.kin = kin::of(&[&word]).map_or_else(Vec::new, |(_, kin)| kin);
            // Too short to be a stem, so it counts as a whole word only.
            let short: Vec<String> = match is_english {
                true => one_of(&word),
                false => of_somebody(&word).into_iter().collect(),
            };
            term.kin.extend(short.into_iter().map(|one| vec![one]));
            if let Some((_, first)) = before.filter(|(place, _)| place + 1 == at && !is_number) {
                term.kin.push(vec![format!("{first}{word}")]);
            }
            before = (!is_number && word.chars().count() >= 3).then_some((at, word));
            add(term, written.into());
        }
    }
    terms
}

/// "Class trip" as one term, with the number of its words.
fn named_in_words(chunks: &[&str]) -> Option<(Term, usize)> {
    let words: Vec<String> = chunks
        .iter()
        .take(kin::MOST_WORDS)
        .map(|chunk| fold(chunk))
        .collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let (count, kin) = kin::of(&words).filter(|(count, _)| *count > 1)?;
    let mut term = Term::new(false, [words[..count].join(" ")]);
    term.kin = kin;
    Some((term, count))
}

/// "Verträge" as "vertraege", for documents from machines without umlauts.
fn written_out(word: &str) -> Option<String> {
    let small = word.to_lowercase();
    let out = small
        .replace('ä', "ae")
        .replace('ö', "oe")
        .replace('ü', "ue");
    (out != small).then(|| fold(&out))
}

pub(crate) fn word_term(word: &str) -> Term {
    if word.chars().any(|c| c.is_ascii_digit()) || word.chars().count() < PREFIX_CHARS {
        return Term::new(false, [word.to_string()]);
    }
    let mut spellings = vec![word.to_string()];
    spellings.extend(stem(word).map(str::to_string));
    spellings.extend(singular(word));
    spellings.extend(participle(word));
    // "Hauptstr." and both long forms begin alike.
    if let Some(street) = word.strip_suffix("strasse").or(word.strip_suffix("straße")) {
        spellings.push(format!("{street}str"));
    }
    if word.contains("ss") {
        spellings.push(word.replace("ss", "ß"));
    }
    if word.contains('ß') {
        spellings.push(word.replace('ß', "ss"));
    }
    if let Some(short) = with_umlauts(word) {
        spellings.push(short);
    }
    Term::new(true, spellings)
}

/// Short English words begin longer ones of other things, as "rent" does "Rental car": there only their forms count.
fn english_term(word: &str) -> Term {
    let term = word_term(word);
    let is_short = (3..=PREFIX_CHARS).contains(&word.chars().count());
    let Some((at, last)) = word.char_indices().next_back().filter(|_| is_short) else {
        return term;
    };
    if word.chars().any(|c| c.is_ascii_digit()) {
        return term;
    }
    let (start, ends) = match last {
        // "Moved" and "moving", "copies" and "copied", "planned" and "planning".
        'e' => (&word[..at], ["ed".to_string(), "ing".into()]),
        'y' => (&word[..at], ["ies".to_string(), "ied".into()]),
        _ => (word, [format!("{last}ed"), format!("{last}ing")]),
    };
    let forms = ["", "s", "es", "ed", "ing"].map(|end| format!("{word}{end}"));
    let changed = ends.map(|end| format!("{start}{end}"));
    Term::new(false, forms.into_iter().chain(changed))
}

/// "Tents" as "tent" and "boxes" as "box"; the "bus", the "glass" and the "news" are no plurals.
fn one_of(word: &str) -> Vec<String> {
    let one = word
        .strip_suffix('s')
        .filter(|one| one.chars().count() >= 3 && !one.ends_with(['s', 'u', 'i']) && *one != "new");
    let bare = one.and_then(|one| one.strip_suffix('e'));
    let bare = bare.filter(|bare| bare.len() >= 3 && bare.ends_with(['x', 's', 'h', 'z']));
    one.into_iter().chain(bare).map(Into::into).collect()
}

/// One of a plural that changes the end of the word: "Zeugnisse", "Ärztinnen", "policies".
pub(crate) fn singular(word: &str) -> Option<String> {
    let ends = [
        ("nissen", "nis"),
        ("nisse", "nis"),
        ("innen", "in"),
        ("ies", "y"),
    ];
    let mut found = ends.iter().filter_map(|(many, one)| {
        let start = word.strip_suffix(many)?;
        Some(format!("{start}{one}"))
    });
    found
        .next()
        .filter(|one| one.chars().count() >= PREFIX_CHARS)
}

/// "ausgezahlt" as "auszahl", with which an "Auszahlung" begins too.
fn participle(word: &str) -> Option<String> {
    const BEFORE: &str =
        "ab an auf aus bei ein fest her hin los mit nach um vor weg zu zuruck zusammen";
    /// Things that only look like one: a "Geschäft" is no "Schaf".
    const THINGS: [&str; 3] = ["geschaft", "geschlecht", "gespenst"];
    if THINGS.contains(&word) {
        return None;
    }
    let own = word.strip_suffix("et").or(word.strip_suffix('t'))?;
    let verb = |before: &str| own.strip_prefix(before)?.strip_prefix("ge");
    let split = BEFORE
        .split(' ')
        .filter_map(|before| Some((before, verb(before)?)));
    let (before, verb) = split.chain(verb("").map(|verb| ("", verb))).next()?;
    let stem = format!("{before}{verb}");
    (stem.chars().count() >= STEM_CHARS).then_some(stem)
}

/// "Evas" as "eva", which is too short to be a stem and so counts as a whole word only. "Mais" is nobody's May.
fn of_somebody(word: &str) -> Option<String> {
    let name = word.strip_suffix('s')?;
    let is_short = (3..STEM_CHARS).contains(&name.chars().count());
    (is_short && month(name).is_none()).then(|| name.into())
}

/// The word without a common ending, so that "Rechnungen" finds "Rechnung".
fn stem(word: &str) -> Option<&str> {
    ENDINGS
        .iter()
        .filter_map(|ending| word.strip_suffix(ending))
        .find(|stem| stem.chars().count() >= STEM_CHARS)
}

/// "vertraege" as the index writes "Verträge". After a vowel or a q the pair is no umlaut: "neue", "Quelle".
pub(crate) fn with_umlauts(word: &str) -> Option<String> {
    let mut out = String::with_capacity(word.len());
    let mut previous = ' ';
    for c in word.chars() {
        let umlaut = c == 'e' && matches!(previous, 'a' | 'o' | 'u');
        let before = out.chars().rev().nth(1).unwrap_or(' ');
        if !(umlaut && !matches!(before, 'a' | 'e' | 'i' | 'o' | 'u' | 'q')) {
            out.push(c);
        }
        previous = c;
    }
    (out != word).then_some(out)
}

pub(crate) const MONTHS: [[&str; 2]; 12] = [
    ["januar", "january"],
    ["februar", "february"],
    ["marz", "march"],
    ["april", "april"],
    ["mai", "may"],
    ["juni", "june"],
    ["juli", "july"],
    ["august", "august"],
    ["september", "september"],
    ["oktober", "october"],
    ["november", "november"],
    ["dezember", "december"],
];

/// The number of a month by its German or English name.
pub fn month(word: &str) -> Option<u32> {
    let word = fold(word);
    let mut months = MONTHS.iter().zip(1..);
    let found = months.find(|(names, _)| names.contains(&word.as_str()));
    found.map(|(_, number)| number)
}

fn written_date(chunks: &[&str]) -> Option<Term> {
    written_day(chunks, month).map(date)
}

/// "3. Mai 2024" and "May 3, 2024" as year, month and day.
pub(crate) fn written_day(
    chunks: &[&str],
    month: impl Fn(&str) -> Option<u32>,
) -> Option<[u32; 3]> {
    let [first, second, year, ..] = chunks else {
        return None;
    };
    let (day, month) = match (month(second), month(first)) {
        (Some(month), _) => (first, month),
        (None, Some(month)) => (second, month),
        (None, None) => return None,
    };
    let year: u32 = year.parse().ok()?;
    a_day(year, month, day.parse().ok()?)
}

fn numeric_date(chunk: &str) -> Option<Term> {
    numeric_day(chunk).map(date)
}

/// "3.5.2024", "03/05/24" and "2024-05-03" as year, month and day.
pub(crate) fn numeric_day(chunk: &str) -> Option<[u32; 3]> {
    let parts: Vec<&str> = chunk.split(['.', '-', '/']).collect();
    let [a, b, c] = parts[..] else { return None };
    let number = |part: &str| part.parse::<u32>().ok().filter(|_| part.len() <= 4);
    let (first, month, last) = (number(a)?, number(b)?, number(c)?);
    if a.len() == 4 {
        a_day(first, month, last)
    } else {
        a_day(if c.len() == 2 { 2000 + last } else { last }, month, first)
    }
}

fn a_day(year: u32, month: u32, day: u32) -> Option<[u32; 3]> {
    let is_day = (1..=31).contains(&day) && (1..=12).contains(&month);
    (is_day && (1900..=2100).contains(&year)).then_some([year, month, day])
}

/// A day in the ways letters, tables and file names write it.
fn date([year, month, day]: [u32; 3]) -> Term {
    let [german, english] = MONTHS[month as usize - 1];
    let short = year % 100;
    Term::new(
        false,
        [
            format!("{day:02} {month:02} {year}"),
            format!("{day} {month} {year}"),
            format!("{year} {month:02} {day:02}"),
            format!("{year}{month:02}{day:02}"),
            format!("{day} {german} {year}"),
            format!("{day:02} {german} {year}"),
            format!("{day} {english} {year}"),
            format!("{english} {day} {year}"),
            format!("{day:02} {month:02} {short:02}"),
            format!("{day} {month} {short:02}"),
        ],
    )
}

/// "1.234,50", "1234,5" and "1,234.50" are one amount, which a letter groups and a table does not.
fn amount(chunk: &str) -> Option<Term> {
    if !chunk
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '\''))
    {
        return None;
    }
    let mut parts: Vec<&str> = chunk.split(['.', ',', '\'']).collect();
    // Three digits after a dot are thousands, everything else after the last sign is the fraction.
    let fraction = match parts.last() {
        Some(last) if parts.len() > 1 && last.len() != 3 => parts.pop().unwrap_or_default(),
        _ => "",
    };
    if parts.iter().skip(1).any(|group| group.len() != 3) || parts[0].is_empty() {
        return None;
    }
    let whole = parts.concat();
    let grouped = grouped(&whole);
    let short = fraction.trim_end_matches('0');
    let mut spellings = Vec::new();
    for fraction in [
        fraction.to_string(),
        format!("{short:0<2}"),
        short.to_string(),
    ] {
        for whole in [&whole, &grouped] {
            let is_whole = fraction.chars().all(|c| c == '0');
            spellings.push(if is_whole {
                whole.clone()
            } else {
                format!("{whole} {fraction}")
            });
        }
    }
    Some(Term::new(false, spellings))
}

fn grouped(whole: &str) -> String {
    let first = whole.len() % 3;
    let mut groups = vec![&whole[..first]];
    groups.extend((first..whole.len()).step_by(3).map(|at| &whole[at..at + 3]));
    groups.retain(|group| !group.is_empty());
    groups.join(" ")
}

/// Whether `words` stand one after the other in `text`, whatever their case, accents and the signs between them.
pub fn holds(text: &str, words: &str) -> bool {
    let (text, words) = (tokens(text), tokens(words));
    let mut runs = text.windows(words.len().max(1));
    !words.is_empty() && runs.any(|run| run.iter().zip(&words).all(|((_, a), (_, b))| a == b))
}

/// How many words of `text` only German uses, and how many only English does.
pub fn languages(text: &str) -> (usize, usize) {
    let count = |filler: &str, other: &str, words: &[(Range<usize>, String)]| {
        let only = |word: &str| {
            filler.split(' ').any(|f| f == word) && !other.split(' ').any(|f| f == word)
        };
        words.iter().filter(|(_, word)| only(word)).count()
    };
    let words = tokens(text);
    let umlauts = text.chars().filter(|c| "äöüßÄÖÜ".contains(*c)).count();
    (
        count(FILLER_DE, FILLER_EN, &words) + umlauts,
        count(FILLER_EN, FILLER_DE, &words),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own(question: &str) -> Vec<String> {
        let terms = terms(question, None);
        terms
            .iter()
            .map(|term| term.spellings[0].join(" "))
            .collect()
    }

    fn finds(question: &str, text: &str) -> bool {
        let words = tokens(text);
        let terms = terms(question, None);
        (0..words.len()).any(|at| terms.iter().any(|term| term.matches(&words[at..])))
    }

    #[test]
    fn filler_words_leave_the_question() {
        assert_eq!(
            own("Wann läuft unser Stromvertrag aus?"),
            ["lauft", "stromvertrag"]
        );
        assert_eq!(
            own("Where is the invoice for my bike?"),
            ["invoice", "bike"]
        );
        assert_eq!(own("Did the price go down?"), ["price"]);
        assert_eq!(
            own("Können Sie mir bitte die KFZ-Versicherung zeigen"),
            ["kfz", "versicherung"]
        );
    }

    #[test]
    fn a_question_of_filler_words_only_still_asks_for_something() {
        assert_eq!(own("Wer ist das?"), ["wer", "ist", "das"]);
        assert_eq!(own("und und und"), ["und"]);
        assert!(own("?!").is_empty());
    }

    #[test]
    fn a_follow_up_goes_on_about_the_question_before() {
        let terms = terms("Und wann endet er?", Some("Was kostet der Stromvertrag?"));
        let own: Vec<_> = terms
            .iter()
            .map(|term| term.spellings[0].join(" "))
            .collect();
        assert_eq!(own, ["endet", "kostet", "stromvertrag"]);
        assert_eq!(
            super::terms("Kündigung Mietvertrag", Some("Strom")).len(),
            2
        );
    }

    #[test]
    fn a_word_is_found_in_its_other_forms() {
        for (question, text) in [
            ("Verträge", "der Vertrag"),
            ("Vertrag", "die Verträge"),
            ("Vertraege", "alle Verträge"),
            ("Verträge", "ALLE VERTRAEGE"),
            ("Vertrag", "das Vertragsende"),
            ("Rechnungen", "Rechnung Nr. 5"),
            ("Hauptstrasse", "Hauptstraße 5"),
            ("Hauptstraße", "HAUPTSTRASSE 5"),
            ("Hauptstraße", "Hauptstr. 5"),
            ("Ärztin", "a\u{308}rztin"),
            ("Was wurde ausgezahlt?", "Auszahlung 200 EUR"),
            ("Was wurde zurückgesendet?", "Zurücksendung vom Mai"),
            ("Where is the tent for the garden?", "Two tents, one torn"),
            ("Evas Zeugnis", "Zeugnis für Eva"),
            ("Wie viele Zeugnisse?", "Zeugnis der Klasse 4"),
            ("Welche Ärztinnen?", "Ihre Ärztin"),
            ("Where are the policies?", "One policy a year"),
            ("When did we move?", "We moved on 3 June"),
            ("When do we plan the trip?", "Planning starts on Monday"),
            ("Which city is it?", "Two cities in a day"),
            ("Where are the goats?", "Our goat Berta"),
            ("Where are the boxes?", "A box of screws"),
            ("Where is the lawn mower?", "Lawnmower, 40 cm"),
            ("Wo ist die Auto Versicherung?", "Autoversicherung 2024"),
        ] {
            assert!(finds(question, text), "{question} in {text}");
        }
        assert!(!finds("Rad", "das Radio"));
        assert!(!finds("Where is the tent?", "A tentative date"));
        assert!(!finds("Kosten", "die Kostüme"));
        assert!(!finds("neue Quelle", "nue Qulle"));
        assert!(!finds("Wo ist das Geschäft?", "Das Schaf schläft"));
        assert!(!finds("Wann wird der Mais reif?", "am 3. Mai"));
        assert!(!finds("What is on the news?", "a new car"));
    }

    #[test]
    fn an_amount_is_found_however_it_is_grouped() {
        for amount in ["1234,50", "1.234,50", "1234.5", "1,234.50"] {
            for text in [
                "1.234,50 €",
                "1234,50",
                "1234.5",
                "1 234,50",
                "EUR 1,234.50",
            ] {
                assert!(finds(amount, text), "{amount} in {text}");
            }
            assert!(!finds(amount, "1.234,75"), "{amount}");
        }
        assert!(finds("1.234", "1234,00 €"));
        assert!(finds("1234,00", "1.234 Euro"));
        assert!(!finds("12,34", "1234"));
        assert!(finds("2024", "im Jahr 2024"));
    }

    #[test]
    fn a_day_is_found_however_it_is_written() {
        for date in [
            "3.5.2024",
            "03.05.2024",
            "3. Mai 2024",
            "2024-05-03",
            "May 3, 2024",
            "03.05.24",
        ] {
            for text in [
                "am 03.05.2024",
                "3. Mai 2024",
                "2024-05-03",
                "IMG_20240503_1",
                "3.5.24",
            ] {
                assert!(finds(date, text), "{date} in {text}");
            }
            assert!(!finds(date, "04.05.2024"), "{date}");
        }
        // No day, but still a year to look for.
        assert_eq!(own("am 99.99.2024"), ["99", "2024"]);
    }

    #[test]
    fn words_are_held_in_their_order_whatever_stands_between_them() {
        let text = "Der Vertrag\nendet am 31.12.2027 – ohne Kündigung.";
        for words in [
            "endet am 31. 12. 2027",
            "VERTRAG endet",
            "Kündigung",
            "kundigung",
        ] {
            assert!(holds(text, words), "{words}");
        }
        for words in ["am endet", "Vertrag am", "31.12.20", "", "–"] {
            assert!(!holds(text, words), "{words}");
        }
    }

    #[test]
    fn a_question_cannot_speak_the_search_language() {
        let terms = terms("\"Strom\" OR NEAR(a b) {text}: -Gas* ^x", None);
        for term in terms {
            let query = term.query();
            let inside = query.replace("\" OR \"", "").replace("\"* OR \"", "");
            let inside = inside.trim_end_matches('*').trim_matches('"');
            assert!(
                inside.chars().all(|c| c.is_alphanumeric() || c == ' '),
                "{query}"
            );
        }
    }

    #[test]
    fn a_language_shows_in_its_small_words() {
        let (de, en) = languages("Wann läuft der Vertrag aus?");
        assert!(de > en);
        let (de, en) = languages("When does the contract end?");
        assert!(en > de);
        assert_eq!(languages("Stromvertrag 2024"), (0, 0));
    }
}
