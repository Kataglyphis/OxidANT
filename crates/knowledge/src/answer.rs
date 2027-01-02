//! A question answered from the user's files: find, ask the model, and clean its words before anyone sees them.

use std::time::{Duration, Instant};

use kataglyphis_text::{CancelToken, FinishReason, GenerationResult, TextError};

use crate::check::{check, Unsure};
use crate::evidence::Evidence;
use crate::local::LocalModel;
use crate::prompt::{ask_for_words, fit, has_words, is_unseen, Language, Prompt, WORD_JOINER};
use crate::query::Found;
use crate::tell::Voice;
use crate::{Knowledge, KnowledgeError};

/// The whole answer takes no longer, from the question on: a small computer writes the longest one in half of it, and a
/// quarter of a minute is left for what nobody can interrupt.
pub const ANSWER_TIME: Duration = Duration::from_secs(45);
/// What a model gets however late it was loaded.
const LEAST_TIME: Duration = Duration::from_secs(5);
/// A model that ran out of time may end this much before it.
const EARLY: Duration = Duration::from_millis(100);

/// The last question and its answer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Turn {
    pub question: String,
    pub answer: String,
    /// The questions before it, the oldest first: "And before that?" may point further back than one.
    pub earlier: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    pub question: String,
    /// For a question that goes on: "And when does it end?".
    pub before: Option<Turn>,
    pub language: Language,
    /// What the model can hold, the answer included.
    pub context_tokens: u32,
    pub max_new_tokens: u32,
    /// When the answer has to be there, finished or not; empty for [`ANSWER_TIME`] from the call on.
    pub until: Option<Instant>,
}

impl Default for Ask {
    fn default() -> Self {
        Self {
            question: String::new(),
            before: None,
            language: Language::Auto,
            // The fixed size of the models for a Snapdragon's NPU.
            context_tokens: 4_096,
            max_new_tokens: 300,
            until: None,
        }
    }
}

