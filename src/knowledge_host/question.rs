//! One question: its sources at once, the steps after them, then the words of a model on this computer.

use std::path::Path;
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::Arc;
use std::thread::Builder;
use std::time::{Duration, Instant};

use kataglyphis_knowledge::{
    Answered, Ask, Found, KnowledgeError, Language, LocalModel, Turn, ANSWER_TIME,
};
use kataglyphis_text::{CancelToken, FinishReason, TextError};

use crate::api::knowledge::{
    KnowledgeEvent, KnowledgeEventKind, KnowledgeFailure, KnowledgeFailureKind, KnowledgeLanguage,
    KnowledgeModel, KnowledgeQuestion,
};
use crate::api::text::{text_endpoint, with_local_model, TextSource};

use super::flat::{self, count, failure, refused};
use super::{guarded, lock, Answer, Host};

/// A user sees sources within three seconds, so the search by words gets two of them when the one by meaning is late.
const MEANING_WAIT: Duration = Duration::from_secs(1);
/// How soon a search sees that nobody waits for it any more.
const LOOK_AGAIN: Duration = Duration::from_millis(50);

/// Gets the events of an answer; `false` when nobody listens any more.
pub(crate) type Listener = Box<dyn Fn(KnowledgeEvent) -> bool + Send + Sync>;

/// A small model on the processor reads half the text in half the time, and had as many of 165 questions right with it.
const ROOM_ON_THE_PROCESSOR: u32 = 2_048;

pub(super) fn ask_of(question: &KnowledgeQuestion, model: &TextSource) -> Ask {
    let defaults = Ask::default();
    let on_the_processor = model.model_dir.is_some() && model.provider == "cpu";
    let room = if on_the_processor {
        ROOM_ON_THE_PROCESSOR
    } else {
        defaults.context_tokens
    };
    Ask {
        question: question.question.clone(),
        before: question.before.as_ref().map(|turn| Turn {
            question: turn.question.clone(),
            answer: turn.answer.clone(),
            earlier: turn.earlier.clone(),
        }),
        language: match question.language {
            KnowledgeLanguage::Auto => Language::Auto,
            KnowledgeLanguage::German => Language::German,
            KnowledgeLanguage::English => Language::English,
        },
        context_tokens: question.context_tokens.unwrap_or(room),
        max_new_tokens: question.max_new_tokens.unwrap_or(defaults.max_new_tokens),
        // From here on, so that the loading of a model is in it.
        until: Instant::now().checked_add(ANSWER_TIME),
    }
}

/// The model `source` names. A server is asked whether it hands questions on, and gets no word of one.
pub(super) fn model(source: &TextSource, wait: Duration) -> Result<KnowledgeModel, KnowledgeError> {
    if let Some(dir) = &source.model_dir {
        let dir = Path::new(dir);
        if !dir.is_dir() {
            let why = "its folder is not there";
            return Err(TextError::ModelLoadFailed(why.into()).into());
        }
        let name = dir.file_name().map(|name| name.to_string_lossy().into());
        return Ok(KnowledgeModel {
            name: name.unwrap_or_default(),
            in_process: true,
        });
    }
    let mut endpoint = text_endpoint(source)?;
    endpoint.timeout = wait;
    let name = endpoint.model.clone().unwrap_or_default();
    LocalModel::server(endpoint)?.check()?;
    Ok(KnowledgeModel {
        name,
        in_process: false,
    })
}

fn sources(found: &Found, preliminary: bool) -> KnowledgeEvent {
    KnowledgeEvent {
        found: Some(flat::found(found.clone(), preliminary)),
        ..flat::event(KnowledgeEventKind::Sources)
    }
}

impl Host {
    /// Ends the question before this one; whoever asked it still gets a `Done`.
    pub(super) fn begin_question(&self) -> CancelToken {
        let mine = CancelToken::for_one_answer();
        std::mem::replace(&mut *lock(&self.question), mine.clone()).cancel();
        mine
    }

    /// Answers on a thread of its own and returns at once.
    pub(super) fn ask(
        self: Arc<Self>,
        question: KnowledgeQuestion,
        model: TextSource,
        listener: Listener,
    ) {
        // Before there is a thread: a stop right after this call has to find the question.
        let cancel = self.begin_question();
        let listener = Arc::new(listener);
        let asker = listener.clone();
        let thread = Builder::new().name("knowledge-ask".into()).spawn(move || {
            let mut emit = |event| {
                // Nobody stops a question whose page is gone, and a reading would stand aside for it.
                if !asker(event) {
                    cancel.cancel();
                }
            };
            let ask = ask_of(&question, &model);
            let last = guarded(|| Ok(self.last_word(&ask, &model, &cancel, &mut emit)));
            emit(last.unwrap_or_else(flat::failed));
        });
        if thread.is_err() {
            listener(flat::failed(refused(KnowledgeFailureKind::Internal)));
        }
    }

