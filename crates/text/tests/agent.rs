//! The agent loop on a fake model's fixed calls and a mocked registry; the same tests run natively and in wasm32.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use kataglyphis_text::agent::{
    Agent, AgentControl, AgentEvent, AgentFinish, AgentOptions, Clock, Progress, ToolRegistry,
};
use kataglyphis_text::{
    CancelToken, ChatMessage, FinishReason, GenerationOptions, GenerationResult, TextBackend,
    TextError, ToolCall, ToolChoice, ToolSpec,
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

/// A clock the fakes move: the model by `model_millis` a turn, a tool by its own cost.
#[derive(Clone, Default)]
struct FakeClock(Rc<Cell<u64>>);

impl FakeClock {
    fn pass(&self, millis: u64) {
        self.0.set(self.0.get() + millis);
    }
}

impl Clock for FakeClock {
    fn now_millis(&self) -> u64 {
        self.0.get()
    }
}

/// Answers each turn with the next of `turns`: calls by tool name, `words`, or a `thought` without any; the last turn repeats.
struct FakeModel {
    turns: Vec<Vec<&'static str>>,
    seen: Rc<RefCell<Vec<Vec<ChatMessage>>>>,
    clock: FakeClock,
    model_millis: u64,
    tokens: usize,
    /// Each turn's `max_millis`, as the loop passed it.
    budgets: Rc<RefCell<Vec<Option<u64>>>>,
    /// How many tools each turn offered.
    offered: Rc<RefCell<Vec<usize>>>,
    /// Each turn's `enable_thinking`.
    thinking: Rc<RefCell<Vec<Option<bool>>>>,
    /// Ends a turn at its `max_millis` with `length`, as GenAI and the endpoint do.
    honors_time: bool,
}

impl TextBackend for FakeModel {
    fn generate(
        &mut self,
        messages: &[ChatMessage],
        options: &GenerationOptions,
        _cancel: &CancelToken,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<GenerationResult, TextError> {
        let turn = self.seen.borrow().len().min(self.turns.len() - 1);
        self.seen.borrow_mut().push(messages.to_vec());
        self.budgets.borrow_mut().push(options.max_millis);
        self.offered.borrow_mut().push(options.tools.len());
        self.thinking.borrow_mut().push(options.enable_thinking);
        let allowed = options.max_millis.unwrap_or(u64::MAX);
        if self.honors_time && allowed < self.model_millis {
            self.clock.pass(allowed);
            return Ok(GenerationResult {
                text: String::new(),
                tokens: Vec::new(),
                finish_reason: FinishReason::Length,
                prompt_tokens: 0,
                completion_tokens: 1,
                time_to_first_token_ms: 0.0,
                decode_tokens_per_second: 0.0,
                thinking_chars: 0,
                thinking: String::new(),
                tool_calls: Vec::new(),
                server_reason: None,
            });
        }
        self.clock.pass(self.model_millis);
        let names = &self.turns[turn];
        let calls: Vec<ToolCall> = names
            .iter()
            .filter(|n| !["words", "thought"].contains(n))
            .enumerate()
            .map(|(i, name)| ToolCall {
                id: format!("t{turn}c{i}"),
                name: (*name).to_string(),
                arguments: r#"{"what":"cat"}"#.into(),
            })
            .collect();
        let text = if names.contains(&"words") {
            "all done"
        } else {
            ""
        };
        if !text.is_empty() {
            on_text(text);
        }
        let cut = (options.max_new_tokens as usize) < self.tokens;
        let finish_reason = match (cut, calls.is_empty()) {
            (true, _) => FinishReason::Length,
            (false, true) => FinishReason::Stop,
            (false, false) => FinishReason::ToolCalls,
        };
        Ok(GenerationResult {
            text: text.into(),
            tokens: Vec::new(),
            finish_reason,
            prompt_tokens: 0,
            completion_tokens: self.tokens.min(options.max_new_tokens as usize),
            time_to_first_token_ms: 0.0,
            decode_tokens_per_second: 0.0,
            thinking_chars: if names.contains(&"thought") { 7 } else { 0 },
            thinking: String::new(),
            tool_calls: if cut { Vec::new() } else { calls },
            server_reason: None,
        })
    }
}

/// `look` reads, `move` acts; each call costs `tool_millis` on the clock.
struct FakeTools {
    offered: &'static [&'static str],
    ran: Rc<RefCell<Vec<String>>>,
    clock: FakeClock,
    tool_millis: u64,
}

impl ToolRegistry for FakeTools {
    fn tools(&self) -> Vec<ToolSpec> {
        self.offered
            .iter()
            .map(|name| ToolSpec {
                name: (*name).into(),
                parameters: r#"{"type":"object"}"#.into(),
                acts: *name == "move",
                ..ToolSpec::default()
            })
            .collect()
    }

    fn call(
        &mut self,
        call: &ToolCall,
        _timeout: u64,
        _cancel: &CancelToken,
    ) -> Result<String, String> {
        self.clock.pass(self.tool_millis);
        self.ran.borrow_mut().push(call.name.clone());
        Ok(format!(r#"{{"{}":"ok"}}"#, call.name))
    }
}

struct Run {
    agent: Agent,
    model: FakeModel,
    tools: FakeTools,
    clock: FakeClock,
    control: AgentControl,
    events: Vec<AgentEvent>,
}

fn run(turns: Vec<Vec<&'static str>>, options: AgentOptions) -> Run {
    let clock = FakeClock::default();
    let control = AgentControl::default();
    Run {
        agent: Agent::new(
            vec![ChatMessage::user("find the cat")],
            options,
            control.clone(),
        ),
        model: FakeModel {
            turns,
            seen: Rc::default(),
            clock: clock.clone(),
            model_millis: 10,
            tokens: 4,
            budgets: Rc::default(),
            offered: Rc::default(),
            thinking: Rc::default(),
            honors_time: false,
        },
        tools: FakeTools {
            offered: &["look", "move"],
            ran: Rc::default(),
            clock: clock.clone(),
            tool_millis: 1,
        },
        clock,
        control,
        events: Vec::new(),
    }
}

impl Run {
    /// Advances until the run ends or waits for an answer.
    fn go(&mut self) -> Progress {
        loop {
            let events = &mut self.events;
            let progress =
                self.agent
                    .advance(&mut self.model, &mut self.tools, &self.clock, &mut |e| {
                        events.push(e.clone())
                    });
            if progress != Progress::Continue {
                return progress;
            }
        }
    }

    fn finish(&self) -> Option<AgentFinish> {
        match self.events.last() {
            Some(AgentEvent::Done { finish }) => Some(*finish),
            _ => None,
        }
    }

    fn kinds(&self) -> Vec<&'static str> {
        self.events
            .iter()
            .map(|e| match e {
                AgentEvent::Piece { .. } => "piece",
                AgentEvent::ToolCall { .. } => "tool_call",
                AgentEvent::ApprovalNeeded { .. } => "approval_needed",
                AgentEvent::ToolResult { .. } => "tool_result",
                AgentEvent::Step { .. } => "step",
                AgentEvent::Done { .. } => "done",
                AgentEvent::Failed { .. } => "failed",
            })
            .filter(|k| *k != "piece")
            .collect()
    }
}

#[test]
fn a_fixed_call_sequence_reads_freely_asks_before_acting_and_ends_in_words() {
    let mut r = run(
        vec![vec!["look"], vec!["move"], vec!["words"]],
        AgentOptions::default(),
    );
    assert_eq!(r.go(), Progress::WaitingForApproval("t1c0".into()));
    assert_eq!(
        *r.tools.ran.borrow(),
        ["look"],
        "the read tool ran without asking"
    );
    r.control.approve("t1c0");
    assert_eq!(r.go(), Progress::Finished);
    assert_eq!(*r.tools.ran.borrow(), ["look", "move"]);
    assert_eq!(
        r.kinds(),
        [
            "step",
            "tool_call",
            "tool_result",
            "step",
            "tool_call",
            "approval_needed",
            "tool_result",
            "step",
            "done"
        ]
    );
    assert_eq!(r.finish(), Some(AgentFinish::Stop));
    assert!(!r.agent.ran_out_of_time());
    let last = r.model.seen.borrow().last().unwrap().clone();
    let answers: Vec<_> = last
        .iter()
        .filter(|m| m.role == "tool")
        .map(|m| m.tool_call_id.clone().unwrap())
        .collect();
    assert_eq!(
        answers,
        ["t0c0", "t1c0"],
        "each tool answer reaches the model under its call"
    );
    assert!(matches!(
        &r.events[1],
        AgentEvent::ToolCall {
            needs_approval: false,
            ..
        }
    ));
    assert_eq!(
        r.agent.trace().len(),
        r.events.len(),
        "the trace holds every event"
    );
}

#[test]
fn a_denied_action_never_runs_and_the_model_reads_why() {
    let mut r = run(vec![vec!["move"], vec!["words"]], AgentOptions::default());
    assert_eq!(r.go(), Progress::WaitingForApproval("t0c0".into()));
    r.control.deny("t0c0", Some("not now".into()));
    assert_eq!(r.go(), Progress::Finished);
    assert!(r.tools.ran.borrow().is_empty());
    let denied = r.events.iter().find_map(|e| match e {
        AgentEvent::ToolResult {
            ok: false, error, ..
        } => error.clone(),
        _ => None,
    });
    assert_eq!(denied.as_deref(), Some("denied by the user: not now"));
    assert_eq!(r.finish(), Some(AgentFinish::Stop));
}

#[test]
fn a_cancel_ends_a_run_that_waits_for_approval() {
    let mut r = run(vec![vec!["move"]], AgentOptions::default());
    assert_eq!(r.go(), Progress::WaitingForApproval("t0c0".into()));
    r.control.cancel();
    assert_eq!(r.go(), Progress::Finished);
    assert_eq!(r.finish(), Some(AgentFinish::Cancelled));
    assert!(r.tools.ran.borrow().is_empty());
}

#[test]
fn the_step_budget_ends_a_model_that_keeps_calling() {
    let mut r = run(
        vec![vec!["look"]],
        AgentOptions {
            max_steps: 3,
            ..AgentOptions::default()
        },
    );
    assert_eq!(r.go(), Progress::Finished);
    assert_eq!(
        (r.model.seen.borrow().len(), r.finish()),
        (3, Some(AgentFinish::Budget))
    );
    assert!(!r.agent.ran_out_of_time(), "steps, not time, ended it");
    r.clock.pass(AgentOptions::default().max_millis);
    assert!(!r.agent.ran_out_of_time(), "judged at the end, not now");
}

/// LFM2.5 spent all its turns on calls and never answered (2026-12-25); without tools the last turn has only words left.
#[test]
fn the_last_turn_offers_no_tools_unless_the_host_forces_a_call() {
    let offered = |max_steps, tool_choice| {
        let mut r = run(
            vec![vec!["look"], vec!["look"], vec!["words"]],
            AgentOptions {
                max_steps,
                generation: GenerationOptions {
                    tool_choice,
                    ..GenerationOptions::default()
                },
                ..AgentOptions::default()
            },
        );
        assert_eq!(r.go(), Progress::Finished);
        let turns = r.model.offered.borrow().clone();
        (turns, r.finish())
    };
    let (stop, budget) = (Some(AgentFinish::Stop), Some(AgentFinish::Budget));
    assert_eq!(offered(3, ToolChoice::Auto), (vec![2, 2, 0], stop));
    assert_eq!(offered(4, ToolChoice::Auto), (vec![2, 2, 2], stop));
    // The only turn of a run has no tool's answer yet, so its call still runs.
    assert_eq!(offered(1, ToolChoice::Auto), (vec![2], budget));
    assert_eq!(offered(2, ToolChoice::Required), (vec![2, 2], budget));
}

#[test]
fn the_token_budget_caps_the_last_turn_and_ends_the_run() {
    let mut r = run(
        vec![vec!["look"]],
        AgentOptions {
            max_tokens: 10,
            ..AgentOptions::default()
        },
    );
    assert_eq!(r.go(), Progress::Finished);
    // 4 + 4 tokens, then a turn capped at 2 that the model could not finish.
    assert_eq!(
        (r.model.seen.borrow().len(), r.finish()),
        (3, Some(AgentFinish::Budget))
    );
    let steps: Vec<u32> = r
        .events
        .iter()
        .filter_map(|e| match e {
            AgentEvent::Step { budget_left, .. } => Some(budget_left.tokens),
            _ => None,
        })
        .collect();
    assert_eq!(steps, [10, 6, 2]);
    assert!(!r.agent.ran_out_of_time(), "tokens, not time, ended it");
}

#[test]
fn the_time_budget_ends_the_run_between_moves() {
    let mut r = run(
        vec![vec!["look"]],
        AgentOptions {
            max_millis: 25,
            ..AgentOptions::default()
        },
    );
    assert_eq!(r.go(), Progress::Finished);
    assert_eq!(r.finish(), Some(AgentFinish::Budget));
    assert_eq!(
        r.model.seen.borrow().len(),
        3,
        "10 ms a turn and 1 ms a call pass 25 ms in the third turn"
    );
    assert!(r.agent.ran_out_of_time());
}

#[test]
fn each_generation_gets_the_time_left_as_its_own_budget() {
    let mut r = run(
        vec![vec!["look"], vec!["look"], vec!["words"]],
        AgentOptions {
            max_millis: 100,
            ..AgentOptions::default()
        },
    );
    assert_eq!(r.go(), Progress::Finished);
    // 10 ms a turn and 1 ms a call.
    assert_eq!(*r.model.budgets.borrow(), [Some(100), Some(89), Some(78)]);
    assert_eq!(r.finish(), Some(AgentFinish::Stop));
}

#[test]
fn every_turn_has_thinking_off_unless_the_host_asks_for_it() {
    let mut r = run(vec![vec!["look"], vec!["words"]], AgentOptions::default());
    assert_eq!(r.go(), Progress::Finished);
    assert_eq!(*r.model.thinking.borrow(), [Some(false), Some(false)]);
    let mut options = AgentOptions::default();
    options.generation.enable_thinking = Some(true);
    let mut r = run(vec![vec!["words"]], options);
    assert_eq!(r.go(), Progress::Finished);
    assert_eq!(*r.model.thinking.borrow(), [Some(true)]);
}

#[test]
fn a_generation_its_own_time_budget_ends_ends_the_run_as_budget() {
    let mut r = run(
        vec![vec!["look"]],
        AgentOptions {
            max_millis: 120,
            ..AgentOptions::default()
        },
    );
    r.model.model_millis = 50;
    r.model.honors_time = true;
    assert_eq!(r.go(), Progress::Finished);
    assert_eq!(*r.model.budgets.borrow(), [Some(120), Some(69), Some(18)]);
    assert_eq!(
        r.finish(),
        Some(AgentFinish::Budget),
        "not length: time cut it"
    );
    assert_eq!(r.clock.now_millis(), 120);
    assert!(r.agent.ran_out_of_time());
    // Judged at the end: time that passes after it does not turn the answer into a time-out, nor back.
    r.clock.pass(1000);
    assert!(r.agent.ran_out_of_time());
}

#[test]
fn a_tool_that_outlasts_its_timeout_is_a_failure_the_model_reads() {
    let mut r = run(
        vec![vec!["look"], vec!["words"]],
        AgentOptions {
            tool_timeout_millis: 5,
            ..AgentOptions::default()
        },
    );
    r.tools.tool_millis = 6;
    assert_eq!(r.go(), Progress::Finished);
    let timed_out = r.events.iter().any(|e| matches!(e,
        AgentEvent::ToolResult { ok: false, error: Some(why), .. } if why.contains("timed out after 5 ms")));
    assert!(timed_out, "{:?}", r.events);
}

#[test]
fn a_call_to_no_tool_is_answered_with_an_error_and_never_run() {
    let mut r = run(vec![vec!["fly"], vec!["words"]], AgentOptions::default());
    assert_eq!(r.go(), Progress::Finished);
    assert!(r.tools.ran.borrow().is_empty());
    assert!(r
        .events
        .iter()
        .any(|e| matches!(e, AgentEvent::ToolResult { ok: false, .. })));
}

#[test]
fn a_failed_generation_ends_the_run_with_its_kind() {
    struct Broken;
    impl TextBackend for Broken {
        fn generate(
            &mut self,
            _: &[ChatMessage],
            _: &GenerationOptions,
            _: &CancelToken,
            _: &mut dyn FnMut(&str),
        ) -> Result<GenerationResult, TextError> {
            Err(TextError::EndpointUnreachable("gone".into()))
        }
    }
    let mut r = run(vec![vec!["words"]], AgentOptions::default());
    let events = &mut r.events;
    let progress = r
        .agent
        .advance(&mut Broken, &mut r.tools, &r.clock, &mut |e| {
            events.push(e.clone())
        });
    assert_eq!(progress, Progress::Finished);
    assert!(
        matches!(r.events.last(), Some(AgentEvent::Failed { failure_kind, .. }) if failure_kind == "endpoint_unreachable")
    );
}

/// A last reply without words fails the run where the host named its budget setting; `/ask` words such a reply itself.
#[test]
fn a_reply_that_only_thought_fails_the_run_of_a_host_that_names_its_budget() {
    let ends = |budget_knob, max_tokens| {
        let mut r = run(
            vec![vec!["look"], vec!["thought"]],
            AgentOptions {
                max_tokens,
                budget_knob,
                ..AgentOptions::default()
            },
        );
        assert_eq!(r.go(), Progress::Finished);
        r.events.pop()
    };
    let done = |finish| Some(AgentEvent::Done { finish });
    let unnamed = AgentOptions::default().budget_knob;
    assert_eq!(ends(unnamed, 2048), done(AgentFinish::Stop));
    assert_eq!(
        ends(Some("max_new_tokens"), 2048),
        Some(AgentEvent::Failed {
            failure_kind: "no_answer".into(),
            message:
                "the model gave no answer (finish_reason stop): it only thought (7 characters of \
                      thinking, 4 tokens); switch thinking off at the endpoint"
                    .into(),
        })
    );
    // The first turn leaves 2 of the run's 6 tokens, so the run's own limit cuts the second.
    assert_eq!(ends(Some("max_new_tokens"), 6), done(AgentFinish::Budget));
}

/// A chat is one turn without tools: a call that nothing can run or answer leaves its reader with nothing.
#[test]
fn a_call_is_no_answer_in_the_last_turn_of_a_run_without_tools() {
    let offers = |offered, turns, max_steps, budget_knob| {
        let mut r = run(
            turns,
            AgentOptions {
                max_steps,
                budget_knob,
                ..AgentOptions::default()
            },
        );
        r.tools.offered = offered;
        assert_eq!(r.go(), Progress::Finished);
        r.events
    };
    let ends = |turns, max_steps, budget_knob| offers(&[], turns, max_steps, budget_knob);
    let knob = Some("max_new_tokens");
    let chat = ends(vec![vec!["thought", "look"]], 1, knob);
    assert_eq!(chat.len(), 2, "no call is reported: {chat:?}");
    assert_eq!(
        chat[1],
        AgentEvent::Failed {
            failure_kind: "no_answer".into(),
            message: "the model gave no answer (finish_reason tool_calls): it only thought (7 characters of \
                      thinking, 4 tokens); switch thinking off at the endpoint"
                .into(),
        }
    );
    let last = |events: Vec<AgentEvent>| events.last().cloned();
    let done = |finish| Some(AgentEvent::Done { finish });
    let words = vec![vec!["words", "look"]];
    assert_eq!(last(ends(words, 1, knob)), done(AgentFinish::Budget));
    // With a turn left the model reads that there is no such tool, and answers.
    let told = vec![vec!["look"], vec!["words"]];
    assert_eq!(last(ends(told, 2, knob)), done(AgentFinish::Stop));
    let unnamed = ends(vec![vec!["look"]], 1, None);
    assert_eq!(last(unnamed), done(AgentFinish::Budget));
    let offered = offers(&["look"], vec![vec!["look"]], 1, knob);
    assert_eq!(last(offered), done(AgentFinish::Budget), "its tool ran");
}

/// Natively the loop waits on its control: a cancel from another thread ends the wait for an approval.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_cancel_from_another_thread_ends_a_blocking_run() {
    use kataglyphis_text::agent::run_blocking;
    let mut r = run(vec![vec!["move"]], AgentOptions::default());
    let control = r.control.clone();
    let canceller = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(30));
        control.cancel();
    });
    let events = &mut r.events;
    run_blocking(
        &mut r.agent,
        &mut r.model,
        &mut r.tools,
        &r.clock,
        &mut |e| events.push(e.clone()),
    );
    canceller.join().unwrap();
    assert_eq!(r.finish(), Some(AgentFinish::Cancelled));
}

