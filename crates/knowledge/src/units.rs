//! Numbers with a unit: "30 days", "12 €", "zwei Jahre".

use std::sync::LazyLock;

use regex::Regex;

use crate::facts::{number, Fact, Value};

/// So many of the smaller make one of the larger: minutes, hours, days, weeks, months.
const OF_A_TIME: [u32; 6] = [60, 24, 7, 4, 30, 12];

// The patterns are fixed; the tests below compile them.
#[allow(clippy::unwrap_used)]
fn pattern(units: &str) -> Regex {
    Regex::new(&format!(r"(?i)^\s?(?:{units})")).unwrap()
}

static AMOUNT: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        r"[€$£%²³]|(?:eur|euros?|chf|dollars?|pounds?|prozent|percent|pour cent|k?wh?|[km]?g|gramm|grams?|grammes?|",
        r"kilos?|km|[cm]?m|m²|m2|qm|[cm]?l|liters?|litres?)\b",
    ))
});
static TIME: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        r"(?:tage?n?|days?|jours?|wochen?|weeks?|semaines?|monate?n?|months?|mois|jahre?n?|years?|ans?|années?|",
        r"stunden?|hours?|heures?|minuten?|minutes?)\b",
    ))
});

/// Whether `behind`, the text behind a number, begins with a unit of money or of size: "1950 Euro" is no year.
fn is_amount(behind: &str) -> bool {
    AMOUNT.is_match(behind)
}

/// The number `fact` of `text` in every unit of its kind, "24 months" for "2 years"; none for a bare number, and none
/// for one of a thing, which a paper writes as "ein Monat".
pub(crate) fn measured(fact: &Fact, text: &str) -> Option<Fact> {
    let behind = &text[fact.range.end..];
    let is_time = TIME.is_match(behind);
    let Value::Number { whole, fraction } = &fact.values[0] else {
        return None;
    };
    if whole == "1" && fraction.is_empty() || !is_time && !is_amount(behind) {
        return None;
    }
    let mut values = fact.values.clone();
    if let (true, Ok(count)) = (is_time && fraction.is_empty(), whole.parse::<u32>()) {
        let larger = OF_A_TIME
            .iter()
            .filter(|of| count % **of == 0)
            .map(|of| count / of);
        let smaller = OF_A_TIME.iter().map(|of| count.saturating_mul(*of));
        values.extend(
            larger
                .chain(smaller)
                .map(|count| number(&count.to_string())),
        );
    }
    let range = fact.range.clone();
    Some(Fact { range, values })
}

/// An amount in cents.
fn cents(fact: &Fact) -> Option<u64> {
    match &fact.values[0] {
        Value::Number { whole, fraction } if fraction.len() <= 2 => {
            format!("0{whole}{fraction:0<2}").parse().ok()
        }
        _ => None,
    }
}

/// Whether `fact` is the sum of `parts`: "417,00 € (365,00 € und 52,00 €)".
pub(crate) fn is_sum(fact: &Fact, parts: &[&Fact]) -> bool {
    let mut parts = parts.iter();
    let sum = parts.try_fold(0u64, |sum, part| sum.checked_add(cents(part)?));
    sum.is_some() && sum == cents(fact)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carry::is_same;
    use crate::facts::facts;

    /// Whether `paper` states the first number of `said`; none for a number without a unit.
    fn stands_in(said: &str, paper: &str) -> Option<bool> {
        let said = measured(&facts(said)[0], said)?;
        Some(facts(paper).iter().any(|own| is_same(&said, own)))
    }

    #[test]
    fn a_number_with_a_unit_is_the_same_in_another_one() {
        for (said, paper) in [
            ("2 Jahre", "24 Monate"),
            ("30 days", "thirty days"),
            ("14 Tage", "zwei Wochen"),
            ("dreißig Tage", "30 Tage"),
            ("90 Minuten", "1,5 Stunden, 90 min"),
        ] {
            assert_eq!(stands_in(said, paper), Some(true), "{said}, {paper}");
        }
        assert_eq!(stands_in("30 days", "60 days"), Some(false));
        assert_eq!(stands_in("12 €", "13 €"), Some(false));
        for bare in ["2 Hunde", "1 Monat", "am 3. Mai"] {
            assert_eq!(stands_in(bare, "9"), None, "{bare}");
        }
    }

    #[test]
    fn an_amount_has_its_unit_right_behind_it() {
        assert!(is_amount(" Euro") && is_amount("€") && is_amount(" kg Mehl"));
        assert!(!is_amount(" gab es") && !is_amount(", €") && !is_amount(" Tage"));
    }
}
