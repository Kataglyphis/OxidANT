//! flutter_rust_bridge surface for `kataglyphis_text::agent`: one run at a time, its events flat for Dart. Every run
//! offers the read tools of [`agent_read_tools`], answered here in Rust; the host adds its acts and answers each
//! with `agent_tool_result` once the user approved it (owner, 2026-12-01).

use kataglyphis_text::agent::ToolRegistry;
use kataglyphis_text::{CancelToken, ToolCall, ToolSpec};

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

/// One agent event; `kind` says which fields it sets, as the text guide's *Tool calls and the agent loop* lists them.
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

/// The read tools every run offers beside the host's `tools`, answered in Rust; the same names on every target.
#[flutter_rust_bridge::frb(sync)]
pub fn agent_read_tools() -> Vec<TextTool> {
    crate::agent_tools::read_tools()
        .into_iter()
        .map(text_tool)
        .collect()
}

/// The act a host registers to let the agent forget the detection history: once approved, the host calls
/// `clear_detection_history` and answers through [`agent_tool_result`].
#[flutter_rust_bridge::frb(sync)]
pub fn agent_clear_detection_history_tool() -> TextTool {
    text_tool(crate::agent_tools::clear_detection_history_tool())
}

fn text_tool(spec: kataglyphis_text::ToolSpec) -> TextTool {
    TextTool {
        name: spec.name,
        description: spec.description,
        parameters: spec.parameters,
        acts: spec.acts,
    }
}

/// The loop's tools: the read tools answered in Rust, every other name by `host`.
pub(crate) struct AgentTools<H> {
    pub(crate) host: H,
}

impl<H: ToolRegistry> ToolRegistry for AgentTools<H> {
    fn tools(&self) -> Vec<ToolSpec> {
        let mut tools = crate::agent_tools::read_tools();
        tools.extend(self.host.tools());
        tools
    }

    fn call(
        &mut self,
        call: &ToolCall,
        timeout_millis: u64,
        cancel: &CancelToken,
    ) -> Result<String, String> {
        crate::agent_tools::answer(&crate::agent_tools::Live, call)
            .unwrap_or_else(|| self.host.call(call, timeout_millis, cancel))
    }
}

/// A host tool may not take a read tool's name: its answers would never reach the model.
fn shadowed_read_tool(tools: &[TextTool]) -> Option<String> {
    let reads = crate::agent_tools::read_tools();
    tools
        .iter()
        .find(|t| reads.iter().any(|r| r.name == t.name))
        .map(|t| format!("the host's tool {:?} has a read tool's name", t.name))
}

