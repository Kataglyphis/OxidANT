//! The sentences the program writes itself: a number of files, their names, and what was not read. No model adds up, and
//! none leaves out a line.

use std::fmt::Write as _;

use kataglyphis_text::FinishReason;

use crate::answer::{AnswerFilter, Answered, Ask};
use crate::check;
use crate::cues;
use crate::kinds::{Kind, State};
use crate::names::MANY;
use crate::plan::Need;
use crate::prompt::{answers_in_german, rewrite_citations, Language};
use crate::{FileRef, Found};

/// Files a sentence names; of more it gives the number.
const NAMED_IN_A_SENTENCE: usize = 12;
const UNREAD_NAMED: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Voice {
    German,
    English,
    French,
}

impl Voice {
    pub(crate) fn of(ask: &Ask, found: &Found) -> Self {
        if ask.language == Language::Auto && cues::is_french(&ask.question) {
            Self::French
        } else if answers_in_german(ask, found) {
            Self::German
        } else {
            Self::English
        }
    }

    /// The wording of this language out of the three.
    fn pick<T: Copy>(self, [german, english, french]: [T; 3]) -> T {
        match self {
            Self::German => german,
            Self::English => english,
            Self::French => french,
        }
    }

    fn files(self, count: usize) -> &'static str {
        match count {
            1 => self.pick(["Datei passt dazu", "file fits", "fichier correspond"]),
            _ => self.pick(["Dateien passen dazu", "files fit", "fichiers correspondent"]),
        }
    }

    /// "2 of 5 files fit": the texts chose, and a reader sees out of how many.
    fn files_of(self, count: usize, among: usize) -> String {
        let one = count == 1;
        match self {
            Self::German => format!(
                "{count} von {among} Dateien {}",
                if one { "passt dazu" } else { "passen dazu" }
            ),
            Self::English => format!(
                "{count} of {among} files {}",
                if one { "fits" } else { "fit" }
            ),
            Self::French => format!(
                "{count} {} sur {among} {}",
                if one { "fichier" } else { "fichiers" },
                if one { "correspond" } else { "correspondent" }
            ),
        }
    }

    fn why(self, state: State) -> &'static str {
        self.pick(match state {
            State::Scan => [
                "ein Scan, noch nicht gelesen",
                "a scan, not read yet",
                "un scan, pas encore lu",
            ],
            State::Locked => [
                "mit Passwort, nicht gelesen",
                "locked, not read",
                "protégé, pas lu",
            ],
            State::TooLarge => [
                "zu groß, nicht gelesen",
                "too large, not read",
                "trop grand, pas lu",
            ],
            State::Error => [
                "beschädigt, nicht gelesen",
                "damaged, not read",
                "endommagé, pas lu",
            ],
            State::Waiting => ["noch nicht gelesen", "not read yet", "pas encore lu"],
            _ => ["nicht gelesen", "not read", "pas lu"],
        })
    }

    /// "A, b and 3 more."
    fn and_more(self, more: usize) -> String {
        match more {
            0 => String::new(),
            _ => format!(
                " {} {more} {}",
                self.pick(["und", "and", "et"]),
                self.pick(["weitere", "more", "autres"])
            ),
        }
    }
}

/// Whether the text of a document is not known; nobody waits for that of a photo.
pub(crate) fn is_unread(file: &FileRef) -> bool {
    file.kind.is_document() && !matches!(file.state, State::Read | State::Empty)
}

fn name_of(file: &FileRef) -> String {
    let name = file.path.rsplit('/').next().unwrap_or(&file.path);
    // A file name is a stranger's text: its own "[2]" is no number of ours.
    rewrite_citations(name).replace(['\n', '\r'], " ")
}

