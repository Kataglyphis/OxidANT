//! Whether a file is one of the things a question counts. "Stromrechnung 2022.pdf" is one of the bills, "Rechnungen.xlsx"
//! holds several of them, and a "Rechnungsbuch" is none.

use crate::words::{tokens, Term, ENDINGS};

/// A shorter name ends too many longer words: "Rat" in "Vorrat".
const END_CHARS: usize = 5;
/// What an ending may leave over; to a shorter name only an "s" is added.
const FORM_CHARS: usize = 4;
/// Things that are papers themselves; `kin` knows their names in the other languages, and each may end a longer word.
const PAPERS: &str = "rechnung quittung beleg vertrag kundigung mahnung angebot bestellung bescheid antrag formular vollmacht \
    urkunde brief schreiben protokoll anleitung rezept auszug zeugnis ausweis bericht report notiz note";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Called {
    /// Only a longer word begins with its name.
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
        _ => Some(Called::InFolder),
    };
    forms.best(name).or_else(by_folder)
}

/// Whether `asked` is a paper, so that each file in a folder of them is one. A folder of members holds lists, not members.
pub(crate) fn are_papers(asked: &Term) -> bool {
    let forms = Forms::of(asked);
    let papers = || PAPERS.split_ascii_whitespace();
    forms
        .one
        .iter()
        .any(|form| papers().any(|paper| ends_with(form, paper)))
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
            let singular: Vec<String> = without_ending(&spelling).map(str::to_string).collect();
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

    /// The most a run of words in `text` says.
    fn best(&self, text: &str) -> Option<Called> {
        let words: Vec<String> = tokens(text).into_iter().map(|(_, word)| word).collect();
        let lengths = self.one.iter().map(|form| form.split(' ').count());
        let longest = lengths.max().unwrap_or(1);
        let runs = (1..=longest).flat_map(|length| words.windows(length));
        runs.filter_map(|run| self.of_run(&run.join(" "))).max()
    }

    fn of_run(&self, run: &str) -> Option<Called> {
        let is_one = |run: &str| self.one.iter().any(|form| ends_with(run, form));
        // One of the "Regatten" is a "Regatta".
        if is_one(run) || run.strip_suffix('a').is_some_and(is_one) {
            return Some(Called::One);
        }
        if self.several.iter().any(|form| ends_with(run, form)) || without_ending(run).any(is_one) {
            return Some(Called::Several);
        }
        let all = self.one.iter().chain(&self.several);
        let rest = all.filter_map(|form| run.strip_prefix(form.as_str()));
        let rest = rest.min_by_key(|rest| rest.len())?;
        // "Invoice2023" is an invoice.
        Some(match rest.contains(|c: char| c.is_ascii_digit()) {
            true => Called::One,
            false => Called::Begun,
        })
    }
}

/// Whether `run` is `form`, or a compound of it: a "Stromrechnung" is a "Rechnung".
fn ends_with(run: &str, form: &str) -> bool {
    run == form || (form.len() >= END_CHARS && !form.contains(' ') && run.ends_with(form))
}

fn without_ending(word: &str) -> impl Iterator<Item = &str> {
    let shorter = ENDINGS
        .iter()
        .filter_map(move |end| Some((end, word.strip_suffix(end)?)));
    let shorter = shorter.filter(|(end, form)| form.len() >= FORM_CHARS || **end == "s");
    shorter.map(|(_, form)| form)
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
            ("Lieferscheine", "Lieferschein 7.pdf", Some(Called::One)),
            ("factures", "Eau/Facture 2023.pdf", Some(Called::One)),
        ] {
            let term = terms(asked, None).remove(0);
            assert_eq!(called(path, &term), wanted, "{asked} in {path}");
        }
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