/// Runs the agent to its end, its events into `sink`; a second run waits for the first.
pub fn agent_run(
    source: TextSource,
    messages: Vec<TextMessage>,
    tools: Vec<TextTool>,
    options: AgentRunOptions,
    sink: StreamSink<AgentEventItem>,
) -> Result<(), String> {
    let mut emit = |event: &kataglyphis_text::agent::AgentEvent| {
        let _ = sink.add(flat(event));
    };
    if let Some(message) = shadowed_read_tool(&tools) {
        emit(&kataglyphis_text::agent::AgentEvent::Failed {
            failure_kind: "invalid_options".into(),
            message,
        });
        return Ok(());
    }
    run::agent(source, messages, tools, options, &mut emit);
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

    use super::{AgentRunOptions, AgentTools, TextMessage, TextSource, TextTool};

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

    /// The host's tools: Dart runs each call and answers through `agent_tool_result`, an act once approved.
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
            budget_knob: Some("max_new_tokens"),
        };
        let mut agent = Agent::new(messages, options, fresh);
        let mut tools = AgentTools {
            host: DartTools {
                specs: tools.into_iter().map(tool_spec).collect(),
            },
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
    use kataglyphis_text::agent::{AgentControl, AgentEvent, AgentFinish, BudgetLeft};

    /// The bridge keeps one run and its control; a test's `agent_cancel` must not end another test's run.
    fn bridge_turn() -> std::sync::MutexGuard<'static, ()> {
        static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
        TURN.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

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
        use std::io::Write;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            read_request(&mut stream);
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
        let _turn = bridge_turn();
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
        let _turn = bridge_turn();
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
        let _turn = bridge_turn();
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
    /// Reads one whole request: its head, then as many body bytes as `Content-Length` promises.
    /// One read may stop at the head; answering then closes the socket under the client's body.
    fn read_request(stream: &mut std::net::TcpStream) -> Vec<u8> {
        use std::io::Read;
        let mut seen = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut complete_at = None;
        loop {
            let read = match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(read) => read,
            };
            seen.extend_from_slice(&chunk[..read]);
            if complete_at.is_none() {
                if let Some(head_end) = seen.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&seen[..head_end]).to_ascii_lowercase();
                    let length = head
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length:"))
                        .and_then(|value| value.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    complete_at = Some(head_end + 4 + length);
                }
            }
            if complete_at.is_some_and(|end| seen.len() >= end) {
                break;
            }
        }
        seen
    }

    #[test]
    fn the_request_reader_waits_for_a_body_that_arrives_after_the_head() {
        use std::io::Write;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let client = std::thread::spawn(move || {
            let mut socket = std::net::TcpStream::connect(addr).unwrap();
            socket
                .write_all(b"POST / HTTP/1.1\r\nContent-Length: 5\r\n\r\n")
                .unwrap();
            std::thread::sleep(std::time::Duration::from_millis(100));
            socket.write_all(b"hello").unwrap();
        });
        let (mut stream, _) = listener.accept().unwrap();
        let seen = read_request(&mut stream);
        client.join().unwrap();
        assert!(
            seen.ends_with(b"hello"),
            "the body was not read: {:?}",
            String::from_utf8_lossy(&seen)
        );
    }

    /// Answers each request in turn with the next of `bodies` as a server-sent stream.
    fn answers(bodies: Vec<String>) -> String {
        use std::io::Write;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for body in bodies {
                let (mut stream, _) = listener.accept().unwrap();
                read_request(&mut stream);
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        url
    }

    #[test]
    fn a_read_tool_the_endpoint_calls_is_answered_in_rust_without_dart() {
        let _turn = bridge_turn();
        let call = "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"r1\",\"type\":\"function\",\"function\":{\"name\":\"webcam_status\",\"arguments\":\"{}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\ndata: [DONE]\n\n";
        let words = "data: {\"choices\":[{\"delta\":{\"content\":\"idle\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
        let mut events = Vec::new();
        run::agent(
            source(answers(vec![call.into(), words.into()])),
            vec![user("is the camera on")],
            Vec::new(),
            agent_default_options(),
            &mut |e| events.push(flat(e)),
        );
        let asked = events
            .iter()
            .find(|e| e.kind == AgentEventKind::ToolCall)
            .unwrap();
        assert_eq!(asked.name.as_deref(), Some("webcam_status"));
        assert!(!asked.needs_approval);
        let result = events
            .iter()
            .find(|e| e.kind == AgentEventKind::ToolResult)
            .unwrap();
        assert_eq!(result.ok, Some(true), "{events:?}");
        let content: serde_json::Value =
            serde_json::from_str(result.content_json.as_deref().unwrap()).unwrap();
        assert_eq!(content["available"], cfg!(desktop));
        assert_eq!(events.last().unwrap().finish.as_deref(), Some("stop"));
    }

    #[test]
    fn the_read_tools_and_the_clear_act_carry_their_flags_and_no_host_tool_shadows_one() {
        let reads = agent_read_tools();
        assert!(!reads.is_empty() && reads.iter().all(|t| !t.acts));
        let clear = agent_clear_detection_history_tool();
        assert!(clear.acts && !reads.iter().any(|t| t.name == clear.name));
        assert_eq!(shadowed_read_tool(std::slice::from_ref(&clear)), None);
        let shadow = shadowed_read_tool(&reads[..1]).unwrap();
        assert!(shadow.contains(&reads[0].name), "{shadow}");
    }

    /// Calls `clear_detection_history`, then `webcam_status`, then answers in words.
    struct Asks {
        turn: usize,
    }

    impl kataglyphis_text::TextBackend for Asks {
        fn generate(
            &mut self,
            _: &[kataglyphis_text::ChatMessage],
            _: &kataglyphis_text::GenerationOptions,
            _: &CancelToken,
            _: &mut dyn FnMut(&str),
        ) -> Result<kataglyphis_text::GenerationResult, kataglyphis_text::TextError> {
            self.turn += 1;
            let calls = if self.turn == 1 {
                ["clear_detection_history", "webcam_status"]
                    .iter()
                    .enumerate()
                    .map(|(i, name)| ToolCall {
                        id: format!("a{i}"),
                        name: (*name).into(),
                        arguments: "{}".into(),
                    })
                    .collect()
            } else {
                Vec::new()
            };
            Ok(kataglyphis_text::GenerationResult {
                text: String::new(),
                tokens: Vec::new(),
                finish_reason: kataglyphis_text::FinishReason::Stop,
                prompt_tokens: 0,
                completion_tokens: 1,
                time_to_first_token_ms: 0.0,
                decode_tokens_per_second: 0.0,
                thinking_chars: 0,
                thinking: String::new(),
                tool_calls: calls,
                server_reason: None,
            })
        }
    }

    /// The host's acts, recording every call that reaches it.
    struct Host {
        ran: Vec<String>,
    }

    impl ToolRegistry for Host {
        fn tools(&self) -> Vec<kataglyphis_text::ToolSpec> {
            vec![crate::agent_tools::clear_detection_history_tool()]
        }

        fn call(&mut self, call: &ToolCall, _: u64, _: &CancelToken) -> Result<String, String> {
            self.ran.push(call.name.clone());
            Ok("{\"cleared\":true}".into())
        }
    }

    /// Runs `Asks` until the act waits, answers it with `decide`, and returns the host's calls and the results.
    fn gated(decide: impl Fn(&AgentControl, &str)) -> (Vec<String>, Vec<AgentEvent>) {
        use kataglyphis_text::agent::{Agent, Progress, SystemClock};
        let control = AgentControl::default();
        let mut agent = Agent::new(
            vec![kataglyphis_text::ChatMessage::user("forget it all")],
            kataglyphis_text::agent::AgentOptions::default(),
            control.clone(),
        );
        let (mut model, clock) = (Asks { turn: 0 }, SystemClock::default());
        let mut tools = AgentTools {
            host: Host { ran: Vec::new() },
        };
        let mut events = Vec::new();
        let mut waits = 0;
        loop {
            match agent.advance(&mut model, &mut tools, &clock, &mut |e| {
                events.push(e.clone());
            }) {
                Progress::Finished => break,
                Progress::Continue => {}
                Progress::WaitingForApproval(id) => {
                    waits += 1;
                    assert!(tools.host.ran.is_empty(), "an act ran before its answer");
                    // Asked twice: a wait without an answer runs nothing.
                    if waits > 1 {
                        decide(&control, &id);
                    }
                }
            }
        }
        let results = events
            .into_iter()
            .filter(|e| matches!(e, AgentEvent::ToolResult { .. }))
            .collect();
        (tools.host.ran, results)
    }

    #[test]
    fn no_act_runs_without_approve_and_the_read_beside_it_runs_at_once() {
        let (ran, results) = gated(|control, id| control.deny(id, Some("keep it".into())));
        assert!(ran.is_empty(), "a denied act reached the host: {ran:?}");
        let AgentEvent::ToolResult { ok, error, .. } = &results[0] else {
            unreachable!()
        };
        assert!(!ok && error.as_deref().unwrap().contains("keep it"));
        let AgentEvent::ToolResult {
            ok, content_json, ..
        } = &results[1]
        else {
            unreachable!()
        };
        assert!(*ok && content_json.contains("available"), "{content_json}");

        let (ran, results) = gated(AgentControl::approve);
        assert_eq!(ran, ["clear_detection_history"]);
        assert!(matches!(
            &results[0],
            AgentEvent::ToolResult { ok: true, .. }
        ));
    }
}
