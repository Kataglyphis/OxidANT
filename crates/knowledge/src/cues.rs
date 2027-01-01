//! The words by which a question says what it needs: a number, a list, the newest, a folder, a time. In German, English
//! and French, folded as the index has them. Whether files fit is not known here.

use std::sync::LazyLock;

use regex::Regex;

use crate::days::Day;
use crate::kinds::Kind;
use crate::words::{fold, goes_on, is_filler, languages, month, tokens, MONTHS};

// The patterns are fixed; the tests below compile them.
#[allow(clippy::unwrap_used)]
fn pattern(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}

macro_rules! cue {
    ($($(#[$doc:meta])* $name:ident = $($pattern:literal)+;)+) => {
        $($(#[$doc])* pub(crate) static $name: LazyLock<Regex> = LazyLock::new(|| pattern(concat!($($pattern),+)));)+
    };
}

cue! {
    HOW_MANY = r"\b(?:wie ?vielen?|anzahl|how many|number of|count|combien d(?:es?)?|nombre d(?:es?)?)\b";
    /// Asks for a number only about what has happened: "how often do I change the filter" asks for a rule.
    HOW_OFTEN = r"\b(?:wie ?oft|wie haufig|how often|how many times|combien de fois)\b.*\b(?:war|waren|hat|hatten?|haben?|"
        r"gab|wurden?|was|were|did|have|has|had|avons|avez|etions|sommes|a|ont|ai|etaient)\b";
    /// Before the umlaut is gone: "zahle" would also be "I pay".
    COUNT_IT = r"\b(?:zähle?n?|zaehle?n?)\b";
    ALL_OF = r"\b(?:alles?|allen|aller|uberall|(?:saemt|samt)liche[nr]?|liste|auflisten|aufzahlen|ubersicht|all|every|list|"
        r"everything|overview|tous|toutes|tout|lister?|enumere\w*|apercu)\b";
    WHICH = r"\b(?:welche|which|quels|quelles)\b";
    WHAT = r"\b(?:was|what|que|qu)\b";
    NEWEST = r"\b(?:zuletzt|letzte[nrsm]?|(?:neu|jung)e?ste[nrsm]?|aktuell\w*|gerade|derzeit|momentan|jetzt|heute|last|latest|"
        r"newest|most recent|current|currently|now|dernier(?:e|s|es)?|plus recente?s?|actuel\w*|maintenant)\b";
    OLDEST = r"\b(?:alteste[nrsm]?|erste[nrsm]?|fruheste[nrsm]?|oldest|first|earliest|premier(?:e|s|es)?|"
        r"plus anciens?|plus anciennes?)\b";
    /// Stands beside the thing whose newest or oldest is meant, which "zuletzt" and "now" do not.
    ORDERED = r"\b(?:letzte[nrsm]?|(?:neu|jung)e?ste[nrsm]?|aktuelle[nrsm]?|alteste[nrsm]?|erste[nrsm]?|fruheste[nrsm]?|last|"
        r"latest|newest|most recent|current|oldest|first|earliest|dernier(?:e|s|es)?|premier(?:e|s|es)?|plus recente?s?|"
        r"actuel(?:le)?s?|plus ancien(?:ne)?s?)\b";
    /// The empty "it" of "how much is it to rent the hall".
    EMPTY_IT = r"\bit(?: (?:take|cost|possible|allowed|necessary|okay|ok|worth))?(?: (?:me|us))? to\b";
    /// What a list is wished of stands behind these: "which boats", "all our contracts".
    LIST_OF = r"\b(?:welche[nr]?|which|what|quel(?:le)?s|was fur|alle[nr]?|(?:saemt|samt)liche[nr]?|all|every|list|liste|"
        r"tous|toutes)\b";
    /// A text that holds "paid" says nothing about a bill that is not.
    NOT = r"\b(?:nicht|kein\w*|ohne|nie|not|no|without|never|\w+n t|pas|sans|jamais|aucune?)\b";
    BEFORE = r"\b(?:davor|vorher|zuvor|fruher|before|previous|previously|earlier|avant|precedent\w*)\b";
    AFTER = r"\b(?:danach|nachher|spater|darauf|nachste[nrsm]?|folgende[nrsm]?|after|afterwards|later|next|following|apres|"
        r"suivant\w*)\b";
    /// "Three years later".
    YEARS_ON = r"\b(\w+) (?:jahre|years|ans|annees) (?:davor|vorher|zuvor|fruher|danach|spater|darauf|before|earlier|after|"
        r"later|avant|apres|plus tot|plus tard)\b";
    GOES_ON = r"^(?:und|and|et|oder|or|ou|dann|then|puis)\b";
    /// What a question with no word of its own begins with: "What about 2024?".
    WHAT_ABOUT = r"\b(?:was ist mit|wie ist es mit|wie sieht es mit|what about|how about|qu en est il|et pour)\b";
    ASKS = r"\b(?:wie\w*|was|wer|wen|wem|wessen|wo\w*|wann|warum|welch\w*|how|what|which|who|whom|whose|when|where|why|"
        r"combien|comment|quand|quel\w*|qui|que|pourquoi|zeig\w*|show|list\w*|find\w*|such\w*|montre\w*)\b";
    TWO_THINGS = r"\b(?:und|and|et|oder|or|ou|sowie)\b";
    /// A year that only counts from today, as "last year" does.
    LAST_YEAR = r"\b(?:(?:letzte|vergangene|vorige)[ns]? jahr(?:es)?|last year|previous year|l an dernier|annee derniere)\b";
    YEAR_BEFORE_LAST = r"\b(?:vorletzte[ns]? jahr(?:es)?|(?:the )?year before last|annee avant derniere)\b";
    YEARS_AGO = r"\b(?:vor (\w+) jahr(?:en)?|(\w+) years? ago|il y a (\w+) ans?)\b";
    DAY = r"\b\d\d? \d\d? (?:19|20)\d\d\b|\b(?:19|20)\d\d \d\d? \d\d?\b";
    /// "08/2019", "2019-08".
    MONTH_OF_YEAR = r"\b(?:(0?[1-9]|1[0-2]) ((?:19|20)\d\d)|((?:19|20)\d\d) (0[1-9]|1[0-2]))\b";
    THIS_YEAR = r"\b(?:diese[sm]? jahr(?:es)?|heuer|this year|cette annee)\b";
    LAST_MONTH = r"\b(?:(?:letzte|vergangene|vorige)[nrsm]? monats?|last month|previous month|mois dernier)\b";
    THIS_MONTH = r"\b(?:diese[nrsm]? monats?|this month|ce mois)\b";
    YEARS_FROM_TO = r"\b((?:19|20)\d\d) (?:bis|to|until|through|a|au) ((?:19|20)\d\d)\b";
}

const FOLDER_WORDS: &str = "ordner verzeichnis folder directory dossier repertoire";
/// What stands between "in" and the name of a folder.
const ARTICLES: &str =
    "den der dem die das the my our unseren unserem meinen meinem le la les mon notre";
const IN: &str = "in im ins dans";
/// Any file is one of these, so they tell no file from another.
const ANY_FILE: &str = "datei dateien dokument dokumente unterlagen papiere sachen file files document documents papers \
    fichier fichiers";
const KINDS: [(&str, Kind); 6] = [
    ("mail mails email emails courriel courriels", Kind::Mail),
    (
        "foto fotos photo photos bild bilder picture pictures image images",
        Kind::Photo,
    ),
    ("film filme video videos movie movies films", Kind::Film),
    ("pdf pdfs", Kind::Pdf),
    ("ebook ebooks", Kind::Book),
    ("tonaufnahmen recordings enregistrements", Kind::Sound),
];
/// Beside the cues above, words a question needs for its grammar and no file has in its name.
const FILLER: &str = "wieviel wieviele wievielen viele vielen viel oft haufig anzahl zahl zahle zahlen hoch ordner folder \
    dossier verzeichnis directory repertoire auf mal liste zeig schau kannst erinnerst alles uberall ubersicht liegen liegt \
    gibt kam kamen kommen gekommen bekommen bekam erhalten zuletzt letzte letzten letztes letzter letztem neueste neuesten \
    neuestes neuester jungste jungsten aktuell aktuelle aktuellen aktueller gerade derzeit momentan jetzt heute alteste \
    altesten altester erste ersten erster erstes davor vorher zuvor danach nachher davon dabei dazu dafur last latest \
    newest most recent current currently now today oldest first earliest many much often times number count list every \
    everything overview look came come got get received before after previous next earlier year month jahr jahres monat \
    monats laut sowie jeweils bitte please jahre years later following spater darauf fruher nachste nachsten nachster \
    nachstes folgende folgenden folgendes besitzt besitzen besitze own owns gespeichert abgelegt vorhanden stored saved \
    exist stammt stammen dated";
const FILLER_FR: &str = "a ai as avons avez ont est sont etait ete fait au aux avec ce ces cet cette c d dans de des du elle \
    elles en et il ils j je l la le les leur leurs lui m ma mais me mes mon n ne nos notre nous on ou par pas pour qu que \
    quel quelle quelles quels qui quoi s sa se ses son sur t ta te tes ton tu un une vos votre vous y combien quand comment \
    pourquoi fichier fichiers document documents contient montre moi liste tous toutes tout dernier derniere derniers \
    dernieres premier premiere plus ancien ancienne recent recente actuel actuelle maintenant avant apres nombre fois \
    recu recus annee annees ans mois sommes alle alles allees suivant suivante precedent precedente tard tot date datent possede \
    possedons";
/// One to ten, by their places.
const NUMBERS: [&str; 3] = [
    "einem zwei drei vier funf sechs sieben acht neun zehn",
    "one two three four five six seven eight nine ten",
    "un deux trois quatre cinq six sept huit neuf dix",
];
const MONTHS_FR: [&str; 12] = [
    "janvier",
    "fevrier",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "aout",
    "septembre",
    "octobre",
    "novembre",
    "decembre",
];
/// Behind a number that looks like a year these say that it is none.
const UNITS: &str = "euro eur dollar usd gbp pfund pounds franken chf kwh wh watt km kilometer m cm mm kg gramm g liter l ml \
    seiten pages stuck kcal ps";
/// "May" is a month behind these only.
const BEFORE_A_MONTH: &str = "in im of since until by last this from ab bis seit fur for";

fn is_in(list: &str, word: &str) -> bool {
    list.split_ascii_whitespace().any(|one| one == word)
}

pub(crate) fn is_any_file(word: &str) -> bool {
    is_in(ANY_FILE, word)
}

pub(crate) fn kind(word: &str) -> Option<Kind> {
    let found = KINDS.iter().find(|(words, _)| is_in(words, word));
    found.map(|(_, kind)| *kind)
}

/// Whether more words of `text` are French than German or English.
pub(crate) fn is_french(text: &str) -> bool {
    let words = tokens(text);
    let french = words.iter().filter(|(_, word)| is_in(FILLER_FR, word));
    let french = french.filter(|(_, word)| !is_filler(word)).count();
    let (german, english) = languages(text);
    // An accent counts for German there, and French has more of them.
    let umlauts = text.chars().filter(|c| "äöüßÄÖÜ".contains(*c)).count();
    french > (german - umlauts).max(english)
}

/// A question as its cues see it: folded words with one space between them.
pub(crate) struct Said {
    pub(crate) words: Vec<String>,
    pub(crate) line: String,
    is_french: bool,
}

impl Said {
    pub(crate) fn of(question: &str) -> Self {
        let words: Vec<String> = tokens(question).into_iter().map(|(_, word)| word).collect();
        Self {
            line: words.join(" "),
            words,
            is_french: is_french(question),
        }
    }

    /// Whether a word is here only for the grammar or for a cue.
    pub(crate) fn is_filler(&self, word: &str) -> bool {
        is_filler(word) || is_in(FILLER, word) || (self.is_french && is_in(FILLER_FR, word))
    }

    /// The line without what a pattern matches.
    pub(crate) fn without(&self, cues: &[&Regex]) -> String {
        cues.iter().fold(self.line.clone(), |line, cue| {
            cue.replace_all(&line, " ").into_owned()
        })
    }

    /// The word that says what is counted or listed: behind "how many", or right behind "which" and "all".
    pub(crate) fn asked(&self) -> Option<&str> {
        let is_number = |word: &str| word.starts_with(|c: char| c.is_ascii_digit());
        let is_one = |word: &&str| is_any_file(word) || !(self.is_filler(word) || is_number(word));
        // "How many times did the landlord" counts no landlords.
        if HOW_OFTEN.is_match(&self.line) {
            return None;
        }
        if let Some(cue) = HOW_MANY.find(&self.line) {
            let mut words = self.line[cue.end()..].split_ascii_whitespace();
            return words.find(is_one);
        }
        let is_next = |word: &&str| !is_in(ARTICLES, word) && !is_in("of unsere meine", word);
        LIST_OF.find_iter(&self.line).find_map(|cue| {
            let mut words = self.line[cue.end()..].split_ascii_whitespace();
            words.find(is_next).filter(is_one)
        })
    }

    /// The words that may say what the newest or the oldest is wanted of: those behind "the last", else the one before "la plus
    /// récente".
    pub(crate) fn ordered(&self) -> Vec<String> {
        let mut found = Vec::new();
        for cue in ORDERED.find_iter(&self.line) {
            let is_own = |word: &&str| !self.is_filler(word);
            let behind = self.line[cue.end()..].split_ascii_whitespace();
            let behind: Vec<String> = behind.take_while(is_own).map(Into::into).collect();
            let mut before = self.line[..cue.start()].split_ascii_whitespace().rev();
            match behind.is_empty() {
                true => found.extend(before.find(is_own).map(Into::into)),
                false => found.extend(behind),
            }
        }
        found
    }

    /// The words that name a thing and do not only say something of it: behind an article, or with a capital letter.
    pub(crate) fn things(&self, question: &str) -> Vec<String> {
        let words = tokens(question);
        let is_capital = |range: &std::ops::Range<usize>| {
            question[range.clone()].starts_with(char::is_uppercase)
        };
        let things = words.iter().enumerate().filter(|(at, (range, _))| {
            let before = at.checked_sub(1).map(|before| &words[before].1);
            before.is_some_and(|before| is_capital(range) || is_in(ARTICLES, before))
        });
        things.map(|(_, (_, word))| word.clone()).collect()
    }

    /// The words behind "from" or "by": who a paper comes from stands in its text and seldom in its name.
    pub(crate) fn origins(&self) -> Vec<String> {
        const FROM: &str = "von vom from by bei beim de du des";
        let mut origins = Vec::new();
        for (at, word) in self.words.iter().enumerate() {
            if is_in(FROM, word) {
                let behind = self.words[at + 1..].iter();
                let behind = behind.skip_while(|word| is_in(ARTICLES, word));
                origins.extend(behind.take_while(|word| !self.is_filler(word)).cloned());
            }
        }
        origins
    }

    /// Whether it speaks of someone or something by a pronoun, and so of what was said before. "Es gibt", "il y a" and the
    /// polite "Sie" say nothing of that, nor does "her" behind the name it stands for: "When did Nora get her passport?"
    pub(crate) fn has_pronoun(&self, question: &str) -> bool {
        const PRONOUNS: &str = "er ihn ihm sie dafur davon damit dabei dazu daran darin darauf daruber dort deren dessen him \
            them lui leur";
        const OF_A_NAME: &str = "he she they his her their";
        const OF_A_THING: &str = "its elle elles ils il";
        const THE: &str =
            "the le la l les un une mon ma mes son sa ses notre nos votre vos ce cette ces";
        let (german, english) = languages(question);
        // There every thing has a capital letter.
        let is_german = !self.is_french && german > english;
        let (mut has_name, mut has_thing) = (false, false);
        let mut before = "";
        for (at, (range, word)) in tokens(question).iter().enumerate() {
            let own = &question[range.clone()];
            let is_back = match word.as_str() {
                "it" => !EMPTY_IT.is_match(&self.line),
                word if is_in(OF_A_NAME, word) => !has_name,
                // "Il y a" and "quel temps fait-il" speak of nothing.
                "il" => false,
                word if is_in(OF_A_THING, word) => !has_name && !has_thing,
                word => is_in(PRONOUNS, word) && own != "Sie",
            };
            if is_back {
                return true;
            }
            let is_own = !self.is_filler(word);
            has_name |= at > 0 && is_own && !is_german && own.starts_with(char::is_uppercase);
            has_thing |= is_own && is_in(THE, before);
            before = word;
        }
        false
    }

    /// How many years on, or back, a question goes: one for "the year after", three for "three years later".
    pub(crate) fn years_on(&self) -> u32 {
        let Some(found) = YEARS_ON.captures(&self.line) else {
            return 1;
        };
        number(&found[1]).unwrap_or(1)
    }

    /// The year and the words of "two years ago".
    fn years_ago(&self, today: Day) -> Option<(u32, Vec<String>)> {
        let words = |text: &str| text.split(' ').map(str::to_string).collect();
        if let Some(found) = YEAR_BEFORE_LAST.find(&self.line) {
            return Some((today.year - 2, words(found.as_str())));
        }
        let found = YEARS_AGO.captures(&self.line)?;
        let years = (1..=3)
            .find_map(|at| found.get(at))
            .and_then(|word| number(word.as_str()))?;
        Some((today.year - years, words(&found[0])))
    }

    /// Whether `word` stands there alone, but for an article and a time: "And the rent in 2023?", not "And for the car?".
    pub(crate) fn names_only(&self, word: &str, times: &[String]) -> bool {
        const OPENS: &str = "und and et oder or ou mit about";
        let Some(at) = self.words.iter().position(|own| own == word) else {
            return false;
        };
        let begins = self.words[..at].last();
        let mut behind = self.words[at + 1..].iter();
        begins.is_none_or(|word| is_in(ARTICLES, word) || is_in(OPENS, word))
            && behind.all(|word| is_in(IN, word) || times.contains(word))
    }

    /// The runs of words that may name a folder, the likeliest first; `true` when the question calls it one.
    pub(crate) fn folders(&self) -> Vec<(Vec<String>, bool)> {
        const LONGEST: usize = 4;
        let mut runs = Vec::new();
        let mut add = |words: &[String], is_called: bool| {
            if !words.is_empty() {
                runs.push((words.to_vec(), is_called));
            }
        };
        for (at, word) in self.words.iter().enumerate() {
            if is_in(FOLDER_WORDS, word) {
                let behind = &self.words[at + 1..];
                (1..=LONGEST.min(behind.len()))
                    .rev()
                    .for_each(|n| add(&behind[..n], true));
                (at.saturating_sub(LONGEST)..at).for_each(|from| add(&self.words[from..at], true));
            }
        }
        for (at, word) in self.words.iter().enumerate() {
            if is_in(IN, word) {
                let behind = &self.words[at + 1..];
                let article = usize::from(behind.first().is_some_and(|word| is_in(ARTICLES, word)));
                let behind = &behind[article..];
                // "In 2026" is a time, also where a folder is called so.
                let is_time = |n: &usize| behind[..*n].iter().all(|word| is_year(word));
                let runs = (1..=LONGEST.min(behind.len())).rev();
                runs.filter(|n| !is_time(n))
                    .for_each(|n| add(&behind[..n], false));
            }
        }
        runs
    }

    /// The years and the month it names, counted from `today`, and the words that name them.
    pub(crate) fn times(&self, today: Day) -> Times {
        let mut times = Times::default();
        for (at, word) in self.words.iter().enumerate() {
            let next = self.words.get(at + 1);
            if is_year(word) && !next.is_some_and(|next| is_in(UNITS, next)) {
                times.year(word.parse().unwrap_or_default());
                times.words.push(word.clone());
                continue;
            }
            let is_month = word != "may"
                || at > 0 && is_in(BEFORE_A_MONTH, &self.words[at - 1])
                || next.is_some_and(|next| is_year(next));
            if let Some(month) = month_of(word).filter(|_| is_month) {
                times.months.push(month);
                times.words.push(word.clone());
            }
        }
        if let Some((year, words)) = self.years_ago(today) {
            times.year(year);
            times.words.extend(words);
        }
        // Of "3.8.2019" the day belongs to it, and only the texts know days.
        if let [found] = &MONTH_OF_YEAR.captures_iter(&self.line).collect::<Vec<_>>()[..] {
            let month = found
                .get(1)
                .or(found.get(4))
                .map_or("", |month| month.as_str());
            if times.months.is_empty() && !DAY.is_match(&self.line) {
                times.months.extend(month.parse::<u32>());
                times.words.push(month.into());
            }
        }
        for found in YEARS_FROM_TO.captures_iter(&self.line) {
            let ends = [&found[1], &found[2]].map(|year| year.parse().unwrap_or_default());
            (ends[0]..=ends[1]).for_each(|year: u32| times.year(year));
        }
        let this_month = today.month.unwrap_or(1);
        let (month_before, its_year) = match this_month {
            1 => (12, today.year - 1),
            month => (month - 1, today.year),
        };
        for (cue, year, month) in [
            (&LAST_YEAR, today.year - 1, None),
            (&THIS_YEAR, today.year, None),
            (&LAST_MONTH, its_year, Some(month_before)),
            (&THIS_MONTH, today.year, Some(this_month)),
        ] {
            if cue.is_match(&self.line) {
                times.year(year);
                times.months.extend(month);
            }
        }
        times
    }
}

/// Whether a question, or the one `before` it goes on about, names no year and no month and does not ask for the first: of
/// files that differ only by their date it then means the last.
pub(crate) fn names_no_time(question: &str, before: Option<&str>) -> bool {
    let before = before.filter(|_| goes_on(question));
    [Some(question), before].into_iter().flatten().all(|text| {
        let said = Said::of(text);
        // Which year "last year" is matters to nobody here.
        let times = said.times(Day::of_time(0));
        times.years.is_empty() && times.months.is_empty() && !OLDEST.is_match(&said.line)
    })
}

/// When a question speaks of.
#[derive(Debug, Default)]
pub(crate) struct Times {
    pub(crate) years: Vec<u32>,
    pub(crate) months: Vec<u32>,
    pub(crate) words: Vec<String>,
}

impl Times {
    fn year(&mut self, year: u32) {
        if !self.years.contains(&year) {
            self.years.push(year);
        }
    }
}

/// A small number, in digits or in one of the three languages.
fn number(word: &str) -> Option<u32> {
    let written = NUMBERS.iter().filter_map(|numbers| {
        let mut numbers = numbers.split(' ').zip(1..);
        numbers.find(|(name, _)| *name == word)
    });
    let written = written.map(|(_, value)| value).next();
    let number = word.parse().ok().or(written);
    number.filter(|number| *number < 100)
}

fn is_year(word: &str) -> bool {
    word.len() == 4
        && word.starts_with(['1', '2'])
        && word
            .parse()
            .is_ok_and(|year: u32| (1900..=2100).contains(&year))
}

pub(crate) fn month_of(word: &str) -> Option<u32> {
    let french = MONTHS_FR.iter().zip(1..).find(|(name, _)| **name == word);
    month(word).or(french.map(|(_, month)| month))
}

/// The number of a month between a day and a year, where its first three letters are enough: "5 Mar 2025".
pub(crate) fn month_in_a_date(word: &str) -> Option<u32> {
    let word = fold(word);
    if word.len() < 3 {
        return None;
    }
    let is_it = |name: &&str| name.starts_with(&word);
    let own = MONTHS.iter().zip(1..);
    let own = own.filter_map(|(names, month)| names.iter().find(|name| is_it(name)).map(|_| month));
    let french = MONTHS_FR.iter().zip(1..);
    let mut all = own.chain(french.filter_map(|(name, month)| is_it(name).then_some(month)));
    all.next()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: Day = Day {
        year: 2026,
        month: Some(1),
        day: Some(9),
    };

    fn times(question: &str) -> (Vec<u32>, Vec<u32>) {
        let times = Said::of(question).times(TODAY);
        (times.years, times.months)
    }

    #[test]
    fn a_question_means_the_last_unless_it_names_a_time_or_the_first() {
        for question in [
            "Was kostet der Strom?",
            "What is our current rent?",
            "wann muss das Auto wieder zum TÜV",
            "Quel est le prix actuel ?",
        ] {
            assert!(names_no_time(question, Some("Und 2019?")), "{question}");
        }
        for question in [
            "Was kostete der Strom 2023?",
            "Was verdiente Nora im März?",
            "What did we pay last year?",
            "What was the first bill?",
            "Quelle était la première facture ?",
        ] {
            assert!(!names_no_time(question, None), "{question}");
        }
        // One that goes on means the time of the question before.
        assert!(!names_no_time("Und wie hoch?", Some("Strom 2023")));
        assert!(names_no_time("Und wie hoch?", Some("Strom")));
    }

    #[test]
    fn every_pattern_compiles() {
        for cue in [
            &HOW_MANY,
            &HOW_OFTEN,
            &COUNT_IT,
            &ALL_OF,
            &WHICH,
            &WHAT,
            &LIST_OF,
            &ORDERED,
            &EMPTY_IT,
            &NOT,
            &YEARS_ON,
            &NEWEST,
            &OLDEST,
            &BEFORE,
            &AFTER,
            &GOES_ON,
            &WHAT_ABOUT,
            &ASKS,
            &TWO_THINGS,
            &LAST_YEAR,
            &YEAR_BEFORE_LAST,
            &YEARS_AGO,
            &MONTH_OF_YEAR,
            &DAY,
            &THIS_YEAR,
            &LAST_MONTH,
            &THIS_MONTH,
            &YEARS_FROM_TO,
        ] {
            assert!(!cue.is_match(""), "{}", cue.as_str());
        }
    }

    #[test]
    fn a_question_names_its_years_and_months() {
        for (question, wanted) in [
            ("Wie hoch war die Rechnung 2022?", (vec![2022], vec![])),
            (
                "War Strom 2021 oder 2022 teurer?",
                (vec![2021, 2022], vec![]),
            ),
            (
                "Alle Belege von 2020 bis 2023",
                (vec![2020, 2023, 2021, 2022], vec![]),
            ),
            ("Was war im August 2023?", (vec![2023], vec![8])),
            ("Et en août ?", (vec![], vec![8])),
            ("And in May?", (vec![], vec![5])),
            ("May I see it?", (vec![], vec![])),
            ("Was kostete das letztes Jahr?", (vec![2025], vec![])),
            ("What did we pay last month?", (vec![2025], vec![12])),
            ("Was war vor zwei Jahren?", (vec![2024], vec![])),
            ("Was war im vorletzten Jahr?", (vec![2024], vec![])),
            ("Die Rechnung vom 08/2019", (vec![2019], vec![8])),
            ("Der Brief vom 3.8.2019", (vec![2019], vec![])),
            ("Wer verlangt 2000 Euro?", (vec![], vec![])),
            ("Fehler 2150", (vec![], vec![])),
        ] {
            assert_eq!(times(question), wanted, "{question}");
        }
    }

    #[test]
    fn a_folder_is_looked_for_where_a_question_names_one() {
        let first = |question: &str| {
            let folders = Said::of(question).folders();
            folders
                .into_iter()
                .map(|(words, called)| (words.join(" "), called))
                .collect::<Vec<_>>()
        };
        assert!(first("Was liegt im Ordner Neue Dateien?").contains(&("neue dateien".into(), true)));
        assert!(first("Look in the London folder").contains(&("london".into(), true)));
        assert!(first("Was steht in den Notizen zum Umzug?").contains(&("notizen".into(), false)));
        assert!(first("Que contient le dossier Eau ?").contains(&("eau".into(), true)));
        assert!(first("Wann endet der Vertrag?").is_empty());
        assert!(first("How many hives do we have in 2026?").is_empty());
        assert!(first("Was liegt im Ordner 2026?").contains(&("2026".into(), true)));
    }

    #[test]
    fn what_is_counted_stands_behind_how_many() {
        for (question, wanted) in [
            ("Wie viele Rechnungen haben wir?", Some("rechnungen")),
            ("How many of our letters are from 2024?", Some("letters")),
            ("Combien de factures avons-nous ?", Some("factures")),
            ("Wie viele Dateien gibt es?", Some("dateien")),
            ("Wie viel kostet das?", None),
            ("Welche Boote besitzt der Club?", Some("boote")),
            ("List all our contracts", Some("contracts")),
            ("Welches Boot ist das?", None),
            ("What did we pay?", None),
            ("How many times did the landlord write?", None),
        ] {
            assert_eq!(Said::of(question).asked(), wanted, "{question}");
        }
    }

    #[test]
    fn how_often_counts_what_happened_and_no_rule() {
        let counts = |question: &str| HOW_OFTEN.is_match(&Said::of(question).line);
        assert!(counts("Wie oft waren wir beim Zahnarzt?"));
        assert!(counts("How often did we see the dentist?"));
        assert!(!counts("Wie oft muss der Filter gereinigt werden?"));
    }

    #[test]
    fn a_pronoun_speaks_of_what_was_said_before() {
        for (question, wanted) in [
            ("Wie viel Kaution hat er bezahlt?", true),
            ("What did they pay for the roof?", true),
            ("Combien a-t-elle payé ?", true),
            ("What did Nora pay for it?", true),
            ("What did Nora give him?", true),
            ("When does it end?", true),
            ("Quand expire-t-elle ?", true),
            // The question itself says who or what is meant.
            ("When did Nora get her passport?", false),
            ("When does the car need its next inspection?", false),
            ("Quand l'assurance expire-t-elle ?", false),
            ("Quand Nora a-t-elle payé ?", false),
            ("How much is it to rent the hall?", false),
            ("How long does it take to dry?", false),
            ("Können Sie mir den Vertrag zeigen?", false),
            ("Gibt es einen Vertrag für die Garage?", false),
            ("Is there a contract?", false),
        ] {
            let said = Said::of(question);
            assert_eq!(said.has_pronoun(question), wanted, "{question}");
        }
    }

    #[test]
    fn the_thing_of_an_order_stands_beside_it() {
        let ordered = |question: &str| Said::of(question).ordered().join(" ");
        for (question, wanted) in [
            (
                "Was hat die letzte Stromrechnung gekostet?",
                "stromrechnung gekostet",
            ),
            ("What was the last electricity bill?", "electricity bill"),
            ("Quelle est la facture la plus récente ?", "facture"),
            ("Welche Rechnung ist die neueste?", "rechnung"),
            ("Wie viel bekam Nora zuletzt?", ""),
            ("Wie viel bekam Nora im letzten Monat?", "nora"),
        ] {
            assert_eq!(ordered(question), wanted, "{question}");
        }
    }

    #[test]
    fn french_is_told_from_german_and_english() {
        assert!(is_french(
            "Combien avons-nous payé pour l’électricité en 2022 ?"
        ));
        assert!(!is_french("Wie viel haben wir für Strom bezahlt?"));
        assert!(!is_french("How much did we pay?"));
        assert!(!is_french("Stromvertrag 2024"));
    }
}
