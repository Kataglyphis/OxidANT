//! A question answered from the user's files: find, ask the model, and clean its words before anyone sees them.

use kataglyphis_text::{CancelToken, FinishReason, TextError};

use crate::local::LocalModel;
use crate::prompt::{fit, Language, Prompt, WORD_JOINER};
use crate::query::Found;
use crate::{Knowledge, KnowledgeError};

/// The last question and its answer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Turn {
    pub question: String,
    pub answer: String,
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
        }
    }
}

/// What an answer reports on its way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskEvent<'a> {
    /// First of all, before the model has read a word. Place 1 is number `[1]` of the answer.
    Sources(&'a Found),
    /// The next words, cleaned.
    Piece(&'a str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    pub text: String,
    /// The numbers the answer names, in its order. Each was shown to the model; that it supports the sentence is not
    /// checked.
    pub cited: Vec<u32>,
    /// How many of the places the model saw; 0 when nothing was found, and then it was not asked.
    pub shown: usize,
    pub finish: FinishReason,
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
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
            sources: String::new(),
        }
    }
}

/// Cleans a model's words as they come: numbers it was not given go, and nothing stays that a page would load or link.
struct AnswerFilter {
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
    fn new(shown: usize) -> Self {
        Self {
            shown,
            cited: Vec::new(),
            bracket: String::new(),
            space: false,
            last: [' '; 3],
            out: String::new(),
        }
    }

    fn push(&mut self, text: &str) -> String {
        text.chars().for_each(|c| self.take(c));
        std::mem::take(&mut self.out)
    }

    fn end(&mut self) -> String {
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
            if matches!(c, ']' | '】') && self.cite() {
                return;
            }
            self.give_up_bracket();
        }
        match c {
            '[' | '【' => self.bracket.push('['),
            ' ' if !self.space => self.space = true,
            _ => self.write(c),
        }
    }

    /// Writes the numbers in the held bracket that were offered; `false` when it holds no numbers.
    fn cite(&mut self) -> bool {
        let inside = self.bracket[1..].trim().to_lowercase();
        let inside = ["quellen", "quelle", "sources", "source"]
            .iter()
            .find_map(|word| inside.strip_prefix(word))
            .unwrap_or(&inside);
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
            self.write(c);
        }
    }

    fn write(&mut self, c: char) {
        if std::mem::take(&mut self.space) {
            self.put(' ');
        }
        // Control signs, and signs that turn the direction of writing to show another address than the real one.
        let hidden = matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
        if hidden || (c.is_control() && !matches!(c, '\n' | '\t')) {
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

impl Knowledge {
    /// Answers from the user's files with a model on this computer. A reading in this program waits meanwhile.
    /// Without a fitting passage no model is asked, so none can make something up.
    pub fn ask(
        &self,
        model: &mut LocalModel<'_>,
        ask: &Ask,
        cancel: &CancelToken,
        on_event: &mut dyn FnMut(AskEvent<'_>),
    ) -> Result<Answered, KnowledgeError> {
        let _reading_waits = self.stand_aside();
        let before = ask.before.as_ref().map(|turn| turn.question.as_str());
        let found = self.find(&ask.question, before)?;
        on_event(AskEvent::Sources(&found));
        self.answer(model, ask, &found, cancel, &mut |piece| {
            on_event(AskEvent::Piece(piece));
        })
    }

    /// The second half of [`Self::ask`], for a program that shows what was found before it has a model.
    pub fn answer(
        &self,
        model: &mut LocalModel<'_>,
        ask: &Ask,
        found: &Found,
        cancel: &CancelToken,
        on_piece: &mut dyn FnMut(&str),
    ) -> Result<Answered, KnowledgeError> {
        let _reading_waits = self.stand_aside();
        if found.places.is_empty() {
            return Ok(Answered::without_model(FinishReason::Stop));
        }
        // A model clears a stop when it begins, unless the token is `CancelToken::for_one_answer`.
        if !model.check_until(cancel)? {
            return Ok(Answered::without_model(FinishReason::Cancelled));
        }
        let mut allowed = None;
        loop {
            let Prompt {
                messages,
                shown,
                source_tokens,
                sources,
            } = fit(ask, found, allowed)?;
            let mut filter = AnswerFilter::new(shown);
            let mut text = String::new();
            let mut show = |piece: String| {
                if !piece.is_empty() {
                    on_piece(&piece);
                    text.push_str(&piece);
                }
            };
            let result = model.generate(&messages, ask.max_new_tokens, cancel, &mut |piece| {
                show(filter.push(piece));
            });
            show(filter.end());
            let too_long = match &result {
                Err(TextError::ContextLengthExceeded(_)) => true,
                // Older GenieX says nothing at all to a prompt past its context.
                Ok(result) => {
                    text.trim().is_empty()
                        && result.finish_reason != FinishReason::Cancelled
                        && result.thinking_chars == 0
                }
                Err(_) => false,
            };
            if too_long && allowed.is_none() {
                allowed = Some(source_tokens / 2);
                continue;
            }
            let result = result?;
            if let Some(why) = result.no_words("max_new_tokens") {
                return Err(TextError::GenerationFailed(why).into());
            }
            return Ok(Answered {
                text,
                cited: filter.cited,
                shown,
                finish: result.finish_reason,
                prompt_tokens: result.prompt_tokens,
                completion_tokens: result.completion_tokens,
                sources,
            });
        }
    }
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
    }

    #[test]
    fn other_brackets_stay() {
        for text in [
            "[Anlage 5] liegt bei",
            "a [b",
            "[",
            "[x] fertig",
            "Zeile\n\nZeile  zwei ",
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
             www.d.example [1](http://e.example)\n[1]: http://f.example",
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
