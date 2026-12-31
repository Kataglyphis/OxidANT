//! The family's agent loop (OmniAccelerANT TP-W6.3): a model and its tools take turns under step, token and time
//! budgets. Read tools run at once; a tool that acts waits for the user's approve or deny (owner, 2026-11-30). The loop
//! is a state machine the host advances, so the browser drives it without threads; [`run_blocking`] drives it natively.
//! [`Agent::advance`] runs the model and the tools itself; a host whose backends are async (the browser's ORT Web
//! loop and tool round trips) takes [`Agent::next`] and answers with [`Agent::generated`] and [`Agent::tool_done`].
//! Each generation gets the time left as its own `max_millis`, so it ends itself on every target; natively a timer
//! cancels a generation that does not (owner, 2026-12-01).

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use crate::{
    CancelToken, ChatMessage, FinishReason, GenerationOptions, GenerationResult, TextBackend,
    TextError, ToolCall, ToolChoice, ToolSpec,
};

/// What the loop reports, in order; every surface renders exactly these (the target-parity plan's event shape).
#[derive(Debug, Clone, PartialEq)]
pub enum AgentEvent {
    Piece {
        text: String,
    },
    ToolCall {
        call_id: String,
        name: String,
        arguments_json: String,
        needs_approval: bool,
    },
    ApprovalNeeded {
        call_id: String,
    },
    ToolResult {
        call_id: String,
        ok: bool,
        content_json: String,
        error: Option<String>,
    },
    Step {
        index: u32,
        budget_left: BudgetLeft,
    },
    Done {
        finish: AgentFinish,
    },
    Failed {
        failure_kind: String,
        message: String,
    },
}

/// What is left when a step starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetLeft {
    pub steps: u32,
    pub tokens: u32,
    pub millis: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentFinish {
    Stop,
    Length,
    Budget,
    Cancelled,
}

impl AgentFinish {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::Length => "length",
            Self::Budget => "budget",
            Self::Cancelled => "cancelled",
        }
    }
}

/// The run's limits; `generation` holds the sampling, its `max_new_tokens` capped by the tokens left.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentOptions {
    /// Model turns, each one generation.
    pub max_steps: u32,
    /// Completion tokens over all steps.
    pub max_tokens: u32,
    /// Wall time of the whole run.
    pub max_millis: u64,
    /// One tool call; a later result is a failure the model reads.
    pub tool_timeout_millis: u64,
    pub generation: GenerationOptions,
    /// The budget setting a last reply without words names as it fails the run (`no_answer`); `None` ends it as `done`.
    pub budget_knob: Option<&'static str>,
}

impl Default for AgentOptions {
    fn default() -> Self {
        Self {
            max_steps: 8,
            max_tokens: 2048,
            max_millis: 120_000,
            tool_timeout_millis: 10_000,
            generation: GenerationOptions::default(),
            budget_knob: None,
        }
    }
}

/// The host's tools. `call` returns the result as JSON text, or the error the model reads; it should end by
/// `timeout_millis` and at `cancel`, and a result that comes later is discarded as a timeout.
pub trait ToolRegistry {
    fn tools(&self) -> Vec<ToolSpec>;
    fn call(
        &mut self,
        call: &ToolCall,
        timeout_millis: u64,
        cancel: &CancelToken,
    ) -> Result<String, String>;
}

/// Milliseconds from any fixed start; the browser has no `Instant`, so the host passes its clock.
pub trait Clock {
    fn now_millis(&self) -> u64;
}

/// The native clock.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Copy)]
pub struct SystemClock(std::time::Instant);

