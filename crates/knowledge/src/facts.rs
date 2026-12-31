//! What a text states that can be checked: days, months, clock times, numbers and codes, each as one value whatever its
//! spelling in German, English or French.

use std::ops::Range;
use std::sync::LazyLock;

use regex::{Captures, Regex};

use crate::clock::{is_one_hour, take_times, Half};
use crate::cues::month_in_a_date;
use crate::digits::{is_one_number, long_number, take_long_numbers};
use crate::stretch::take_neighbours;
use crate::words::tokens;

/// One thing a text states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Value {
    /// Without a year it is that day of any.
    Day {
        year: Option<u32>,
        month: u32,
        day: u32,
    },
    Month {
        year: u32,
        month: u32,
    },
    /// Of 24 hours, as far as its writer tells which half of the day it is.
    Time {
        hour: u32,
        minute: u32,
        half: Half,
    },
    /// The whole part without leading zeros, and the fraction as it is written.
    Number {
        whole: String,
        fraction: String,
    },
    /// "E07", "C4": letters and digits in one word.
    Code(String),
    /// The digits of a telephone or an account, without the zeros before them.
    Long(String),
}

/// A value and where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Fact {
    pub(crate) range: Range<usize>,
    /// Every way to read it, the likeliest first: "April 26" is a day or a month.
    pub(crate) values: Vec<Value>,
}

// The patterns are fixed; the tests below compile them.
#[allow(clippy::unwrap_used)]
fn pattern(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}

macro_rules! patterns {
    ($($name:ident = $pattern:expr;)*) => {
        $(static $name: LazyLock<Regex> = LazyLock::new(|| pattern($pattern));)*
    };
}

patterns! {
    // A mail writes the hour right behind its day: "2026-02-17T09:30".
    ISO_DAY = r"\b(\d{4})[-/](\d{1,2})[-/](\d{1,2})(?:T|\b)";
    NUMERIC_DAY = r"\b(\d{1,2})([./-])\s?(\d{1,2})[./-]\s?(\d{4}|\d{2})\b";
    // The first day of "18. bis 22. Mai 2026", of "21 to 24 August" and of "18.-22.05.2026".
    FROM_DAY = r"\b(\d{1,2})\.?\s*(?:-|–|bis|to|until|au|jusqu'au|et|und|and)\s*(?:zum\s+)?(\d{1,2})(?:\.\s?(\d{1,2})\.\s?(\d{4})|\.?\s+(\p{L}{3,9})(?:\s+(\d{4}))?)\b";
    SHORT_DAY = r"\b(\d{1,2})\.\s?(\d{1,2})\.";
    WRITTEN_DAY = r"\b(\d{1,2})(?:\.|st|nd|rd|th|er)?\s+(?:of\s+|de\s+)?(\p{L}{3,9})\b\.?(?:,?\s+(?:de\s+)?(\d{4})\b)?";
    // "im Februar 4 Stunden" names no day.
    AMERICAN_DAY = r"(?:\b([Ii]m|[Ii]n|[Ee]n|[Ss]eit)\s+)?\b(\p{L}{3,9})\.?\s+(\d{1,2})(?:st|nd|rd|th)?\b(?:,?\s+(\d{4})\b)?";
    // The last day of "August 21-24, 2026".
    AMERICAN_LAST = r"\b(\p{L}{3,9})\.?\s+\d{1,2}(?:st|nd|rd|th)?\s*(?:-|–|to|through|until)\s*((\d{1,2})(?:st|nd|rd|th)?\b(?:,?\s+(\d{4})\b)?)";
    WRITTEN_MONTH = r"\b(\p{L}{3,9})\.?\s+(\d{4})\b";
    NUMERIC_MONTH = r"\b(?:(\d{1,2})[/.](\d{4})|(\d{4})[-/](\d{2}))\b";
    // "05/27" on a card or a plate.
    SHORT_MONTH = r"\b(\d{2})/(\d{2})\b";
    NUMBER = r"\d{1,3}(?:[ \u{a0}\u{202f}]\d{3})+(?:[.,]\d+)?|\d+(?:[.,'’]\d+)*";
    AMOUNT = r"^(?:\d{1,3}(?:[.,'’ \u{a0}\u{202f}]\d{3})+|\d+)(?:[.,]\d+)?$";
}

