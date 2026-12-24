//! `/ask` and `/summary`: a language model answers from the visit log, never from the picture; see `docs/observant.md`.
//! `/ask` runs the family's agent loop (`kataglyphis_text::agent`) over the read tools of [`crate::ask_tools`].

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError, Weak};
use std::time::{Duration, Instant};

use anyhow::Context as _;
use bytes::Bytes;
use http_body_util::BodyExt as _;
use hyper::body::Incoming;
use hyper::header::{self, HeaderValue};
use hyper::{Method, Request, Response, StatusCode};
use jiff::civil::{Date, DateTime};
use jiff::tz::{Offset, TimeZone};
use jiff::{Timestamp, ToSpan, Zoned};
use kataglyphis_text::agent::{
    Agent, AgentControl, AgentEvent, AgentFinish, AgentOptions, Progress, SystemClock,
};
use kataglyphis_text::endpoint::EndpointChoice;
use kataglyphis_text::{
    CancelToken, ChatMessage, FinishReason, GenerationOptions, GenerationResult, TextBackend,
    TextError,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::ask_tools::{settings_act, Act, AskTools};
use crate::config::Config;
use crate::status::{Status, Stay};
use crate::web::{full, plain, Body};

/// `POST {"question": "..."}`: the model's answer and the facts it was given.
pub const ASK_PATH: &str = "/ask";
/// `POST {"run_id", "call_id", "approve", "reason"?}`: the user's answer to an act `/ask` waits for.
pub const ASK_APPROVE_PATH: &str = "/ask/approve";
/// `GET` one day's figures; `POST` adds the model's words about them.
pub const SUMMARY_PATH: &str = "/summary";

const BODY_LIMIT: usize = 4096;
/// What a client puts in `Accept` to get `/ask`'s answer as it is decoded, one JSON object per line.
const NDJSON: &str = "application/x-ndjson";
/// Lines waiting for a slow client before the model waits for it.
const STREAM_BUFFER: usize = 64;
const QUESTION_LIMIT: usize = 1000;
/// Days of figures `/ask` hands the model, today included.
const ASK_DAYS: u64 = 7;
/// Model turns of one question: tool reads, then the answer.
const ASK_STEPS: u32 = 4;
const LONGEST_OFFSET_MIN: i32 = 14 * 60;
/// The default of `llm_timeout_s`.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(300);

const SYSTEM: &str = "You answer questions about a camera's visit log. Use only these facts, and say so when they do not answer the question.";
const ASK_SYSTEM: &str = "You answer questions about a camera's visit log. The facts below are only a summary: for anything they do not state, call a tool. Never guess; say so when neither the facts nor the tools answer the question. To change the camera's rotation, score, name or classes, call set_observant_settings; the user approves it first.";
const SUMMARISE: &str = "Summarise this day's visits in at most two sentences.";

type Opener = Box<dyn Fn() -> Result<Box<dyn TextBackend + Send>, TextError> + Send + Sync>;

/// Which backend answered; the reply names it (owner decision, 2026-11-30).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    Local,
    Endpoint,
}

impl Source {
    fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Endpoint => "endpoint",
        }
    }
}

/// One backend: opened at its first question, then kept.
struct Slot {
    open: Opener,
    model: Option<Box<dyn TextBackend + Send>>,
    /// What the reply calls it: the model directory's name, or the endpoint's model or backend.
    name: Option<String>,
}

impl Slot {
    fn new(name: Option<String>, open: Opener) -> Self {
        Self {
            open,
            model: None,
            name,
        }
    }

    fn opened(&mut self) -> Result<&mut Box<dyn TextBackend + Send>, TextError> {
        if self.model.is_none() {
            self.model = Some((self.open)()?);
        }
        Ok(self.model.as_mut().expect("opened above"))
    }
}

/// The configured backends, tried local first, the endpoint second (owner decision, 2026-11-30).
#[derive(Default)]
struct Backends {
    local: Option<Slot>,
    endpoint: Option<Slot>,
}

/// What one run's generations reported, for its reply.
#[derive(Debug, Default)]
struct Report {
    source: Option<Source>,
    model: Option<String>,
    last: Option<GenerationResult>,
    completion_tokens: usize,
    thinking_chars: usize,
    error: Option<TextError>,
    /// The local model failed once in this run, so the endpoint answers the rest.
    local_failed: bool,
    /// A model loaded and began; a refusal before keeps its status in a stream.
    started: bool,
}

impl Report {
    fn answered_by(&self) -> Value {
        json!({ "answered_by": self.source.map(Source::as_str), "model": self.model })
    }
}

/// The backends as one model: the local one, or the endpoint when the local one cannot answer.
struct Answering<'a> {
    backends: &'a mut Backends,
    report: &'a mut Report,
    on_start: &'a mut dyn FnMut(),
}

impl TextBackend for Answering<'_> {
    fn generate(
        &mut self,
        messages: &[ChatMessage],
        options: &GenerationOptions,
        cancel: &CancelToken,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<GenerationResult, TextError> {
        let result = self.first_that_answers(messages, options, cancel, on_text);
        match &result {
            Ok(done) => {
                self.report.completion_tokens += done.completion_tokens;
                self.report.thinking_chars += done.thinking_chars;
                self.report.last = Some(done.clone());
            }
            Err(err) => self.report.error = Some(err.clone()),
        }
        result
    }
}

impl Answering<'_> {
    fn first_that_answers(
        &mut self,
        messages: &[ChatMessage],
        options: &GenerationOptions,
        cancel: &CancelToken,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<GenerationResult, TextError> {
        let has_endpoint = self.backends.endpoint.is_some();
        for source in [Source::Local, Source::Endpoint] {
            let slot = match source {
                Source::Local if self.report.local_failed => continue,
                Source::Local => self.backends.local.as_mut(),
                Source::Endpoint => self.backends.endpoint.as_mut(),
            };
            let Some(slot) = slot else { continue };
            let falls_back = source == Source::Local && has_endpoint;
            let model = match slot.opened() {
                Ok(model) => model,
                Err(err) if falls_back => {
                    log::warn!("the local model did not load, so the endpoint answers: {err}");
                    self.report.local_failed = true;
                    continue;
                }
                Err(err) => return Err(err),
            };
            // A client that left while the model loaded gets no answer decoded for nobody.
            if cancel.is_cancelled() {
                return Ok(unanswered());
            }
            if !self.report.started {
                self.report.started = true;
                (self.on_start)();
            }
            let mut spoke = false;
            let result = model.generate(messages, options, cancel, &mut |piece| {
                spoke = true;
                on_text(piece);
            });
            match result {
                // Words already shown cannot be taken back, so only a silent failure moves on.
                Err(err) if falls_back && !spoke => {
                    log::warn!("the local model failed, so the endpoint answers: {err}");
                    self.report.local_failed = true;
                }
                Ok(done) => {
                    self.report.source = Some(source);
                    self.report.model.clone_from(&slot.name);
                    return Ok(done);
                }
                Err(err) => return Err(err),
            }
        }
        Err(TextError::ModelLoadFailed(
            "neither the local model nor the endpoint answered".into(),
        ))
    }
}

/// A cancelled generation that never began.
fn unanswered() -> GenerationResult {
    GenerationResult {
        text: String::new(),
        tokens: Vec::new(),
        finish_reason: FinishReason::Cancelled,
        prompt_tokens: 0,
        completion_tokens: 0,
        time_to_first_token_ms: 0.0,
        decode_tokens_per_second: 0.0,
        thinking_chars: 0,
        thinking: String::new(),
        tool_calls: Vec::new(),
    }
}

/// One question's loop; kept between `/ask` and `/ask/approve` while an act waits.
struct AskRun {
    id: String,
    agent: Agent,
    control: AgentControl,
    tools: AskTools,
    clock: SystemClock,
    report: Report,
    /// Each call the model made, with its outcome once it ran.
    calls: Vec<Value>,
    facts: String,
}

impl AskRun {
    fn note(calls: &mut Vec<Value>, event: &AgentEvent) {
        match event {
            AgentEvent::ToolCall {
                call_id,
                name,
                arguments_json,
                needs_approval,
            } => calls.push(json!({"call_id": call_id, "name": name,
                "arguments": as_json(arguments_json), "needs_approval": needs_approval})),
            AgentEvent::ToolResult {
                call_id, ok, error, ..
            } => {
                if let Some(call) = calls.iter_mut().find(|c| c["call_id"] == *call_id) {
                    call["ok"] = json!(ok);
                    call["error"] = json!(error);
                }
            }
            _ => {}
        }
    }

