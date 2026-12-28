//! The visible answer of a reply as it streams: thinking is split off, and text that may begin a tag or a stop string is held back.

use crate::{stop_scan, ChatMessage, GenerationResult, TextError};

/// The tags a thinking model writes around its reasoning inside the text.
const THINK_TAGS: (&str, &str) = ("<think>", "</think>");

/// Whether the chat template left a `<think>` block open at the end of `prompt`, which it rendered from `messages`;
/// `render` renders others the same way.
pub(crate) fn opens_thinking(
    prompt: &str,
    messages: &[ChatMessage],
    render: impl FnOnce(&[ChatMessage]) -> Result<String, TextError>,
) -> Result<bool, TextError> {
    let open = |text: &str| text.trim_end().ends_with(THINK_TAGS.0);
    let brackets = ['<', '>'];
    if !open(prompt) || !messages.iter().any(|m| m.content.contains(brackets)) {
        return Ok(open(prompt));
    }
    // The tag at the end may be a message's own, or joined from two: without their brackets only the template's is left.
    let untagged: Vec<ChatMessage> = messages
        .iter()
        .map(|m| ChatMessage {
            // Replaced and not removed: a template may treat an empty message apart.
            content: m.content.replace(brackets, "-"),
            ..m.clone()
        })
        .collect();
    render(&untagged).map(|text| open(&text))
}

/// What a piece settles, in the order of the reply.
#[derive(Debug, PartialEq)]
pub(crate) enum Part {
    Answer(String),
    /// Thinking: its characters, a block's tags included, and the text a block holds (empty for a tag).
    Thinking {
        chars: usize,
        text: String,
    },
    /// A closing tag came without its opening one, which an endpoint's prompt may hold or a template may leave to the model:
    /// all answer text before it was thinking.
    EarlierWasThinking,
}

impl Part {
    fn thinking(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| Self::Thinking {
            chars: text.chars().count(),
            text: text.to_string(),
        })
    }

    /// A `<think>` or `</think>` tag: thinking by its characters, with no text of its own.
    fn tag(tag: &str) -> Option<Self> {
        (!tag.is_empty()).then(|| Self::Thinking {
            chars: tag.chars().count(),
            text: String::new(),
        })
    }
}

/// Splits a reply's pieces into answer and thinking; a `<think>` block and its tags are thinking.
#[derive(Debug, Default)]
pub(crate) struct ThinkingSplitter {
    /// The end of the reply so far that may still begin a tag.
    pending: String,
    inside: bool,
    /// The prompt opened the block and only white space came since: a tag here repeats the prompt's.
    may_repeat: bool,
    /// A block has just closed: the white space a model writes after it is not the answer's.
    after_close: bool,
}

impl ThinkingSplitter {
    /// What `piece` settles.
    pub(crate) fn push(&mut self, piece: &str) -> Vec<Part> {
        self.pending.push_str(piece);
        let mut parts = Vec::new();
        loop {
            let start = self.pending.trim_start();
            self.may_repeat &= start.starts_with(THINK_TAGS.0) || THINK_TAGS.0.starts_with(start);
            let tags: &[&str] = if self.inside && !self.may_repeat {
                &[THINK_TAGS.1]
            } else {
                &[THINK_TAGS.0, THINK_TAGS.1]
            };
            let (found, safe) = stop_scan(&self.pending, tags);
            let settled: String = self.pending.drain(..safe).collect();
            parts.extend(self.part(&settled));
            if found.is_none() {
                return parts;
            }
            let closing = self.pending.starts_with(THINK_TAGS.1);
            let tag = if closing { THINK_TAGS.1 } else { THINK_TAGS.0 };
            self.pending.drain(..tag.len());
            if closing && !self.inside {
                parts.push(Part::EarlierWasThinking);
            }
            parts.extend(Part::tag(tag));
            self.inside = !closing;
            self.may_repeat = false;
            self.after_close = closing;
        }
    }

    /// `text` as thinking inside a block, else as answer without the white space that directly follows a closing tag.
    fn part(&mut self, text: &str) -> Option<Part> {
        if self.inside {
            return Part::thinking(text);
        }
        let text = if self.after_close {
            text.trim_start()
        } else {
            text
        };
        if text.is_empty() {
            return None;
        }
        self.after_close = false;
        Some(Part::Answer(text.to_string()))
    }

    /// What was held back when the reply ended: answer text, or thinking when the block never closed.
    pub(crate) fn finish(&mut self) -> Option<Part> {
        let rest = std::mem::take(&mut self.pending);
        self.part(&rest)
    }
}

