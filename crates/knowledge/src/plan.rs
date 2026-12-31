//! What a question needs beyond a search, read off the question and those before it. The text of a file and the last
//! answer never get here, so nothing a stranger wrote decides over a step.

use rusqlite::Connection;

use crate::cues::{self, Said};
use crate::days::Day;
use crate::kinds::Kind;
use crate::words::{content_words, tokens, widen, Term};
use crate::KnowledgeError;

/// The kind of step a question asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Need {
    #[default]
    Plain,
    Count,
    List,
    Newest,
    Oldest,
}

impl Need {
    pub(crate) fn is_order(self) -> bool {
        matches!(self, Self::Newest | Self::Oldest)
    }
}

/// How sure a question wants a list: "all" is, "which" may ask for one thing, "what" does so mostly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord)]
pub(crate) enum Wish {
    #[default]
    Sure,
    Maybe,
    Hardly,
}

/// One thing the question asks for, as the search and as the question write it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Word {
    pub(crate) term: Term,
    pub(crate) written: String,
    /// It names a thing and does not only say something of one.
    pub(crate) is_thing: bool,
    /// It says who a paper comes from.
    is_origin: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Plan {
    pub(crate) need: Need,
    pub(crate) wish: Wish,
    /// The word that says what is counted or listed; empty for "how often".
    pub(crate) asked: Option<String>,
    /// The words that may say what the newest or the oldest is wanted of.
    ordered: Vec<String>,
    pub(crate) years: Vec<u32>,
    pub(crate) month: Option<u32>,
    /// The question's own words for its time.
    said_times: Vec<String>,
    /// Runs of words that may name a folder, the likeliest first; `true` when the question calls it one.
    pub(crate) folders: Vec<(Vec<String>, bool)>,
    pub(crate) kind: Option<Kind>,
    /// What it asks about, its own words before those it takes along.
    pub(crate) words: Vec<Word>,
    /// So many of `words` are its own.
    pub(crate) own: usize,
    /// "How often", which counts what happened.
    is_happening: bool,
    /// It names things by their capital letters, as German does and as names are written.
    has_capitals: bool,
    /// It says what is not so, which no text that holds its words can tell.
    is_negated: bool,
    /// It names someone or something by a pronoun only.
    has_pronoun: bool,
    /// It goes on about the question before.
    pub(crate) follows: bool,
    /// Its years or its month are only those of the question before.
    pub(crate) has_time_of_before: bool,
    /// It only names what is different now: "And 2023?".
    pub(crate) is_short: bool,
    /// "A and B": each may stand in a file of its own.
    pub(crate) is_double: bool,
    /// So many of the newest, or oldest, were told already.
    pub(crate) back: usize,
    /// The last question that stood alone, which gives a short one its meaning.
    pub(crate) base: String,
    /// `base` before this question put its own words into it.
    base_before: String,
    /// `base` already names what this question names: "And 2023?" became "What did we pay in 2023?".
    pub(crate) is_put_in: bool,
}

/// A question that goes on, for a model: it knows neither the plan nor, as a rule, what "the same" means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Linked {
    /// This one says all.
    Whole(String),
    /// The question before, of which this one names only what is different.
    SameFor(String),
    After(String),
}

/// Whether a file's name holds this term.
pub(crate) type Names<'a> = dyn FnMut(&Term) -> Result<bool, KnowledgeError> + 'a;