    fn steps(&self) -> usize {
        self.agent
            .trace()
            .iter()
            .filter(|t| matches!(t.event, AgentEvent::Step { .. }))
            .count()
    }

    /// The finished run's reply object, or why it has no answer.
    fn answer(&self) -> Result<Value, Refusal> {
        let finish = match self.agent.trace().last().map(|t| &t.event) {
            Some(AgentEvent::Done { finish }) => *finish,
            Some(AgentEvent::Failed { message, .. }) => {
                let err = self.report.error.clone();
                return Err(Refusal::Text(
                    err.unwrap_or_else(|| TextError::GenerationFailed(message.clone())),
                ));
            }
            _ => AgentFinish::Cancelled,
        };
        if finish == AgentFinish::Cancelled {
            return Err(Refusal::Cancelled);
        }
        let last = self.report.last.clone().unwrap_or_else(unanswered);
        if last.text.trim().is_empty() {
            // llm_timeout_s is a 504 whichever timer fired first: the endpoint's request, the turn's or the run's.
            if self.agent.ran_out_of_time() {
                return Err(Refusal::TimedOut);
            }
            let why = if finish == AgentFinish::Budget {
                Some(format!(
                    "the model gave no answer before its budget ended ({} turns, {} tool calls)",
                    self.steps(),
                    self.calls.len()
                ))
            } else {
                no_words_text(&last)
            };
            if let Some(why) = why {
                return Err(Refusal::NoAnswer(why));
            }
        }
        let mut reply = self.report.answered_by();
        let figures = json!({
            "answer": last.text,
            "facts": self.facts,
            "steps": self.steps(),
            "tool_calls": self.calls,
            "finish_reason": finish.as_str(),
            "prompt_tokens": last.prompt_tokens,
            "completion_tokens": self.report.completion_tokens,
            "thinking_chars": self.report.thinking_chars,
            "time_to_first_token_ms": last.time_to_first_token_ms,
            "decode_tokens_per_second": last.decode_tokens_per_second,
        });
        merge(&mut reply, figures);
        Ok(reply)
    }

    /// What the client needs to answer the act `call_id` waits for.
    fn waiting(&self, call_id: &str) -> Value {
        let call = self.calls.iter().find(|c| c["call_id"] == call_id);
        let approval = json!({"run_id": self.id, "call_id": call_id,
            "name": call.map(|c| c["name"].clone()), "arguments": call.map(|c| c["arguments"].clone())});
        json!({"approval_needed": approval, "facts": self.facts, "tool_calls": self.calls})
    }
}

fn merge(into: &mut Value, from: Value) {
    if let (Value::Object(into), Value::Object(from)) = (into, from) {
        into.extend(from);
    }
}

/// A model's arguments as JSON, or the text it wrote when that is none.
fn as_json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| json!(text))
}

/// Where a run stopped: at its end, or at an act it waits for.
enum Stop {
    Done,
    Waiting(String),
}

/// A finished drive as the client sees it.
enum Concluded {
    Answer(Value),
    Waiting(Value),
    Refused(Refusal),
}

/// The configured language model: opened at the first question, then kept, one answer at a time.
pub struct Assistant {
    backends: Mutex<Backends>,
    max_new_tokens: u32,
    timeout: Duration,
    /// How long an in-process model may rest before it is unloaded; `None` keeps it (an endpoint, or 0).
    idle_unload: Option<Duration>,
    /// When the last answer ended.
    last_used: Mutex<Instant>,
    /// The acts `/ask` offers; each waits for `/ask/approve`.
    acts: Vec<Act>,
    /// The one run that waits for an approval; a new question replaces it.
    parked: Mutex<Option<AskRun>>,
    runs: AtomicU64,
}

/// Why no answer came; each one reaches the client with its own status.
#[derive(Debug)]
enum Refusal {
    Busy,
    TimedOut,
    /// The client left before the model was asked.
    Cancelled,
    /// The run ended without words.
    NoAnswer(String),
    Text(TextError),
}

/// Cancels a running answer when the client leaves or the time runs out, which drops the request's future.
struct CancelOnDrop(CancelToken);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

/// [`CancelOnDrop`] for a run; disarmed when the run is parked to wait for an approval.
struct StopOnDrop(Option<AgentControl>);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        if let Some(control) = self.0.take() {
            control.cancel();
        }
    }
}

#[cfg(any(target_os = "linux", windows))]
fn local_backend(
    dir: &std::path::Path,
    provider: &str,
    threads: u32,
) -> Result<Box<dyn TextBackend + Send>, TextError> {
    use kataglyphis_text::genai::{GenaiGenerator, Provider};
    let provider: Provider = provider.parse()?;
    let threads = (threads > 0).then_some(threads);
    #[cfg(target_os = "linux")]
    kataglyphis_text::genai::set_plugin_registrar(kataglyphis_inference::ort_plugin::register);
    Ok(Box::new(GenaiGenerator::load_with(dir, provider, threads)?))
}

#[cfg(not(any(target_os = "linux", windows)))]
fn local_backend(
    _: &std::path::Path,
    _: &str,
    _: u32,
) -> Result<Box<dyn TextBackend + Send>, TextError> {
    Err(TextError::LibraryUnavailable(
        "the chain's ONNX Runtime GenAI exists for Linux and Windows only; use an endpoint".into(),
    ))
}

impl Assistant {
    /// `None` when the config names no language model, which leaves `/ask` answering 503.
    pub fn from_config(config: &Config) -> Option<Self> {
        if !config.names_a_language_model() {
            return None;
        }
        let model_dir: Option<PathBuf> = config.llm_model_dir.clone();
        let (provider, threads) = (config.llm_provider.clone(), config.llm_threads);
        let limit = Duration::from_secs(u64::from(config.llm_timeout_s));
        let local = model_dir.clone().map(|dir| {
            let name = dir.file_name().map(|n| n.to_string_lossy().into_owned());
            let open: Opener = Box::new(move || local_backend(&dir, &provider, threads));
            Slot::new(name, open)
        });
        let choice = EndpointChoice {
            base_url: config.llm_base_url.clone(),
            backend: config.llm_backend.clone(),
            registry: None,
            model: config.llm_model.clone(),
        };
        let endpoint = (choice.base_url.is_some() || choice.backend.is_some()).then(|| {
            let name = choice.model.clone().or_else(|| choice.backend.clone());
            let open: Opener = Box::new(move || {
                let mut endpoint = choice.resolve()?;
                endpoint.timeout = limit;
                Ok(Box::new(endpoint))
            });
            Slot::new(name, open)
        });
        let mut assistant = Self::with_backends(local, endpoint, config.llm_max_new_tokens);
        // An endpoint holds no memory here; only a model in this process is worth unloading (owner decision).
        assistant.idle_unload = (model_dir.is_some() && config.llm_idle_unload_s > 0)
            .then(|| Duration::from_secs(u64::from(config.llm_idle_unload_s)));
        assistant.timeout = limit;
        Some(assistant)
    }

    fn with_backends(local: Option<Slot>, endpoint: Option<Slot>, max_new_tokens: u32) -> Self {
        Self {
            backends: Mutex::new(Backends { local, endpoint }),
            max_new_tokens,
            timeout: ANSWER_TIMEOUT,
            idle_unload: None,
            last_used: Mutex::new(Instant::now()),
            acts: vec![settings_act()],
            parked: Mutex::new(None),
            runs: AtomicU64::new(0),
        }
    }

    /// Drops an in-process model that rested longer than `idle_unload`; a running answer holds the lock and keeps it.
    pub(crate) fn unload_if_idle(&self, now: Instant) -> bool {
        let Some(idle) = self.idle_unload else {
            return false;
        };
        let last = *self
            .last_used
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let rested = now.saturating_duration_since(last);
        if rested < idle {
            return false;
        }
        let Ok(mut backends) = self.backends.try_lock() else {
            return false;
        };
        if backends
            .local
            .as_mut()
            .and_then(|s| s.model.take())
            .is_none()
        {
            return false;
        }
        log::info!(
            "unloaded the language model after {} s without a question",
            rested.as_secs()
        );
        true
    }

    /// The backends for one answer: a second question while one is running is refused, not queued.
    fn lock(&self) -> Result<MutexGuard<'_, Backends>, Refusal> {
        match self.backends.try_lock() {
            Ok(backends) => Ok(backends),
            // A panic in an earlier answer must not read as busy for the rest of the service's life.
            Err(TryLockError::Poisoned(poisoned)) => Ok(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => Err(Refusal::Busy),
        }
    }

