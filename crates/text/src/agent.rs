//! The family's agent loop (OmniAccelerANT TP-W6.3): a model and its tools take turns under step, token and time
//! budgets. Read tools run at once; a tool that acts waits for the user's approve or deny (owner, 2026-11-30). The loop
//! is a state machine the host advances, so the browser drives it without threads; [`run_blocking`] drives it natively.
//! Each generation gets the time left as its own `max_millis`, so it ends itself on every target; natively a timer
//! cancels a generation that does not (owner, 2026-12-01).

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use crate::{
    CancelToken, ChatMessage, FinishReason, GenerationOptions, TextBackend, TextError, ToolCall,
    ToolSpec,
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
}

impl Default for AgentOptions {
    fn default() -> Self {
        Self {
            max_steps: 8,
            max_tokens: 2048,
            max_millis: 120_000,
            tool_timeout_millis: 10_000,
            generation: GenerationOptions::default(),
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
        }
    }

    /// The conversation with every model turn and tool answer the run added.
    pub fn messages(&self) -> &[ChatMessage] {
        &self.messages
    }

    pub fn trace(&self) -> &[TraceEntry] {
        &self.trace
    }

    /// Takes the run one move further: a generation, one tool call, or the end.
    pub fn advance(
        &mut self,
        model: &mut dyn TextBackend,
        tools: &mut dyn ToolRegistry,
        clock: &dyn Clock,
        emit: &mut dyn FnMut(&AgentEvent),
    ) -> Progress {
        if self.finished {
            return Progress::Finished;
        }
        let mut out = Out {
            trace: Vec::new(),
            clock,
            emit,
        };
        let progress = self.move_once(model, tools, &mut out);
        self.trace.append(&mut out.trace);
        progress
    }

    fn move_once(
        &mut self,
        model: &mut dyn TextBackend,
        tools: &mut dyn ToolRegistry,
        out: &mut Out<'_>,
    ) -> Progress {
        let now = out.clock.now_millis();
        let started = *self.started.get_or_insert(now);
        if self.control.is_cancelled() {
            return self.end(out, AgentFinish::Cancelled);
        }
        let left = self.left(now.saturating_sub(started));
        // Time also ends a run that waits for an answer; steps and tokens only stop the next generation.
        if left.millis == 0 || self.control.is_timed_out() {
            return self.end(out, AgentFinish::Budget);
        }
        if !self.pending.is_empty() {
            return self.next_call(tools, out);
        }
        if left.steps == 0 || left.tokens == 0 {
            return self.end(out, AgentFinish::Budget);
        }
        out.send(AgentEvent::Step {
            index: self.steps,
            budget_left: left,
        });
        self.steps += 1;
        self.generate(model, tools, left, out)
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

    fn fail(&mut self, out: &mut Out<'_>, error: &TextError) -> Progress {
        self.finished = true;
        out.send(AgentEvent::Failed {
            failure_kind: error.kind().to_string(),
            message: error.to_string(),
        });
        Progress::Finished
    }

    /// One model turn with the registry's tools; its calls queue, its words stream as pieces.
    fn generate(
        &mut self,
        model: &mut dyn TextBackend,
        tools: &dyn ToolRegistry,
        left: BudgetLeft,
        out: &mut Out<'_>,
    ) -> Progress {
        let specs = tools.tools();
        let mut options = self.options.generation.clone();
        let capped = left.tokens < options.max_new_tokens;
        options.max_new_tokens = options.max_new_tokens.min(left.tokens);
        options.max_millis = Some(
            options
                .max_millis
                .map_or(left.millis, |m| m.min(left.millis)),
        );
        options.tools.clone_from(&specs);
        let token = self.control.0.generation.clone();
        let result = model.generate(&self.messages, &options, &token, &mut |text| {
            out.send(AgentEvent::Piece {
                text: text.to_string(),
            });
        });
        let result = match result {
            Ok(result) => result,
            Err(e) => return self.fail(out, &e),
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
        match result.finish_reason {
            _ if !self.pending.is_empty() => Progress::Continue,
            FinishReason::Length if capped || out_of_time => self.end(out, AgentFinish::Budget),
            FinishReason::Length => self.end(out, AgentFinish::Length),
            _ => self.end(out, AgentFinish::Stop),
        }
    }

    /// The first queued call: asked about, waited for, denied, or run.
    fn next_call(&mut self, tools: &mut dyn ToolRegistry, out: &mut Out<'_>) -> Progress {
        let Some(front) = self.pending.front_mut() else {
            return Progress::Continue;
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
                    return Progress::WaitingForApproval(id);
                }
                Some(Decision::Deny(reason)) => {
                    self.pending.pop_front();
                    let why = reason.map_or_else(
                        || "denied by the user".to_string(),
                        |r| format!("denied by the user: {r}"),
                    );
                    self.answer(out, &id, Err(why));
                    return Progress::Continue;
                }
                Some(Decision::Approve) => {}
            }
        }
        let Some(Pending { call, .. }) = self.pending.pop_front() else {
            return Progress::Continue;
        };
        let known = tools.tools().iter().any(|t| t.name == call.name);
        let outcome = if known {
            self.run_tool(tools, &call, out.clock)
        } else {
            Err(format!("no tool is named {:?}", call.name))
        };
        self.answer(out, &id, outcome);
        Progress::Continue
    }

    fn run_tool(
        &self,
        tools: &mut dyn ToolRegistry,
        call: &ToolCall,
        clock: &dyn Clock,
    ) -> Result<String, String> {
        let timeout = self
            .options
            .tool_timeout_millis
            .min(self.millis_left(clock));
        let start = clock.now_millis();
        let outcome = tools.call(call, timeout, &self.control.0.generation);
        let took = clock.now_millis().saturating_sub(start);
        if took > timeout {
            return Err(format!("{} timed out after {timeout} ms", call.name));
        }
        outcome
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