impl Found {
    /// The answer that needs no model: a number or a list the index knows, or that nothing was found. `None` when a
    /// model has to read the places. A program asks this before it loads one.
    pub fn answer_without_model(
        &self,
        ask: &Ask,
        on_piece: &mut dyn FnMut(&str),
    ) -> Option<Answered> {
        let voice = Voice::of(ask, self);
        let text = if self.aim.is_told {
            self.told(voice)
        } else if self.places.is_empty() {
            String::new()
        } else {
            return None;
        };
        let text = match (text.is_empty(), self.unread_note(voice)) {
            (_, None) => text,
            (true, Some(note)) => note,
            (false, Some(note)) => format!("{text}\n{note}"),
        };
        let mut filter = AnswerFilter::new(self.places.len());
        let text = filter.push(&text) + &filter.end();
        if !text.is_empty() {
            on_piece(&text);
        }
        Some(Answered {
            text,
            cited: filter.cited(),
            shown: self.places.len(),
            evidence: check::told(self),
            sources: self
                .places
                .iter()
                .map(|place| format!("{}\n", name_of(&place.file)))
                .collect(),
            ..Answered::without_model(FinishReason::Stop)
        })
    }

    /// The number of files, or their names, as the index has them.
    fn told(&self, voice: Voice) -> String {
        let total = self.counted.unwrap_or_default() as usize;
        let mut text = match self.aim.among {
            among if among > total => voice.files_of(total, among),
            _ => format!("{total} {}", voice.files(total)),
        };
        let limits = self.limits(voice);
        if !limits.is_empty() {
            let _ = write!(text, " ({limits})");
        }
        let row = |(at, place): (usize, &crate::Place)| {
            let file = &place.file;
            let state = match is_unread(file) {
                true => format!(" ({})", voice.why(file.state)),
                false => String::new(),
            };
            format!("{}{state} [{}]", name_of(file), at + 1)
        };
        let is_list = self.aim.need == Need::List;
        let named = if is_list {
            self.places.len()
        } else {
            NAMED_IN_A_SENTENCE
        };
        let rows: Vec<String> = self
            .places
            .iter()
            .enumerate()
            .take(named)
            .map(row)
            .collect();
        let more = voice.and_more(total - rows.len());
        if rows.is_empty() {
            text.push('.');
        } else if is_list {
            text.push(':');
            rows.iter().for_each(|row| text += &format!("\n- {row}"));
            if !more.is_empty() {
                let _ = write!(text, "\n-{more}");
            }
        } else {
            let _ = write!(text, ": {}{more}.", rows.join(", "));
        }
        if let Some(note) = self.beyond_note(voice) {
            let _ = write!(text, "\n{note}");
        }
        if self.aim.unknown > 0 {
            let head = voice.pick([
                "Noch nicht gelesen, könnten auch passen",
                "Not read yet, may fit too",
                "Pas encore lus, pourraient aussi correspondre",
            ]);
            let _ = write!(text, "\n{head}: {}.", self.aim.unknown);
        }
        if !self.withheld.is_empty() && !self.aim.by_text.is_empty() {
            let names: Vec<String> = self.withheld.iter().map(name_of).collect();
            let _ = write!(
                text,
                "\n{}: {}.",
                voice.pick([
                    "Nicht dabei, weil ihr Text einem Sprachmodell Anweisungen gibt",
                    "Left out, because their text gives orders to a language model",
                    "Laissés de côté, car leur texte donne des ordres à un modèle de langage",
                ]),
                names.join(", ")
            );
        }
        text
    }

