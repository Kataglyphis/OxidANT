//! Whether a file is one of the things a question counts. "Stromrechnung 2022.pdf" is one of the bills, "Rechnungen.xlsx"
//! holds several of them, and a "Rechnungsbuch" is none.

use crate::kin;
use crate::words::{singular, tokens, with_umlauts, Term, ENDINGS};

/// A shorter name ends too many longer words: "Rat" in "Vorrat".
const END_CHARS: usize = 5;
/// What an ending may leave over; to a shorter name only an "s" is added.
const FORM_CHARS: usize = 4;
/// Things that are papers themselves; `kin` knows their names in the other languages, and each may end a longer word.
const PAPERS: &str = "rechnung quittung beleg vertrag kundigung mahnung angebot bestellung bescheid antrag formular vollmacht \
    urkunde brief schreiben protokoll anleitung rezept auszug zeugnis ausweis bericht report notiz note";

/// These end with the name of another thing: a payslip is a "Lohnabrechnung" and no "Rechnung".
const OTHERS: [&str; 3] = ["abrechnung", "berechnung", "preise"];
/// A table in a folder of bills speaks of them and is none.
const TABLES: [&str; 6] = ["xlsx", "xls", "ods", "csv", "tsv", "numbers"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Called {
    /// Only a longer word begins with its name, or it lies among them and is called something else.
    Begun,
    /// Its number stands inside, if anywhere.
    Several,
    /// It lies in a folder of them.
    InFolder,
    One,
}

/// How a path calls what `asked` counts, which is mostly a word for several; `None` where no word of it does. The file's own
/// name comes before its folders.
pub(crate) fn called(path: &str, asked: &Term) -> Option<Called> {
    let forms = Forms::of(asked);
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", path));
    let by_folder = || match forms.best(folders)? {
        Called::Begun => Some(Called::Begun),
        _ if forms.is_paper() && is_other_paper(name) => Some(Called::Begun),
        _ => Some(Called::InFolder),
    };
    forms.best(name).or_else(by_folder)
}

/// Whether a file is called by `asked` and at most a date or a number: "Regatta 2024.txt".
pub(crate) fn is_nothing_else(path: &str, asked: &Term) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let name = name.rsplit_once('.').map_or(name, |(name, _)| name);
    let words = tokens(name).into_iter().map(|(_, word)| word);
    let words = words.filter(|word| !word.starts_with(|c: char| c.is_ascii_digit()));
    words.count() == 1 && Forms::of(asked).best(name) == Some(Called::One)
}

/// Whether `asked` is a paper, so that each file in a folder of them is one. A folder of members holds lists, not members.
pub(crate) fn are_papers(asked: &Term) -> bool {
    Forms::of(asked).is_paper()
}

fn is_paper(name: &str) -> bool {
    let mut papers = PAPERS.split_ascii_whitespace();
    papers.any(|paper| ends_with(name, paper))
}

/// Whether a file says by its own name that it is a paper of some kind, or a table: a "Mahnung" among the bills.
fn is_other_paper(name: &str) -> bool {
    let (stem, end) = name.rsplit_once('.').unwrap_or((name, ""));
    let is_table = TABLES.iter().any(|table| end.eq_ignore_ascii_case(table));
    let words = tokens(stem).into_iter().map(|(_, word)| word);
    let mut words = words.map(|word| with_umlauts(&word).unwrap_or(word));
    is_table
        || words.any(|word| {
            let kin = kin::of(&[&word]).map_or_else(Vec::new, |(_, kin)| kin);
            is_paper(&word) || kin.iter().any(|name| is_paper(&name.join(" ")))
        })
}

/// The names of a thing, as one and as several of it are called.
#[derive(Default)]
struct Forms {
    one: Vec<String>,
    several: Vec<String>,
}

impl Forms {
    fn of(asked: &Term) -> Self {
        let mut forms = Self::default();
        let written = asked.spellings[0].join(" ");
        for spelling in asked.spellings.iter().map(|words| words.join(" ")) {
            let is_stem = spelling.len() < written.len() && written.starts_with(&spelling);
            let singular: Vec<String> = without_ending(&spelling).collect();
            if is_stem || singular.is_empty() {
                forms.one.push(spelling);
            } else {
                forms.one.extend(singular);
                forms.several.push(spelling);
            }
        }
        forms
            .one
            .extend(asked.kin.iter().map(|words| words.join(" ")));
        forms
    }

    fn is_paper(&self) -> bool {
        self.one.iter().any(|form| is_paper(form))
    }

    /// The most a run of words in `text` says.
    fn best(&self, text: &str) -> Option<Called> {
        let words: Vec<String> = tokens(text).into_iter().map(|(_, word)| word).collect();
        let lengths = self.one.iter().map(|form| form.split(' ').count());
        let longest = lengths.max().unwrap_or(1);
        let runs = (1..=longest).flat_map(|length| words.windows(length));
        runs.filter_map(|run| self.of_run(&run.join(" "))).max()
    }