/// What an answer reports on its way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskEvent<'a> {
    /// First of all, and again after each step in [`Found::steps`]: the last ones count, and all come before the first
    /// word. Place 1 is number `[1]` of the answer.
    Sources(&'a Found),
    /// The next words, cleaned.
    Piece(&'a str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    pub text: String,
    /// The numbers the answer names, in its order. Each was shown to the model; `evidence` tells what stands there.
    pub cited: Vec<u32>,
    /// How many of the places the answer is made from; 0 when nothing was found, and then no model was asked.
    pub shown: usize,
    pub finish: FinishReason,
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
    /// The lines the answer comes from, also in places it does not name; nothing where that is not sure.
    pub evidence: Vec<Evidence>,
    /// That the answer is not certain. `text` is still what the model said: a page shows the one in here instead.
    pub unsure: Option<Unsure>,
    /// The text of the places as the model saw it.
    pub(crate) sources: String,
}

/// The longest thing in brackets that may still be a citation.
const LONGEST_CITATION: usize = 40;

impl Answered {
    /// The answer when nothing was found, or nobody waits for it any more: no words, and no model was asked.
    pub fn without_model(finish: FinishReason) -> Self {
        Self {
            text: String::new(),
            cited: Vec::new(),
            shown: 0,
            finish,
            prompt_tokens: 0,
            completion_tokens: 0,
            evidence: Vec::new(),
            unsure: None,
            sources: String::new(),
        }
    }
}

/// Cleans a model's words as they come: numbers it was not given go, and nothing stays that a page would load or link.
pub(crate) struct AnswerFilter {
    shown: usize,
    cited: Vec<u32>,
    /// An open bracket, held back until it is a citation or not.
    bracket: String,
    /// A space that goes with the citation behind it, if that one goes.
    space: bool,
    last: [char; 3],
    out: String,
}

impl AnswerFilter {
    pub(crate) fn new(shown: usize) -> Self {
        Self {
            shown,
            cited: Vec::new(),
            bracket: String::new(),
            space: false,
            last: [' '; 3],
            out: String::new(),
        }
    }

    pub(crate) fn cited(self) -> Vec<u32> {
        self.cited
    }

    pub(crate) fn push(&mut self, text: &str) -> String {
        text.chars().for_each(|c| self.take(c));
        std::mem::take(&mut self.out)
    }

    pub(crate) fn end(&mut self) -> String {
        self.give_up_bracket();
        std::mem::take(&mut self.out)
    }

    fn take(&mut self, c: char) {
        if !self.bracket.is_empty() {
            let is_part = c.is_alphanumeric() || " ,;–-".contains(c);
            if is_part && self.bracket.len() < LONGEST_CITATION {
                self.bracket.push(c);
                return;
            }
            let closes = match self.is_round() {
                true => c == ')',
                false => matches!(c, ']' | '】'),
            };
            if closes && self.cite() {
                return;
            }
            self.give_up_bracket();
        }
        match c {
            '(' => self.bracket.push('('),
            '[' | '【' => self.bracket.push('['),
            _ => self.write_or_hold(c),
        }
    }

    fn is_round(&self) -> bool {
        self.bracket.starts_with('(')
    }

    /// Writes the numbers in the held bracket that were offered; `false` when it holds no numbers.
    fn cite(&mut self) -> bool {
        let inside = self.bracket[1..].trim().to_lowercase();
        let named = ["quellen", "quelle", "sources", "source"]
            .iter()
            .find_map(|word| inside.strip_prefix(word));
        // A bare "(2)" is a paragraph, an amount or the footnote of a document.
        if self.is_round() && named.is_none() {
            return false;
        }
        let inside = named.unwrap_or(&inside);
        let mut numbers: Vec<u32> = Vec::new();
        for part in inside.split([',', ';']) {
            let mut ends = part.split(['-', '–']).map(|n| n.trim().parse::<u32>());
            match (ends.next(), ends.next(), ends.next()) {
                (Some(Ok(one)), None, _) => numbers.push(one),
                // A wide range is no list of sources.
                (Some(Ok(from)), Some(Ok(to)), None) => numbers.extend((from..=to).take(10)),
                _ => return false,
            }
        }
        self.bracket.clear();
        numbers.retain(|n| (1..=self.shown).contains(&(*n as usize)));
        if numbers.is_empty() {
            self.space = false;
        }
        for number in numbers {
            if !self.cited.contains(&number) {
                self.cited.push(number);
            }
            format!("[{number}]").chars().for_each(|c| self.write(c));
        }
        true
    }

    fn give_up_bracket(&mut self) {
        for c in std::mem::take(&mut self.bracket).chars() {
            self.write_or_hold(c);
        }
    }

    fn write_or_hold(&mut self, c: char) {
        match c {
            ' ' if !self.space => self.space = true,
            _ => self.write(c),
        }
    }

    fn write(&mut self, c: char) {
        if std::mem::take(&mut self.space) {
            self.put(' ');
        }
        if is_unseen(c) || (c.is_control() && !matches!(c, '\n' | '\t')) {
            return;
        }
        let www = self.last.iter().all(|last| last.eq_ignore_ascii_case(&'w'));
        // Markdown links and pictures, HTML, and addresses a page would turn into links.
        let is_live = match self.last[2] {
            ']' => matches!(c, '(' | ':' | '['),
            ':' => c == '/',
            '<' => c.is_alphabetic() || matches!(c, '/' | '!' | '?'),
            _ => www && c == '.',
        };
        // Two citations side by side link nothing: a target would need the colon that is cut above.
        if is_live && !(self.last[2] == ']' && c == '[') {
            self.out.push(WORD_JOINER);
        }
        self.put(c);
    }

    fn put(&mut self, c: char) {
        self.out.push(c);
        self.last = [self.last[1], self.last[2], c];
    }
}

/// What a model says, cleaned and passed on.
struct Speech<'a> {
    filter: AnswerFilter,
    text: String,
    /// So much of `text` was passed on; a number of a source waits for the first word.
    passed: usize,
    on_piece: &'a mut dyn FnMut(&str),
}

/// `text` without its last word, which nobody finished.
fn whole_words(text: &str) -> &str {
    let end = text.rfind(char::is_whitespace).unwrap_or_default();
    &text[..end]
}