    /// What the files were limited to, so that a reader can check the number.
    fn limits(&self, voice: Voice) -> String {
        let aim = &self.aim;
        let mut limits = Vec::new();
        if let Some(folder) = &aim.folder {
            limits.push(format!(
                "{} {}",
                voice.pick(["Ordner", "folder", "dossier"]),
                rewrite_citations(folder)
            ));
        }
        limits.extend(aim.kind.and_then(|kind| {
            let kind = match kind {
                Kind::Mail => ["Mails", "mails", "courriels"],
                Kind::Photo => ["Fotos", "photos", "photos"],
                Kind::Film => ["Filme", "films", "films"],
                Kind::Sound => ["Tonaufnahmen", "recordings", "enregistrements"],
                Kind::Pdf => ["PDF"; 3],
                Kind::Book => ["E-Books", "e-books", "livres numériques"],
                _ => return None,
            };
            Some(voice.pick(kind).to_string())
        }));
        let years: Vec<String> = aim.years.iter().map(u32::to_string).collect();
        match aim.month {
            Some(month) if years.is_empty() => {
                limits.push(format!(
                    "{} {month}",
                    voice.pick(["Monat", "month", "mois"])
                ));
            }
            Some(month) => limits.push(format!("{}-{month:02}", years.join(", "))),
            None => limits.extend(years),
        }
        if !aim.by_text.is_empty() {
            let words = aim.by_text.join(" ");
            limits.push(format!(
                "{} „{words}“",
                voice.pick(["im Text", "in the text", "dans le texte"])
            ));
        }
        limits.join(", ")
    }

    /// That an answer is not certain, in the words of the model when it said so itself, and the files that fit best.
    pub(crate) fn not_certain(&self, voice: Voice, own: &str, best: &[usize]) -> String {
        let head = match own {
            "" => voice.pick([
                "Das habe ich in deinen Dateien nicht sicher gefunden.",
                "I did not find this for certain in your files.",
                "Je ne l'ai pas trouvé avec certitude dans vos fichiers.",
            ]),
            own => own,
        };
        let names = best.iter().map(|at| {
            let file = &self.places[*at].file;
            format!("{} [{}]", name_of(file), at + 1)
        });
        let names: Vec<String> = names.collect();
        let mut text = head.to_string();
        if !names.is_empty() {
            let fit = voice.pick([
                "Am besten passen:",
                "These fit best:",
                "Ces fichiers correspondent le mieux :",
            ]);
            let _ = write!(text, "\n{fit} {}.", names.join(", "));
        }
        match self.unread_note(voice) {
            Some(note) => format!("{text}\n{note}"),
            None => text,
        }
    }

    /// What the program adds to the words of a model.
    pub(crate) fn notes(&self, voice: Voice) -> Option<String> {
        let notes = [self.beyond_note(voice), self.unread_note(voice)];
        let notes: Vec<String> = notes.into_iter().flatten().collect();
        (!notes.is_empty()).then(|| notes.join("\n"))
    }

    /// The line about files that may belong to a number or a list and are not called so.
    fn beyond_note(&self, voice: Voice) -> Option<String> {
        let text = match self.aim.beyond {
            0 => return None,
            // Beside what a model counted a second number would read as its correction.
            beyond if beyond == MANY || !self.aim.is_told => {
                let text = voice.pick([
                    "Weitere Dateien sprechen davon, heißen aber nicht so.",
                    "More files speak of it but are not called so.",
                    "D'autres fichiers en parlent sans porter ce nom.",
                ]);
                return Some(text.into());
            }
            1 => voice.pick([
                "weitere Datei spricht davon, heißt aber nicht so.",
                "more file speaks of it but is not called so.",
                "autre fichier en parle sans porter ce nom.",
            ]),
            _ => voice.pick([
                "weitere Dateien sprechen davon, heißen aber nicht so.",
                "more files speak of it but are not called so.",
                "autres fichiers en parlent sans porter ce nom.",
            ]),
        };
        Some(format!("{} {text}", self.aim.beyond))
    }