fn read(text: &str) -> Option<u32> {
    text.parse().ok()
}

fn day(year: Option<u32>, month: u32, day: u32) -> Option<Value> {
    let year = year.map(|year| if year < 100 { 2000 + year } else { year });
    let is_day = (1..=31).contains(&day) && (1..=12).contains(&month);
    let is_year = year.is_none_or(|year| (1900..=2100).contains(&year));
    (is_day && is_year).then_some(Value::Day { year, month, day })
}

fn month(year: u32, month: u32) -> Option<Value> {
    let is_month = (1..=12).contains(&month) && (1900..=2100).contains(&year);
    is_month.then_some(Value::Month { year, month })
}

/// "1.015", "1,015.00" and "1 015" as one number. Three digits after the last sign are thousands.
pub(crate) fn number(text: &str) -> Value {
    let mut parts: Vec<&str> = text.split(|c: char| !c.is_ascii_digit()).collect();
    let fraction = match parts.last() {
        Some(last) if parts.len() > 1 && last.len() != 3 => parts.pop().unwrap_or_default(),
        _ => "",
    };
    let whole = parts.concat();
    let whole = whole.trim_start_matches('0');
    Value::Number {
        whole: if whole.is_empty() { "0" } else { whole }.into(),
        fraction: fraction.into(),
    }
}