impl Plan {
    /// The plan of the last of `questions`, each of which may go on about the one before it.
    pub(crate) fn of<'q>(
        questions: impl IntoIterator<Item = &'q str>,
        today: Day,
        names: &mut Names<'_>,
    ) -> Result<Self, KnowledgeError> {
        let mut plan: Option<Self> = None;
        for question in questions {
            let said = Said::of(question);
            let mut next = Self::alone(question, &said, today);
            if let Some(before) = plan {
                next.is_short = is_short(&said, next.words.len());
                if next.is_short || next.points_back(&said, names)? {
                    next.follow(before, &said, names)?;
                }
            }
            // "How many were there" counts no files, unless the question before did.
            let is_count = next.need == Need::Count && !next.is_happening;
            if is_count && next.asked.is_none() {
                next.need = Need::Plain;
            }
            plan = Some(next);
        }
        Ok(plan.unwrap_or_default())
    }

    fn alone(question: &str, said: &Said, today: Day) -> Self {
        let times = said.times(today);
        let is_left_out =
            |word: &str| said.is_filler(word) || times.words.iter().any(|w| w == word);
        let words = content_words(question, &is_left_out).into_iter();
        let things = said.things(question);
        let origins = said.origins();
        let is_among = |all: &[String], written: &str| {
            let own = tokens(written);
            own.iter().any(|(_, word)| all.contains(word))
        };
        let words: Vec<Word> = words
            .map(|(term, written)| Word {
                is_thing: is_among(&things, &written),
                is_origin: is_among(&origins, &written),
                term,
                written,
            })
            // "2022" and "08.2022" get past the filler words as amounts.
            .filter(|word| {
                let own = tokens(&word.written);
                !own.iter().all(|(_, part)| times.words.contains(part))
            })
            .collect();
        let (need, wish) = need(question, said);
        let line = said.line.get(4..).unwrap_or_default();
        let is_double = cues::TWO_THINGS.is_match(line) && words.len() >= 2;
        Self {
            // "What was it then, and what is it now" asks for two things, not for the newest.
            need: if is_double && need.is_order() {
                Need::Plain
            } else {
                need
            },
            wish,
            asked: said.asked().map(Into::into),
            ordered: said.ordered(),
            is_happening: !cues::HOW_MANY.is_match(&said.line)
                || cues::HOW_OFTEN.is_match(&said.line),
            has_capitals: question
                .split_whitespace()
                .skip(1)
                .any(|word| word.starts_with(char::is_uppercase)),
            is_negated: cues::NOT.is_match(&said.line),
            has_pronoun: said.has_pronoun(question),
            folders: said.folders(),
            kind: said.words.iter().find_map(|word| cues::kind(word)),
            own: words.len(),
            words,
            // Two months name no single one.
            month: times
                .months
                .first()
                .copied()
                .filter(|_| times.months.len() == 1),
            years: times.years,
            said_times: times.words,
            is_double,
            base: question.trim().into(),
            ..Self::default()
        }
    }

    /// Whether the question cannot stand alone: it names little beside a pronoun, or it has at most one word of its own or
    /// begins with "and", and no file is called by what it names.
    fn points_back(&self, said: &Said, names: &mut Names<'_>) -> Result<bool, KnowledgeError> {
        /// "What did he pay for the deposit": of more words a search makes something without knowing him.
        const BESIDE_A_PRONOUN: usize = 2;
        if self.has_pronoun && self.words.len() <= BESIDE_A_PRONOUN {
            return Ok(true);
        }
        if self.words.len() > 1 && !cues::GOES_ON.is_match(&said.line) {
            return Ok(false);
        }
        for word in &self.words {
            if names(&word.term)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// As [`widen`] does for the words of a search.
    pub(crate) fn widen(&mut self, db: &Connection) -> rusqlite::Result<()> {
        let mut terms: Vec<&mut Term> = self.words.iter_mut().map(|word| &mut word.term).collect();
        widen(db, &mut terms)
    }

    /// The two questions a double one asks, split where the second asks anew, else at its last "and".
    pub(crate) fn halves(&self) -> Vec<&str> {
        let words = tokens(&self.base);
        let is_joint = |word: &str| cues::TWO_THINGS.is_match(word);
        let joints = || (1..words.len()).filter(|at| is_joint(&words[*at].1));
        let asks = |at: &usize| {
            words
                .get(at + 1)
                .is_some_and(|(_, word)| cues::ASKS.is_match(word))
        };
        let Some(at) = joints().find(asks).or_else(|| joints().next_back()) else {
            return Vec::new();
        };
        let place = &words[at].0;
        vec![&self.base[..place.start], &self.base[place.end..]]
    }

    fn has_time(&self) -> bool {
        !self.years.is_empty() || self.month.is_some()
    }

    /// Whether the plan is a number or a list of files.
    pub(crate) fn needs_files(&self) -> bool {
        matches!(self.need, Need::Count | Need::List)
    }

    /// Whether `word` says what is counted or listed.
    pub(crate) fn is_asked(&self, word: &Word) -> bool {
        self.asked.as_deref().is_some_and(|asked| word.is(asked))
    }

    /// Whether `word` says what the files are to be: "the last bill", "all contracts".
    pub(crate) fn is_wanted(&self, word: &Word) -> bool {
        match self.need.is_order() {
            true => self.ordered.iter().any(|wanted| word.is(wanted)),
            false => self.is_asked(word),
        }
    }

    /// Whether `word` stands in the question itself and not only in one before it.
    pub(crate) fn is_own(&self, word: &Word) -> bool {
        self.words[..self.own].contains(word)
    }

    /// Whether a text that holds `word` may bear out what the question says with it.
    pub(crate) fn is_in_text(&self, word: &Word) -> bool {
        let is_number = word.written.starts_with(|c: char| c.is_ascii_digit());
        // "Which bills, and with what price": the price is asked for and chooses no bill.
        let may_choose = match self.need {
            Need::List => word.is_origin,
            _ => word.is_thing || !self.has_capitals,
        };
        !self.is_negated && !is_number && may_choose
    }

    /// How this question hangs on the ones before it; `None` when it stands alone.
    pub(crate) fn linked(&self) -> Option<Linked> {
        let link = match (self.is_put_in, self.is_short) {
            (true, _) => Linked::Whole,
            (_, true) => Linked::SameFor,
            _ => Linked::After,
        };
        self.follows.then(|| link(self.base.clone()))
    }

    /// The question before with what this short one names in its place. `None` as soon as the place is not certain.
    fn put_in(&self, before: &Self, old: Option<&Word>, said: &Said) -> Option<String> {
        let names_folder = self.folders.iter().any(|(_, is_called)| *is_called);
        if self.own > 1 || names_folder || self.back > 0 {
            return None;
        }
        let mut swaps = Vec::new();
        if self.own == 1 {
            let (old, new) = (old?, &self.words[0]);
            let folded = tokens(&new.written).pop()?.1;
            if !said.names_only(&folded, &self.said_times) {
                return None;
            }
            swaps.push((old.written.clone(), new.written.clone()));
        }
        if self.years != before.years {
            let ([old], [new]) = (&before.years[..], &self.years[..]) else {
                return None;
            };
            swaps.push((old.to_string(), new.to_string()));
        }
        if self.month != before.month {
            let is_new = |word: &&String| cues::month_of(word) == self.month;
            let new = said
                .words
                .iter()
                .find(is_new)
                .filter(|_| self.month.is_some())?;
            let words = tokens(&before.base);
            let old = words
                .iter()
                .find(|(_, word)| before.month.is_some() && cues::month_of(word) == before.month);
            let mut new = new.clone();
            new[..1].make_ascii_uppercase();
            swaps.push((before.base[old?.0.clone()].into(), new));
        }
        let mut whole = before.base.clone();
        for (old, new) in &swaps {
            let mut places = tokens(&whole).into_iter().map(|(range, _)| range);
            let place = places.find(|range| whole[range.clone()] == **old)?;
            whole.replace_range(place, new);
        }
        (!swaps.is_empty()).then_some(whole)
    }

    /// "And the crown?" where only other files know a crown: it asks of that what was asked before, so only the words that name
    /// no thing stay of the question before.
    pub(crate) fn of_another(mut self) -> Self {
        let taken = self.words.split_off(self.own);
        let asked = taken.into_iter().filter(|word| !word.is_thing);
        self.words.extend(asked);
        self.folders.clear();
        if self.has_time_of_before {
            (self.years, self.month) = (Vec::new(), None);
        }
        if self.needs_files() {
            self.need = Need::Plain;
        }
        (self.base, self.is_put_in) = (std::mem::take(&mut self.base_before), false);
        self
    }

    /// Takes from the question before what this one leaves out.
    fn follow(
        &mut self,
        before: Self,
        said: &Said,
        names: &mut Names<'_>,
    ) -> Result<(), KnowledgeError> {
        let is_silent = self.need == Need::Plain || self.wish > Wish::Sure;
        if is_silent && (self.is_short || before.need.is_order()) {
            self.need = before.need;
            self.wish = before.wish;
            self.asked = before.asked.clone();
            self.ordered = before.ordered.clone();
        }
        if self.need == Need::Count && self.asked.is_none() && before.needs_files() {
            (self.asked, self.is_happening) = (before.asked.clone(), before.is_happening);
        }
        self.follows = true;
        self.is_double = false;
        self.kind = self.kind.or(before.kind);
        let is_earlier = cues::BEFORE.is_match(&said.line);
        let is_later = !is_earlier && cues::AFTER.is_match(&said.line);
        if self.years.is_empty() {
            self.month = self.month.or(before.month);
            let years = said.years_on();
            let shift = |year: &u32| match (is_earlier, is_later) {
                (true, _) => year.saturating_sub(years),
                (_, true) => year + years,
                _ => *year,
            };
            self.years = before.years.iter().map(shift).collect();
            self.has_time_of_before =
                self.said_times.is_empty() && !is_earlier && !is_later && self.has_time();
        }
        if self.years.is_empty() && (is_earlier || is_later) {
            let has_order = before.need.is_order();
            self.need = if has_order { before.need } else { Need::Newest };
            let is_onward = is_earlier == (self.need == Need::Newest);
            self.back = if is_onward {
                before.back + 1
            } else {
                before.back.saturating_sub(1)
            };
        }
        // The thing a question is about is the one of its words that files are called by.
        let mut things = Vec::new();
        for word in &before.words {
            if before.words.len() == 1 || names(&word.term)? {
                things.push(word);
            }
        }
        let thing = things.first().copied().filter(|_| things.len() == 1);
        let whole = self.put_in(&before, thing, said).filter(|_| self.is_short);
        self.is_put_in = whole.is_some();
        let replaced = thing.cloned().filter(|_| self.is_put_in && self.own == 1);
        self.base = whole.unwrap_or_else(|| before.base.clone());
        self.base_before = before.base;
        for word in before.words {
            // What the new word replaced is asked no more.
            if replaced.as_ref() != Some(&word) && self.words.iter().all(|w| w.term != word.term) {
                self.words.push(word);
            }
        }
        if self.folders.is_empty() {
            self.folders = before.folders;
        }
        Ok(())
    }
}

/// Whether a question only names what is different now. A few search words typed in a row stand alone.
fn is_short(said: &Said, words: usize) -> bool {
    let rest = said.without(&[&cues::WHAT_ABOUT]);
    let begins = rest.len() < said.line.len() || cues::GOES_ON.is_match(&said.line);
    !cues::ASKS.is_match(&rest) && (begins || words <= 1)
}

fn need(question: &str, said: &Said) -> (Need, Wish) {
    // "Last year" is a time and no wish for the last file.
    let line = said.without(&[
        &cues::LAST_YEAR,
        &cues::THIS_YEAR,
        &cues::LAST_MONTH,
        &cues::THIS_MONTH,
    ]);
    let is_count = cues::HOW_MANY.is_match(&line)
        || cues::HOW_OFTEN.is_match(&line)
        || cues::COUNT_IT.is_match(&question.to_lowercase());
    if is_count {
        return (Need::Count, Wish::Sure);
    }
    for (cue, need, wish) in [
        (&cues::OLDEST, Need::Oldest, Wish::Sure),
        (&cues::NEWEST, Need::Newest, Wish::Sure),
        (&cues::ALL_OF, Need::List, Wish::Sure),
        (&cues::WHICH, Need::List, Wish::Maybe),
        (&cues::WHAT, Need::List, Wish::Hardly),
    ] {
        if cue.is_match(&line) {
            return (need, wish);
        }
    }
    (Need::Plain, Wish::Sure)
}

impl Word {
    /// Whether `word` is it, or one of the words of its name.
    pub(crate) fn is(&self, word: &str) -> bool {
        self.term.spellings[0].iter().any(|own| own == word)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: Day = Day {
        year: 2026,
        month: Some(3),
        day: Some(9),
    };

    /// The plan of the last question, in an index whose files are called by these words.
    fn plan(questions: &[&str]) -> Plan {
        const NAMED: [&str; 5] = [
            "stromrechnung",
            "miete",
            "haftpflicht",
            "werkstatt",
            "zahnarzt",
        ];
        let mut names = |term: &Term| {
            let spellings = term.spellings.iter().map(|words| words.join(" "));
            Ok(spellings
                .into_iter()
                .any(|own| NAMED.contains(&own.as_str())))
        };
        Plan::of(questions.iter().copied(), TODAY, &mut names).unwrap()
    }

    fn written(plan: &Plan) -> Vec<&str> {
        plan.words
            .iter()
            .map(|word| word.written.as_str())
            .collect()
    }

    #[test]
    fn a_question_says_what_it_needs() {
        for (question, need) in [
            ("Wie viele Stromrechnungen haben wir?", Need::Count),
            ("Wieviele Mails gibt es?", Need::Count),
            ("Zähl bitte die Kontoauszüge", Need::Count),
            ("How many receipts do we have?", Need::Count),
            ("Combien de factures avons-nous ?", Need::Count),
            ("Wie oft waren wir beim Zahnarzt?", Need::Count),
            ("Wie oft muss der Filter gewechselt werden?", Need::Plain),
            ("Was zahle ich für Strom?", Need::List),
            ("Wie viel kostet der Strom?", Need::Plain),
            ("Liste alle Verträge auf", Need::List),
            ("Wann waren wir zuletzt in der Werkstatt?", Need::Newest),
            ("What is the latest bill?", Need::Newest),
            ("Quelle est la dernière facture ?", Need::Newest),
            ("Welche war die erste Reparatur?", Need::Oldest),
            ("Wie hoch war die Rechnung letztes Jahr?", Need::Plain),
            (
                "Was kostete die Wohnung damals und was kostet sie jetzt?",
                Need::Plain,
            ),
        ] {
            assert_eq!(plan(&[question]).need, need, "{question}");
        }
        assert_eq!(plan(&["Was zahle ich für Strom?"]).wish, Wish::Hardly);
        assert_eq!(plan(&["Welche Verträge haben wir?"]).wish, Wish::Maybe);
    }

    #[test]
    fn only_words_about_the_subject_are_left() {
        let plan = plan(&["Wie viele Rechnungen aus dem August 2025 liegen im Ordner Haus?"]);
        assert_eq!(written(&plan), ["Rechnungen", "Haus"]);
        assert_eq!((&plan.years[..], plan.month), (&[2025][..], Some(8)));
        assert_eq!(plan.asked.as_deref(), Some("rechnungen"));
    }

    #[test]
    fn a_short_question_takes_what_it_leaves_out_from_the_one_before() {
        let plan = |after: &str| plan(&["Wie hoch war die Stromrechnung 2022?", after]);
        let year = plan("Und 2023?");
        assert_eq!(
            (&year.years[..], written(&year)),
            (&[2023][..], vec!["Stromrechnung"])
        );
        assert_eq!(
            year.linked(),
            Some(Linked::Whole("Wie hoch war die Stromrechnung 2023?".into()))
        );
        assert_eq!(plan("Und davor?").years, [2021]);
        assert_eq!(plan("Und danach?").years, [2023]);
        assert_eq!(plan("Und ein Jahr später?").years, [2023]);
        assert_eq!(plan("Und im Jahr darauf?").years, [2023]);
        assert_eq!(plan("And three years later?").years, [2025]);
        assert_eq!(plan("What about 2024?").years, [2024]);
        let other = plan("Und die Haftpflicht?");
        assert!(other.follows && other.is_short && other.own == 1);
        assert_eq!(written(&other), ["Haftpflicht"]);
        assert_eq!(other.years, [2022]);
        assert_eq!(other.base, "Wie hoch war die Haftpflicht 2022?");
    }

    #[test]
    fn a_question_is_only_put_together_where_the_place_is_certain() {
        for (before, now, whole) in [
            (
                "What was the salary in May 2026?",
                "And in June?",
                Some("What was the salary in June 2026?"),
            ),
            (
                "Was kostet die Haftpflicht im Jahr?",
                "Und die Miete?",
                Some("Was kostet die Miete im Jahr?"),
            ),
            ("Was kostete das Fahrrad?", "Und für Lotte?", None),
            ("Was kostet der Strom?", "Und pro Monat?", None),
            ("Wann hat Emil Geburtstag?", "Und Lotte?", None),
            ("Wie hoch ist die Miete gerade?", "Und davor?", None),
            ("Wie hoch war die Rechnung letztes Jahr?", "Und 2020?", None),
        ] {
            let plan = plan(&[before, now]);
            assert!(plan.follows, "{now}");
            let same_for = Linked::SameFor(before.into());
            let wanted = whole.map_or(same_for, |whole| Linked::Whole(whole.into()));
            assert_eq!(plan.linked(), Some(wanted), "{now}");
        }
    }

    #[test]
    fn a_chain_of_short_questions_keeps_its_first() {
        let chain = [
            "Wie hoch war die Stromrechnung 2022?",
            "Und 2023?",
            "Und davor?",
        ];
        let last = plan(&chain);
        assert_eq!(
            (&last.years[..], last.base.as_str()),
            (&[2022][..], chain[0])
        );
        let chain = ["Wie hoch ist die Miete gerade?", "Und davor?", "Und davor?"];
        let last = plan(&chain);
        assert_eq!((last.need, last.back), (Need::Newest, 2));
        let first = plan(&["Welche war die älteste Miete?", "Und danach?"]);
        assert_eq!((first.need, first.back), (Need::Oldest, 1));
    }

    #[test]
    fn a_question_that_stands_alone_takes_nothing_along() {
        for question in [
            "Wo ist die Haftpflicht?",
            "Und was kostet die Haftpflicht?",
            "passwort wlan",
            "Wann hat Lotte Geburtstag?",
        ] {
            let plan = plan(&["Wie hoch war die Stromrechnung 2022?", question]);
            assert!(!plan.follows, "{question}");
            assert!(plan.years.is_empty(), "{question}");
        }
    }

    #[test]
    fn a_question_that_points_back_goes_on() {
        let before = "Wann war das Auto zuletzt in der Werkstatt?";
        for question in [
            "Was wurde da gemacht?",
            "Wie viel hat das gekostet?",
            "Und wer war das?",
        ] {
            let plan = plan(&[before, question]);
            assert!(plan.follows && !plan.is_short, "{question}");
            assert_eq!(plan.need, Need::Newest, "{question}");
            assert!(written(&plan).contains(&"Werkstatt"), "{question}");
        }
        let counted = plan(&[
            "Wie oft waren wir beim Zahnarzt?",
            "Und wie viele davon sind aus 2024?",
        ]);
        assert_eq!(
            (counted.need, &counted.years[..]),
            (Need::Count, &[2024][..])
        );
        assert_eq!(
            plan(&["Wie oft waren wir beim Zahnarzt?", "Und 2024?"]).need,
            Need::Count
        );
    }

    #[test]
    fn a_pronoun_points_back_beside_a_word_or_two() {
        let first = "Wann ist Herr Sommer in die Werkstatt eingezogen?";
        let next = plan(&[first, "Wie viele Schlüssel hat er für die Haftpflicht?"]);
        assert!(next.follows);
        assert_eq!(next.linked(), Some(Linked::After(first.into())));
        assert!(!plan(&[first, "Wie viele Schlüssel hat die Haftpflicht?"]).follows);
        let long = "Hat er Schlüssel, Kaution und Miete quittiert?";
        assert!(!plan(&[first, long]).follows);
    }

    #[test]
    fn the_same_question_about_another_thing_keeps_only_what_was_asked() {
        let short = plan(&["Was hat der Zahnarzt 2023 gekostet?", "Und der Rasenmäher?"]);
        let other = short.of_another();
        assert_eq!(written(&other), ["Rasenmäher", "gekostet"]);
        assert!(other.years.is_empty());
        let before = "Was hat der Zahnarzt 2023 gekostet?".into();
        assert_eq!(other.linked(), Some(Linked::SameFor(before)));
    }

    #[test]
    fn two_things_are_no_wish_for_the_newest() {
        let plan = plan(&["Wie hoch war die Miete in London und was zahlen wir jetzt?"]);
        assert!(plan.is_double);
        assert_eq!(plan.need, Need::Plain);
    }
}