    fn touch(&self) {
        *self
            .last_used
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Instant::now();
    }

    /// One generation without tools, on a blocking thread: `/summary`'s words and who said them.
    fn run(
        &self,
        messages: &[ChatMessage],
        cancel: &CancelToken,
    ) -> Result<(GenerationResult, Report), Refusal> {
        let mut backends = self.lock()?;
        let options = GenerationOptions {
            max_new_tokens: self.max_new_tokens,
            ..GenerationOptions::default()
        };
        let mut report = Report::default();
        let answered = Answering {
            backends: &mut backends,
            report: &mut report,
            on_start: &mut || {},
        }
        .generate(messages, &options, cancel, &mut |_| {});
        self.touch();
        let answered = answered.map_err(Refusal::Text)?;
        if !report.started {
            return Err(Refusal::Cancelled);
        }
        Ok((answered, report))
    }

    async fn answer(
        self: Arc<Self>,
        messages: Vec<ChatMessage>,
    ) -> Result<(GenerationResult, Report), Refusal> {
        let guard = CancelOnDrop(CancelToken::default());
        let cancel = guard.0.clone();
        let timeout = self.timeout;
        let work = tokio::task::spawn_blocking(move || self.run(&messages, &cancel));
        match tokio::time::timeout(timeout, work).await {
            Ok(joined) => joined.unwrap_or_else(|panicked| Err(panic_refusal(&panicked))),
            Err(_) => Err(Refusal::TimedOut),
        }
    }

    /// A new run of the loop over `messages`; an older one that waits for an approval is dropped.
    fn start(&self, messages: Vec<ChatMessage>, tools: AskTools, facts: String) -> AskRun {
        if self.unpark(None).is_some() {
            log::info!("a new question dropped the one that waited for an approval");
        }
        let control = AgentControl::default();
        let options = AgentOptions {
            max_steps: ASK_STEPS,
            max_tokens: self.max_new_tokens.saturating_mul(ASK_STEPS),
            max_millis: u64::try_from(self.timeout.as_millis()).unwrap_or(u64::MAX),
            generation: GenerationOptions {
                max_new_tokens: self.max_new_tokens,
                ..GenerationOptions::default()
            },
            ..AgentOptions::default()
        };
        AskRun {
            id: format!("r{}", self.runs.fetch_add(1, Ordering::Relaxed) + 1),
            agent: Agent::new(messages, options, control.clone()),
            control,
            tools,
            clock: SystemClock::default(),
            report: Report::default(),
            calls: Vec::new(),
            facts,
        }
    }

    /// The parked run; with `ids`, only the one that waits for that call.
    fn unpark(&self, ids: Option<(&str, &str)>) -> Option<AskRun> {
        let mut parked = self.parked.lock().unwrap_or_else(PoisonError::into_inner);
        let matches = parked.as_ref().is_some_and(|run| {
            ids.is_none_or(|(run_id, call_id)| run.id == run_id && run.waits_for() == Some(call_id))
        });
        if matches {
            parked.take()
        } else {
            None
        }
    }

    /// Advances `run` on a blocking thread until it ends or waits for an approval.
    fn drive(
        &self,
        run: &mut AskRun,
        on_start: &mut dyn FnMut(),
        on_event: &mut dyn FnMut(&AgentEvent),
    ) -> Result<Stop, Refusal> {
        let mut backends = self.lock()?;
        if run.report.started {
            on_start();
        }
        let mut model = Answering {
            backends: &mut backends,
            report: &mut run.report,
            on_start,
        };
        let calls = &mut run.calls;
        let mut emit = |event: &AgentEvent| {
            AskRun::note(calls, event);
            on_event(event);
        };
        let stop = loop {
            match run
                .agent
                .advance(&mut model, &mut run.tools, &run.clock, &mut emit)
            {
                Progress::Continue => {}
                Progress::WaitingForApproval(call_id) => break Stop::Waiting(call_id),
                Progress::Finished => break Stop::Done,
            }
        };
        self.touch();
        Ok(stop)
    }

    /// A drive's end for the client: the answer, or the parked run's approval request.
    fn conclude(
        &self,
        run: AskRun,
        stop: Result<Stop, Refusal>,
        guard: &mut StopOnDrop,
    ) -> Concluded {
        match stop {
            // Another answer holds the model and nothing ran: the act waits on, unless a newer one took its place.
            Err(Refusal::Busy) if run.waits_for().is_some() => {
                guard.0 = None;
                self.parked
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .get_or_insert(run);
                Concluded::Refused(Refusal::Busy)
            }
            Err(refusal) => Concluded::Refused(refusal),
            Ok(Stop::Waiting(call_id)) => {
                guard.0 = None;
                let waiting = run.waiting(&call_id);
                *self.parked.lock().unwrap_or_else(PoisonError::into_inner) = Some(run);
                Concluded::Waiting(waiting)
            }
            Ok(Stop::Done) => match run.answer() {
                Ok(answer) => {
                    log::info!(
                        "answer by the {} backend: {} turns, {} tool calls, {} tokens",
                        answer["answered_by"].as_str().unwrap_or("-"),
                        answer["steps"],
                        run.calls.len(),
                        answer["completion_tokens"]
                    );
                    Concluded::Answer(answer)
                }
                Err(refusal) => Concluded::Refused(refusal),
            },
        }
    }

    /// The whole reply of `run`: 200 with the answer, or 202 with the act it waits for.
    async fn reply(self: Arc<Self>, run: AskRun) -> Response<Body> {
        let mut guard = StopOnDrop(Some(run.control.clone()));
        let me = self.clone();
        let work = tokio::task::spawn_blocking(move || {
            let mut run = run;
            let stop = me.drive(&mut run, &mut || {}, &mut |_| {});
            (run, stop)
        });
        let (run, stop) = match tokio::time::timeout(self.timeout, work).await {
            Ok(Ok(done)) => done,
            Ok(Err(panicked)) => return refused(panic_refusal(&panicked)),
            Err(_) => return refused(Refusal::TimedOut),
        };
        match self.conclude(run, stop, &mut guard) {
            Concluded::Answer(answer) => json_reply(StatusCode::OK, &answer),
            Concluded::Waiting(waiting) => json_reply(StatusCode::ACCEPTED, &waiting),
            Concluded::Refused(refusal) => refused(refusal),
        }
    }

    /// `run` as NDJSON lines: facts, the loop's events, then `done`, `approval_needed` or `error`; a refusal before the
    /// start keeps its status.
    async fn stream(self: Arc<Self>, run: AskRun) -> Response<Body> {
        let mut guard = StopOnDrop(Some(run.control.clone()));
        let deadline = tokio::time::Instant::now() + self.timeout;
        let (lines, body) = tokio::sync::mpsc::channel::<Bytes>(STREAM_BUFFER);
        // The buffer is empty, so the facts always fit.
        let _ = lines.try_send(ndjson(&json!({ "facts": run.facts })));
        let (started, has_started) = tokio::sync::oneshot::channel::<()>();
        let (events, control, me) = (lines.clone(), run.control.clone(), self.clone());
        let mut work = tokio::task::spawn_blocking(move || {
            let (mut run, mut started) = (run, Some(started));
            let stop = me.drive(
                &mut run,
                &mut || {
                    if let Some(started) = started.take() {
                        let _ = started.send(());
                    }
                },
                &mut |event| {
                    // A client that left closed the channel: the rest would be decoded for nobody.
                    let line = event_line(event);
                    if line.is_some_and(|line| events.blocking_send(line).is_err()) {
                        control.cancel();
                    }
                },
            );
            (run, stop)
        });
        // Biased, start first: a fast run is done by the time it is polled, and a random pick then called it unstarted.
        tokio::select! {
            biased;
            Ok(()) = has_started => {}
            joined = &mut work => return match joined {
                Ok((run, stop)) => match self.conclude(run, stop, &mut guard) {
                    Concluded::Refused(refusal) => refused(refusal),
                    _ => plain(StatusCode::BAD_GATEWAY, "the model ended before it started"),
                },
                Err(panicked) => refused(panic_refusal(&panicked)),
            },
            () = tokio::time::sleep_until(deadline) => return refused(Refusal::TimedOut),
        }
        tokio::spawn(async move {
            let mut guard = guard;
            let last = tokio::select! {
                joined = tokio::time::timeout_at(deadline, work) => match joined {
                    Ok(Ok((run, stop))) => self.conclude_line(run, stop, &mut guard),
                    Ok(Err(panicked)) => error_line(panic_refusal(&panicked)),
                    Err(_) => error_line(Refusal::TimedOut),
                },
                () = lines.closed() => return,
            };
            let _ = lines.send(last).await;
        });
        ndjson_reply(body)
    }

