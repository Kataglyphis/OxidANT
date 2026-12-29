use kataglyphis_text::agent::{AgentFinish, BudgetLeft};
use kataglyphis_text::{
    CancelToken, ChatMessage, FinishReason, GenerationOptions, GenerationResult, TextError,
};
use serde_json::Value;

use super::*;

fn reply(text: &str, calls: Vec<ToolCall>) -> GenerationResult {
    GenerationResult {
        text: text.into(),
        tokens: Vec::new(),
        finish_reason: if calls.is_empty() {
            FinishReason::Stop
        } else {
            FinishReason::ToolCalls
        },
        prompt_tokens: 0,
        completion_tokens: 1,
        time_to_first_token_ms: 0.0,
        decode_tokens_per_second: 0.0,
        thinking_chars: 0,
        thinking: String::new(),
        tool_calls: calls,
        server_reason: None,
    }
}

/// Calls `name` once, then answers with what the tool said.
struct Caller {
    name: &'static str,
}

impl TextBackend for Caller {
    fn generate(
        &mut self,
        messages: &[ChatMessage],
        _: &GenerationOptions,
        _: &CancelToken,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<GenerationResult, TextError> {
        let Some(answer) = messages.iter().find(|m| m.role == "tool") else {
            return Ok(reply(
                "",
                vec![ToolCall {
                    id: "c1".into(),
                    name: self.name.into(),
                    arguments: "{}".into(),
                }],
            ));
        };
        on_text(&answer.content);
        Ok(reply(&answer.content, Vec::new()))
    }
}

struct Host;

impl ToolRegistry for Host {
    fn tools(&self) -> Vec<ToolSpec> {
        let mut tools = read_tools();
        tools.push(clear_detection_history_tool());
        tools
    }

    fn call(&mut self, call: &ToolCall, _: u64, _: &CancelToken) -> Result<String, String> {
        Ok(json!({ "answered": call.name }).to_string())
    }
}

fn events(name: &'static str, control: &AgentControl) -> Vec<Value> {
    let mut seen = Vec::new();
    run(
        &mut Caller { name },
        &[("user".into(), "what do you see?".into())],
        AgentOptions::default(),
        &mut Host,
        control,
        &mut |event| {
            if let AgentEvent::ApprovalNeeded { call_id } = event {
                control.deny(call_id, Some("not now".into()));
            }
            seen.push(serde_json::from_str(&event_json(event)).unwrap());
        },
    );
    seen
}

fn kinds(events: &[Value]) -> Vec<&str> {
    events
        .iter()
        .map(|e| e["kind"].as_str().unwrap_or_default())
        .collect()
}

#[test]
fn a_read_tool_is_answered_by_the_host_and_its_answer_reaches_the_model() {
    let seen = events("webcam_status", &AgentControl::default());
    assert_eq!(
        kinds(&seen),
        ["step", "tool_call", "tool_result", "step", "piece", "done"]
    );
    assert_eq!(seen[1]["needs_approval"], false);
    assert_eq!(seen[2]["content_json"], r#"{"answered":"webcam_status"}"#);
    assert_eq!(seen[4]["text"], r#"{"answered":"webcam_status"}"#);
    assert_eq!(seen[5]["finish"], "stop");
}

#[test]
fn an_act_waits_for_the_user_whose_refusal_the_model_reads() {
    let seen = events("clear_detection_history", &AgentControl::default());
    assert_eq!(seen[1]["needs_approval"], true);
    assert_eq!(seen[2], json!({"kind": "approval_needed", "call_id": "c1"}));
    assert_eq!(seen[3]["ok"], false);
    assert_eq!(seen[3]["error"], "denied by the user: not now");
}

#[test]
fn a_cancelled_run_ends_before_the_model_is_asked() {
    let control = AgentControl::default();
    control.cancel();
    assert_eq!(
        events("webcam_status", &control),
        [json!({"kind": "done", "finish": "cancelled"})]
    );
}

/// The shape ANThology's `AgentEvent.fromJson` reads: `index` and a nested `budget_left`, not the browser's flat form.
#[test]
fn a_step_and_a_failure_keep_the_widgets_shape() {
    let step = event_json(&AgentEvent::Step {
        index: 2,
        budget_left: BudgetLeft {
            steps: 1,
            tokens: 9,
            millis: 7,
        },
    });
    let read: Value = serde_json::from_str(&step).unwrap();
    assert_eq!(
        read,
        json!({"kind": "step", "index": 2, "budget_left": {"steps": 1, "tokens": 9, "millis": 7}})
    );
    let failed = event_json(&AgentEvent::Failed {
        failure_kind: "no_answer".into(),
        message: "nothing".into(),
    });
    let read: Value = serde_json::from_str(&failed).unwrap();
    assert_eq!(
        read,
        json!({"kind": "failed", "failure_kind": "no_answer", "message": "nothing"})
    );
    let done = event_json(&AgentEvent::Done {
        finish: AgentFinish::Budget,
    });
    assert_eq!(done, r#"{"finish":"budget","kind":"done"}"#);
}