/// One reply's answer for both backends: `on_text` receives only text that is neither thinking nor the start of a stop string.
pub(crate) struct Answer {
    stops: Vec<String>,
    thinking: ThinkingSplitter,
    thinking_chars: usize,
    thinking_text: String,
    text: String,
    shown: usize,
    stopped: bool,
}

impl Answer {
    /// `stops` is empty for an endpoint, whose server ends the reply at a stop string itself.
    pub(crate) fn new(stops: &[String]) -> Self {
        Self {
            stops: stops.to_vec(),
            thinking: ThinkingSplitter::default(),
            thinking_chars: 0,
            thinking_text: String::new(),
            text: String::new(),
            shown: 0,
            stopped: false,
        }
    }

    /// The same for a reply that starts inside a block when `inside`, as [`opens_thinking`] tells.
    pub(crate) fn starting(mut self, inside: bool) -> Self {
        self.thinking.inside = inside;
        self.thinking.may_repeat = inside;
        self
    }

    /// Takes the next piece of the reply; true once a stop string has ended the answer, and nothing after it counts.
    pub(crate) fn push(&mut self, piece: &str, on_text: &mut dyn FnMut(&str)) -> bool {
        if self.stopped {
            return true;
        }
        let mut parts = self.thinking.push(piece);
        self.hide_before_late_close(&mut parts);
        for part in parts {
            if self.take(part, on_text) {
                break;
            }
        }
        self.stopped
    }

    /// Owner D5 (hub CON288 (b)): this piece's answer before a late close is never shown, unless a stop string in it ends the reply first.
    fn hide_before_late_close(&self, parts: &mut [Part]) {
        let Some(late) = parts
            .iter()
            .rposition(|p| matches!(p, Part::EarlierWasThinking))
        else {
            return;
        };
        let before: String = parts[..late]
            .iter()
            .filter_map(|p| match p {
                Part::Answer(text) => Some(text.as_str()),
                _ => None,
            })
            .collect();
        // Piece by piece, a stop string in that text would have ended the reply before the tag came.
        let stopped_first = stop_scan(&format!("{}{before}", self.text), &self.stops)
            .0
            .is_some();
        if before.is_empty() || stopped_first {
            return;
        }
        for part in &mut parts[..late] {
            if let Part::Answer(text) = part {
                *part = Part::Thinking {
                    chars: text.chars().count(),
                    text: std::mem::take(text),
                };
            }
        }
    }