    /// A stream's last line: `done` with the answer's figures, `approval_needed`, or `error`.
    fn conclude_line(
        &self,
        run: AskRun,
        stop: Result<Stop, Refusal>,
        guard: &mut StopOnDrop,
    ) -> Bytes {
        match self.conclude(run, stop, guard) {
            Concluded::Answer(mut answer) => {
                if let Some(answer) = answer.as_object_mut() {
                    answer.remove("facts");
                }
                ndjson(&json!({ "done": answer }))
            }
            Concluded::Waiting(waiting) => {
                ndjson(&json!({ "approval_needed": waiting["approval_needed"] }))
            }
            Concluded::Refused(refusal) => error_line(refusal),
        }
    }
}

impl AskRun {
    /// The act this run waits for, the last one it asked about.
    fn waits_for(&self) -> Option<&str> {
        self.agent
            .trace()
            .iter()
            .rev()
            .find_map(|t| match &t.event {
                AgentEvent::ApprovalNeeded { call_id } => Some(call_id.as_str()),
                _ => None,
            })
    }
}

/// A panic inside an answer is a failed generation.
fn panic_refusal(panicked: &tokio::task::JoinError) -> Refusal {
    Refusal::Text(TextError::GenerationFailed(panicked.to_string()))
}

/// One loop event as a stream line; the end comes from the run's outcome, the approval once the run is parked.
fn event_line(event: &AgentEvent) -> Option<Bytes> {
    let line = match event {
        AgentEvent::Piece { text } => json!({ "piece": text }),
        AgentEvent::Step { index, budget_left } => json!({ "step": {"index": index,
            "steps_left": budget_left.steps, "tokens_left": budget_left.tokens,
            "millis_left": budget_left.millis} }),
        AgentEvent::ToolCall {
            call_id,
            name,
            arguments_json,
            needs_approval,
        } => json!({ "tool_call": {"call_id": call_id, "name": name,
            "arguments": as_json(arguments_json), "needs_approval": needs_approval} }),
        AgentEvent::ToolResult {
            call_id,
            ok,
            content_json,
            error,
        } => json!({ "tool_result": {"call_id": call_id, "ok": ok,
            "content": as_json(content_json), "error": error} }),
        AgentEvent::ApprovalNeeded { .. } | AgentEvent::Done { .. } | AgentEvent::Failed { .. } => {
            return None
        }
    };
    Some(ndjson(&line))
}

fn ndjson(value: &serde_json::Value) -> Bytes {
    Bytes::from(format!("{value}\n"))
}

fn error_line(refusal: Refusal) -> Bytes {
    let (status, text) = refusal_parts(refusal);
    ndjson(&serde_json::json!({ "error": text, "status": status.as_u16() }))
}

fn ndjson_reply(lines: tokio::sync::mpsc::Receiver<Bytes>) -> Response<Body> {
    let mut response = Response::new(crate::web::ChannelBody(lines).boxed_unsync());
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(NDJSON));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Asks now and then whether the in-process model rested long enough to unload; ends with the assistant.
pub async fn unload_when_idle(assistant: Weak<Assistant>) {
    let Some(idle) = assistant.upgrade().and_then(|a| a.idle_unload) else {
        return;
    };
    let mut tick =
        tokio::time::interval((idle / 4).clamp(Duration::from_secs(1), Duration::from_secs(60)));
    loop {
        tick.tick().await;
        let Some(assistant) = assistant.upgrade() else {
            return;
        };
        assistant.unload_if_idle(Instant::now());
    }
}

/// One local day of the visit log; a stay still running counts toward the visits only.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct DayFacts {
    day: Date,
    visits: usize,
    first: Option<String>,
    last: Option<String>,
    longest_s: u64,
    total_s: u64,
}

pub(crate) fn local(arrived: u64, offset: Offset) -> Option<Zoned> {
    let at = Timestamp::from_second(i64::try_from(arrived).ok()?).ok()?;
    Some(at.to_zoned(TimeZone::fixed(offset)))
}

/// `stays` is newest first, as the log keeps it.
pub(crate) fn day_facts(stays: &[Stay], day: Date, offset: Offset) -> DayFacts {
    let of_day: Vec<(DateTime, Option<u64>)> = stays
        .iter()
        .filter_map(|(arrived, stayed)| Some((local(*arrived, offset)?.datetime(), *stayed)))
        .filter(|(at, _)| at.date() == day)
        .collect();
    let clock = |at: &DateTime| at.strftime("%H:%M").to_string();
    DayFacts {
        day,
        visits: of_day.len(),
        first: of_day.iter().map(|(at, _)| at).min().map(clock),
        last: of_day.iter().map(|(at, _)| at).max().map(clock),
        longest_s: of_day.iter().filter_map(|(_, s)| *s).max().unwrap_or(0),
        total_s: of_day.iter().filter_map(|(_, s)| *s).sum(),
    }
}

impl DayFacts {
    fn line(&self) -> String {
        format!(
            "{}: {} visits, first {}, last {}, longest stay {} s, total stay {} s.",
            self.day,
            self.visits,
            self.first.as_deref().unwrap_or("-"),
            self.last.as_deref().unwrap_or("-"),
            self.longest_s,
            self.total_s
        )
    }

    pub(crate) fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "day": self.day.to_string(),
            "visits": self.visits,
            "first": self.first,
            "last": self.last,
            "longest_stay_s": self.longest_s,
            "total_stay_s": self.total_s,
        })
    }
}

/// What `/ask` tells the model: bounded by [`ASK_DAYS`] lines, whatever the history holds.
#[derive(Debug, PartialEq, Eq)]
struct Facts {
    camera: String,
    /// The minute and the view. They go with the question: a model server keeps what it read only up to the first change.
    now: String,
    days: String,
}

impl Facts {
    fn new(camera: &str, watching: &str, in_view: bool, stays: &[Stay], now: &Zoned) -> Self {
        let today = now.date();
        let days: Vec<String> = (0..ASK_DAYS)
            .filter_map(|back| today.checked_sub(i64::try_from(back).ok()?.days()).ok())
            .map(|day| day_facts(stays, day, now.offset()))
            .filter(|facts| facts.visits > 0)
            .map(|facts| facts.line())
            .collect();
        Self {
            camera: format!("Camera {camera:?} watches for {watching}."),
            now: format!(
                "Now {}. In view now: {}.",
                now.strftime("%Y-%m-%d %H:%M %:z"),
                if in_view { "yes" } else { "no" },
            ),
            days: if days.is_empty() {
                format!("No visits in the last {ASK_DAYS} days.")
            } else {
                days.join("\n")
            },
        }
    }

    /// The reply's `facts`, everything the model was given.
    fn text(&self) -> String {
        format!("{} {}\n{}", self.camera, self.now, self.days)
    }

    /// The question stands last, behind all that changes with the minute.
    fn messages(&self, language: &str, question: &str) -> Vec<ChatMessage> {
        let system = format!("{ASK_SYSTEM}\n{}\n{}{language}", self.camera, self.days);
        vec![
            ChatMessage::new("system", system),
            ChatMessage::user(format!("{}\n\n{question}", self.now)),
        ]
    }
}

fn offset_of(minutes: i32) -> anyhow::Result<Offset> {
    anyhow::ensure!(
        minutes.abs() <= LONGEST_OFFSET_MIN,
        "tz_offset_min must lie within {LONGEST_OFFSET_MIN} minutes of UTC"
    );
    Offset::from_seconds(minutes * 60).context("tz_offset_min is not an offset")
}

fn language_line(language: Option<&str>) -> anyhow::Result<&'static str> {
    match language {
        None => Ok(""),
        Some("en") => Ok("\nAnswer in English."),
        Some("de") => Ok("\nAnswer in German."),
        Some(other) => anyhow::bail!("language must be de or en (got {other:?})"),
    }
}

/// The local date now, or `day` when one is given.
pub(crate) fn chosen_day(day: Option<&str>, now: &Zoned) -> anyhow::Result<Date> {
    day.map_or(Ok(now.date()), |text| {
        Date::strptime("%Y-%m-%d", text).context("day must be YYYY-MM-DD")
    })
}

