//! Clock times in a text, each with the half of the day its writer tells.

use std::sync::LazyLock;

use regex::{Captures, Regex};

use crate::facts::{number, take, Fact, Value};

/// How a time tells its half of the day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Half {
    /// "19:30", "07:30": counted to 24.
    Whole,
    /// "7.30 pm", "7 Uhr abends".
    Said,
    /// "7:30" may be either.
    Open,
}

const SIGN: &str = r"\s?(uhr|h|heures?|am|pm|a\.m|p\.m|o'clock)\b";
const HALF: &str = concat!(
    r"(?:\s(morgens|früh|vormittags|nachmittags|abends|",
    r"in the morning|in the afternoon|in the evening|du matin|de l['’]après-midi|du soir)\b)?",
);

// The patterns are fixed; the tests below compile them.
#[allow(clippy::unwrap_used)]
static CLOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        // "14 h 07" and "19 Uhr 30" too.
        r"(?i)\b(\d{{1,2}})(?::|\.|\s?h\s?|\s?uhr\s)(\d{{2}})\b(?:{SIGN})?{HALF}"
    ))
    .unwrap()
});
#[allow(clippy::unwrap_used)]
static HOUR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)\b(\d{{1,2}})(){SIGN}{HALF}")).unwrap());

/// Takes the times out of `left`.
pub(crate) fn take_times(left: &mut String, facts: &mut Vec<Fact>) {
    let times = |found: &Captures<'_>| {
        let half = found.get(4).or(found.get(3));
        let time = time(&found[1], &found[2], half.map_or("", |half| half.as_str()));
        // "7.30" alone may be an amount.
        let is_bare = half.is_none() && found[0].contains('.');
        let amount = is_bare.then(|| number(&found[0]));
        // "um 10 Uhr 12 Kinder"
        let is_whole = found[0].to_lowercase().contains("uhr ");
        let whole = is_whole.then(|| self::time(&found[1], "", ""));
        let whole = whole.flatten().filter(|whole| time.as_ref() != Some(whole));
        amount.into_iter().chain(time).chain(whole).collect()
    };
    take(left, facts, &CLOCK, times);
    take(left, facts, &HOUR, times);
}

/// `sign` is what stands behind the digits: "pm", "Uhr", "abends" or nothing.
pub(crate) fn time(hour: &str, minute: &str, sign: &str) -> Option<Value> {
    const LATE: [&str; 7] = [
        "pm",
        "p.m",
        "nachmittags",
        "abends",
        "in the afternoon",
        "in the evening",
        "du soir",
    ];
    const EARLY: [&str; 7] = [
        "am",
        "a.m",
        "morgens",
        "früh",
        "vormittags",
        "in the morning",
        "du matin",
    ];
    let sign = sign.to_lowercase();
    let is_late = LATE.contains(&sign.as_str()) || sign.starts_with("de l");
    let is_said = is_late || EARLY.contains(&sign.as_str());
    let is_padded = hour.len() == 2;
    let hour: u32 = hour.parse().ok()?;
    let minute: u32 = if minute.is_empty() {
        0
    } else {
        minute.parse().ok()?
    };
    if hour > 24 || minute > 59 {
        return None;
    }
    let (hour, half) = match hour {
        13.. => (hour % 24, Half::Whole),
        _ if is_said => (hour % 12 + if is_late { 12 } else { 0 }, Half::Said),
        0 => (0, Half::Whole),
        1..=9 if is_padded => (hour, Half::Whole),
        _ => (hour, Half::Open),
    };
    Some(Value::Time { hour, minute, half })
}

/// Whether two hours, each with its half of the day, may be the same.
pub(crate) fn is_one_hour(one: (u32, Half), other: (u32, Half)) -> bool {
    // "7:30" on a poster that says "pm" once at its head, but never beside "19:30".
    let is_open = matches!(
        (one.1, other.1),
        (Half::Open, Half::Said) | (Half::Said, Half::Open)
    );
    one.0 == other.0 || is_open && one.0 % 12 == other.0 % 12
}

#[cfg(test)]
mod tests {
    use crate::facts::{facts, Fact, Value};

    fn is_one(one: &str, other: &str) -> bool {
        let first = |text: &str| -> Fact { facts(text).remove(0) };
        let (one, other) = (first(one), first(other));
        let is_in = |value: &Value| other.values.iter().any(|own| value.is(own));
        one.values.iter().any(is_in)
    }

    #[test]
    fn a_time_knows_its_half_of_the_day() {
        for (one, other) in [
            ("um 19:30 Uhr", "7.30 pm"),
            ("7 Uhr abends", "19:00"),
            ("à 7 h du soir", "19h00"),
            ("7:30", "7:30 pm"),
            ("7 Uhr", "07:00"),
            ("12 pm", "12:00"),
            ("0:15 Uhr", "24:15"),
            ("Beginn 19.30", "19:30 Uhr"),
            ("14 h 07", "14h07"),
            ("départ 9\u{a0}h\u{a0}05", "9:05"),
            ("19 Uhr 30", "19:30"),
            ("um 10 Uhr 12 Kinder", "10:00"),
        ] {
            assert!(is_one(one, other), "{one}, {other}");
            assert!(is_one(other, one), "{other}, {one}");
        }
        for (one, other) in [("7 Uhr", "19:00"), ("7 am", "7 pm"), ("07:30", "7.30 pm")] {
            assert!(!is_one(one, other), "{one}, {other}");
            assert!(!is_one(other, one), "{other}, {one}");
        }
    }

    #[test]
    fn an_amount_stays_one() {
        assert!(is_one("7.30", "7,30 €"));
        assert!(!is_one("12.75 €", "12.57"));
    }
}