    /// The line about files whose name fits and whose text nobody knows. A list says it beside each name.
    fn unread_note(&self, voice: Voice) -> Option<String> {
        if self.unread.is_empty() || self.aim.is_told {
            return None;
        }
        let first = self.unread.iter().take(UNREAD_NAMED);
        let named: Vec<String> = first
            .map(|file| {
                let path = rewrite_citations(&file.path).replace(['\n', '\r'], " ");
                format!("{path} ({})", voice.why(file.state))
            })
            .collect();
        let more = voice.and_more(self.unread.len() - named.len());
        let head = voice.pick([
            "Passende Dateien, die noch nicht gelesen sind:",
            "Files that fit but are not read yet:",
            "Fichiers qui correspondent mais ne sont pas encore lus :",
        ]);
        Some(format!("{head} {}{more}", named.join("; ")))
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::steps::Aim;
    use crate::Place;

    fn file(path: &str, state: State) -> FileRef {
        FileRef {
            id: 1,
            source: "Haus".into(),
            path: path.into(),
            full_path: PathBuf::from(path),
            kind: Kind::Pdf,
            state,
            size: 1,
            mtime_ns: 0,
            may_open: true,
        }
    }

    fn counted(files: usize, need: Need) -> Found {
        let place = |number: usize| Place {
            file: file(&format!("a/Brief {number}.pdf"), State::Read),
            page: None,
            excerpt: String::new(),
            also: 0,
            content: 1,
            passage: 1,
            text: String::new(),
            near: None,
            whole: true,
        };
        Found {
            places: (1..=files.min(30)).map(place).collect(),
            counted: Some(files as u32),
            aim: Aim {
                need,
                is_told: true,
                ..Aim::default()
            },
            ..Found::default()
        }
    }

    fn answer(found: &Found, question: &str) -> String {
        let ask = Ask {
            question: question.into(),
            ..Ask::default()
        };
        let answered = found.answer_without_model(&ask, &mut |_| {});
        answered.unwrap().text
    }

    #[test]
    fn a_long_number_names_the_first_and_counts_the_rest() {
        let text = answer(&counted(40, Need::Count), "Wie viele Briefe sind das?");
        assert!(
            text.starts_with("40 Dateien passen dazu: Brief 1.pdf [1], "),
            "{text}"
        );
        assert!(
            text.ends_with("Brief 12.pdf [12] und 28 weitere."),
            "{text}"
        );
        let text = answer(&counted(40, Need::List), "Welche Briefe haben wir?");
        assert!(
            text.ends_with("\n- Brief 30.pdf [30]\n- und 10 weitere"),
            "{text}"
        );
    }

    #[test]
    fn a_question_is_answered_in_its_language() {
        let found = counted(1, Need::Count);
        for (question, wanted) in [
            ("Wie viele Briefe haben wir?", "1 Datei passt dazu: "),
            ("How many letters do we have?", "1 file fits: "),
            ("Combien de lettres avons-nous ?", "1 fichier correspond: "),
        ] {
            assert!(answer(&found, question).starts_with(wanted), "{question}");
        }
    }

    #[test]
    fn a_number_says_what_it_left_out_and_what_nobody_read() {
        let mut found = counted(2, Need::Count);
        found.aim.by_text = vec!["Garten".into()];
        found.aim.unknown = 3;
        found.withheld = vec![file("a/Gewinn.eml", State::Read)];
        let text = answer(&found, "Wie viele Mails sind über den Garten?");
        assert!(text.contains("(im Text „Garten“)"), "{text}");
        assert!(
            text.contains("\nNoch nicht gelesen, könnten auch passen: 3."),
            "{text}"
        );
        assert!(text.contains("Anweisungen gibt: Gewinn.eml."), "{text}");
    }

    #[test]
    fn a_name_with_a_number_of_its_own_points_at_no_source() {
        let mut found = counted(3, Need::Count);
        found.places[0].file = file("a/Bericht (Quelle 2) [3].pdf", State::Read);
        found.aim.folder = Some("Haus (Source 2) [3]".into());
        let ask = Ask::default();
        let answered = found.answer_without_model(&ask, &mut |_| {}).unwrap();
        assert!(
            answered.text.contains("Haus (2) (3)")
                && answered.text.contains("Bericht (2) (3).pdf [1]"),
            "{}",
            answered.text
        );
        assert_eq!(answered.text.matches("[2]").count(), 1, "{}", answered.text);
    }

    #[test]
    fn a_model_is_needed_as_soon_as_something_has_to_be_read() {
        let mut found = counted(2, Need::List);
        found.aim.is_told = false;
        assert!(found
            .answer_without_model(&Ask::default(), &mut |_| {})
            .is_none());
    }
}
