//! A reply as it streams, a local model's for GenAI and the browser alike and an endpoint's in the browser: thinking
//! split off, stop strings and call markup held back, and at its end the answer, its calls and its finish reason.

use crate::answer::Answer;
use crate::tools::CallHold;
use crate::{FinishReason, GenerationOptions, GenerationResult};

/// One reply's visible text and calls.
pub struct ReplyStream {
    answer: Answer,
    calls: CallHold,
}

impl ReplyStream {
    pub fn new(options: &GenerationOptions) -> Self {
        Self {
            answer: Answer::new(&options.stop),
            calls: CallHold::new(options),
        }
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