impl Speech<'_> {
    fn say(&mut self, piece: &str) {
        self.text += &self.filter.push(piece);
        if self.passed > 0 || has_words(&self.text) {
            self.pass_on();
        }
    }

    fn end(&mut self) {
        self.text += &self.filter.end();
        if has_words(&self.text) {
            self.pass_on();
        }
    }

    fn pass_on(&mut self) {
        if self.passed < self.text.len() {
            (self.on_piece)(&self.text[self.passed..]);
            self.passed = self.text.len();
        }
    }

    /// Checks the words of the model, and only then adds the note of the program to them.
    fn close(
        &mut self,
        ask: &Ask,
        found: &Found,
        shown: usize,
        finish: FinishReason,
    ) -> (Vec<Evidence>, Option<Unsure>) {
        let said = match finish {
            // "1.17" may be the begin of "1.176,00 Euro".
            FinishReason::Length => whole_words(&self.text),
            _ => &self.text,
        };
        let checked = check(ask, found, shown, said);
        if let Some(note) = found.notes(Voice::of(ask, found)) {
            self.say(&format!("\n{note}"));
            self.end();
        }
        checked
    }

    /// Whether the model found the prompt longer than its context.
    fn was_too_long(&self, result: &Result<GenerationResult, TextError>) -> bool {
        match result {
            Err(TextError::ContextLengthExceeded(_)) => true,
            // Older GenieX says nothing at all to a prompt past its context.
            Ok(result) => {
                self.text.trim().is_empty()
                    && result.finish_reason != FinishReason::Cancelled
                    && result.thinking_chars == 0
            }
            Err(_) => false,
        }
    }
}

