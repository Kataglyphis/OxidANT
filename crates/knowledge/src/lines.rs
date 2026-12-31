//! A text in pieces a person can check at a glance: rows of a table, lines of a letter, sentences of a page.

use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

/// A line this long may go on in the next one; a shorter one ends where its writer ended it.
const WRAPPED_CHARS: usize = 45;
/// So much of the longest line beside it a wrapped line fills.
const WRAPPED_SHARE: f64 = 0.7;

// The patterns are fixed; the tests below compile them.
#[allow(clippy::unwrap_used)]
fn pattern(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}

/// "2. ", "- ", "§ 9", "Total:": what begins a thing of its own.
static BEGINS: LazyLock<Regex> = LazyLock::new(|| {
    pattern(r"^\s*(?:\d{1,2}[.)]\s|[-•*–]\s|§|(?:\p{L}[\p{L}\d ./-]{0,30}):\s|#)")
});
/// "31,80 EUR" at the end of a line, as in a table that came out of a PDF without its columns.
static ENDS_IN_AMOUNT: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"(?i)\d\s?(?:€|eur|euros?|£|\$|chf|%)$|\d[.,]\d{2}$"));
static SENTENCE_END: LazyLock<Regex> = LazyLock::new(|| pattern(r"[.!?][»”“\x22)]?\s+"));