    fn last_word(
        &self,
        ask: &Ask,
        model: &TextSource,
        cancel: &CancelToken,
        emit: &mut dyn FnMut(KnowledgeEvent),
    ) -> KnowledgeEvent {
        match self.answer(ask, model, cancel, emit) {
            Ok(answered) => KnowledgeEvent {
                cited: answered.cited,
                shown: count(answered.shown as u64),
                finish_reason: Some(flat::finish(answered.finish)),
                prompt_tokens: Some(count(answered.prompt_tokens as u64)),
                completion_tokens: Some(count(answered.completion_tokens as u64)),
                evidence: answered.evidence.into_iter().map(flat::evidence).collect(),
                unsure: answered.unsure.map(flat::unsure),
                ..flat::event(KnowledgeEventKind::Done)
            },
            Err(failure) => flat::failed(failure),
        }
    }

    fn answer(
        &self,
        ask: &Ask,
        source: &TextSource,
        cancel: &CancelToken,
        emit: &mut dyn FnMut(KnowledgeEvent),
    ) -> Result<Answered, KnowledgeFailure> {
        // From the first step on: a search beside a reading takes twice as long, and so does the loading of a model.
        let _reading_waits = self.knowledge.stand_aside();
        let nobody_waits = || Ok(Answered::without_model(FinishReason::Cancelled));
        let Some(found) = self.search(ask, cancel, emit)? else {
            return nobody_waits();
        };
        let steps = self.knowledge.go_on(ask, &found, cancel, &mut |found| {
            emit(sources(found, false));
        });
        let found = steps.map_err(|e| failure(&e))?;
        if cancel.is_cancelled() {
            return nobody_waits();
        }
        let mut on_piece = |piece: &str| {
            emit(KnowledgeEvent {
                text: Some(piece.into()),
                ..flat::event(KnowledgeEventKind::Piece)
            });
        };
        // No model is loaded, or even looked at, to say nothing or what the index knows.
        if let Some(answered) = found.answer_without_model(ask, &mut on_piece) {
            return Ok(answered);
        }
        let answered = with_local_model(source, cancel, |model| {
            self.knowledge
                .answer(model, ask, &found, cancel, &mut on_piece)
        });
        match answered {
            Ok(Some(Ok(answered))) => Ok(answered),
            Ok(None) => nobody_waits(),
            Ok(Some(Err(e))) | Err(e) => Err(failure(&e)),
        }
    }

    /// Emits the sources of a question, twice when the model for meaning lets it wait; `None` when nobody waits any more.
    fn search(
        &self,
        ask: &Ask,
        cancel: &CancelToken,
        emit: &mut dyn FnMut(KnowledgeEvent),
    ) -> Answer<Option<Found>> {
        let before = ask.before.as_ref().map(|turn| turn.question.clone());
        let mut show = |found: &Found, preliminary| emit(sources(found, preliminary));
        let by_words = || {
            let found = self
                .knowledge
                .find_by_words(&ask.question, before.as_deref());
            found.map_err(|e| failure(&e))
        };
        if self.asked.meaning.is_none() {
            let found = by_words()?;
            show(&found, false);
            return Ok(Some(found));
        }
        let (out, whole) = channel();
        let (knowledge, question, earlier) =
            (self.knowledge.clone(), ask.question.clone(), before.clone());
        let search = std::thread::Builder::new().name("knowledge-find".into());
        // Without a thread the channel is closed, which is the same as a search that fell over.
        let _ = search.spawn(move || {
            let _ = out.send(knowledge.find(&question, earlier.as_deref()));
        });
        let mut wait = MEANING_WAIT;
        let found = loop {
            match whole.recv_timeout(wait) {
                Ok(found) => break found.map_err(|e| failure(&e))?,
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(refused(KnowledgeFailureKind::Internal));
                }
                Err(RecvTimeoutError::Timeout) if cancel.is_cancelled() => return Ok(None),
                Err(RecvTimeoutError::Timeout) if wait == MEANING_WAIT => {
                    show(&by_words()?, true);
                    wait = LOOK_AGAIN;
                }
                Err(RecvTimeoutError::Timeout) => {}
            }
        };
        show(&found, false);
        Ok(Some(found))
    }
}