fn now_at(offset: Offset) -> Zoned {
    Timestamp::now().to_zoned(TimeZone::fixed(offset))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AskBody {
    question: String,
    #[serde(default)]
    tz_offset_min: i32,
    language: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SummaryBody {
    day: Option<String>,
    #[serde(default)]
    tz_offset_min: i32,
    language: Option<String>,
}

fn json_reply(status: StatusCode, value: &serde_json::Value) -> Response<Body> {
    let mut response = Response::new(full(Bytes::from(value.to_string())));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response
}

fn text_reply(status: StatusCode, text: String) -> Response<Body> {
    let mut response = Response::new(full(Bytes::from(text)));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    response
}

fn bad_request(err: &anyhow::Error) -> Response<Body> {
    text_reply(StatusCode::BAD_REQUEST, format!("{err:#}"))
}

fn refused(refusal: Refusal) -> Response<Body> {
    let (status, text) = refusal_parts(refusal);
    text_reply(status, text)
}

/// A refusal's status and words, the same in a whole reply and in a stream's `error` line.
fn refusal_parts(refusal: Refusal) -> (StatusCode, String) {
    match refusal {
        Refusal::Busy => (
            StatusCode::SERVICE_UNAVAILABLE,
            "still answering another question".into(),
        ),
        Refusal::TimedOut => (
            StatusCode::GATEWAY_TIMEOUT,
            "the model took too long".into(),
        ),
        Refusal::Cancelled => (
            StatusCode::SERVICE_UNAVAILABLE,
            "the question was cancelled".into(),
        ),
        Refusal::NoAnswer(text) => (StatusCode::BAD_GATEWAY, text),
        Refusal::Text(err) => {
            log::warn!("language model ({}): {err}", err.kind());
            (status_of(&err), err.to_string())
        }
    }
}

/// The caller's mistake is 400, a model that cannot load 503, a server too slow 504, and everything else past it 502.
fn status_of(err: &TextError) -> StatusCode {
    match err {
        TextError::InvalidOptions(_) | TextError::ContextLengthExceeded(_) => {
            StatusCode::BAD_REQUEST
        }
        TextError::EndpointTimedOut(_) => StatusCode::GATEWAY_TIMEOUT,
        TextError::LibraryUnavailable(_)
        | TextError::ModelLoadFailed(_)
        | TextError::ProviderUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
        _ => StatusCode::BAD_GATEWAY,
    }
}

/// The refusal for a reply without words: a model that spent its budget thinking answers nothing, and 200 would show it as an answer.
fn no_words(result: &GenerationResult) -> Option<Response<Body>> {
    no_words_text(result).map(|text| text_reply(StatusCode::BAD_GATEWAY, text))
}

/// The text crate's sentence with ObservANT's budget setting; a cancelled run owes no answer.
fn no_words_text(result: &GenerationResult) -> Option<String> {
    result.no_answer("llm_max_new_tokens")
}

/// A POST body as `T`: JSON only, for the reason `/settings` gives, and small.
async fn read_body<T: for<'a> Deserialize<'a>>(
    req: Request<Incoming>,
) -> Result<T, Box<Response<Body>>> {
    let json = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("application/json"));
    if !json {
        return Err(Box::new(plain(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "application/json only",
        )));
    }
    let body = crate::web::read_limited(req.into_body(), BODY_LIMIT).await?;
    serde_json::from_slice(&body).map_err(|err| Box::new(bad_request(&anyhow::Error::from(err))))
}

fn check_question(question: &str) -> anyhow::Result<()> {
    anyhow::ensure!(!question.trim().is_empty(), "the question is empty");
    anyhow::ensure!(
        question.chars().count() <= QUESTION_LIMIT,
        "the question is longer than {QUESTION_LIMIT} characters"
    );
    Ok(())
}

fn no_model() -> Response<Body> {
    plain(
        StatusCode::SERVICE_UNAVAILABLE,
        "no language model is configured: set llm_model_dir, llm_base_url or llm_backend",
    )
}

/// Whether the client asked for NDJSON lines.
fn wants_lines(req: &Request<Incoming>) -> bool {
    req.headers()
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains(NDJSON))
}

/// `POST /ask`: one run of the agent loop over the camera's read tools.
pub(crate) async fn ask(
    req: Request<Incoming>,
    assistant: Option<Arc<Assistant>>,
    status: Arc<Status>,
) -> Response<Body> {
    if req.method() != Method::POST {
        return plain(StatusCode::METHOD_NOT_ALLOWED, "POST only");
    }
    let streamed = wants_lines(&req);
    let body: AskBody = match read_body(req).await {
        Ok(body) => body,
        Err(response) => return *response,
    };
    let Some(assistant) = assistant else {
        return no_model();
    };
    let prompt = check_question(&body.question)
        .and_then(|()| offset_of(body.tz_offset_min))
        .and_then(|offset| {
            let language = language_line(body.language.as_deref())?;
            let facts = Facts::new(
                &status.name(),
                &status.watching_text(),
                status.anything_seen(),
                &status.stays(),
                &now_at(offset),
            );
            Ok((facts, language, offset))
        });
    let (facts, language, offset) = match prompt {
        Ok(prompt) => prompt,
        Err(err) => return bad_request(&err),
    };
    let messages = facts.messages(language, &body.question);
    let tools = AskTools {
        status,
        offset,
        acts: assistant.acts.clone(),
    };
    let run = assistant.start(messages, tools, facts.text());
    if streamed {
        return assistant.stream(run).await;
    }
    assistant.reply(run).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ApproveBody {
    run_id: String,
    call_id: String,
    approve: bool,
    reason: Option<String>,
}

/// `POST /ask/approve`: the user's yes or no to the act a run waits for; the run goes on as `/ask` would.
pub(crate) async fn approve(
    req: Request<Incoming>,
    assistant: Option<Arc<Assistant>>,
) -> Response<Body> {
    if req.method() != Method::POST {
        return plain(StatusCode::METHOD_NOT_ALLOWED, "POST only");
    }
    let streamed = wants_lines(&req);
    let body: ApproveBody = match read_body(req).await {
        Ok(body) => body,
        Err(response) => return *response,
    };
    let Some(assistant) = assistant else {
        return no_model();
    };
    let Some(run) = assistant.unpark(Some((&body.run_id, &body.call_id))) else {
        return plain(
            StatusCode::CONFLICT,
            "no question waits for that call: it was answered, a newer question replaced it, or the service restarted",
        );
    };
    if body.approve {
        run.control.approve(&body.call_id);
    } else {
        run.control.deny(&body.call_id, body.reason);
    }
    if streamed {
        return assistant.stream(run).await;
    }
    assistant.reply(run).await
}

fn query_value<'a>(query: Option<&'a str>, key: &str) -> Option<&'a str> {
    query?
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v)
}

/// `GET /summary?day=YYYY-MM-DD&tz=<minutes east of UTC>`: the figures alone; no model runs.
fn summary_figures(query: Option<&str>, status: &Status) -> anyhow::Result<serde_json::Value> {
    let minutes = query_value(query, "tz")
        .map(str::parse)
        .transpose()
        .context("tz must be whole minutes")?
        .unwrap_or(0);
    let offset = offset_of(minutes)?;
    let day = chosen_day(query_value(query, "day"), &now_at(offset))?;
    Ok(day_facts(&status.stays(), day, offset).json())
}

/// `POST /summary`: the figures and the model's words; a day without visits asks no model and has none.
async fn summary_words(
    req: Request<Incoming>,
    assistant: Option<Arc<Assistant>>,
    status: Arc<Status>,
) -> Response<Body> {
    let body: SummaryBody = match read_body(req).await {
        Ok(body) => body,
        Err(response) => return *response,
    };
    let Some(assistant) = assistant else {
        return no_model();
    };
    let chosen = offset_of(body.tz_offset_min).and_then(|offset| {
        let language = language_line(body.language.as_deref())?;
        let day = chosen_day(body.day.as_deref(), &now_at(offset))?;
        Ok((day_facts(&status.stays(), day, offset), language))
    });
    let (facts, language) = match chosen {
        Ok(chosen) => chosen,
        Err(err) => return bad_request(&err),
    };
    let mut reply = facts.json();
    if facts.visits == 0 {
        reply["summary"] = serde_json::Value::Null;
        return json_reply(StatusCode::OK, &reply);
    }
    let messages = vec![
        ChatMessage::new(
            "system",
            format!(
                "{SYSTEM}\nCamera {:?} watches for {}.\n{}{language}",
                status.name(),
                status.watching_text(),
                facts.line()
            ),
        ),
        ChatMessage::user(SUMMARISE),
    ];
    match assistant.answer(messages).await {
        Ok((result, report)) => {
            if let Some(refusal) = no_words(&result) {
                return refusal;
            }
            merge(&mut reply, report.answered_by());
            reply["summary"] = result.text.into();
            reply["finish_reason"] = result.finish_reason.as_str().into();
            reply["time_to_first_token_ms"] = result.time_to_first_token_ms.into();
            reply["decode_tokens_per_second"] = result.decode_tokens_per_second.into();
            json_reply(StatusCode::OK, &reply)
        }
        Err(refusal) => refused(refusal),
    }
}