/// An approval from another thread lets a blocking run go on to its end.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn an_approval_from_another_thread_runs_the_action() {
    use kataglyphis_text::agent::run_blocking;
    let mut r = run(vec![vec!["move"], vec!["words"]], AgentOptions::default());
    let control = r.control.clone();
    let approver = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(30));
        control.approve("t0c0");
    });
    let events = &mut r.events;
    run_blocking(
        &mut r.agent,
        &mut r.model,
        &mut r.tools,
        &r.clock,
        &mut |e| events.push(e.clone()),
    );
    approver.join().unwrap();
    assert_eq!(
        (r.tools.ran.borrow().clone(), r.finish()),
        (vec!["move".to_string()], Some(AgentFinish::Stop))
    );
}

/// Natively a timer backs the time budget up: a generation that ignores its own `max_millis` is cancelled at the
/// deadline, and the run ends as `budget`, not `cancelled`.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_timer_ends_a_generation_that_ignores_its_time_budget() {
    use kataglyphis_text::agent::{run_blocking, SystemClock};
    use std::time::{Duration, Instant};
    struct Endless;
    impl TextBackend for Endless {
        fn generate(
            &mut self,
            _: &[ChatMessage],
            _: &GenerationOptions,
            cancel: &CancelToken,
            on_text: &mut dyn FnMut(&str),
        ) -> Result<GenerationResult, TextError> {
            let give_up = Instant::now() + Duration::from_secs(20);
            while !cancel.is_cancelled() && Instant::now() < give_up {
                on_text("a");
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(GenerationResult {
                text: String::new(),
                tokens: Vec::new(),
                finish_reason: FinishReason::Cancelled,
                prompt_tokens: 0,
                completion_tokens: 1,
                time_to_first_token_ms: 0.0,
                decode_tokens_per_second: 0.0,
                thinking_chars: 0,
                thinking: String::new(),
                tool_calls: Vec::new(),
                server_reason: None,
            })
        }
    }
    let mut r = run(
        vec![vec!["words"]],
        AgentOptions {
            max_millis: 200,
            ..AgentOptions::default()
        },
    );
    let started = Instant::now();
    let events = &mut r.events;
    run_blocking(
        &mut r.agent,
        &mut Endless,
        &mut r.tools,
        &SystemClock::default(),
        &mut |e| events.push(e.clone()),
    );
    assert_eq!(r.finish(), Some(AgentFinish::Budget));
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    assert!(!r.control.is_cancelled(), "the timer is no user's cancel");
    assert!(r.control.is_timed_out());
    assert!(r.agent.ran_out_of_time());
}
