//! Long numbers that everybody groups another way: of a telephone and of a bank account.

use std::ops::RangeInclusive;
use std::sync::LazyLock;

use regex::Regex;

use crate::facts::{Fact, Value};

// The patterns are fixed; the tests below compile them.
/// "+49 (0)170 1234567", "0170/1234567", "(040) 123 456 78", "06 12 34 56 78"
#[allow(clippy::unwrap_used)]
static PHONE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?:\+\d{1,3}(?:[ ./-]?\(0\))?|\(?\b0\d{1,5}\)?)(?: ?[/–-] ?|[ .\u{a0}])?",
        r"\d{1,}(?:[ ./\u{a0}-]\d{2,})*\b",
    ))
    .unwrap()
});
/// "DE02 1203 0000 0000 2020 51"
#[allow(clippy::unwrap_used)]
static ACCOUNT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[A-Z]{2}\d{2}(?: ?\d{4}){3,6}(?: ?\d{1,3})?\b").unwrap());

/// "276 0981 0245 7713" of a chip or a card.
#[allow(clippy::unwrap_used)]
static GROUPED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b\d{2,4}(?:[ \u{a0}-]\d{4}){2,}\b").unwrap());

/// Fewer digits are a price, a year or a house.
const DIGITS: RangeInclusive<usize> = 7..=24;
/// Of a number in one piece or in groups of four; fewer may be an amount.
const SERIAL: usize = 9;
/// So many digits at the end tell a number without its area.
const TAIL: usize = 6;

/// Takes the numbers of telephones and accounts out of `left`.
pub(crate) fn take_long_numbers(left: &mut String, facts: &mut Vec<Fact>) {
    take_all(left, facts, &ACCOUNT);
    add_grouped_numbers(left, facts);
    take_all(left, facts, &PHONE);
}

fn take_all(left: &mut String, facts: &mut Vec<Fact>, regex: &Regex) {
    let mut rest = left.clone();
    for found in regex.find_iter(left) {
        let digits = found.as_str().replace("(0)", "");
        let digits: String = digits.chars().filter(char::is_ascii_digit).collect();
        if DIGITS.contains(&digits.len()) {
            rest.replace_range(found.range(), &" ".repeat(found.len()));
            facts.push(Fact {
                range: found.range(),
                values: vec![Value::Long(digits.trim_start_matches('0').into())],
            });
        }
    }
    *left = rest;
}

/// Adds the numbers in groups of four beside their groups, for those may be the cells of a row.
fn add_grouped_numbers(text: &str, facts: &mut Vec<Fact>) {
    for found in GROUPED.find_iter(text) {
        let mut groups = found.as_str().split(|c: char| !c.is_ascii_digit());
        // "2023 2024 2025" are years.
        let is_year = |group: &str| group.starts_with("19") || group.starts_with("20");
        let values: Vec<Value> = long_number(found.as_str()).into_iter().collect();
        if !groups.all(is_year) && !values.is_empty() {
            let range = found.range();
            facts.push(Fact { range, values });
        }
    }
}

/// The digits of `text` as one number, when they are too many for an amount.
pub(crate) fn long_number(text: &str) -> Option<Value> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    let is_serial = digits.len() >= SERIAL && !text.contains([',', '.']);
    is_serial.then(|| Value::Long(digits.trim_start_matches('0').into()))
}

/// Whether both are one number, one of them perhaps without its country or its area.
pub(crate) fn is_one_number(one: &str, other: &str) -> bool {
    let is_end = |long: &str, short: &str| short.len() >= TAIL && long.ends_with(short);
    one == other || is_end(one, other) || is_end(other, one)
}

#[cfg(test)]
mod tests {
    use crate::facts::{facts, Fact, Value};

    #[test]
    fn a_telephone_number_is_one_value_however_it_is_grouped() {
        let first = |text: &str| facts(text).remove(0).values.pop().unwrap();
        for (one, other) in [
            ("0170 1234567", "Mobil: 01701234567"),
            ("0170/12 34 567", "+49 170 1234567"),
            ("+49 (0)170 1234567", "0170-1234567"),
            ("040 12345678", "(040) 123 456 78"),
            ("06 12 34 56 78", "+33 6 12 34 56 78"),
            ("DE02120300000000202051", "DE02 1203 0000 0000 2020 51"),
            ("276 0981 0245 7713", "Chip-Nr. 276098102457713"),
            ("4111-2222-3333-4444", "4111 2222 3333 4444"),
        ] {
            let (one, other) = (first(one), first(other));
            assert!(one.is(&other), "{one:?} {other:?}");
        }
        assert!(!first("0170 1234567").is(&first("0170 1234568")));
    }

    #[test]
    fn a_price_and_a_date_are_no_telephone_number() {
        for text in [
            "0,75 € je Stück",
            "1 945 000 €",
            "03.04.2027 08:15",
            "Haus 012, 25 Zimmer",
            "2023 2024 2025",
        ] {
            let is_long = |fact: &Fact| matches!(fact.values[0], Value::Long(_));
            assert!(!facts(text).iter().any(is_long), "{text}");
        }
    }
}
