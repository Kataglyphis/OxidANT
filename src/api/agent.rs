//! flutter_rust_bridge surface for `kataglyphis_text::agent`: one run at a time, its events flat for Dart. Dart runs
//! the tools: it answers each `tool_call` with `agent_tool_result`, an acting one only after the user approved it.

use crate::api::text::{TextMessage, TextOptions, TextSource, TextTool};
use crate::frb_generated::StreamSink;

/// Which of the shared agent events an [`AgentEventItem`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentEventKind {
    Piece,
    ToolCall,
    ApprovalNeeded,
    ToolResult,
    Step,
    Done,
    Failed,
}

/// One agent event; `kind` says which fields it sets, as `docs/text.md` § The agent loop lists them.
#[derive(Clone, Debug, PartialEq)]
pub struct AgentEventItem {
    pub kind: AgentEventKind,
    pub text: Option<String>,
    pub call_id: Option<String>,
    pub name: Option<String>,
    pub arguments_json: Option<String>,
    pub needs_approval: bool,
    pub ok: Option<bool>,
    pub content_json: Option<String>,
    pub error: Option<String>,
    pub step_index: Option<u32>,
    pub steps_left: Option<u32>,
    pub tokens_left: Option<u32>,
    pub millis_left: Option<u64>,
    /// `stop`, `length`, `budget` or `cancelled`.
    pub finish: Option<String>,
    pub failure_kind: Option<String>,
    pub message: Option<String>,
}

/// The run's budgets and each turn's generation options.
pub struct AgentRunOptions {
    pub max_steps: u32,
    pub max_tokens: u32,
    pub max_millis: u64,
    pub tool_timeout_millis: u64,
    pub generation: TextOptions,
}

#[flutter_rust_bridge::frb(sync)]
pub fn agent_default_options() -> AgentRunOptions {
    let defaults = kataglyphis_text::agent::AgentOptions::default();
    AgentRunOptions {
        max_steps: defaults.max_steps,
        max_tokens: defaults.max_tokens,
        max_millis: defaults.max_millis,
        tool_timeout_millis: defaults.tool_timeout_millis,
        generation: crate::api::text::text_default_options(),
    }
}

/// Runs the agent to its end, its events into `sink`; a second run waits for the first.
pub fn agent_run(
    source: TextSource,
    messages: Vec<TextMessage>,
    tools: Vec<TextTool>,
    options: AgentRunOptions,
    sink: StreamSink<AgentEventItem>,
) -> Result<(), String> {
    run::agent(source, messages, tools, options, &mut |event| {
        let _ = sink.add(flat(event));
    });
    Ok(())
}

/// The user approved the acting call `call_id`.
#[flutter_rust_bridge::frb(sync)]
pub fn agent_approve(call_id: String) {
    run::control().approve(&call_id);
}

/// The user refused the acting call `call_id`; the model reads `reason`.
#[flutter_rust_bridge::frb(sync)]
pub fn agent_deny(call_id: String, reason: Option<String>) {
    run::control().deny(&call_id, reason);
}

/// Ends the running agent: its generation after the current token, a wait at once.
#[flutter_rust_bridge::frb(sync)]
pub fn agent_cancel() {
    run::control().cancel();
}

/// Dart's result of the tool call `call_id`: JSON text, or the error the model reads.
#[flutter_rust_bridge::frb(sync)]
pub fn agent_tool_result(call_id: String, ok: bool, content_json: String) {
    run::answer(call_id, ok, content_json);
}

fn item(kind: AgentEventKind) -> AgentEventItem {
    AgentEventItem {
        kind,
        text: None,
        call_id: None,
        name: None,
        arguments_json: None,
        needs_approval: false,
        ok: None,
        content_json: None,
        error: None,
        step_index: None,
        steps_left: None,
        tokens_left: None,
        millis_left: None,
        finish: None,
        failure_kind: None,
        message: None,
    }
}