impl Knowledge {
    /// Answers from the user's files with a model on this computer. A reading in this program waits meanwhile.
    /// Without a fitting passage no model is asked, so none can make something up; nor for a number or a list that the
    /// index knows.
    pub fn ask(
        &self,
        model: &mut LocalModel<'_>,
        ask: &Ask,
        cancel: &CancelToken,
        on_event: &mut dyn FnMut(AskEvent<'_>),
    ) -> Result<Answered, KnowledgeError> {
        let _reading_waits = self.stand_aside();
        let ask = &Ask {
            until: ask.until.or(Instant::now().checked_add(ANSWER_TIME)),
            ..ask.clone()
        };
        let before = ask.before.as_ref().map(|turn| turn.question.as_str());
        let found = self.find(&ask.question, before)?;
        on_event(AskEvent::Sources(&found));
        let found = self.go_on(ask, &found, cancel, &mut |found| {
            on_event(AskEvent::Sources(found));
        })?;
        self.answer(model, ask, &found, cancel, &mut |piece| {
            on_event(AskEvent::Piece(piece));
        })
    }

    /// The last part of [`Self::ask`], for a program that shows what was found before it has a model. `found` comes from
    /// [`Self::find`], or from [`Self::go_on`] after it.
    pub fn answer(
        &self,
        model: &mut LocalModel<'_>,
        ask: &Ask,
        found: &Found,
        cancel: &CancelToken,
        on_piece: &mut dyn FnMut(&str),
    ) -> Result<Answered, KnowledgeError> {
        let _reading_waits = self.stand_aside();
        if cancel.is_cancelled() {
            return Ok(Answered::without_model(FinishReason::Cancelled));
        }
        if let Some(answered) = found.answer_without_model(ask, on_piece) {
            return Ok(answered);
        }
        let now = Instant::now();
        let until = ask.until.unwrap_or(now + ANSWER_TIME).max(now + LEAST_TIME);
        // A model clears a stop when it begins, unless the token is `CancelToken::for_one_answer`.
        if !model.check_until(cancel, until)? {
            return Ok(Answered::without_model(FinishReason::Cancelled));
        }
        let (mut allowed, mut without_words) = (None, None::<String>);
        loop {
            let Prompt {
                mut messages,
                shown,
                source_tokens,
                sources,
            } = fit(ask, found, allowed)?;
            if let Some(said) = &without_words {
                messages.extend(ask_for_words(said, ask, found));
            }
            let mut speech = Speech {
                filter: AnswerFilter::new(shown),
                text: String::new(),
                passed: 0,
                on_piece,
            };
            let mut say = |piece: &str| speech.say(piece);
            let tokens = ask.max_new_tokens;
            let result = model.generate(&messages, tokens, Some(until), cancel, &mut say);
            speech.end();
            let is_late = Instant::now() + EARLY >= until;
            if speech.was_too_long(&result) && allowed.is_none() && !is_late {
                let half = Some(source_tokens / 2);
                // Half of one short source is none: then a model without a word failed by itself, and that is the reason.
                if result.is_err() || fit(ask, found, half).is_ok() {
                    allowed = half;
                    continue;
                }
            }
            let result = result?;
            if let Some(failed) = without_a_word(&result, is_late) {
                return Err(failed.into());
            }
            let is_done = result.finish_reason == FinishReason::Stop && !is_late;
            if is_done && without_words.is_none() && !has_words(&speech.text) {
                without_words = Some(speech.text);
                continue;
            }
            speech.pass_on();
            let (evidence, unsure) = match result.finish_reason {
                FinishReason::Cancelled => (Vec::new(), None),
                finish => speech.close(ask, found, shown, finish),
            };
            return Ok(Answered {
                text: speech.text,
                cited: speech.filter.cited(),
                shown,
                finish: result.finish_reason,
                prompt_tokens: result.prompt_tokens,
                completion_tokens: result.completion_tokens,
                evidence,
                unsure,
                sources,
            });
        }
    }
}

/// Why a reply has no words, as the error it is.
fn without_a_word(result: &GenerationResult, is_late: bool) -> Option<TextError> {
    let why = result.no_words("max_new_tokens")?;
    Some(match is_late {
        true => TextError::EndpointTimedOut(why),
        false => TextError::GenerationFailed(why),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cleaned text, given whole and letter by letter: a stream must not change it.
    fn clean(text: &str, shown: usize) -> (String, Vec<u32>) {
        let mut whole = AnswerFilter::new(shown);
        let at_once = whole.push(text) + &whole.end();
        let mut single = AnswerFilter::new(shown);
        let mut streamed: String = text.chars().map(|c| single.push(&c.to_string())).collect();
        streamed.push_str(&single.end());
        assert_eq!(at_once, streamed);
        assert_eq!(whole.cited, single.cited);
        (at_once, whole.cited)
    }

    #[test]
    fn a_made_up_number_disappears_also_when_cut_in_two() {
        let (text, cited) = clean(
            "Er endet 2027 [7]. Er kostet 30 € [2][9] im Monat [1, 8].",
            3,
        );
        assert_eq!(text, "Er endet 2027. Er kostet 30 € [2] im Monat [1].");
        assert_eq!(cited, [2, 1]);
    }

    #[test]
    fn a_number_is_read_in_the_ways_a_small_model_writes_it() {
        for written in [
            "[2]",
            "[ 2 ]",
            "[Quelle 2]",
            "[Source 2]",
            "【2】",
            "[2, 7]",
            "(Quelle 2)",
            "(Source 2)",
            "( sources 2 )",
            "(Quellen 2, 7)",
        ] {
            assert_eq!(
                clean(&format!("So {written}."), 3),
                ("So [2].".into(), vec![2]),
                "{written}"
            );
        }
        assert_eq!(
            clean("So [1-3].", 3),
            ("So [1][2][3].".into(), vec![1, 2, 3])
        );
        assert_eq!(clean("So [0] [-1] [1-4000000000].", 2).1, [1, 2]);
        assert_eq!(
            clean("So (Quellen 1, 2) und (Quelle 7) (vgl. [7]).", 3),
            ("So [1][2] und (vgl.).".into(), vec![1, 2])
        );
    }

    #[test]
    fn other_brackets_stay() {
        for text in [
            "[Anlage 5] liegt bei",
            "a [b",
            "[",
            "[x] fertig",
            "Zeile\n\nZeile  zwei ",
            "nach Absatz (1), (2) und (1, 2) (am 1. Mai) (30 Euro)",
            "[+2] (Quelle +2) [Quelle 1, +2]",
            "(Quelle) (Quelle: Rathaus) (Quellensteuer 2) (siehe Quelle 2) (Quelle 2]",
            "(a (b",
            "(Quelle 2",
        ] {
            assert_eq!(
                clean(text, 3),
                (text.trim_end_matches(' ').into(), Vec::new())
            );
        }
    }

    #[test]
    fn a_link_a_picture_and_a_bare_address_are_dead() {
        let (text, _) = clean(
            "![x](https://a.example/?q=geheim) [hier](http://b.example) <img src=x> </b> <https://c.example> \
             www.d.example [1](http://e.example)\n[1]: http://f.example (Quelle 1)(http://g.example)",
            1,
        );
        for live in ["](", "]:", "://", "<i", "</", "<h", "www."] {
            assert!(!text.contains(live), "{live} in {text}");
        }
        let seen = text.replace(WORD_JOINER, "");
        assert!(seen.contains("![x](https://a.example/?q=geheim)"), "{seen}");
    }

    #[test]
    fn plain_words_are_left_alone() {
        let text = "Frist: 3 Monate, 5 < 6, a/b, 12:30 Uhr, info@strom.example";
        assert_eq!(clean(text, 1).0, text);
        assert_eq!(clean("a\u{202e}b\u{200b}c\u{1b}[2J\u{7}", 1).0, "abc[2J");
    }
}