    fn of_run(&self, run: &str) -> Option<Called> {
        let begins = self.one.iter().chain(&self.several);
        let is_begun = begins
            .into_iter()
            .any(|form| run.starts_with(form.as_str()));
        // "Invoice2023" is an invoice.
        let run = run.trim_end_matches(|c: char| c.is_ascii_digit());
        let is_one = |run: &str| self.one.iter().any(|form| ends_with(run, form));
        // One of the "Regatten" is a "Regatta".
        if is_one(run) || run.strip_suffix('a').is_some_and(is_one) {
            return Some(Called::One);
        }
        let is_several = self.several.iter().any(|form| ends_with(run, form));
        if is_several || without_ending(run).any(|run| is_one(&run)) {
            return Some(Called::Several);
        }
        let is_other = self.one.iter().any(|form| run.ends_with(form.as_str()));
        (is_begun || (is_other && ends_as_other(run))).then_some(Called::Begun)
    }
}

/// Whether `run` is `form`, or a compound of it: a "Stromrechnung" is a "Rechnung".
fn ends_with(run: &str, form: &str) -> bool {
    let is_compound = form.len() >= END_CHARS && !form.contains(' ') && run.ends_with(form);
    let is_other = |other: &&str| run.ends_with(*other) && !form.ends_with(*other);
    run == form || (is_compound && !OTHERS.iter().any(is_other))
}

fn ends_as_other(run: &str) -> bool {
    OTHERS.iter().any(|other| run.ends_with(other))
}

fn without_ending(word: &str) -> impl Iterator<Item = String> + '_ {
    let shorter = ENDINGS
        .iter()
        .filter_map(move |end| Some((end, word.strip_suffix(end)?)));
    let shorter = shorter.filter(|(end, form)| form.len() >= FORM_CHARS || **end == "s");
    let shorter = shorter.map(|(_, form)| form.to_string());
    singular(word).into_iter().chain(shorter)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::terms;

    #[test]
    fn a_name_tells_one_thing_from_several_and_from_another() {
        for (asked, path, wanted) in [
            (
                "Rechnungen",
                "Strom/Stromrechnung 2022.pdf",
                Some(Called::One),
            ),
            (
                "Rechnungen",
                "Rechnungen/Stadtwerke 2022.pdf",
                Some(Called::InFolder),
            ),
            ("Rechnungen", "Rechnungen 2022.xlsx", Some(Called::Several)),
            (
                "Rechnungen",
                "Rechnungen/Rechnungsbuch.xlsx",
                Some(Called::Begun),
            ),
            ("Rechnungen", "Strom/Vertrag.pdf", None),
            ("bills", "Haus/Rechnung Dach.pdf", Some(Called::One)),
            ("bills", "Haus/Rechnungen.ods", Some(Called::Several)),
            ("invoices", "Invoice2023.pdf", Some(Called::One)),
            (
                "electricity bills",
                "Stromrechnung 2022.pdf",
                Some(Called::One),
            ),
            (
                "Mitglieder",
                "Mitgliederversammlung 2024.pdf",
                Some(Called::Begun),
            ),
            ("Regatten", "Herbstregatta 2024.txt", Some(Called::One)),
            ("Verträge", "Mietvertrag.pdf", Some(Called::One)),
            ("Verträge", "Alle Verträge.odt", Some(Called::Several)),
            (
                "Rechnungen",
                "Personal/Lohnabrechnung 2026-01.pdf",
                Some(Called::Begun),
            ),
            (
                "Rechnungen",
                "Rechnungen/Mahnung Ofen.pdf",
                Some(Called::Begun),
            ),
            (
                "invoices",
                "Rechnungen/Reminder March.pdf",
                Some(Called::Begun),
            ),
            (
                "Rechnungen",
                "Rechnungen/Offene Posten.xlsx",
                Some(Called::Begun),
            ),
            (
                "Verträge",
                "Verträge/Kuendigung Fitness.txt",
                Some(Called::Begun),
            ),
            ("Rechnungen", "Rechnungen2023.csv", Some(Called::Several)),
            ("Gäste", "Gästebuch2024.txt", Some(Called::Begun)),
            ("Zeugnisse", "Zeugnis Emil.pdf", Some(Called::One)),
            ("Mitglieder", "Mitglieder/Liste.csv", Some(Called::InFolder)),
            ("Lieferscheine", "Lieferschein 7.pdf", Some(Called::One)),
            ("factures", "Eau/Facture 2023.pdf", Some(Called::One)),
        ] {
            let term = terms(asked, None).remove(0);
            assert_eq!(called(path, &term), wanted, "{asked} in {path}");
        }
    }

    #[test]
    fn a_name_of_one_word_and_a_date_is_nothing_else() {
        let is_it = |asked: &str, path: &str| is_nothing_else(path, &terms(asked, None)[0]);
        assert!(is_it("Regatta", "Feste/Herbstregatta 2024.txt"));
        assert!(is_it("Werkstatt", "Auto/Werkstatt 2025-05.pdf"));
        assert!(!is_it("Emil", "Brille Emil.pdf"));
        assert!(!is_it("Regatta", "Regatta/Helfer 2024.txt"));
    }

    #[test]
    fn a_bill_is_a_paper_in_every_language_and_a_member_is_none() {
        let is_one = |asked: &str| are_papers(&terms(asked, None)[0]);
        for asked in [
            "Rechnungen",
            "Stromrechnungen",
            "invoices",
            "contrats",
            "Briefe",
            "reports",
        ] {
            assert!(is_one(asked), "{asked}");
        }
        for asked in ["Mitglieder", "boats", "Schlüssel", "Kinder"] {
            assert!(!is_one(asked), "{asked}");
        }
    }
}