#[cfg(not(target_arch = "wasm32"))]
impl Default for SystemClock {
    fn default() -> Self {
        Self(std::time::Instant::now())
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Clock for SystemClock {
    fn now_millis(&self) -> u64 {
        u64::try_from(self.0.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Decision {
    Approve,
    Deny(Option<String>),
}

/// Cancel and the approval answers, from any thread; clones share one run.
#[derive(Debug, Clone, Default)]
pub struct AgentControl(Arc<Shared>);

#[derive(Debug, Default)]
struct Shared {
    cancelled: AtomicBool,
    timed_out: AtomicBool,
    generation: CancelToken,
    decisions: Mutex<HashMap<String, Decision>>,
    answered: Condvar,
}

impl AgentControl {
    /// Ends the run: the running generation after its token, a waiting approval at once.
    pub fn cancel(&self) {
        self.0.cancelled.store(true, Ordering::SeqCst);
        self.0.generation.cancel();
        self.0.answered.notify_all();
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.cancelled.load(Ordering::SeqCst)
    }

    /// The time backstop: ends the running generation and the run with `budget`, not `cancelled`.
    pub fn time_out(&self) {
        self.0.timed_out.store(true, Ordering::SeqCst);
        self.0.generation.cancel();
        self.0.answered.notify_all();
    }

    pub fn is_timed_out(&self) -> bool {
        self.0.timed_out.load(Ordering::SeqCst)
    }

    pub fn approve(&self, call_id: &str) {
        self.decide(call_id, Decision::Approve);
    }

    pub fn deny(&self, call_id: &str, reason: Option<String>) {
        self.decide(call_id, Decision::Deny(reason));
    }

    fn decide(&self, call_id: &str, decision: Decision) {
        self.decisions().insert(call_id.to_string(), decision);
        self.0.answered.notify_all();
    }

    fn decisions(&self) -> std::sync::MutexGuard<'_, HashMap<String, Decision>> {
        self.0
            .decisions
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn take(&self, call_id: &str) -> Option<Decision> {
        self.decisions().remove(call_id)
    }

    /// Waits up to `millis` for any answer or a cancel; the browser never waits, it advances on its events.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn wait(&self, call_id: &str, millis: u64) {
        let guard = self.decisions();
        let _ = self.0.answered.wait_timeout_while(
            guard,
            std::time::Duration::from_millis(millis),
            |d| !d.contains_key(call_id) && !self.is_cancelled() && !self.is_timed_out(),
        );
    }
}

/// What one [`Agent::advance`] left: more to do, an approval to wait for, or the end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Progress {
    Continue,
    WaitingForApproval(String),
    Finished,
}

/// What the host does next when it runs the model and the tools itself.
#[derive(Debug, Clone, PartialEq)]
pub enum Next {
    /// One model turn over `messages`; answer with [`Agent::generated`], streaming its words with [`Agent::piece`].
    Generate {
        messages: Vec<ChatMessage>,
        options: GenerationOptions,
    },
    /// Run `call` and answer with [`Agent::tool_done`] within `timeout_millis`; an act comes only once approved.
    Tool {
        call: ToolCall,
        timeout_millis: u64,
    },
    /// A generation or a tool runs; nothing moves until its answer.
    Busy,
    Progress(Progress),
}

/// What the run waits for while the host works.
#[derive(Debug, Clone)]
enum Running {
    Generation {
        specs: Vec<ToolSpec>,
        capped: bool,
    },
    Tool {
        call: ToolCall,
        started: u64,
        timeout: u64,
    },
}

/// One entry of the run's trace: when it happened and what.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceEntry {
    pub millis: u64,
    pub event: AgentEvent,
}

/// A call the model made that has not run yet.
#[derive(Debug, Clone)]
struct Pending {
    call: ToolCall,
    acts: bool,
    asked: bool,
}

/// One run of the loop: the conversation so far, what is left and what waits.
#[derive(Debug)]
pub struct Agent {
    messages: Vec<ChatMessage>,
    options: AgentOptions,
    control: AgentControl,
    started: Option<u64>,
    steps: u32,
    tokens: u32,
    pending: VecDeque<Pending>,
    trace: Vec<TraceEntry>,
    finished: bool,
    running: Option<Running>,
}

impl Agent {
    pub fn new(messages: Vec<ChatMessage>, options: AgentOptions, control: AgentControl) -> Self {
        Self {
            messages,
            options,
            control,
            started: None,
            steps: 0,
            tokens: 0,
            pending: VecDeque::new(),
            trace: Vec::new(),
            finished: false,
            running: None,
        }
    }

    /// The conversation with every model turn and tool answer the run added.
    pub fn messages(&self) -> &[ChatMessage] {
        &self.messages
    }

    pub fn trace(&self) -> &[TraceEntry] {
        &self.trace
    }

    /// Whether the run ended as `budget` because its time ran out, judged by its clock at that end, not now.
    pub fn ran_out_of_time(&self) -> bool {
        let Some(started) = self.started else {
            return false;
        };
        self.trace.last().is_some_and(|end| {
            matches!(
                end.event,
                AgentEvent::Done {
                    finish: AgentFinish::Budget
                }
            ) && (self.control.is_timed_out()
                || end.millis.saturating_sub(started) >= self.options.max_millis)
        })
    }

    /// Takes the run one move further: a generation, one tool call, or the end.
    pub fn advance(
        &mut self,
        model: &mut dyn TextBackend,
        tools: &mut dyn ToolRegistry,
        clock: &dyn Clock,
        emit: &mut dyn FnMut(&AgentEvent),
    ) -> Progress {
        match self.next(&tools.tools(), clock, emit) {
            Next::Progress(progress) => progress,
            Next::Busy => Progress::Continue,
            Next::Generate { messages, options } => {
                let token = self.control.0.generation.clone();
                let result = self.recorded(clock, emit, |_, out| {
                    model.generate(&messages, &options, &token, &mut |text| {
                        out.send(AgentEvent::Piece {
                            text: text.to_string(),
                        });
                    })
                });
                self.generated(result, clock, emit)
            }
            Next::Tool {
                call,
                timeout_millis,
            } => {
                let outcome = tools.call(&call, timeout_millis, &self.control.0.generation);
                self.tool_done(&call.id, outcome, clock, emit)
            }
        }
    }

    /// The next move for a host that runs the model and the tools; `tools` are the registry's specs.
    pub fn next(
        &mut self,
        tools: &[ToolSpec],
        clock: &dyn Clock,
        emit: &mut dyn FnMut(&AgentEvent),
    ) -> Next {
        if self.finished {
            return Next::Progress(Progress::Finished);
        }
        self.recorded(clock, emit, |agent, out| agent.move_once(tools, out))
    }

    /// One piece of the running generation's words, as the host's backend streams them.
    pub fn piece(&mut self, text: &str, clock: &dyn Clock, emit: &mut dyn FnMut(&AgentEvent)) {
        if matches!(self.running, Some(Running::Generation { .. })) {
            self.recorded(clock, emit, |_, out| {
                out.send(AgentEvent::Piece {
                    text: text.to_string(),
                });
            });
        }
    }

    /// The running generation's outcome; its calls queue, and the run ends unless it made any.
    pub fn generated(
        &mut self,
        result: Result<GenerationResult, TextError>,
        clock: &dyn Clock,
        emit: &mut dyn FnMut(&AgentEvent),
    ) -> Progress {
        let Some(Running::Generation { specs, capped }) = self.running.take() else {
            return self.idle();
        };
        self.recorded(clock, emit, |agent, out| {
            agent.after_generation(result, &specs, capped, out)
        })
    }

    /// The outcome of the running call `call_id`; one that came after its timeout is a failure the model reads.
    pub fn tool_done(
        &mut self,
        call_id: &str,
        outcome: Result<String, String>,
        clock: &dyn Clock,
        emit: &mut dyn FnMut(&AgentEvent),
    ) -> Progress {
        let Some(Running::Tool {
            call,
            started,
            timeout,
        }) = self
            .running
            .take_if(|r| matches!(r, Running::Tool { call, .. } if call.id == call_id))
        else {
            return self.idle();
        };
        let took = clock.now_millis().saturating_sub(started);
        let outcome = if took > timeout {
            Err(format!("{} timed out after {timeout} ms", call.name))
        } else {
            outcome
        };
        self.recorded(clock, emit, |agent, out| {
            agent.answer(out, call_id, outcome)
        });
        Progress::Continue
    }

    /// What a stray answer leaves: the run as it was.
    fn idle(&self) -> Progress {
        if self.finished {
            Progress::Finished
        } else {
            Progress::Continue
        }
    }

    /// Runs `f` with an [`Out`] whose events join the trace.
    fn recorded<R>(
        &mut self,
        clock: &dyn Clock,
        emit: &mut dyn FnMut(&AgentEvent),
        f: impl FnOnce(&mut Self, &mut Out<'_>) -> R,
    ) -> R {
        let mut out = Out {
            trace: Vec::new(),
            clock,
            emit,
        };
        let r = f(self, &mut out);
        self.trace.append(&mut out.trace);
        r
    }

    fn move_once(&mut self, tools: &[ToolSpec], out: &mut Out<'_>) -> Next {
        let now = out.clock.now_millis();
        let started = *self.started.get_or_insert(now);
        if self.control.is_cancelled() {
            self.running = None;
            return Next::Progress(self.end(out, AgentFinish::Cancelled));
        }
        let left = self.left(now.saturating_sub(started));
        // Time also ends a run that waits for an answer; steps and tokens only stop the next generation.
        if left.millis == 0 || self.control.is_timed_out() {
            self.running = None;
            return Next::Progress(self.end(out, AgentFinish::Budget));
        }
        if self.running.is_some() {
            return Next::Busy;
        }
        if !self.pending.is_empty() {
            return self.next_call(tools, out);
        }
        if left.steps == 0 || left.tokens == 0 {
            return Next::Progress(self.end(out, AgentFinish::Budget));
        }
        out.send(AgentEvent::Step {
            index: self.steps,
            budget_left: left,
        });
        self.steps += 1;
        self.turn(tools, left)
    }

    fn left(&self, elapsed: u64) -> BudgetLeft {
        BudgetLeft {
            steps: self.options.max_steps.saturating_sub(self.steps),
            tokens: self.options.max_tokens.saturating_sub(self.tokens),
            millis: self.options.max_millis.saturating_sub(elapsed),
        }
    }

    /// Wall time left now; the whole budget before the first move.
    fn millis_left(&self, clock: &dyn Clock) -> u64 {
        self.started.map_or(self.options.max_millis, |s| {
            self.left(clock.now_millis().saturating_sub(s)).millis
        })
    }

    fn end(&mut self, out: &mut Out<'_>, finish: AgentFinish) -> Progress {
        self.finished = true;
        out.send(AgentEvent::Done { finish });
        Progress::Finished
    }

    fn fail(&mut self, out: &mut Out<'_>, kind: &str, message: String) -> Progress {
        self.finished = true;
        out.send(AgentEvent::Failed {
            failure_kind: kind.to_string(),
            message,
        });
        Progress::Finished
    }

    /// One model turn with the registry's tools, the run's last one without; its calls queue, its words stream as pieces.
    fn turn(&mut self, tools: &[ToolSpec], left: BudgetLeft) -> Next {
        let mut options = self.options.generation.clone();
        let capped = left.tokens < options.max_new_tokens;
        options.max_new_tokens = options.max_new_tokens.min(left.tokens);
        options.max_millis = Some(
            options
                .max_millis
                .map_or(left.millis, |m| m.min(left.millis)),
        );
        // The last turn after a tool's answer offers none, so a model that keeps calling must put it into words.
        let must_answer =
            left.steps == 1 && self.steps > 1 && options.tool_choice == ToolChoice::Auto;
        let specs = if must_answer {
            Vec::new()
        } else {
            tools.to_vec()
        };
        options.tools.clone_from(&specs);
        // Thinking spent a turn's budget before the call or the answer came (owner 2026-12-02); a host may still ask.
        options.enable_thinking.get_or_insert(false);
        self.running = Some(Running::Generation { specs, capped });
        Next::Generate {
            messages: self.messages.clone(),
            options,
        }
    }

    fn after_generation(
        &mut self,
        result: Result<GenerationResult, TextError>,
        specs: &[ToolSpec],
        capped: bool,
        out: &mut Out<'_>,
    ) -> Progress {
        let result = match result {
            Ok(result) => result,
            Err(e) => return self.fail(out, e.kind(), e.to_string()),
        };
        self.tokens = self
            .tokens
            .saturating_add(u32::try_from(result.completion_tokens).unwrap_or(u32::MAX));
        if self.control.is_cancelled() {
            return self.end(out, AgentFinish::Cancelled);
        }
        let out_of_time = self.millis_left(out.clock) == 0 || self.control.is_timed_out();
        if result.finish_reason == FinishReason::Cancelled {
            let finish = if out_of_time {
                AgentFinish::Budget
            } else {
                AgentFinish::Cancelled
            };
            return self.end(out, finish);
        }
        let knob = self.options.budget_knob;
        // Without tools nothing runs a call, and after the last turn nothing can tell the model so.
        if !result.tool_calls.is_empty() && specs.is_empty() && self.steps >= self.options.max_steps
        {
            if let Some(why) = knob.and_then(|knob| result.no_words(knob)) {
                return self.fail(out, "no_answer", why);
            }
        }
        let no_answer = knob.and_then(|knob| result.no_answer(knob));
        self.messages.push(ChatMessage::assistant_calls(
            result.text.clone(),
            result.tool_calls.clone(),
        ));
        for call in result.tool_calls {
            let acts = specs
                .iter()
                .find(|s| s.name == call.name)
                .is_some_and(|s| s.acts);
            out.send(AgentEvent::ToolCall {
                call_id: call.id.clone(),
                name: call.name.clone(),
                arguments_json: call.arguments.clone(),
                needs_approval: acts,
            });
            self.pending.push_back(Pending {
                call,
                acts,
                asked: false,
            });
        }
        let finish = match result.finish_reason {
            _ if !self.pending.is_empty() => return Progress::Continue,
            FinishReason::Length if capped || out_of_time => AgentFinish::Budget,
            FinishReason::Length => AgentFinish::Length,
            _ => AgentFinish::Stop,
        };
        match no_answer {
            // The run's own limit cut a `budget` end, so the setting `why` names would not help.
            Some(why) if finish != AgentFinish::Budget => self.fail(out, "no_answer", why),
            _ => self.end(out, finish),
        }
    }

    /// The first queued call: asked about, waited for, denied, or handed to the host to run.
    fn next_call(&mut self, tools: &[ToolSpec], out: &mut Out<'_>) -> Next {
        let Some(front) = self.pending.front_mut() else {
            return Next::Progress(Progress::Continue);
        };
        let id = front.call.id.clone();
        if front.acts {
            match self.control.take(&id) {
                None => {
                    if !front.asked {
                        front.asked = true;
                        out.send(AgentEvent::ApprovalNeeded {
                            call_id: id.clone(),
                        });
                    }
                    return Next::Progress(Progress::WaitingForApproval(id));
                }
                Some(Decision::Deny(reason)) => {
                    self.pending.pop_front();
                    let why = reason.map_or_else(
                        || "denied by the user".to_string(),
                        |r| format!("denied by the user: {r}"),
                    );
                    self.answer(out, &id, Err(why));
                    return Next::Progress(Progress::Continue);
                }
                Some(Decision::Approve) => {}
            }
        }
        let Some(Pending { call, .. }) = self.pending.pop_front() else {
            return Next::Progress(Progress::Continue);
        };
        if !tools.iter().any(|t| t.name == call.name) {
            self.answer(out, &id, Err(format!("no tool is named {:?}", call.name)));
            return Next::Progress(Progress::Continue);
        }
        let timeout = self
            .options
            .tool_timeout_millis
            .min(self.millis_left(out.clock));
        self.running = Some(Running::Tool {
            call: call.clone(),
            started: out.clock.now_millis(),
            timeout,
        });
        Next::Tool {
            call,
            timeout_millis: timeout,
        }
    }

    /// Reports a call's outcome and hands it to the model as the tool's message; an error is `{"error": …}`.
    fn answer(&mut self, out: &mut Out<'_>, call_id: &str, outcome: Result<String, String>) {
        let (ok, content_json, error) = match outcome {
            Ok(content) => (true, content, None),
            Err(why) => (
                false,
                serde_json::json!({ "error": why }).to_string(),
                Some(why),
            ),
        };
        self.messages
            .push(ChatMessage::tool_result(call_id, content_json.clone()));
        out.send(AgentEvent::ToolResult {
            call_id: call_id.to_string(),
            ok,
            content_json,
            error,
        });
    }
}

/// Where events go: the host's `emit`, and the trace this move adds.
struct Out<'a> {
    trace: Vec<TraceEntry>,
    clock: &'a dyn Clock,
    emit: &'a mut dyn FnMut(&AgentEvent),
}

impl Out<'_> {
    fn send(&mut self, event: AgentEvent) {
        (self.emit)(&event);
        self.trace.push(TraceEntry {
            millis: self.clock.now_millis(),
            event,
        });
    }
}

/// Runs `agent` to its end on this thread, waiting for approvals on its control; native only.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_blocking(
    agent: &mut Agent,
    model: &mut dyn TextBackend,
    tools: &mut dyn ToolRegistry,
    clock: &dyn Clock,
    emit: &mut dyn FnMut(&AgentEvent),
) {
    // Short, so the time budget ends a wait for an answer that never comes.
    const POLL_MILLIS: u64 = 50;
    let _backstop = Backstop::start(agent.control.clone(), agent.millis_left(clock));
    loop {
        match agent.advance(model, tools, clock, emit) {
            Progress::Finished => return,
            Progress::Continue => {}
            Progress::WaitingForApproval(id) => agent.control.wait(&id, POLL_MILLIS),
        }
    }
}

/// Times the run out at its deadline, for a backend or a tool that does not end by itself; dropped, it stops waiting.
#[cfg(not(target_arch = "wasm32"))]
struct Backstop {
    done: Option<std::sync::mpsc::Sender<()>>,
    timer: Option<std::thread::JoinHandle<()>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Backstop {
    fn start(control: AgentControl, millis: u64) -> Self {
        let (done, wait) = std::sync::mpsc::channel::<()>();
        let timer = std::thread::Builder::new()
            .name("agent-backstop".into())
            .spawn(move || {
                let at = std::time::Duration::from_millis(millis);
                if wait.recv_timeout(at) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                    control.time_out();
                }
            })
            .ok();
        Self {
            done: Some(done),
            timer,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for Backstop {
    fn drop(&mut self) {
        drop(self.done.take());
        if let Some(timer) = self.timer.take() {
            let _ = timer.join();
        }
    }
}