/// The shared event, flat.
pub(crate) fn flat(event: &kataglyphis_text::agent::AgentEvent) -> AgentEventItem {
    use kataglyphis_text::agent::AgentEvent as E;
    use AgentEventKind as K;
    match event.clone() {
        E::Piece { text } => AgentEventItem {
            text: Some(text),
            ..item(K::Piece)
        },
        E::ToolCall {
            call_id,
            name,
            arguments_json,
            needs_approval,
        } => AgentEventItem {
            call_id: Some(call_id),
            name: Some(name),
            arguments_json: Some(arguments_json),
            needs_approval,
            ..item(K::ToolCall)
        },
        E::ApprovalNeeded { call_id } => AgentEventItem {
            call_id: Some(call_id),
            ..item(K::ApprovalNeeded)
        },
        E::ToolResult {
            call_id,
            ok,
            content_json,
            error,
        } => AgentEventItem {
            call_id: Some(call_id),
            ok: Some(ok),
            content_json: Some(content_json),
            error,
            ..item(K::ToolResult)
        },
        E::Step { index, budget_left } => AgentEventItem {
            step_index: Some(index),
            steps_left: Some(budget_left.steps),
            tokens_left: Some(budget_left.tokens),
            millis_left: Some(budget_left.millis),
            ..item(K::Step)
        },
        E::Done { finish } => AgentEventItem {
            finish: Some(finish.as_str().into()),
            ..item(K::Done)
        },
        E::Failed {
            failure_kind,
            message,
        } => AgentEventItem {
            failure_kind: Some(failure_kind),
            message: Some(message),
            ..item(K::Failed)
        },
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod run {
    use std::collections::HashMap;
    use std::sync::{Condvar, Mutex, OnceLock};
    use std::time::{Duration, Instant};

    use kataglyphis_text::agent::{
        run_blocking, Agent, AgentControl, AgentEvent, AgentOptions, SystemClock, ToolRegistry,
    };
    use kataglyphis_text::{CancelToken, ToolCall, ToolSpec};

    use super::{AgentRunOptions, TextMessage, TextSource, TextTool};

    /// The running agent's control; a new run takes a fresh one, so a stale cancel ends nothing.
    static CONTROL: Mutex<Option<AgentControl>> = Mutex::new(None);
    /// One run at a time, as one text turn: the local model is too large to hold twice.
    static RUN: Mutex<()> = Mutex::new(());

    pub(super) fn control() -> AgentControl {
        CONTROL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get_or_insert_with(AgentControl::default)
            .clone()
    }

    /// Dart's tool results by call id, and the signal a waiting call wakes on.
    type Results = (Mutex<HashMap<String, Result<String, String>>>, Condvar);

    fn results() -> &'static Results {
        static RESULTS: OnceLock<Results> = OnceLock::new();
        RESULTS.get_or_init(Default::default)
    }

    pub(super) fn answer(call_id: String, ok: bool, content_json: String) {
        let (map, signal) = results();
        let outcome = if ok {
            Ok(content_json)
        } else {
            Err(content_json)
        };
        map.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(call_id, outcome);
        signal.notify_all();
    }

    /// The host's tools: Dart runs each call and answers through `agent_tool_result`.
    pub(super) struct DartTools {
        pub(super) specs: Vec<ToolSpec>,
    }

    impl ToolRegistry for DartTools {
        fn tools(&self) -> Vec<ToolSpec> {
            self.specs.clone()
        }

        fn call(
            &mut self,
            call: &ToolCall,
            timeout_millis: u64,
            cancel: &CancelToken,
        ) -> Result<String, String> {
            let (map, signal) = results();
            let deadline = Instant::now() + Duration::from_millis(timeout_millis);
            let mut answered = map
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            loop {
                if let Some(outcome) = answered.remove(&call.id) {
                    return outcome;
                }
                let now = Instant::now();
                if now >= deadline || cancel.is_cancelled() {
                    return Err(format!(
                        "{} gave no result in {timeout_millis} ms",
                        call.name
                    ));
                }
                // Short waits, so a cancel is seen without a signal of its own.
                let wait = (deadline - now).min(Duration::from_millis(50));
                answered = signal
                    .wait_timeout(answered, wait)
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .0;
            }
        }
    }

    pub(super) fn tool_spec(tool: TextTool) -> ToolSpec {
        ToolSpec {
            name: tool.name,
            description: tool.description,
            parameters: tool.parameters,
            acts: tool.acts,
        }
    }

    pub(super) fn agent(
        source: TextSource,
        messages: Vec<TextMessage>,
        tools: Vec<TextTool>,
        options: AgentRunOptions,
        emit: &mut dyn FnMut(&AgentEvent),
    ) {
        let _one = RUN
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let fresh = AgentControl::default();
        *CONTROL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(fresh.clone());
        let (messages, generation) = crate::api::text::text_request(messages, &options.generation);
        let options = AgentOptions {
            max_steps: options.max_steps,
            max_tokens: options.max_tokens,
            max_millis: options.max_millis,
            tool_timeout_millis: options.tool_timeout_millis,
            generation,
        };
        let mut agent = Agent::new(messages, options, fresh);
        let mut tools = DartTools {
            specs: tools.into_iter().map(tool_spec).collect(),
        };
        let ran = crate::api::text::with_text_backend(&source, |model| {
            run_blocking(&mut agent, model, &mut tools, &SystemClock::default(), emit);
        });
        if let Err(e) = ran {
            emit(&AgentEvent::Failed {
                failure_kind: e.kind().into(),
                message: e.to_string(),
            });
        }
    }
}

/// The web build drives the loop from its own worker; this bridge has no model there.
#[cfg(target_arch = "wasm32")]
mod run {
    use kataglyphis_text::agent::{AgentControl, AgentEvent};

    use super::{AgentRunOptions, TextMessage, TextSource, TextTool};

    pub(super) fn control() -> AgentControl {
        AgentControl::default()
    }

    pub(super) fn answer(_: String, _: bool, _: String) {}

    pub(super) fn agent(
        _: TextSource,
        _: Vec<TextMessage>,
        _: Vec<TextTool>,
        _: AgentRunOptions,
        emit: &mut dyn FnMut(&AgentEvent),
    ) {
        emit(&AgentEvent::Failed {
            failure_kind: "library_unavailable".into(),
            message: "the web build runs the agent loop in its worker, not through this bridge"
                .into(),
        });
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use kataglyphis_text::agent::{AgentEvent, AgentFinish, BudgetLeft, ToolRegistry};
    use kataglyphis_text::{CancelToken, ToolCall};

    #[test]
    fn every_shared_event_flattens_to_its_kind_and_fields() {
        let step = flat(&AgentEvent::Step {
            index: 2,
            budget_left: BudgetLeft {
                steps: 1,
                tokens: 9,
                millis: 7,
            },
        });
        assert_eq!(
            (
                step.kind,
                step.step_index,
                step.tokens_left,
                step.millis_left
            ),
            (AgentEventKind::Step, Some(2), Some(9), Some(7))
        );
        let call = flat(&AgentEvent::ToolCall {
            call_id: "c".into(),
            name: "move".into(),
            arguments_json: "{}".into(),
            needs_approval: true,
        });
        assert!(call.needs_approval && call.name.as_deref() == Some("move"));
        let done = flat(&AgentEvent::Done {
            finish: AgentFinish::Budget,
        });
        assert_eq!(done.finish.as_deref(), Some("budget"));
        let result = flat(&AgentEvent::ToolResult {
            call_id: "c".into(),
            ok: false,
            content_json: "{}".into(),
            error: Some("no".into()),
        });
        assert_eq!(
            (result.ok, result.error.as_deref()),
            (Some(false), Some("no"))
        );
        for (event, kind) in [
            (
                AgentEvent::Piece { text: "a".into() },
                AgentEventKind::Piece,
            ),
            (
                AgentEvent::ApprovalNeeded {
                    call_id: "c".into(),
                },
                AgentEventKind::ApprovalNeeded,
            ),
            (
                AgentEvent::Failed {
                    failure_kind: "k".into(),
                    message: "m".into(),
                },
                AgentEventKind::Failed,
            ),
        ] {
            assert_eq!(flat(&event).kind, kind);
        }
    }

    #[test]
    fn dart_answers_a_tool_call_and_a_silent_dart_times_it_out() {
        let mut tools = run::DartTools { specs: Vec::new() };
        let call = ToolCall {
            id: "bridge-test-1".into(),
            name: "look".into(),
            arguments: "{}".into(),
        };
        agent_tool_result(call.id.clone(), true, r#"{"seen":"cat"}"#.into());
        assert_eq!(
            tools.call(&call, 1000, &CancelToken::default()),
            Ok(r#"{"seen":"cat"}"#.into())
        );
        let silent = ToolCall {
            id: "bridge-test-2".into(),
            ..call
        };
        let late = tools
            .call(&silent, 20, &CancelToken::default())
            .unwrap_err();
        assert!(late.contains("no result in 20 ms"), "{late}");
    }

    /// Answers one request with `body` as a server-sent stream, then closes.
    fn one_answer(body: String) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut head = [0u8; 65536];
            let _ = stream.read(&mut head);
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        });
        url
    }

    fn source(base_url: String) -> TextSource {
        TextSource {
            model_dir: None,
            provider: "cpu".into(),
            base_url: Some(base_url),
            backend: None,
            backends_path: None,
            model: Some("m".into()),
            api_key: None,
        }
    }

    fn user(text: &str) -> TextMessage {
        TextMessage {
            role: "user".into(),
            content: text.into(),
            tool_calls: Vec::new(),
            tool_call_id: None,
        }
    }

    #[test]
    fn a_run_against_an_endpoint_streams_its_words_and_ends() {
        let body = "data: {\"choices\":[{\"delta\":{\"content\":\"a cat\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
        let mut events = Vec::new();
        run::agent(
            source(one_answer(body.into())),
            vec![user("what do you see")],
            Vec::new(),
            agent_default_options(),
            &mut |e| events.push(flat(e)),
        );
        let kinds: Vec<_> = events.iter().map(|e| e.kind).collect();
        assert_eq!(
            kinds,
            [
                AgentEventKind::Step,
                AgentEventKind::Piece,
                AgentEventKind::Done
            ],
            "{events:?}"
        );
        assert_eq!(events[2].finish.as_deref(), Some("stop"));
    }

    #[test]
    fn a_run_whose_model_does_not_load_fails_with_its_kind() {
        let mut events = Vec::new();
        let nowhere = TextSource {
            model_dir: Some("/absent/model".into()),
            ..source(String::new())
        };
        run::agent(
            nowhere,
            vec![user("hi")],
            Vec::new(),
            agent_default_options(),
            &mut |e| events.push(flat(e)),
        );
        assert_eq!(
            events.last().map(|e| e.kind),
            Some(AgentEventKind::Failed),
            "{events:?}"
        );
    }

    #[test]
    fn the_defaults_and_the_tool_flag_reach_the_loop() {
        let options = agent_default_options();
        assert_eq!(
            (options.max_steps, options.generation.max_new_tokens),
            (8, 128)
        );
        let spec = run::tool_spec(TextTool {
            name: "move".into(),
            description: String::new(),
            parameters: "{}".into(),
            acts: true,
        });
        assert!(spec.acts);
        agent_approve("nothing-runs".into());
        agent_deny("nothing-runs".into(), None);
        agent_cancel();
    }
}