/// Takes every match that `read` understands out of `left` and leaves blanks in its place.
pub(crate) fn take(
    left: &mut String,
    facts: &mut Vec<Fact>,
    regex: &Regex,
    read: impl Fn(&Captures<'_>) -> Vec<Value>,
) {
    let mut rest = left.clone();
    for found in regex.captures_iter(left) {
        let range = found.get(0).map_or(0..0, |whole| whole.range());
        let values = read(&found);
        if !values.is_empty() {
            rest.replace_range(range.clone(), &" ".repeat(range.len()));
            facts.push(Fact { range, values });
        }
    }
    *left = rest;
}

fn one(value: Option<Value>) -> Vec<Value> {
    value.into_iter().collect()
}

/// Takes the values out of `left`, but nothing else that was needed to read them.
fn put(left: &mut String, facts: &mut Vec<Fact>, found: Vec<(Range<usize>, Value)>) {
    for (range, value) in found {
        left.replace_range(range.clone(), &" ".repeat(range.len()));
        let values = vec![value];
        facts.push(Fact { range, values });
    }
}

fn take_days(left: &mut String, facts: &mut Vec<Fact>) {
    take(left, facts, &ISO_DAY, |found| {
        one(read(&found[1]).and_then(|year| day(Some(year), read(&found[2])?, read(&found[3])?)))
    });
    let first_days = FROM_DAY.captures_iter(left).filter_map(|found| {
        let part = |at: usize| found.get(at).map(|part| part.as_str());
        let month = part(3)
            .and_then(read)
            .or_else(|| month_in_a_date(part(5)?))?;
        let year = part(4).or(part(6)).and_then(read);
        // "Zimmer 12 und 3. Mai" is no stretch.
        let first = read(&found[1]).filter(|first| Some(*first) < read(&found[2]))?;
        let value = day(year, month, first)?;
        Some((found.get(1)?.range(), value))
    });
    // Only its number goes: the second day still needs the month behind both.
    let first_days = first_days.collect();
    put(left, facts, first_days);
    take(left, facts, &NUMERIC_DAY, |found| {
        let of = |month: usize, number: usize| {
            let year = Some(read(&found[4])?);
            day(year, read(&found[month])?, read(&found[number])?)
        };
        let mut values = one(of(3, 1));
        // "06/23/2027" begins with its month, and "03/04/2027" may.
        if &found[2] == "/" && found[1] != found[3] {
            values.extend(of(1, 3));
        }
        values
    });
    take_written_days(left, facts);
    take_months(left, facts);
    take(left, facts, &SHORT_DAY, |found| {
        let mut values = one(read(&found[2]).and_then(|month| day(None, month, read(&found[1])?)));
        // "It costs 12.5." at the end of a sentence.
        if !values.is_empty() {
            values.push(number(found[0].trim_end_matches('.')));
        }
        values
    });
}

fn take_written_days(left: &mut String, facts: &mut Vec<Fact>) {
    let written = |month: &str, number: &str, year: Option<&str>| {
        month_in_a_date(month).and_then(|month| day(year.and_then(read), month, read(number)?))
    };
    take(left, facts, &WRITTEN_DAY, |found| {
        one(written(
            &found[2],
            &found[1],
            found.get(3).map(|y| y.as_str()),
        ))
    });
    let last_days = AMERICAN_LAST.captures_iter(left).filter_map(|found| {
        let year = found.get(4).map(|year| year.as_str());
        let value = written(&found[1], &found[3], year)?;
        Some((found.get(2)?.range(), value))
    });
    let last_days = last_days.collect();
    put(left, facts, last_days);
    take(left, facts, &AMERICAN_DAY, |found| {
        let year = found.get(4).map(|year| year.as_str());
        if year.is_none() && found.get(1).is_some() {
            return Vec::new();
        }
        let mut values = one(written(&found[2], &found[3], year));
        // "April 26" may be a month of 2026.
        if let (None, false, Some(of)) = (year, values.is_empty(), read(&found[3])) {
            values.extend(month_in_a_date(&found[2]).and_then(|at| month(2000 + of, at)));
        }
        values
    });
}

fn take_months(left: &mut String, facts: &mut Vec<Fact>) {
    take(left, facts, &WRITTEN_MONTH, |found| {
        one(month_in_a_date(&found[1]).and_then(|at| month(read(&found[2])?, at)))
    });
    take(left, facts, &NUMERIC_MONTH, |found| {
        let (at, year) = match (found.get(1), found.get(2), found.get(3), found.get(4)) {
            (Some(at), Some(year), ..) | (_, _, Some(year), Some(at)) => (at, year),
            _ => return Vec::new(),
        };
        one(read(year.as_str()).and_then(|year| month(year, read(at.as_str())?)))
    });
    take(left, facts, &SHORT_MONTH, |found| {
        let (Some(first), Some(last)) = (read(&found[1]), read(&found[2])) else {
            return Vec::new();
        };
        let month = month(2000 + last, first).filter(|_| (10..50).contains(&last));
        let days = [day(None, last, first), day(None, first, last)];
        month
            .into_iter()
            .chain(days.into_iter().flatten())
            .collect()
    });
}

fn take_codes(left: &mut String, facts: &mut Vec<Fact>) {
    for (range, word) in tokens(left) {
        let Some(first) = word.find(|c: char| c.is_ascii_digit()) else {
            continue;
        };
        let is_mixed = word[first..].contains(|c: char| c.is_ascii_alphabetic());
        // A long mix of both is a key or a mark, and its digits are no numbers: "3c767528a4d1".
        let is_key = word.len() > 8 && (first > 0 || is_mixed);
        let is_code = (1..=4).contains(&first) && word.len() <= 8;
        if is_key || is_code {
            left.replace_range(range.clone(), &" ".repeat(range.len()));
        }
        if is_code && !matches!(word.as_str(), "m2" | "m3" | "qm2" | "co2") {
            let values = vec![Value::Code(word)];
            facts.push(Fact { range, values });
        }
    }
}

/// What `text` states, in its order.
pub(crate) fn facts(text: &str) -> Vec<Fact> {
    // What was read as a date is no number any more; blanks keep the places of the rest.
    let (mut left, mut facts) = (text.to_owned(), Vec::new());
    take_days(&mut left, &mut facts);
    take_long_numbers(&mut left, &mut facts);
    take_times(&mut left, &mut facts);
    take_neighbours(&mut left, &mut facts);
    take_codes(&mut left, &mut facts);
    for found in NUMBER.find_iter(&left) {
        let mut values = vec![number(found.as_str())];
        // Cells of a table with commas between them are no amount.
        if !AMOUNT.is_match(found.as_str()) {
            let cells = found.as_str().split(|c: char| !c.is_ascii_digit());
            values.extend(cells.map(number));
        }
        // Behind a count or the number of a name: "2 689,00 €" of two tents, "Corvex 14 949,00 EUR".
        let behind = found.as_str().split_once(' ');
        values.extend(behind.map(|(_, amount)| number(amount)));
        values.extend(long_number(found.as_str()));
        facts.push(Fact {
            range: found.range(),
            values,
        });
    }
    facts.extend(tokens(text).into_iter().filter_map(|(range, word)| {
        let values = vec![number(small_number(&word)?)];
        Some(Fact { range, values })
    }));
    facts.sort_by_key(|fact| fact.range.start);
    facts
}

/// What a line of a source states: of "Lumo 200 149,00 €" also the 200, for a bill writes only a blank between two columns.
pub(crate) fn facts_of_line(line: &str) -> Vec<Fact> {
    let mut all = facts(line);
    let is_number = |fact: &&Fact| matches!(fact.values[0], Value::Number { .. });
    let names = all.iter().filter(is_number).filter_map(|fact| {
        let (name, _) = line[fact.range.clone()].split_once(' ')?;
        let range = fact.range.start..fact.range.start + name.len();
        let values = vec![number(name)];
        Some(Fact { range, values })
    });
    let names: Vec<Fact> = names.collect();
    all.extend(names);
    all
}

/// "zwei", "two" and "deux" up to twenty, and the tens; "ein", "one" and "un" are no number, for they stand before any word.
fn small_number(word: &str) -> Option<&'static str> {
    const WORDS: [(&str, &str); 24] = [
        ("zwei two deux", "2"),
        ("drei three trois", "3"),
        ("vier four quatre", "4"),
        ("funf five cinq", "5"),
        ("sechs six", "6"),
        ("sieben seven sept", "7"),
        ("acht eight huit", "8"),
        ("neun nine neuf", "9"),
        ("zehn ten dix", "10"),
        ("elf eleven onze", "11"),
        ("zwolf twelve douze", "12"),
        ("dreizehn thirteen treize", "13"),
        ("vierzehn fourteen quatorze", "14"),
        ("funfzehn fifteen quinze", "15"),
        ("sechzehn sixteen seize", "16"),
        ("siebzehn seventeen", "17"),
        ("achtzehn eighteen", "18"),
        ("neunzehn nineteen", "19"),
        ("zwanzig twenty vingt", "20"),
        ("dreißig dreissig thirty trente", "30"),
        ("vierzig forty quarante", "40"),
        ("funfzig fifty cinquante", "50"),
        ("sechzig sixty soixante", "60"),
        ("neunzig ninety", "90"),
    ];
    let word = word.strip_suffix("mal").unwrap_or(word);
    let found = WORDS
        .iter()
        .find(|(names, _)| names.split(' ').any(|name| name == word));
    found.map(|(_, digits)| *digits)
}

