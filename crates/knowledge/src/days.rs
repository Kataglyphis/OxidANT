//! The day a file is about: what its name says, else the first date of its text, else the day it was written.

use crate::cues;
use crate::prompt;
use crate::words::{fold, numeric_day, written_day};

/// A letter names its day in its head; further down stand the days it writes about.
const HEAD_CHARS: usize = 900;

/// A day, a month or a year, as exactly as it is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Day {
    pub(crate) year: u32,
    pub(crate) month: Option<u32>,
    pub(crate) day: Option<u32>,
}

impl Day {
    fn whole([year, month, day]: [u32; 3]) -> Self {
        Self {
            year,
            month: Some(month),
            day: Some(day),
        }
    }

    /// The day of a time in nanoseconds since 1970.
    pub(crate) fn of_time(nanoseconds: i64) -> Self {
        numeric_day(&prompt::day(nanoseconds)).map_or(
            Self {
                year: 0,
                month: None,
                day: None,
            },
            Self::whole,
        )
    }

    /// For an order in time: a bill of 2024 is as late as its year ends.
    pub(crate) fn last(self) -> [u32; 3] {
        [self.year, self.month.unwrap_or(12), self.day.unwrap_or(31)]
    }
}

/// The runs of digits in a name, each with the byte it begins at.
fn numbers(name: &str) -> Vec<(usize, &str)> {
    let mut runs: Vec<(usize, &str)> = Vec::new();
    let mut from = None;
    for (at, c) in name.char_indices().chain([(name.len(), ' ')]) {
        match (from, c.is_ascii_digit()) {
            (None, true) => from = Some(at),
            (Some(start), false) => {
                runs.push((start, &name[start..at]));
                from = None;
            }
            _ => {}
        }
    }
    runs
}

fn a_year(digits: &str) -> Option<u32> {
    let year = digits.parse().ok().filter(|_| digits.len() == 4)?;
    (1900..=2100).contains(&year).then_some(year)
}

/// The date in a file's name: "2024", "2024-05", "20240513", "13.05.2024".
pub(crate) fn in_name(name: &str) -> Option<Day> {
    let runs = numbers(name);
    // "2024-05" is a month, "2024 - 05" may be a number of its own.
    let beside = |at: usize| {
        let ((left, digits), (right, next)) = (runs.get(at)?, runs.get(at + 1)?);
        (left + digits.len() + 1 == *right && next.len() <= 2).then(|| next.parse::<u32>().ok())?
    };
    for (at, (start, digits)) in runs.iter().enumerate() {
        if digits.len() == 8 {
            let written = format!("{}-{}-{}", &digits[..4], &digits[4..6], &digits[6..]);
            if let Some(day) = numeric_day(&written) {
                return Some(Day::whole(day));
            }
        }
        let Some(year) = a_year(digits) else { continue };
        let german = at.checked_sub(2).and_then(|first| {
            let written = &name[runs[first].0..start + digits.len()];
            numeric_day(written).filter(|_| written.len() <= 10)
        });
        if let Some(day) = german {
            return Some(Day::whole(day));
        }
        let month = beside(at).filter(|month| (1..=12).contains(month));
        let day = month.and_then(|_| beside(at + 1));
        return Some(Day {
            year,
            month,
            day: day.filter(|day| (1..=31).contains(day)),
        });
    }
    None
}

/// The first whole date in the head of a text that is not somebody's birthday: a doctor names that before anything else.
pub(crate) fn in_text(text: &str) -> Option<Day> {
    let end = text.char_indices().nth(HEAD_CHARS);
    let head = &text[..end.map_or(text.len(), |(at, _)| at)];
    let chunks: Vec<&str> = head
        .split_whitespace()
        .map(|chunk| chunk.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|chunk| !chunk.is_empty())
        .collect();
    let is_birthday = |at: usize| {
        const BORN: &str = "geboren geb geburtsdatum geburtstag born birth dob ne nee naissance";
        let before = chunks[at.saturating_sub(2)..at]
            .iter()
            .map(|chunk| fold(chunk));
        before
            .into_iter()
            .any(|word| BORN.split(' ').any(|born| born == word))
    };
    let day = (0..chunks.len())
        .filter(|at| !is_birthday(*at))
        .find_map(|at| {
            // A mail writes the hour behind its day: "2026-02-17T09:30:00Z".
            let chunk = chunks[at].split('T').next().unwrap_or_default();
            numeric_day(chunk).or_else(|| written_day(&chunks[at..], cues::month_in_a_date))
        });
    day.map(Day::whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: u32, month: Option<u32>, day: Option<u32>) -> Option<Day> {
        Some(Day { year, month, day })
    }

    #[test]
    fn a_name_tells_its_day_month_or_year() {
        for (name, wanted) in [
            ("Stromrechnung 2022.pdf", day(2022, None, None)),
            ("Zahnarzt 2024-06.pdf", day(2024, Some(6), None)),
            ("Beleg_2024_06_03.pdf", day(2024, Some(6), Some(3))),
            ("IMG_20240603_1200.jpg", day(2024, Some(6), Some(3))),
            ("Brief 03.06.2024.pdf", day(2024, Some(6), Some(3))),
            ("Vertrag2023.pdf", day(2023, None, None)),
            ("Rechnung 2023-4711.pdf", day(2023, None, None)),
            ("Router R2.pdf", None),
            ("Rechnung 48120.pdf", None),
        ] {
            assert_eq!(in_name(name), wanted, "{name}");
        }
    }

    #[test]
    fn a_letter_tells_its_day_in_its_head() {
        for (text, wanted) in [
            (
                "Stadtwerke\n\nMusterstadt, 20. Januar 2023\nWir schulden seit dem 1. Mai 2020",
                [2023, 1, 20],
            ),
            ("Subject: x\nDate: 2026-02-17T09:30:00Z\n", [2026, 2, 17]),
            ("Paris, le 3 août 2024", [2024, 8, 3]),
            ("Issued 5 Mar 2025", [2025, 3, 5]),
            ("Lotte, geb. am 9.5.2015\nBefund vom 3.8.2024", [2024, 8, 3]),
            (
                "Emil, geboren: 9. Mai 2015\nBefund vom 3.8.2024",
                [2024, 8, 3],
            ),
            ("Date of birth: 1988-05-09\nVisit: 2024-08-03", [2024, 8, 3]),
        ] {
            assert_eq!(in_text(text).map(Day::last), Some(wanted), "{text}");
        }
        assert_eq!(in_text("Absatz 3.2.1, 7 Mann 2020"), None);
        let late = format!("{} 1.2.2020", "wort ".repeat(300));
        assert_eq!(in_text(&late), None);
    }

    #[test]
    fn a_bill_of_a_year_is_as_late_as_the_year() {
        let of = |name| in_name(name).map(Day::last);
        assert!(of("a 2024.pdf") > of("a 2024-06.pdf"));
        assert!(of("a 2024.pdf") < of("a 2025-01.pdf"));
        assert_eq!(Day::of_time(0).last(), [1970, 1, 1]);
    }
}
