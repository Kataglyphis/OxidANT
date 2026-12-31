//! A reply as it streams, a local model's for GenAI and the browser alike and an endpoint's in the browser: thinking
//! split off, stop strings and call markup held back, and at its end the answer, its calls and its finish reason.

use crate::answer::{opens_thinking, Answer};
use crate::tools::{forces_call, CallHold};
use crate::{ChatMessage, FinishReason, GenerationOptions, GenerationResult, TextError};

/// One reply's visible text and calls.
pub struct ReplyStream {
    answer: Answer,
    calls: CallHold,
}

impl ReplyStream {
    /// A reply to a prompt nobody here sees, such as an endpoint's.
    pub fn new(options: &GenerationOptions) -> Self {
        Self {
            answer: Answer::new(&options.stop),
            calls: CallHold::new(options),
        }
    }

    /// The reply to `prompt`, which the chat template rendered from `messages`: it starts inside the thinking where the
    /// template left a `<think>` block open at the end. `render` renders other messages with the same tools and options.
    pub fn to_prompt(
        options: &GenerationOptions,
        messages: &[ChatMessage],
        prompt: &str,
        render: impl FnOnce(&[ChatMessage]) -> Result<String, TextError>,
    ) -> Result<Self, TextError> {
        let Self { answer, calls } = Self::new(options);
        // Guidance holds a reply to JSON from its first token, so it is an answer and could never close the block.
        let guided = options.json_schema.is_some() || forces_call(options);
        let inside = !guided && opens_thinking(prompt, messages, render)?;
        Ok(Self {
            answer: answer.starting(inside),
            calls,
        })
    }

    /// Takes the next decoded piece; true once a stop string has ended the reply.
    pub fn push(&mut self, piece: &str, on_text: &mut dyn FnMut(&str)) -> bool {
        let calls = &mut self.calls;
        self.answer
            .push(piece, &mut |shown| calls.show(shown, on_text))
    }

    /// Ends the reply into `result`: `stop` at a stop string or when `ended_by_model` (its last token was an end
    /// token), else `length` unless it was cancelled; calls set `tool_calls`.
    pub fn finish(
        self,
        result: &mut GenerationResult,
        ended_by_model: bool,
        on_text: &mut dyn FnMut(&str),
    ) {
        let Self { answer, mut calls } = self;
        if answer.finish(&mut |shown| calls.show(shown, on_text), result) {
            result.finish_reason = FinishReason::Stop;
        } else if result.finish_reason != FinishReason::Cancelled {
            result.finish_reason = if ended_by_model {
                FinishReason::Stop
            } else {
                FinishReason::Length
            };
        }
        calls.finish(on_text, result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ToolCall, ToolChoice, ToolSpec};

    /// QwQ's template in small: it opens the block whatever `enable_thinking` says.
    fn opening(messages: &[ChatMessage]) -> Result<String, TextError> {
        let turns = messages
            .iter()
            .map(|m| format!("<|{}|>{}\n", m.role, m.content));
        Ok(turns.collect::<String>() + "<|assistant|><think>\n")
    }

    /// The reply `pieces` make to `messages` under `options`, and what a reader saw of it.
    fn answered(
        messages: &[ChatMessage],
        options: &GenerationOptions,
        pieces: &[&str],
    ) -> (String, GenerationResult) {
        let prompt = opening(messages).unwrap();
        let mut reply = ReplyStream::to_prompt(options, messages, &prompt, opening).unwrap();
        let mut shown = String::new();
        let mut result = GenerationResult {
            finish_reason: FinishReason::Length,
            ..GenerationResult::cancelled()
        };
        for piece in pieces {
            if reply.push(piece, &mut |t| shown.push_str(t)) {
                break;
            }
        }
        reply.finish(&mut result, true, &mut |t| shown.push_str(t));
        (shown, result)
    }

    fn reading() -> GenerationOptions {
        GenerationOptions {
            tools: vec![ToolSpec {
                name: "read".into(),
                parameters: "{}".into(),
                ..ToolSpec::default()
            }],
            ..GenerationOptions::default()
        }
    }

    const CALL: &str = r#"<tool_call>{"name":"read","arguments":{}}</tool_call>"#;

    #[test]
    fn a_call_runs_only_once_the_thinking_has_closed() {
        let ask = [ChatMessage::user("Read it.")];
        let (shown, result) = answered(&ask, &reading(), &["I read.</thi", "nk>\n\n", CALL]);
        assert_eq!((shown.as_str(), result.text.as_str()), ("", ""));
        assert_eq!(result.finish_reason, FinishReason::ToolCalls);
        assert_eq!(result.tool_calls[0].name, "read");
        assert_eq!(result.thinking, "I read.");
        // A call the model only thought of runs nothing, as inside a block it opened itself.
        let (shown, result) = answered(&ask, &reading(), &["Maybe ", CALL]);
        assert_eq!((shown.as_str(), result.tool_calls.len()), ("", 0));
        let why = result.no_answer("knob").unwrap();
        assert!(why.contains("it only thought (59 characters"), "{why}");
    }

    #[test]
    fn a_turn_after_a_tools_answer_starts_inside_too() {
        let mut turns = vec![ChatMessage::user("Read it.")];
        turns.push(ChatMessage::assistant_calls(
            String::new(),
            vec![ToolCall {
                id: "c1".into(),
                name: "read".into(),
                arguments: "{}".into(),
            }],
        ));
        for answer in ["7", "the file ends in <think>"] {
            turns.push(ChatMessage::tool_result("c1", answer));
            let (shown, result) = answered(&turns, &reading(), &["Seven", ".</think>", "It is 7."]);
            assert_eq!((shown.as_str(), result.thinking_chars), ("It is 7.", 14));
        }
    }

    /// Guidance allows only the JSON, so nothing in such a reply is thinking.
    #[test]
    fn a_guided_reply_is_an_answer_although_the_template_opened_the_block() {
        let ask = [ChatMessage::user("Pick.")];
        let schema = GenerationOptions {
            json_schema: Some(r#"{"enum":[7]}"#.into()),
            ..GenerationOptions::default()
        };
        let (shown, result) = answered(&ask, &schema, &["7"]);
        assert_eq!((shown.as_str(), result.text.as_str()), ("7", "7"));
        let forced = GenerationOptions {
            tool_choice: ToolChoice::Required,
            ..reading()
        };
        let (_, result) = answered(&ask, &forced, &[r#"{"name":"read","arguments":{}}"#]);
        assert_eq!(result.tool_calls.len(), 1);
        assert_eq!(result.thinking_chars, 0);
    }
}
