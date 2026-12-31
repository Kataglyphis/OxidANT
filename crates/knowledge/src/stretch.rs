//! What a stretch or a list leaves to its last member: the month of "3., 10. und 17. Mai", the year of "Mai bis Juli
//! 2026", the hour sign of "7 bis 19 Uhr".

use std::sync::LazyLock;

use regex::Regex;

use crate::clock::time;
use crate::cues::month_in_a_date;
use crate::facts::{Fact, Value};

/// So far before a value its neighbour may begin: "Mittwoch, 30. September bis zum ".
const REACH: usize = 48;

/// Behind the first of two, up to the last.
const BETWEEN: &str = concat!(
    r"\s*(,|/|&|-|–|—|bis|to|until|till|through|au|à|jusqu'au|und|and|et|oder|or|ou)\s*",
    r"(?:(?:zum|the|le|um|at|",
    r"montag|dienstag|mittwoch|donnerstag|freitag|samstag|sonnabend|sonntag|mo|di|mi|do|fr|sa|so|",
    r"monday|tuesday|wednesday|thursday|friday|saturday|sunday|mon|tue|wed|thu|fri|sat|sun|",
    r"lundi|mardi|mercredi|jeudi|vendredi|samedi|dimanche)\b[.,]*\s*)*$",
);

// The patterns are fixed; the tests below compile them.
#[allow(clippy::unwrap_used)]
fn before(what: &str) -> Regex {
    Regex::new(&format!(r"(?i){what}{BETWEEN}")).unwrap()
}

static DAY: LazyLock<Regex> =
    LazyLock::new(|| before(r"(?:^|[^\d.,:/])(\d{1,2})(\.|st|nd|rd|th|er)?"));
static HOUR: LazyLock<Regex> =
    LazyLock::new(|| before(r"(?:^|[^\d.,:/])(\d{1,2})(?:[:.](\d{2}))?"));
static MONTH: LazyLock<Regex> = LazyLock::new(|| before(r"\b(\p{L}{3,9})(\.)?"));

/// Takes what stands before the values in `facts` and shares a part with them out of `left`, one after the other.
pub(crate) fn take_neighbours(left: &mut String, facts: &mut Vec<Fact>) {
    let mut at = 0;
    while at < facts.len() {
        if let Some(fact) = neighbour(left, &facts[at]) {
            let blank = " ".repeat(fact.range.len());
            left.replace_range(fact.range.clone(), &blank);
            facts.push(fact);
        }
        at += 1;
    }
}

fn neighbour(left: &str, of: &Fact) -> Option<Fact> {
    let from = left.floor_char_boundary(of.range.start.saturating_sub(REACH));
    let text = &left[from..of.range.start];
    let regex = match of.values.first()? {
        Value::Day { .. } => &DAY,
        Value::Month { .. } => &MONTH,
        Value::Time { .. } => &HOUR,
        _ => return None,
    };
    let found = regex.captures(text)?;
    let part = |at: usize| found.get(at).map_or("", |part| part.as_str());
    let is_list = matches!(part(3), "," | "/");
    let values = match of.values.first()? {
        Value::Day { year, month, day } => {
            let first = part(1).parse().ok()?;
            // "Zimmer 2, 3. Mai": a comma or a slash needs the sign of a day before it.
            let is_day = (1..*day).contains(&first) && (!is_list || !part(2).is_empty());
            let (year, month) = (*year, *month);
            is_day.then_some(vec![Value::Day {
                year,
                month,
                day: first,
            }])
        }
        Value::Month { year, month } => month_in_a_date(part(1)).map(|first| {
            // "November bis Januar 2027" begins the year before, "September und Juli 2025" may not.
            let years = [(first > *month).then_some(*year - 1), Some(*year)];
            let of = |year| Value::Month { year, month: first };
            years.into_iter().flatten().map(of).collect()
        }),
        _ if is_list => None,
        _ => time(part(1), part(2), "").map(|time| vec![time]),
    };
    let first = found.get(1)?;
    let end = found.get(2).map_or(first.end(), |sign| sign.end());
    Some(Fact {
        range: from + first.start()..from + end,
        values: values?,
    })
}

#[cfg(test)]
mod tests {
    use crate::facts::{facts, Value};

    fn values(text: &str) -> Vec<Value> {
        let found = facts(text).into_iter();
        found.map(|mut fact| fact.values.remove(0)).collect()
    }

    fn all_known(answer: &str, source: &str) -> bool {
        let known = values(source);
        let mut said = values(answer).into_iter();
        said.all(|value| known.iter().any(|own| value.is(own)))
    }

    #[test]
    fn the_first_days_of_a_stretch_or_a_list_have_the_month_of_the_last() {
        for (answer, source) in [
            (
                "21 August to 24 August 2026",
                "from 21st to 24th August 2026",
            ),
            ("du 1er mai au 5 mai 2026", "du 1er au 5 mai 2026"),
            (
                "3. August bis 7. August 2026",
                "Montag, 3. – Freitag, 7. August 2026",
            ),
            ("3. Mai, 10. Mai und 17. Mai", "am 3., 10. und 17. Mai 2026"),
            ("August 21 to August 24, 2026", "August 21-24, 2026"),
        ] {
            assert!(all_known(answer, source), "{answer}");
            assert!(all_known(source, answer), "{source}");
        }
        assert!(!all_known(
            "2. August 2026",
            "Montag, 3. – Freitag, 7. August 2026"
        ));
    }

    #[test]
    fn a_number_that_is_no_day_stays_one() {
        for text in ["Zimmer 2, 3. Mai 2026", "Zimmer 12 und 3. Mai 2026"] {
            assert!(matches!(values(text)[0], Value::Number { .. }), "{text}");
        }
    }

    #[test]
    fn the_first_month_and_the_first_hour_of_a_stretch_are_read() {
        assert!(all_known(
            "Mai 2026 bis Juli 2026",
            "Elternzeit von Mai bis Juli 2026"
        ));
        assert!(all_known("November 2026", "November bis Januar 2027"));
        assert!(all_known(
            "von 7 Uhr bis 19 Uhr",
            "werktags von 7 bis 19 Uhr"
        ));
        assert!(all_known(
            "8 Uhr, 12 Uhr, 14 Uhr und 18 Uhr",
            "8–12 und 14–18 Uhr"
        ));
        assert!(!all_known("9 Uhr", "werktags von 7 bis 19 Uhr"));
    }
}
