//! The family's agent loop for Python: OxidANT runs the model and keeps the budgets, Python's tools answer the calls.
//! The loop runs on the caller's thread; [`AgentControl`] approves, denies and cancels from any other.

use kataglyphis_text::agent::{run_blocking, Agent, SystemClock};
use serde_json::json;

use crate::text::{chat, TextBackend};

pub use kataglyphis_text::agent::{AgentControl, AgentEvent, AgentOptions, ToolRegistry};
/// The four read tools every family app offers, and the act that forgets the detections; Python answers them.
pub use kataglyphis_text::app_tools::{clear_detection_history_tool, read_tools};
pub use kataglyphis_text::{ToolCall, ToolSpec};

/// One run over `(role, content)` turns to its end, each event through `emit`; a failure is the last event.
pub fn run(
    backend: &mut dyn TextBackend,
    messages: &[(String, String)],
    options: AgentOptions,
    tools: &mut dyn ToolRegistry,
    control: &AgentControl,
    emit: &mut dyn FnMut(&AgentEvent),
) {
    let mut agent = Agent::new(chat(messages), options, control.clone());
    run_blocking(&mut agent, backend, tools, &SystemClock::default(), emit);
}

/// An event as the JSON text ANThology's `AgentEvent.fromJson` reads.
pub fn event_json(event: &AgentEvent) -> String {
    match event {
        AgentEvent::Piece { text } => json!({"kind": "piece", "text": text}),
        AgentEvent::ToolCall {
            call_id,
            name,
            arguments_json,
            needs_approval,
        } => json!({"kind": "tool_call", "call_id": call_id, "name": name,
            "arguments_json": arguments_json, "needs_approval": needs_approval}),
        AgentEvent::ApprovalNeeded { call_id } => {
            json!({"kind": "approval_needed", "call_id": call_id})
        }
        AgentEvent::ToolResult {
            call_id,
            ok,
            content_json,
            error,
        } => json!({"kind": "tool_result", "call_id": call_id, "ok": ok,
            "content_json": content_json, "error": error}),
        AgentEvent::Step { index, budget_left } => json!({"kind": "step", "index": index,
            "budget_left": {"steps": budget_left.steps, "tokens": budget_left.tokens,
                            "millis": budget_left.millis}}),
        AgentEvent::Done { finish } => json!({"kind": "done", "finish": finish.as_str()}),
        AgentEvent::Failed {
            failure_kind,
            message,
        } => json!({"kind": "failed", "failure_kind": failure_kind, "message": message}),
    }
    .to_string()
}

#[cfg(test)]
mod tests;