impl Value {
    /// Whether `self`, said in an answer, is what `other` says in a source.
    pub(crate) fn is(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Day { year, month, day },
                Self::Day {
                    year: other_year,
                    month: other_month,
                    day: other_day,
                },
            ) => {
                let same_year = year.is_none() || other_year.is_none() || year == other_year;
                (month, day) == (other_month, other_day) && same_year
            }
            (
                Self::Month { year, month },
                Self::Day {
                    year: other_year,
                    month: other_month,
                    ..
                },
            ) => month == other_month && other_year.is_none_or(|other| other == *year),
            (
                Self::Number { whole, fraction },
                Self::Number {
                    whole: other_whole,
                    fraction: other_fraction,
                },
            ) => {
                let cut = |fraction: &str| fraction.trim_end_matches('0').len();
                whole == other_whole
                    && fraction[..cut(fraction)] == other_fraction[..cut(other_fraction)]
            }
            (
                Self::Time { hour, minute, half },
                Self::Time {
                    hour: other_hour,
                    minute: other_minute,
                    half: other_half,
                },
            ) => minute == other_minute && is_one_hour((*hour, *half), (*other_hour, *other_half)),
            (Self::Long(one), Self::Long(other)) => is_one_number(one, other),
            _ => self == other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(text: &str) -> Value {
        facts(text).remove(0).values.remove(0)
    }