/// Whether the dot behind `before` ends a sentence, and no "Nr.", "z. B." or "23. Juni".
fn ends_sentence(before: &str) -> bool {
    const SHORT: &str = "nr str dr hr fr ca bzw usw inkl zzgl tel evtl ggf max min abs art jan feb apr jun jul aug sep sept \
        okt oct nov dez dec mr mrs ms no vs approx env mme janv fevr avr juil geb gez vgl bspw co st ing prof";
    let word = before
        .rsplit(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or_default();
    // "184,50 €." and "[1]." end what they stand in.
    if before.ends_with(['€', '$', '£', '%', ']', ')']) {
        return true;
    }
    let letters = word.chars().count();
    let is_number = word.chars().all(|c| c.is_ascii_digit());
    letters > 1
        && !(is_number && letters < 3)
        && !SHORT
            .split_ascii_whitespace()
            .any(|short| short == word.to_lowercase())
}

/// The bytes of `text` between `from` and `to` without the blanks around them.
fn trimmed(text: &str, from: usize, to: usize) -> Range<usize> {
    let piece = &text[from..to];
    let begin = from + piece.len() - piece.trim_start().len();
    let end = from + piece.trim_end().len();
    begin.min(end)..end
}

/// The physical lines of `text`; a list gives a file in one line, with " / " between its own.
fn physical(text: &str) -> Vec<Range<usize>> {
    let sign = if text.contains('\n') { "\n" } else { " / " };
    let mut at = 0;
    let pieces = text.split(sign).map(|piece| {
        let from = at;
        at += piece.len() + sign.len();
        trimmed(text, from, from + piece.len())
    });
    pieces.collect()
}

/// The rows and sentences of `text`, in its order and without empty ones. A sentence may go over several lines.
pub(crate) fn lines(text: &str) -> Vec<Range<usize>> {
    let physical = physical(text);
    let length = |line: &Range<usize>| text[line.clone()].chars().count();
    let mut found = Vec::new();
    for block in physical.split(|line| line.is_empty()) {
        let longest = block.iter().map(length).max().unwrap_or_default();
        let ends_in_amount = |at: usize| {
            let line = block.get(at);
            line.is_some_and(|line| ENDS_IN_AMOUNT.is_match(&text[line.clone()]))
        };
        // Two such lines one after the other are no sentence.
        let is_row = |at: usize| {
            ends_in_amount(at) && (ends_in_amount(at + 1) || at > 0 && ends_in_amount(at - 1))
        };
        let goes_on = |at: usize| {
            let line = &text[block[at].clone()];
            let next = &text[block[at + 1].clone()];
            let is_full = length(&block[at]) as f64 >= WRAPPED_SHARE * longest as f64;
            length(&block[at]) >= WRAPPED_CHARS
                && is_full
                && !line.contains(['\t', ';'])
                && !line.ends_with(['.', '!', '?', ':'])
                && !BEGINS.is_match(next)
                && !(is_row(at) || is_row(at + 1))
        };
        let mut from = 0;
        for at in 0..block.len() {
            if at + 1 < block.len() && goes_on(at) {
                continue;
            }
            sentences(text, block[from].start..block[at].end, &mut found);
            from = at + 1;
        }
    }
    found
}

fn sentences(text: &str, whole: Range<usize>, found: &mut Vec<Range<usize>>) {
    let mut from = whole.start;
    let piece = &text[whole.clone()];
    // The cells of a row belong together, whatever stands in them.
    if !piece.contains('\t') {
        for end in SENTENCE_END.find_iter(piece) {
            let (at, next) = (whole.start + end.start(), whole.start + end.end());
            let goes_on = text[next..].starts_with(char::is_lowercase);
            if goes_on || !ends_sentence(&text[from..at]) && text[at..].starts_with('.') {
                continue;
            }
            found.push(trimmed(text, from, next));
            from = next;
        }
    }
    let rest = trimmed(text, from, whole.end);
    if !rest.is_empty() {
        found.push(rest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(text: &str) -> Vec<&str> {
        lines(text).into_iter().map(|line| &text[line]).collect()
    }

    #[test]
    fn a_letter_falls_into_its_lines() {
        assert_eq!(
            of("Prüfung\n\nSchriftlicher Teil: 12. Mai 2027, 8:00 Uhr\nPraktischer Teil: 23. Juni 2027, 7:30 Uhr\n"),
            ["Prüfung", "Schriftlicher Teil: 12. Mai 2027, 8:00 Uhr", "Praktischer Teil: 23. Juni 2027, 7:30 Uhr"]
        );
    }

    #[test]
    fn a_label_with_a_date_begins_a_line_of_its_own() {
        let card = "Patient: Kater Mikesch, geboren im April 2020, wiegt 5,4 kg\n\
                    Behandlung am 03.12.2025: Impfung gegen Schnupfen, Entwurmung";
        assert_eq!(of(card).len(), 2);
    }

    #[test]
    fn a_sentence_goes_over_the_end_of_a_line() {
        let page = "Lichtschalter und Türgriffe trägt der Mieter, soweit sie im Einzelfall\n\
                    110 Euro nicht übersteigen. Im Jahr zahlt er dafür höchstens 330 Euro. Ist eine\n\
                    Reparatur teurer, trägt die Vermieterin sie ganz.";
        assert_eq!(of(page).len(), 3);
        assert!(of(page)[0].ends_with("110 Euro nicht übersteigen."));
        assert_eq!(of(page)[1], "Im Jahr zahlt er dafür höchstens 330 Euro.");
    }

    #[test]
    fn a_row_of_a_table_or_a_list_stays_whole() {
        assert_eq!(
            of("Samt\tB2\t15\nLeinen\tA3\t18"),
            ["Samt\tB2\t15", "Leinen\tA3\t18"]
        );
        let table = "Preisliste Stoffe und Zubehör, gültig ab Januar\n\
                     Samt dunkelblau, 140 cm breit, schwer    31,80 EUR\n\
                     Leinen natur, 140 cm breit, gewaschen    24,50 EUR";
        assert_eq!(of(table).len(), 3);
        assert_eq!(
            of("Bank / Nr. 5 / Summe: 3 EUR"),
            ["Bank", "Nr. 5", "Summe: 3 EUR"]
        );
        assert_eq!(
            of("Es kostet 12 €. Bezahlt ist es [1]. Mehr steht dort nicht."),
            [
                "Es kostet 12 €.",
                "Bezahlt ist es [1].",
                "Mehr steht dort nicht."
            ]
        );
        assert_eq!(
            of("Der Termin am 3. Mai bei Dr. Quint, z. B. um 9 Uhr."),
            ["Der Termin am 3. Mai bei Dr. Quint, z. B. um 9 Uhr."]
        );
    }
}