/// `/summary`, either way.
pub(crate) async fn summary(
    req: Request<Incoming>,
    assistant: Option<Arc<Assistant>>,
    status: Arc<Status>,
) -> Response<Body> {
    if req.method() == Method::POST {
        return summary_words(req, assistant, status).await;
    }
    if req.method() != Method::GET && req.method() != Method::HEAD {
        return plain(StatusCode::METHOD_NOT_ALLOWED, "GET or POST only");
    }
    match summary_figures(req.uri().query(), &status) {
        Ok(figures) => json_reply(StatusCode::OK, &figures),
        Err(err) => bad_request(&err),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use kataglyphis_text::FinishReason;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Answers without a model; `hold` keeps it busy until a cancel, as a slow model would.
    pub(crate) struct Stub {
        pub(crate) seen: Arc<Mutex<Vec<ChatMessage>>>,
        pub(crate) reply: Result<String, TextError>,
        pub(crate) hold: bool,
        /// What the reply reports as thinking, as a thinking model's backend would.
        pub(crate) thinking_chars: usize,
        /// Set once a held run ended because its cancel came.
        pub(crate) saw_cancel: Arc<std::sync::atomic::AtomicBool>,
        /// The calls its first turn makes instead of words, as a model that reads before it answers.
        pub(crate) calls: Vec<kataglyphis_text::ToolCall>,
    }

    impl TextBackend for Stub {
        fn generate(
            &mut self,
            messages: &[ChatMessage],
            _: &GenerationOptions,
            cancel: &CancelToken,
            on_text: &mut dyn FnMut(&str),
        ) -> Result<GenerationResult, TextError> {
            *self.seen.lock().unwrap() = messages.to_vec();
            let calls = std::mem::take(&mut self.calls);
            if !calls.is_empty() {
                return Ok(GenerationResult {
                    finish_reason: FinishReason::ToolCalls,
                    tool_calls: calls,
                    ..unanswered()
                });
            }
            if let Ok(reply) = &self.reply {
                reply.split_inclusive(' ').for_each(&mut *on_text);
            }
            let deadline = std::time::Instant::now() + Duration::from_secs(10);
            while self.hold && !cancel.is_cancelled() && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(2));
            }
            let finish_reason = if cancel.is_cancelled() {
                self.saw_cancel.store(true, Ordering::SeqCst);
                FinishReason::Cancelled
            } else {
                FinishReason::Stop
            };
            Ok(GenerationResult {
                text: self.reply.clone()?,
                tokens: Vec::new(),
                finish_reason,
                prompt_tokens: 11,
                completion_tokens: 2,
                time_to_first_token_ms: 0.0,
                decode_tokens_per_second: 0.0,
                thinking_chars: self.thinking_chars,
                thinking: String::new(),
                tool_calls: Vec::new(),
            })
        }
    }

    /// An assistant with only a local model, opened by `open`.
    pub(crate) fn local_only(open: Opener, max_new_tokens: u32) -> Assistant {
        Assistant::with_backends(
            Some(Slot::new(Some("stub".into()), open)),
            None,
            max_new_tokens,
        )
    }

    pub(crate) fn stub_assistant(
        reply: Result<String, TextError>,
        hold: bool,
    ) -> (Arc<Assistant>, Arc<Mutex<Vec<ChatMessage>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (shared, reply) = (seen.clone(), Mutex::new(Some(reply)));
        let open: Opener = Box::new(move || {
            let reply = reply.lock().unwrap().take().expect("opened once");
            Ok(Box::new(Stub {
                seen: shared.clone(),
                reply,
                hold,
                thinking_chars: 0,
                saw_cancel: Arc::default(),
                calls: Vec::new(),
            }))
        });
        (Arc::new(local_only(open, 16)), seen)
    }

    /// An assistant whose every open is counted, so a test sees when the model loads again.
    fn counting_assistant(idle: Option<Duration>) -> (Assistant, Arc<AtomicUsize>) {
        let opens = Arc::new(AtomicUsize::new(0));
        let counted = opens.clone();
        let open: Opener = Box::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(Box::new(Stub {
                seen: Arc::default(),
                reply: Ok("Twice.".into()),
                hold: false,
                thinking_chars: 0,
                saw_cancel: Arc::default(),
                calls: Vec::new(),
            }))
        });
        let mut assistant = local_only(open, 16);
        assistant.idle_unload = idle;
        (assistant, opens)
    }

    #[test]
    fn only_an_in_process_model_unloads_and_zero_keeps_it() {
        let local = Config {
            llm_model_dir: Some("/m".into()),
            ..Config::default()
        };
        let idle = |config: &Config| Assistant::from_config(config).unwrap().idle_unload;
        assert_eq!(idle(&local), Some(Duration::from_secs(600)));
        let endpoint = Config {
            llm_base_url: Some("http://127.0.0.1:1".into()),
            ..Config::default()
        };
        assert_eq!(idle(&endpoint), None);
        let kept = Config {
            llm_idle_unload_s: 0,
            ..local
        };
        assert_eq!(idle(&kept), None);
    }

    #[test]
    fn an_idle_model_is_unloaded_and_the_next_question_loads_it_again() {
        let (assistant, opens) = counting_assistant(Some(Duration::from_secs(600)));
        let ask = || {
            assistant
                .run(&[ChatMessage::user("hi")], &CancelToken::default())
                .unwrap()
        };
        ask();
        let now = Instant::now();
        assert!(!assistant.unload_if_idle(now), "it just answered");
        assert!(assistant.unload_if_idle(now + Duration::from_secs(601)));
        assert!(
            !assistant.unload_if_idle(now + Duration::from_secs(602)),
            "nothing left to unload"
        );
        ask();
        assert_eq!(opens.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn a_running_answer_or_an_endpoint_keeps_the_model() {
        let (assistant, _) = counting_assistant(Some(Duration::from_secs(1)));
        assistant
            .run(&[ChatMessage::user("hi")], &CancelToken::default())
            .unwrap();
        let later = Instant::now() + Duration::from_secs(5);
        let running = assistant.backends.lock().unwrap();
        assert!(
            !assistant.unload_if_idle(later),
            "an answer holds the model"
        );
        drop(running);
        assert!(assistant.unload_if_idle(later));
        let (endpoint, _) = counting_assistant(None);
        endpoint
            .run(&[ChatMessage::user("hi")], &CancelToken::default())
            .unwrap();
        assert!(!endpoint.unload_if_idle(later + Duration::from_secs(3600)));
    }

    /// An assistant whose model holds its answer until a cancel comes, and the flag it sets then.
    pub(crate) fn held_assistant() -> (Arc<Assistant>, Arc<std::sync::atomic::AtomicBool>) {
        let saw_cancel: Arc<std::sync::atomic::AtomicBool> = Arc::default();
        let flag = saw_cancel.clone();
        let open: Opener = Box::new(move || {
            Ok(Box::new(Stub {
                seen: Arc::default(),
                reply: Ok("never".into()),
                hold: true,
                thinking_chars: 0,
                saw_cancel: flag.clone(),
                calls: Vec::new(),
            }))
        });
        (Arc::new(local_only(open, 16)), saw_cancel)
    }

    /// An assistant whose model thinks for `thinking_chars` characters and then answers `reply`.
    pub(crate) fn thinking_assistant(reply: &str, thinking_chars: usize) -> Arc<Assistant> {
        let reply = reply.to_string();
        let open: Opener = Box::new(move || {
            Ok(Box::new(Stub {
                seen: Arc::default(),
                reply: Ok(reply.clone()),
                hold: false,
                thinking_chars,
                saw_cancel: Arc::default(),
                calls: Vec::new(),
            }))
        });
        Arc::new(local_only(open, 16))
    }

    /// An assistant whose model first calls `calls` (name, arguments), then answers `reply`; it offers `acts`.
    pub(crate) fn calling_assistant(
        calls: &[(&str, &str)],
        reply: &str,
        acts: Vec<Act>,
    ) -> (Arc<Assistant>, Arc<Mutex<Vec<ChatMessage>>>) {
        let calls: Vec<kataglyphis_text::ToolCall> = calls
            .iter()
            .enumerate()
            .map(|(i, (name, arguments))| kataglyphis_text::ToolCall {
                id: format!("c{i}"),
                name: (*name).into(),
                arguments: (*arguments).into(),
            })
            .collect();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (shared, reply, calls) = (seen.clone(), reply.to_string(), Mutex::new(Some(calls)));
        let open: Opener = Box::new(move || {
            Ok(Box::new(Stub {
                seen: shared.clone(),
                reply: Ok(reply.clone()),
                hold: false,
                thinking_chars: 0,
                saw_cancel: Arc::default(),
                calls: calls.lock().unwrap().take().unwrap_or_default(),
            }))
        });
        let mut assistant = local_only(open, 16);
        assistant.acts = acts;
        (Arc::new(assistant), seen)
    }

    /// Says nothing until its turn's `max_millis` ends, as an endpoint that took the question; then ends as the
    /// endpoint's request timer would (`EndpointTimedOut`) or as its stream's deadline would (`length`, no words).
    struct Silent {
        request_timed_out: bool,
    }

    impl TextBackend for Silent {
        fn generate(
            &mut self,
            _: &[ChatMessage],
            options: &GenerationOptions,
            cancel: &CancelToken,
            _: &mut dyn FnMut(&str),
        ) -> Result<GenerationResult, TextError> {
            let millis = options
                .max_millis
                .expect("the loop gives every turn its time");
            let deadline = Instant::now() + Duration::from_millis(millis);
            while !cancel.is_cancelled() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(1));
            }
            if self.request_timed_out {
                return Err(TextError::EndpointTimedOut("timeout: global".into()));
            }
            Ok(GenerationResult {
                finish_reason: FinishReason::Length,
                ..unanswered()
            })
        }
    }

    /// Calls `camera_status` every turn and never answers, so the step budget ends the run long before its time.
    struct KeepsReading(usize);

    impl TextBackend for KeepsReading {
        fn generate(
            &mut self,
            _: &[ChatMessage],
            _: &GenerationOptions,
            _: &CancelToken,
            _: &mut dyn FnMut(&str),
        ) -> Result<GenerationResult, TextError> {
            self.0 += 1;
            Ok(GenerationResult {
                finish_reason: FinishReason::ToolCalls,
                tool_calls: vec![kataglyphis_text::ToolCall {
                    id: format!("c{}", self.0),
                    name: "camera_status".into(),
                    arguments: "{}".into(),
                }],
                ..unanswered()
            })
        }
    }

    /// One `/ask` run of `assistant` driven to its end on this thread: the status and words the client would get.
    fn refusal_of_a_run(assistant: &Assistant) -> (StatusCode, String) {
        let tools = AskTools {
            status: Arc::new(Status::new("Cam", false, 4, 4)),
            offset: Offset::UTC,
            acts: Vec::new(),
        };
        let mut run = assistant.start(vec![ChatMessage::user("How often?")], tools, String::new());
        let stop = assistant.drive(&mut run, &mut || {}, &mut |_| {});
        let mut guard = StopOnDrop(Some(run.control.clone()));
        match assistant.conclude(run, stop, &mut guard) {
            Concluded::Refused(refusal) => refusal_parts(refusal),
            Concluded::Answer(answer) => panic!("answered: {answer}"),
            Concluded::Waiting(waiting) => panic!("waits: {waiting}"),
        }
    }

    #[test]
    fn llm_timeout_s_is_a_504_whichever_timer_ends_a_silent_turn() {
        for request_timed_out in [false, true] {
            let open: Opener = Box::new(move || Ok(Box::new(Silent { request_timed_out })));
            let mut assistant = local_only(open, 16);
            assistant.timeout = Duration::from_millis(40);
            let (status, text) = refusal_of_a_run(&assistant);
            assert_eq!(
                status,
                StatusCode::GATEWAY_TIMEOUT,
                "request_timed_out {request_timed_out}: {text}"
            );
        }
    }

    #[test]
    fn a_run_the_step_budget_ends_without_words_stays_a_502() {
        let open: Opener = Box::new(|| Ok(Box::new(KeepsReading(0))));
        let (status, text) = refusal_of_a_run(&local_only(open, 16));
        assert_eq!(status, StatusCode::BAD_GATEWAY, "{text}");
        assert!(
            text.contains("no answer before its budget ended (4 turns, 4 tool calls)"),
            "{text}"
        );
    }

    #[test]
    fn a_configured_assistant_offers_the_settings_act() {
        let open: Opener = Box::new(|| Err(TextError::LibraryUnavailable("none".into())));
        let names: Vec<_> = local_only(open, 1)
            .acts
            .into_iter()
            .map(|a| a.spec.name)
            .collect();
        assert_eq!(names, [crate::ask_tools::SET_SETTINGS]);
    }

    /// Holds the model as a running answer does; the returned call lets it go.
    pub(crate) fn keep_busy(assistant: &Arc<Assistant>) -> impl FnOnce() {
        let assistant = assistant.clone();
        let (held, is_held) = std::sync::mpsc::channel();
        let (free, is_free) = std::sync::mpsc::channel::<()>();
        let answer = std::thread::spawn(move || {
            let _model = assistant.lock().expect("the model is idle");
            held.send(()).unwrap();
            let _ = is_free.recv();
        });
        is_held.recv().unwrap();
        move || {
            drop(free);
            answer.join().unwrap();
        }
    }

    /// The act the approval tests offer: it turns the picture upside down, which `Status::rotation` shows.
    pub(crate) fn turn_act() -> Act {
        Act {
            spec: kataglyphis_text::ToolSpec::new(
                "turn_upside_down",
                "Turns the picture by 180 degrees.",
                &kataglyphis_text::tools::no_parameters(),
                true,
            ),
            run: |status, _| {
                status.set_rotation(180).map_err(|e| e.to_string())?;
                Ok(json!({ "rotate": 180 }).to_string())
            },
        }
    }

    fn utc_plus_one() -> Offset {
        Offset::from_hours(1).unwrap()
    }

    /// 2026-11-04 00:30 UTC, which is 01:30 in UTC+1 and still 2026-11-03 at UTC-1.
    const NIGHT: u64 = 1793752200;

    #[test]
    fn a_day_counts_the_visits_of_its_local_date_only() {
        let stays = [
            (NIGHT + 3600, None),
            (NIGHT, Some(60)),
            (NIGHT - 2 * 3600, Some(40)),
        ];
        let day = jiff::civil::date(2026, 11, 4);
        let facts = day_facts(&stays, day, utc_plus_one());
        assert_eq!(
            facts,
            DayFacts {
                day,
                visits: 2,
                first: Some("01:30".into()),
                last: Some("02:30".into()),
                longest_s: 60,
                total_s: 60,
            }
        );
        let west = day_facts(&stays, day, Offset::from_hours(-1).unwrap());
        assert_eq!(west.visits, 1, "{west:?}");
    }

    #[test]
    fn an_empty_day_has_no_clock_and_no_stay() {
        let day = jiff::civil::date(2026, 1, 1);
        let facts = day_facts(&[(NIGHT, Some(5))], day, utc_plus_one());
        assert_eq!((facts.visits, facts.first, facts.total_s), (0, None, 0));
        assert_eq!(facts.day.to_string(), "2026-01-01",);
    }

    #[test]
    fn the_facts_name_the_camera_today_and_only_days_with_visits() {
        let now = local(NIGHT, utc_plus_one()).unwrap();
        let older = NIGHT - 2 * 86_400;
        let past_the_window = NIGHT - (ASK_DAYS + 1) * 86_400;
        let text = Facts::new(
            "Garden",
            "cat",
            true,
            &[
                (NIGHT, Some(60)),
                (older, Some(5)),
                (past_the_window, Some(9)),
            ],
            &now,
        )
        .text();
        assert!(text.contains("\"Garden\" watches for cat"), "{text}");
        assert!(text.contains("Now 2026-11-04 01:30 +01:00"), "{text}");
        assert!(text.contains("In view now: yes"), "{text}");
        assert!(
            text.contains("2026-11-04: 1 visits, first 01:30, last 01:30, longest stay 60 s, total stay 60 s."),
            "{text}"
        );
        assert!(text.contains("2026-11-02: 1 visits"), "{text}");
        assert!(!text.contains("total stay 9 s"), "{text}");
        assert_eq!(text.lines().count(), 3, "{text}");
        let none = Facts::new("Garden", "cat", false, &[], &now).text();
        assert!(none.contains("No visits in the last 7 days."), "{none}");
        assert!(none.contains("In view now: no"), "{none}");
    }

    #[test]
    fn a_minute_later_only_the_question_s_message_differs() {
        let stays = [(NIGHT - 3600, Some(60))];
        let ask_at = |now: u64, in_view: bool| {
            let now = local(now, utc_plus_one()).unwrap();
            let facts = Facts::new("Garden", "cat", in_view, &stays, &now);
            assert_eq!(
                facts.text(),
                format!(
                    "Camera \"Garden\" watches for cat. {}\n{}",
                    facts.now, facts.days
                )
            );
            facts.messages("\nAnswer in English.", "How often?")
        };
        let (first, later) = (ask_at(NIGHT, false), ask_at(NIGHT + 60, true));
        assert_eq!(first[0].content, later[0].content);
        for moving in ["Now ", "In view now"] {
            assert!(
                !first[0].content.contains(moving),
                "{moving}: {}",
                first[0].content
            );
        }
        assert_eq!(
            first[1].content,
            "Now 2026-11-04 01:30 +01:00. In view now: no.\n\nHow often?"
        );
        assert_eq!(
            later[1].content,
            "Now 2026-11-04 01:31 +01:00. In view now: yes.\n\nHow often?"
        );
    }

    #[test]
    fn a_full_history_keeps_the_facts_bounded() {
        let now = local(NIGHT, utc_plus_one()).unwrap();
        let stays: Vec<Stay> = (0..10_000).map(|i| (NIGHT - i * 300, Some(5))).collect();
        let text = Facts::new("Garden", "cat", false, &stays, &now).text();
        assert_eq!(text.lines().count(), 1 + ASK_DAYS as usize, "{text}");
        assert!(text.len() < 1000, "{}", text.len());
    }

    #[test]
    fn an_offset_a_language_a_day_and_a_question_are_checked() {
        assert!(offset_of(840).is_ok());
        assert!(offset_of(-840).is_ok());
        assert!(offset_of(841).is_err());
        assert_eq!(language_line(None).unwrap(), "");
        assert!(language_line(Some("de")).unwrap().contains("German"));
        assert!(language_line(Some("en")).unwrap().contains("English"));
        assert!(language_line(Some("fr")).is_err());
        let now = local(NIGHT, utc_plus_one()).unwrap();
        assert_eq!(chosen_day(None, &now).unwrap().to_string(), "2026-11-04");
        assert_eq!(
            chosen_day(Some("2026-01-02"), &now).unwrap().to_string(),
            "2026-01-02"
        );
        assert!(chosen_day(Some("yesterday"), &now).is_err());
        assert!(check_question("how many?").is_ok());
        assert!(check_question(" \n").is_err());
        assert!(check_question(&"x".repeat(QUESTION_LIMIT)).is_ok());
        assert!(check_question(&"x".repeat(QUESTION_LIMIT + 1)).is_err());
    }

    #[tokio::test]
    async fn a_failed_open_is_tried_again_at_the_next_question() {
        let tries = Arc::new(AtomicUsize::new(0));
        let counted = tries.clone();
        let open: Opener = Box::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            Err(TextError::ModelLoadFailed("not yet".into()))
        });
        let assistant = Arc::new(local_only(open, 1));
        for _ in 0..2 {
            let refused = assistant.clone().answer(vec![ChatMessage::user("a")]).await;
            assert!(
                matches!(refused, Err(Refusal::Text(TextError::ModelLoadFailed(_)))),
                "{refused:?}"
            );
        }
        assert_eq!(tries.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_second_question_is_refused_while_the_first_runs_and_the_time_limit_cancels() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let shared = seen.clone();
        let open: Opener = Box::new(move || {
            Ok(Box::new(Stub {
                seen: shared.clone(),
                reply: Ok("late".into()),
                hold: true,
                thinking_chars: 0,
                saw_cancel: Arc::default(),
                calls: Vec::new(),
            }))
        });
        let mut slow = local_only(open, 1);
        slow.timeout = Duration::from_millis(300);
        let slow = Arc::new(slow);
        let first = tokio::spawn(slow.clone().answer(vec![ChatMessage::user("one")]));
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while seen.lock().unwrap().is_empty() && std::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        let second = slow.clone().answer(vec![ChatMessage::user("two")]).await;
        assert!(matches!(second, Err(Refusal::Busy)), "{second:?}");
        assert!(matches!(first.await.unwrap(), Err(Refusal::TimedOut)));
        // The cancel frees the model on its next look, so a later question runs.
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while slow.backends.try_lock().is_err() && std::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        assert!(slow.backends.try_lock().is_ok());
    }

    #[test]
    fn a_client_that_left_while_the_model_opened_is_not_answered() {
        let (assistant, seen) = stub_assistant(Ok("an answer".into()), false);
        let cancel = CancelToken::default();
        cancel.cancel();
        let refused = assistant.run(&[ChatMessage::user("hi")], &cancel);
        assert!(matches!(refused, Err(Refusal::Cancelled)), "{refused:?}");
        // The backend was opened and kept, but never asked.
        assert!(seen.lock().unwrap().is_empty());
        let kept = assistant
            .backends
            .lock()
            .unwrap()
            .local
            .as_ref()
            .map(|s| s.model.is_some());
        assert_eq!(kept, Some(true));
        let answered = assistant.run(&[ChatMessage::user("hi")], &CancelToken::default());
        let (answered, report) = answered.unwrap();
        assert_eq!(answered.text, "an answer");
        assert_eq!(report.answered_by()["answered_by"], "local");
    }

    #[test]
    fn a_reply_without_words_is_a_refusal_that_names_why_the_model_stopped() {
        let mut result = GenerationResult {
            text: " \n".into(),
            tokens: Vec::new(),
            finish_reason: FinishReason::Length,
            prompt_tokens: 3,
            completion_tokens: 128,
            time_to_first_token_ms: 0.0,
            decode_tokens_per_second: 0.0,
            thinking_chars: 0,
            thinking: String::new(),
            tool_calls: Vec::new(),
        };
        let refusal = no_words(&result).expect("a blank reply is no answer");
        assert_eq!(refusal.status(), StatusCode::BAD_GATEWAY);
        result.text = "Twice.".into();
        assert!(no_words(&result).is_none());
        // Thinking beside an answer is no refusal.
        result.thinking_chars = 412;
        assert!(no_words(&result).is_none());
    }

    #[test]
    fn the_thinking_hint_names_the_count_the_tokens_and_both_ways_out() {
        let mut result = GenerationResult {
            text: String::new(),
            tokens: Vec::new(),
            finish_reason: FinishReason::Length,
            prompt_tokens: 3,
            completion_tokens: 128,
            time_to_first_token_ms: 0.0,
            decode_tokens_per_second: 0.0,
            thinking_chars: 412,
            thinking: String::new(),
            tool_calls: Vec::new(),
        };
        let hint = no_words_text(&result).unwrap();
        for part in [
            "spent its budget thinking",
            "412 characters of thinking, 128 tokens",
            "llm_max_new_tokens",
            "thinking off at the endpoint",
        ] {
            assert!(hint.contains(part), "{part}: {hint}");
        }
        // A model that ended by itself had budget left: a larger one is no way out.
        result.finish_reason = FinishReason::Stop;
        let hint = no_words_text(&result).unwrap();
        assert!(
            hint.contains("it only thought (412 characters of thinking, 128 tokens)"),
            "{hint}"
        );
        assert!(hint.contains("thinking off at the endpoint"), "{hint}");
        assert!(!hint.contains("llm_max_new_tokens"), "{hint}");
    }

    #[test]
    fn a_config_without_a_language_model_has_no_assistant() {
        assert!(Assistant::from_config(&Config::default()).is_none());
        for config in [
            Config {
                llm_base_url: Some("http://127.0.0.1:1".into()),
                ..Config::default()
            },
            Config {
                llm_backend: Some("lab".into()),
                ..Config::default()
            },
            Config {
                llm_model_dir: Some("/m".into()),
                ..Config::default()
            },
        ] {
            assert!(Assistant::from_config(&config).is_some());
        }
    }
}