    #[test]
    fn a_day_is_one_value_however_it_is_written() {
        for text in [
            "am 23.06.2027 um",
            "23. Juni 2027",
            "2027-06-23T07:30:00Z",
            "June 23, 2027",
            "23rd of June 2027",
            "le 23 juin 2027",
            "23.6.27",
        ] {
            assert_eq!(first(text), day(Some(2027), 6, 23).unwrap(), "{text}");
        }
        assert!(first("23. Juni").is(&first("23.06.2027")));
        assert!(!first("23. Juni 2026").is(&first("23.06.2027")));
        assert!(first("Juni 2027").is(&first("23.06.2027")));
    }

    #[test]
    fn both_days_of_a_stretch_are_read() {
        for text in [
            "vom 18. bis 22. Mai 2026 fahren wir",
            "from 18 to 22 May 2026",
            "18.-22.05.2026",
            "du 18 au 22 mai 2026",
        ] {
            let found = facts(text);
            let days: Vec<&Value> = found.iter().map(|fact| &fact.values[0]).collect();
            let (first, last) = (
                day(Some(2026), 5, 18).unwrap(),
                day(Some(2026), 5, 22).unwrap(),
            );
            assert_eq!(days, [&first, &last], "{text}");
        }
        assert_eq!(facts("2 und 3 Stück").len(), 2);
    }

    #[test]
    fn a_number_is_one_value_however_it_is_grouped() {
        for text in [
            "1.945,78 EUR",
            "EUR 1,945.78",
            "1945.78",
            "1 945,78 €",
            "1'945.78",
        ] {
            assert_eq!(first(text), number("1945.78"), "{text}");
        }
        assert_eq!(first("zwei Monate"), number("2"));
        assert_eq!(first("Code E07"), Value::Code("e07".into()));
        let cells = facts("Leinen,3,14,2026,beige").remove(0);
        assert!(cells.values.contains(&number("14")));
    }

    #[test]
    fn a_date_with_slashes_and_a_short_month_are_read_in_every_way() {
        for (text, value) in [
            ("06/23/2027", day(Some(2027), 6, 23)),
            ("03/04/2027", day(Some(2027), 3, 4)),
            ("03/04/2027", day(Some(2027), 4, 3)),
            ("HU 05/27", month(2027, 5)),
            ("gültig bis 02/27", month(2027, 2)),
        ] {
            let values = &facts(text)[0].values;
            assert!(values.contains(&value.unwrap()), "{text}: {values:?}");
        }
    }

    #[test]
    fn a_number_behind_a_month_is_no_day_when_something_was_in_that_month() {
        assert_eq!(facts("im Februar 4 Überstunden")[0].values, [number("4")]);
        assert_eq!(first("on June 23"), day(None, 6, 23).unwrap());
    }
}
