//! Every question of a file asked as a user asks it, and each answer graded. It goes through [`Knowledge::ask`], so
//! another way to answer is measured without a change here.

use std::time::Instant;

use kataglyphis_text::CancelToken;

use crate::answer::{Answered, Ask, AskEvent, Turn};
use crate::grade::{holds_all, miss, Graded, Miss, Seen};
use crate::questions::Right;
use crate::{
    Found, Knowledge, KnowledgeError, LocalModel, Measured, Outcome, Question, QuestionKind,
    Ranking,
};

/// A model that fails at so many questions and has answered none is not there at all.
const FAILURES: usize = 3;

/// An answer with what a user saw meanwhile, and when.
struct Reply {
    answered: Answered,
    found: Found,
    sources_millis: u64,
    words_millis: Option<u64>,
    millis: u64,
}

impl Reply {
    fn grade(&self, question: &Question, right: &Right) -> Graded {
        let places = &self.found.places[..self.answered.shown.min(self.found.places.len())];
        let files = places.iter().map(|place| place.file.id);
        let shown = match question.kind {
            // One number stands in many texts; to count, every file has to be there.
            QuestionKind::Count => right.count(files.clone()) >= question.files.len(),
            _ => holds_all(&self.answered.sources, &question.expected()),
        };
        let seen = Seen {
            found: right.place(files).is_some(),
            shown,
        };
        Graded {
            miss: miss(question, &self.answered.text, &seen),
            doubt: self.answered.unsure.as_ref().map(|unsure| unsure.why),
            sources_millis: self.sources_millis,
            words_millis: self.words_millis,
            millis: self.millis,
            prompt_tokens: self.answered.prompt_tokens,
            completion_tokens: self.answered.completion_tokens,
        }
    }
}

impl Knowledge {
    /// Has `model` answer every question and grades what it says. `ask` tells everything but the question. `on_outcome`
    /// also gets what was found and the answer, which is empty when the model failed.
    pub fn measure_answers(
        &self,
        questions: &[Question],
        model: &mut LocalModel<'_>,
        ask: &Ask,
        on_outcome: &mut dyn FnMut(&Question, &Outcome, &Found, &str),
    ) -> Result<Measured, KnowledgeError> {
        let ranking = Ranking::default();
        let mut measured = self.measured(&ranking)?;
        let mut failed = 0;
        for question in questions {
            let is_gradable =
                question.kind == QuestionKind::NoAnswer || !question.expected().is_empty();
            let right = Right::of(&self.reader()?, question)?.filter(|_| is_gradable);
            let Some(right) = right else {
                measured.without_file += 1;
                continue;
            };
            let start = Instant::now();
            let reply = self.reply(question, model, ask);
            // Afterwards, for it would warm the index up for the answer.
            let (mut outcome, found) = self.look_up(question, &right, &ranking)?;
            let (graded, found, text) = match reply {
                Ok(reply) => {
                    let graded = reply.grade(question, &right);
                    (graded, reply.found, reply.answered.text)
                }
                Err(KnowledgeError::Model(e)) => {
                    failed += 1;
                    if failed == FAILURES && measured.outcomes.len() + 1 == failed {
                        return Err(e.into());
                    }
                    (failure(start), found, String::new())
                }
                Err(e) => return Err(e),
            };
            outcome.reply = Some(graded);
            on_outcome(question, &outcome, &found, &text);
            measured.outcomes.push(outcome);
        }
        Ok(measured)
    }

    /// Asks one question, after the one before it if it goes on.
    fn reply(
        &self,
        question: &Question,
        model: &mut LocalModel<'_>,
        ask: &Ask,
    ) -> Result<Reply, KnowledgeError> {
        let before = match (&question.before, &question.before_answer) {
            (None, _) => None,
            (Some(before), Some(answer)) => Some(Turn {
                question: before.clone(),
                answer: answer.clone(),
                earlier: Vec::new(),
            }),
            (Some(before), None) => Some(Turn {
                question: before.clone(),
                answer: self.timed(model, ask, before, None)?.answered.text,
                earlier: Vec::new(),
            }),
        };
        self.timed(model, ask, &question.question, before)
    }

    fn timed(
        &self,
        model: &mut LocalModel<'_>,
        ask: &Ask,
        question: &str,
        before: Option<Turn>,
    ) -> Result<Reply, KnowledgeError> {
        let ask = Ask {
            question: question.into(),
            before,
            ..ask.clone()
        };
        let start = Instant::now();
        let millis = || start.elapsed().as_millis() as u64;
        let (mut sources, mut words, mut seen) = (None, None, Found::default());
        let answered = self.ask(
            model,
            &ask,
            &CancelToken::default(),
            &mut |event| match event {
                AskEvent::Sources(found) => {
                    sources.get_or_insert_with(millis);
                    seen = found.clone();
                }
                AskEvent::Piece(piece) if !piece.trim().is_empty() => {
                    words.get_or_insert_with(millis);
                }
                AskEvent::Piece(_) => {}
            },
        )?;
        let millis = millis();
        // An answer by words alone would mix two ways to search in one number.
        if let Some(why) = seen.words_only.take() {
            return Err(why);
        }
        Ok(Reply {
            answered,
            found: seen,
            sources_millis: sources.unwrap_or(millis),
            words_millis: words,
            millis,
        })
    }
}

/// The grade of a question the model gave no answer to.
fn failure(start: Instant) -> Graded {
    let millis = start.elapsed().as_millis() as u64;
    Graded {
        miss: Some(Miss::NoWords),
        doubt: None,
        sources_millis: millis,
        words_millis: None,
        millis,
        prompt_tokens: 0,
        completion_tokens: 0,
    }
}