    /// Takes thinking a server sent apart from the text.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn push_thinking(&mut self, thinking: &str) {
        self.thinking_chars += thinking.chars().count();
        self.thinking_text.push_str(thinking);
    }

    fn take(&mut self, part: Part, on_text: &mut dyn FnMut(&str)) -> bool {
        match part {
            Part::Answer(answer) => return self.show(&answer, on_text),
            Part::Thinking { chars, text } => {
                self.thinking_chars += chars;
                self.thinking_text.push_str(&text);
            }
            // What `on_text` received stays shown: nothing could tell it was thinking before the tag came.
            Part::EarlierWasThinking => {
                self.thinking_chars += self.text.chars().count();
                self.thinking_text.push_str(&self.text);
                self.text.clear();
                self.shown = 0;
            }
        }
        self.stopped
    }

    fn show(&mut self, answer: &str, on_text: &mut dyn FnMut(&str)) -> bool {
        self.text.push_str(answer);
        let (stop_at, safe) = stop_scan(&self.text, &self.stops);
        if safe > self.shown {
            on_text(&self.text[self.shown..safe]);
            self.shown = safe;
        }
        if let Some(at) = stop_at {
            self.text.truncate(at);
            self.stopped = true;
        }
        self.stopped
    }

    /// Ends the reply: shows what was held back and writes the answer and its thinking count into `result`; true when a stop string ended it.
    pub(crate) fn finish(
        mut self,
        on_text: &mut dyn FnMut(&str),
        result: &mut GenerationResult,
    ) -> bool {
        if !self.stopped {
            if let Some(part) = self.thinking.finish() {
                self.take(part, on_text);
            }
        }
        if !self.stopped && self.shown < self.text.len() {
            on_text(&self.text[self.shown..]);
        }
        result.text = self.text;
        result.thinking_chars = self.thinking_chars;
        result.thinking = self.thinking_text;
        self.stopped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FinishReason;

    fn empty_result() -> GenerationResult {
        GenerationResult {
            text: String::new(),
            tokens: Vec::new(),
            finish_reason: FinishReason::Stop,
            prompt_tokens: 0,
            completion_tokens: 0,
            time_to_first_token_ms: 0.0,
            decode_tokens_per_second: 0.0,
            thinking_chars: 0,
            thinking: String::new(),
            tool_calls: Vec::new(),
            server_reason: None,
        }
    }

    /// Runs `pieces` through an answer: what `on_text` received, the answer, the thinking count, and whether a stop string ended it.
    fn replay(pieces: &[&str], stops: &[&str]) -> (Vec<String>, String, usize, bool) {
        replay_from(false, pieces, stops)
    }

    /// [`replay`] of a reply that starts inside a block when `inside`.
    fn replay_from(
        inside: bool,
        pieces: &[&str],
        stops: &[&str],
    ) -> (Vec<String>, String, usize, bool) {
        let stops: Vec<String> = stops.iter().map(ToString::to_string).collect();
        let mut result = empty_result();
        let mut shown = Vec::new();
        let mut on_text = |text: &str| shown.push(text.to_string());
        let mut answer = Answer::new(&stops).starting(inside);
        for piece in pieces {
            if answer.push(piece, &mut on_text) {
                break;
            }
        }
        let stopped = answer.finish(&mut on_text, &mut result);
        (shown, result.text, result.thinking_chars, stopped)
    }

    #[test]
    fn a_think_block_is_counted_and_left_out_of_the_answer() {
        let (shown, text, thinking, _) =
            replay(&["<think>", "hm, cats", "</think>", "Twice."], &[]);
        assert_eq!(shown, ["Twice."]);
        assert_eq!(text, "Twice.");
        assert_eq!(thinking, "<think>hm, cats</think>".chars().count());
        // One piece may hold the whole block, text before it and text after it.
        let (shown, text, thinking, _) = replay(&["A <think>x</think>B"], &[]);
        assert_eq!((shown.concat().as_str(), text.as_str()), ("A B", "A B"));
        assert_eq!(thinking, "<think>x</think>".len());
    }

    #[test]
    fn a_tag_split_over_two_pieces_is_held_back_until_it_is_decided() {
        let (shown, text, thinking, _) = replay(&["Hi <th", "ink>secret</thi", "nk> there"], &[]);
        assert_eq!(shown, ["Hi ", "there"]);
        assert_eq!(text, "Hi there");
        assert_eq!(thinking, "<think>secret</think>".len());
    }

    #[test]
    fn a_closing_tag_alone_makes_everything_before_it_thinking() {
        // Qwen3's template opens the block in the prompt on some servers, so the reply holds only the end of it.
        let (shown, text, thinking, _) = replay(
            &["Okay, the user", " asks.\n", "</think>", "\n\n", "Twice."],
            &[],
        );
        assert_eq!(shown, ["Okay, the user", " asks.\n", "Twice."]);
        assert_eq!(text, "Twice.");
        assert_eq!(thinking, "Okay, the user asks.\n</think>".len());
        // In one piece the earlier text is never shown (owner D5), unless a stop string in it ends the reply first.
        let (shown, text, thinking, stopped) = replay(&["hm</think>\n\nTwice."], &["END"]);
        assert_eq!(shown, ["Twice."]);
        assert_eq!((text.as_str(), thinking, stopped), ("Twice.", 10, false));
        let (shown, text, thinking, stopped) = replay(&["one END two</think>three"], &["END"]);
        assert_eq!((shown.concat().as_str(), text.as_str()), ("one ", "one "));
        assert_eq!((thinking, stopped), (0, true));
    }

    /// The late closes the splitter counts over `pieces`.
    fn late_closes(pieces: &[&str]) -> usize {
        let mut splitter = ThinkingSplitter::default();
        pieces
            .iter()
            .flat_map(|piece| splitter.push(piece))
            .filter(|part| matches!(part, Part::EarlierWasThinking))
            .count()
    }

    /// The hub's think split (owner D5, hub CON288 (b)): shown, answer, thinking and late closes; final is the lab's.
    #[test]
    fn every_think_split_case_shows_and_answers_as_the_hub_says() {
        let doc: serde_json::Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../third_party/ANTfrastructure/shared/contracts/think-split.json"
        )))
        .unwrap();
        let cases = doc["cases"].as_array().unwrap();
        assert!(cases.len() >= 11, "the file shrank: {}", cases.len());
        for case in cases {
            let name = case["name"].as_str().unwrap();
            let pieces: Vec<&str> = case["pieces"]
                .as_array()
                .unwrap()
                .iter()
                .map(|piece| piece.as_str().unwrap())
                .collect();
            let (shown, text, thinking, _) = replay(&pieces, &[]);
            let expect = &case["expect"];
            assert_eq!(
                shown.concat(),
                expect["shown"].as_str().unwrap(),
                "{name}: shown"
            );
            assert_eq!(text, expect["answer"].as_str().unwrap(), "{name}: answer");
            assert_eq!(
                thinking as u64,
                expect["thinking"].as_u64().unwrap(),
                "{name}: thinking"
            );
            assert_eq!(
                late_closes(&pieces) as u64,
                expect["late_closes"].as_u64().unwrap(),
                "{name}: late closes"
            );
        }
    }

    #[test]
    fn a_reply_that_starts_inside_a_block_shows_nothing_until_the_block_closes() {
        let (shown, text, thinking, _) = replay_from(
            true,
            &["Okay, END", " asks.\n</thi", "nk>\n", "\nTwi", "ce."],
            &["END"],
        );
        assert_eq!(shown, ["Twi", "ce."]);
        assert_eq!(text, "Twice.");
        // The opening tag stands in the prompt, so the model did not write it and it does not count.
        assert_eq!(thinking, "Okay, END asks.\n</think>".len());
        // Closed at once: the model wrote the tag alone.
        let (shown, _, thinking, _) = replay_from(true, &["</think>", "\n\nTwice."], &[]);
        assert_eq!((shown.concat().as_str(), thinking), ("Twice.", 8));
    }

    #[test]
    fn a_reply_that_starts_inside_a_block_and_never_closes_it_has_no_answer() {
        let (shown, text, thinking, _) = replay_from(true, &["the log says", " </thi"], &[]);
        assert!(shown.is_empty() && text.is_empty(), "{shown:?} {text:?}");
        assert_eq!(thinking, "the log says </thi".len());
        let (_, text, thinking, _) = replay_from(true, &[], &[]);
        assert_eq!((text.as_str(), thinking), ("", 0), "no reply, no thinking");
    }

    #[test]
    fn a_reply_that_starts_inside_reads_as_one_that_opens_the_block_itself() {
        for reply in [
            "",
            "never closed </thi",
            "hm \u{e9}t\u{e9}</think>\n\nTwice.",
            "<think>again</think>Twice END or so",
            "one</think>two<think>three</think>four",
            "one</think>two</think>three",
        ] {
            let opened = replay(&[&format!("<think>{reply}")], &["END"]);
            let cut: Vec<String> = reply.chars().map(String::from).collect();
            let cut: Vec<&str> = cut.iter().map(String::as_str).collect();
            for pieces in [&[reply][..], &cut[..]] {
                let (_, text, thinking, stopped) = replay_from(true, pieces, &["END"]);
                assert_eq!(
                    (text, thinking + "<think>".len(), stopped),
                    (opened.1.clone(), opened.2, opened.3),
                    "{reply}"
                );
            }
        }
    }

    /// Whether `template` leaves a block open over user messages of `contents`, and how often it was rendered again.
    fn opens(contents: &[&str], template: impl Fn(&[ChatMessage]) -> String) -> (bool, usize) {
        let messages: Vec<ChatMessage> = contents.iter().copied().map(ChatMessage::user).collect();
        let mut again = 0;
        let open = opens_thinking(&template(&messages), &messages, |others| {
            again += 1;
            Ok(template(others))
        });
        (open.unwrap(), again)
    }

    /// Each message on a line of its own, then `end`.
    fn lines(end: &'static str) -> impl Fn(&[ChatMessage]) -> String {
        move |messages| {
            let lines = messages.iter().map(|m| format!("{}\n", m.content));
            lines.collect::<String>() + end
        }
    }

    #[test]
    fn a_template_opens_the_block_only_when_its_prompt_ends_in_the_tag() {
        for (end, open) in [
            ("<bot><think>", true),
            ("<bot><think>\n", true),
            ("<bot><think> \n\n", true),
            ("<bot>", false),
            ("", false),
            // Qwen3 with enable_thinking false, and a template that starts the thinking itself.
            ("<bot><think>\n\n</think>\n\n", false),
            ("<bot><think>\nOkay", false),
        ] {
            assert_eq!(opens(&["Hi"], lines(end)), (open, 0), "{end:?}");
        }
    }

    #[test]
    fn a_messages_own_tag_opens_no_block_and_hides_none_of_the_templates() {
        for contents in [
            &["What is <think>"][..],
            &["<think>\n"],
            &["<think>", "<think>"],
            // Taking the inner tag out must not leave a new one.
            &["<thi<think>nk><think>"],
            &["<<think>>", "a<think>"],
        ] {
            assert!(!opens(contents, lines("")).0, "{contents:?}");
            assert!(!opens(contents, lines("<bot>")).0, "{contents:?}");
            assert!(opens(contents, lines("<bot><think>\n")).0, "{contents:?}");
        }
        // A template may join messages, or its own text and one, into a tag that no message holds.
        let joined = |messages: &[ChatMessage]| -> String {
            messages.iter().map(|m| m.content.as_str()).collect()
        };
        assert_eq!(opens(&["<thi", "nk>"], joined), (false, 1));
        assert_eq!(
            opens(&["think>"], |m| format!("<{}", m[0].content)),
            (false, 1)
        );
        assert_eq!(
            opens(&["<think"], |m| format!("{}>", m[0].content)),
            (false, 1)
        );
        // A template that opens the block only for a message that says something.
        let said = |messages: &[ChatMessage]| {
            let empty = messages[0].content.is_empty();
            if empty { "" } else { "<think>" }.to_string()
        };
        assert_eq!(opens(&["<>"], said), (true, 1));
        // A template that leaves the last message out still ends in the one before it.
        let skips = |messages: &[ChatMessage]| messages[0].content.clone();
        assert_eq!(opens(&["<think>", "Hi"], skips), (false, 1));
    }

    #[test]
    fn a_template_that_fails_the_second_time_is_an_error() {
        let failed = || TextError::ChatTemplateFailed("broken".into());
        let messages = [ChatMessage::user("<think>")];
        let refused = opens_thinking("<think>", &messages, |_| Err(failed()));
        assert_eq!(refused, Err(failed()));
    }

    #[test]
    fn white_space_after_a_closing_tag_is_dropped_also_piece_by_piece() {
        let (shown, text, thinking, _) = replay(
            &["<think>x</think>", "\n", "\n ", "Twice.\n", " Or so."],
            &[],
        );
        assert_eq!(shown, ["Twice.\n", " Or so."]);
        assert_eq!(text, "Twice.\n Or so.");
        // The dropped white space is neither answer nor thinking.
        assert_eq!(thinking, "<think>x</think>".len());
        let (shown, text, _, _) = replay(&["<think>x</think>\n\n"], &[]);
        assert!(shown.is_empty() && text.is_empty(), "{shown:?} {text:?}");
        // White space anywhere else is the model's own.
        let (_, text, _, _) = replay(&["\n A\n\nB "], &[]);
        assert_eq!(text, "\n A\n\nB ");
    }

    #[test]
    fn text_that_only_begins_like_a_tag_is_answer_once_it_is_decided() {
        let (shown, text, thinking, _) = replay(&["a <", "b and <thin", " air", " <"], &[]);
        assert_eq!(shown, ["a ", "<b and ", "<thin air", " ", "<"]);
        assert_eq!(text, "a <b and <thin air <");
        assert_eq!(thinking, 0);
    }

    #[test]
    fn an_unclosed_think_block_leaves_an_empty_answer_and_a_thinking_count() {
        let (shown, text, thinking, _) =
            replay(&["<think>", "the log says \u{e9}t\u{e9}", " </thi"], &[]);
        assert!(shown.is_empty(), "{shown:?}");
        assert_eq!(text, "");
        assert_eq!(
            thinking,
            "<think>the log says \u{e9}t\u{e9} </thi".chars().count()
        );
    }

    #[test]
    fn a_stop_string_ends_the_answer_and_is_not_looked_for_in_thinking() {
        let (shown, text, thinking, stopped) =
            replay(&["<think>END</think>", "one E", "ND two"], &["END"]);
        assert_eq!(shown, ["one "]);
        assert_eq!(text, "one ");
        assert_eq!(thinking, "<think>END</think>".len());
        assert!(stopped);
        // A held-back start of a stop string is shown when the reply ends without the rest.
        let (shown, text, _, stopped) = replay(&["one E"], &["END"]);
        assert_eq!((shown.concat().as_str(), text.as_str()), ("one E", "one E"));
        assert!(!stopped);
    }

    #[test]
    fn a_stop_string_that_ends_in_a_held_back_tag_start_still_ends_the_answer() {
        let (shown, text, _, stopped) = replay(&["yes a<"], &["a<"]);
        assert_eq!((shown.concat().as_str(), text.as_str()), ("yes ", "yes "));
        assert!(stopped);
    }

    #[test]
    fn a_reply_cut_into_single_characters_gives_the_answer_of_the_whole_reply() {
        for reply in [
            "",
            "plain words",
            "<think>hm \u{e9}t\u{e9}</think>\n\nTwice.",
            "a < b <thin air <think>x</think> c </think> d<",
            "<think>never closed </thi",
            "<<think>><</think>>",
            "<think>one</think>two<think>three</think>four END five",
            "hm, cats</think>\n\nTwice.",
            "<think>a</think> \n b </think>\n c END d",
            "one END two</think>three",
        ] {
            let whole = replay(&[reply], &["END"]);
            let cut: Vec<String> = reply.chars().map(String::from).collect();
            let cut: Vec<&str> = cut.iter().map(String::as_str).collect();
            let (shown, text, thinking, stopped) = replay(&cut, &["END"]);
            // Only a closing tag without its opening one leaves more shown than the answer holds.
            assert!(shown.concat().ends_with(&text), "{reply}");
            assert!(whole.0.concat().ends_with(&whole.1), "{reply}");
            assert_eq!(
                (text, thinking, stopped),
                (whole.1, whole.2, whole.3),
                "{reply}"
            );
        }
    }

    #[test]
    fn thinking_a_server_sends_apart_is_counted_and_never_shown() {
        let stops: Vec<String> = Vec::new();
        let mut result = empty_result();
        let mut shown = String::new();
        let mut answer = Answer::new(&stops);
        answer.push_thinking("hm, \u{e9}t\u{e9}");
        answer.push("Twice.", &mut |text| shown.push_str(text));
        answer.finish(&mut |text| shown.push_str(text), &mut result);
        assert_eq!((shown.as_str(), result.text.as_str()), ("Twice.", "Twice."));
        assert_eq!(result.thinking_chars, 7);
    }

    /// The thinking text of a reply, read in full; `replay` gives the count.
    fn reasoning(pieces: &[&str]) -> String {
        reasoning_from(false, pieces)
    }

    /// [`reasoning`] of a reply that starts inside a block when `inside`.
    fn reasoning_from(inside: bool, pieces: &[&str]) -> String {
        let mut result = empty_result();
        let mut on_text = |_: &str| {};
        let mut answer = Answer::new(&[]).starting(inside);
        for piece in pieces {
            if answer.push(piece, &mut on_text) {
                break;
            }
        }
        answer.finish(&mut on_text, &mut result);
        result.thinking
    }

    #[test]
    fn a_think_block_is_kept_as_thinking_text_without_its_tags() {
        assert_eq!(reasoning(&["<think>plan it</think>", " Paris"]), "plan it");
    }

    /// A model may repeat the tag its template wrote; only that first one is a tag, as in a block it opens itself.
    #[test]
    fn an_opening_tag_repeated_at_the_start_is_no_thinking_text() {
        for (reply, thinking) in [
            ("<think>again</think>Twice", "again"),
            ("\n <think>again</think>Twice", "\n again"),
            ("<think><think>again</think>Twice", "<think>again"),
            ("so <think>again</think>Twice", "so <think>again"),
            ("<b> <think>again</think>Twice", "<b> <think>again"),
            ("one</think>two<think>three</think>four", "onethree"),
            ("</think><think>three</think>four", "three"),
            ("<thi", "<thi"),
        ] {
            let cut: Vec<String> = reply.chars().map(String::from).collect();
            let cut: Vec<&str> = cut.iter().map(String::as_str).collect();
            for pieces in [&[reply][..], &cut[..]] {
                assert_eq!(reasoning_from(true, pieces), thinking, "{reply}");
            }
        }
    }

    #[test]
    fn answer_text_before_a_late_close_is_thinking_text_too() {
        assert_eq!(reasoning(&["I count.</think>", "Paris"]), "I count.");
    }

    #[test]
    fn reasoning_a_server_sends_apart_is_thinking_text() {
        let mut result = empty_result();
        let mut shown = Vec::new();
        let mut on_text = |text: &str| shown.push(text.to_string());
        let mut answer = Answer::new(&[]);
        answer.push_thinking("deep ");
        answer.push("ok", &mut on_text);
        answer.push_thinking("thought");
        answer.finish(&mut on_text, &mut result);
        assert_eq!(
            (result.thinking.as_str(), result.text.as_str()),
            ("deep thought", "ok")
        );
        assert_eq!(result.thinking_chars, "deep thought".chars().count());
    }
}
