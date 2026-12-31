//! The browser's chat turn and agent loop as wasm-bindgen classes; `crates/text_web/js/text-web-agent.mjs` drives
//! them over the hub's `ort-web-generate.mjs`. Every JSON in and out is OpenAI's or the text contract's shape.

use kataglyphis_text::agent::{
    Agent, AgentControl, AgentEvent, AgentOptions, Clock, Next, Progress,
};
use kataglyphis_text::{GenerationOptions, GenerationResult, TextError, ToolSpec};
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

use crate::chat::{
    chat_messages, endpoint_move, generation_options, loop_error, loop_options, reply_figures_json,
    reply_json, EndpointReply, Turn,
};
use crate::guide::{Constraint, Guidance};
use crate::{ChatTokenizer, TextWebError};

fn parse(json: &str, what: &str) -> Result<Value, TextWebError> {
    serde_json::from_str(json).map_err(|e| {
        TextWebError::Text(TextError::InvalidOptions(format!(
            "{what} is not JSON: {e}"
        )))
    })
}

fn text_error(e: TextWebError) -> TextError {
    match e {
        TextWebError::Text(t) => t,
        other => TextError::GenerationFailed(other.to_string()),
    }
}

/// A model directory in the browser: its tokenizer, chat template and llguidance.
#[wasm_bindgen]
pub struct WebChat {
    tokenizer: ChatTokenizer,
    guidance: Guidance,
}

#[wasm_bindgen]
impl WebChat {
    /// From `tokenizer.json`'s bytes, the chat template's text and `genai_config.json`'s text.
    #[wasm_bindgen(constructor)]
    pub fn new(
        tokenizer_json: &[u8],
        chat_template: &str,
        genai_config: &str,
    ) -> Result<WebChat, TextWebError> {
        Ok(Self {
            tokenizer: ChatTokenizer::new(tokenizer_json, chat_template)?,
            guidance: Guidance::new(tokenizer_json, genai_config)?,
        })
    }

    /// One turn of OpenAI messages, tools (or none) and the contract's options; refused as every backend refuses.
    pub fn begin(
        &self,
        messages_json: &str,
        tools_json: Option<String>,
        options_json: &str,
    ) -> Result<WebTurn, TextWebError> {
        let messages =
            chat_messages(&parse(messages_json, "messages")?).map_err(TextWebError::Text)?;
        let tools = tools_json
            .as_deref()
            .map_or(Ok(Value::Null), |t| parse(t, "tools"))?;
        let options = generation_options(&parse(options_json, "options")?, &tools)
            .map_err(TextWebError::Text)?;
        let turn = self
            .tokenizer
            .turn(&messages, &options)
            .map_err(TextWebError::Text)?;
        Ok(WebTurn { turn, options })
    }

    /// A schema's constraint for `generate({ guide })`; one llguidance refuses throws `Grammar`.
    pub fn constraint(&self, json_schema: &str) -> Result<WebConstraint, TextWebError> {
        self.guidance.constraint(json_schema).map(WebConstraint)
    }

    /// The ids the mask covers: `genai_config.json`'s `vocab_size`, or the tokenizer's if larger.
    #[wasm_bindgen(getter, js_name = vocabSize)]
    pub fn vocab_size(&self) -> usize {
        self.guidance.vocab_size()
    }

    /// The ids as text, special tokens dropped or kept.
    pub fn decode(&self, ids: &[u32], skip_special: bool) -> Result<String, TextWebError> {
        self.tokenizer.decode(ids, skip_special)
    }
}

/// One turn under way: its prompt, its loop options and its reply as ids arrive.
#[wasm_bindgen]
pub struct WebTurn {
    turn: Turn,
    options: GenerationOptions,
}

#[wasm_bindgen]
impl WebTurn {
    #[wasm_bindgen(getter, js_name = promptIds)]
    pub fn prompt_ids(&self) -> Vec<u32> {
        self.turn.prompt_ids.clone()
    }

    /// The options `generate()` takes, as JSON: sampling, budget, `max_millis` and the schema to guide.
    #[wasm_bindgen(js_name = loopOptions)]
    pub fn loop_options(&self) -> String {
        loop_options(&self.options, self.turn.json_schema.as_deref()).to_string()
    }

    /// The loop's next id; the answer text it settles, often empty.
    pub fn token(&mut self, chat: &WebChat, id: u32) -> Result<String, TextWebError> {
        let mut shown = String::new();
        self.turn
            .token(&chat.tokenizer, id, &mut |t| shown.push_str(t))
            .map_err(TextWebError::Text)?;
        Ok(shown)
    }

    /// A stop string ended the answer: abort the loop.
    #[wasm_bindgen(getter)]
    pub fn stopped(&self) -> bool {
        self.turn.stopped()
    }

    /// The reply once the loop ended with `finish_reason`, as JSON: `text`, `tool_calls`, `finish_reason` and
    /// `thinking_chars`, and in `tail` the answer text held back until now.
    pub fn finish(&mut self, finish_reason: &str) -> String {
        let mut tail = String::new();
        let result = self.turn.finish(finish_reason, &mut |t| tail.push_str(t));
        let mut out = reply_json(&result);
        out["tail"] = tail.into();
        out.to_string()
    }
}

/// llguidance's state for one generation, as `ort-web-generate.mjs` calls it.
#[wasm_bindgen]
pub struct WebConstraint(Constraint);

#[wasm_bindgen]
impl WebConstraint {
    /// The allowed ids, bit `id & 31` of word `id >> 5`.
    pub fn mask(&mut self) -> Result<Vec<u32>, TextWebError> {
        self.0.mask()
    }

    pub fn commit(&mut self, token: u32) -> Result<(), TextWebError> {
        self.0.commit(token)
    }
}

/// The host's clock, read once per call.
struct Now(u64);

impl Clock for Now {
    fn now_millis(&self) -> u64 {
        self.0
    }
}

fn now(millis: f64) -> Now {
    // A browser's clock is a non-negative double; anything else reads as the start.
    Now(if millis.is_finite() && millis > 0.0 {
        millis as u64
    } else {
        0
    })
}

/// The shared event, flat as the native bridge's `AgentEventItem`, its `kind` in snake case.
pub fn event_json(event: &AgentEvent) -> Value {
    match event {
        AgentEvent::Piece { text } => json!({"kind": "piece", "text": text}),
        AgentEvent::ToolCall {
            call_id,
            name,
            arguments_json,
            needs_approval,
        } => json!({"kind": "tool_call",
            "call_id": call_id, "name": name, "arguments_json": arguments_json, "needs_approval": needs_approval}),
        AgentEvent::ApprovalNeeded { call_id } => {
            json!({"kind": "approval_needed", "call_id": call_id})
        }
        AgentEvent::ToolResult {
            call_id,
            ok,
            content_json,
            error,
        } => json!({"kind": "tool_result",
            "call_id": call_id, "ok": ok, "content_json": content_json, "error": error}),
        AgentEvent::Step { index, budget_left } => json!({"kind": "step", "step_index": index,
            "steps_left": budget_left.steps, "tokens_left": budget_left.tokens, "millis_left": budget_left.millis}),
        AgentEvent::Done { finish } => json!({"kind": "done", "finish": finish.as_str()}),
        AgentEvent::Failed {
            failure_kind,
            message,
        } => json!({"kind": "failed",
            "failure_kind": failure_kind, "message": message}),
    }
}

fn progress_json(progress: &Progress) -> Value {
    match progress {
        Progress::Continue => json!({"kind": "continue"}),
        Progress::WaitingForApproval(id) => json!({"kind": "approval", "call_id": id}),
        Progress::Finished => json!({"kind": "finished"}),
    }
}

/// The agent's options as JSON: the run's budgets beside `generation`, the contract's options; absent ones default.
fn agent_options(options: &Value) -> Result<AgentOptions, TextError> {
    let d = AgentOptions::default();
    let n = |key: &str, default: u64| options[key].as_u64().unwrap_or(default);
    Ok(AgentOptions {
        max_steps: u32::try_from(n("max_steps", d.max_steps.into())).unwrap_or(u32::MAX),
        max_tokens: u32::try_from(n("max_tokens", d.max_tokens.into())).unwrap_or(u32::MAX),
        max_millis: n("max_millis", d.max_millis),
        tool_timeout_millis: n("tool_timeout_millis", d.tool_timeout_millis),
        generation: generation_options(&options["generation"], &Value::Null)?,
        budget_knob: Some("max_new_tokens"),
    })
}

/// One agent run in the browser: the family's loop (`kataglyphis_text::agent`) with a chat turn as its model and the
/// host's tools; read tools run at once, an act only after `approve`.
#[wasm_bindgen]
pub struct WebAgent {
    agent: Agent,
    control: AgentControl,
    tools: Vec<ToolSpec>,
    turn: Option<WebTurn>,
    /// An endpoint's running reply, as `turn` is the local model's.
    remote: Option<EndpointReply>,
    last_reply: Value,
}

#[wasm_bindgen]
impl WebAgent {
    /// OpenAI messages, OpenAI tools with the family's `acts` flag, and the run's options (see `agent_options`).
    #[wasm_bindgen(constructor)]
    pub fn new(
        messages_json: &str,
        tools_json: &str,
        options_json: &str,
    ) -> Result<WebAgent, TextWebError> {
        let messages =
            chat_messages(&parse(messages_json, "messages")?).map_err(TextWebError::Text)?;
        let tools = match parse(tools_json, "tools")? {
            Value::Array(list) => list
                .iter()
                .map(ToolSpec::from_openai)
                .collect::<Result<_, _>>(),
            _ => Err(TextError::InvalidOptions(
                "tools are not a JSON array".into(),
            )),
        }
        .map_err(TextWebError::Text)?;
        let options =
            agent_options(&parse(options_json, "options")?).map_err(TextWebError::Text)?;
        let control = AgentControl::default();
        Ok(Self {
            agent: Agent::new(messages, options, control.clone()),
            control,
            tools,
            turn: None,
            remote: None,
            last_reply: Value::Null,
        })
    }

    /// The next move, as JSON: `generate` (with `prompt_ids` and `options`), `tool` (with `call_id`, `name`,
    /// `arguments_json`, `timeout_millis` and `acts`), `approval` (with `call_id`), `continue`, `busy` or `finished`.
    pub fn advance(&mut self, chat: &WebChat, now_millis: f64, emit: &js_sys::Function) -> String {
        self.step(Some(chat), now_millis, emit)
    }

    /// `advance` for a host whose model is an endpoint: `generate` carries `messages`, `tools`, `tool_choice` and
    /// `options` as the hub's `endpoint-generate.mjs` takes them; answer it with `piece` and `replied`.
    #[wasm_bindgen(js_name = advanceMessages)]
    pub fn advance_messages(&mut self, now_millis: f64, emit: &js_sys::Function) -> String {
        self.step(None, now_millis, emit)
    }

    fn step(&mut self, chat: Option<&WebChat>, now_millis: f64, emit: &js_sys::Function) -> String {
        let clock = now(now_millis);
        let mut emit = emitter(emit);
        match self.agent.next(&self.tools, &clock, &mut emit) {
            Next::Progress(p) => progress_json(&p).to_string(),
            Next::Busy => json!({"kind": "busy"}).to_string(),
            Next::Tool {
                call,
                timeout_millis,
            } => {
                let acts = self.tools.iter().any(|t| t.name == call.name && t.acts);
                json!({"kind": "tool", "call_id": call.id, "name": call.name, "arguments_json": call.arguments,
                       "timeout_millis": timeout_millis, "acts": acts})
                .to_string()
            }
            Next::Generate { messages, options } => {
                let Some(chat) = chat else {
                    self.remote = Some(EndpointReply::default());
                    return endpoint_move(&messages, &options).to_string();
                };
                match chat.tokenizer.turn(&messages, &options) {
                    Ok(turn) => {
                        let web = WebTurn { turn, options };
                        let out = json!({"kind": "generate", "prompt_ids": web.turn.prompt_ids,
                        "options": loop_options(&web.options, web.turn.json_schema.as_deref())});
                        self.turn = Some(web);
                        out.to_string()
                    }
                    Err(e) => {
                        progress_json(&self.agent.generated(Err(e), &clock, &mut emit)).to_string()
                    }
                }
            }
        }
    }

    /// An endpoint's streamed words for the running generation; the answer text they settle goes out as `piece` events.
    pub fn piece(&mut self, text: &str, now_millis: f64, emit: &js_sys::Function) {
        let clock = now(now_millis);
        let mut emit = emitter(emit);
        if let Some(remote) = self.remote.as_mut() {
            remote.push(text, &mut |t| self.agent.piece(t, &clock, &mut emit));
        }
    }

    /// The reply to `advanceMessages`' generation as `endpoint-generate.mjs` gives it, or
    /// `{"error": {"code", "message", "status"?}}`; gives the progress as `advance` does.
    pub fn replied(
        &mut self,
        reply_json: &str,
        now_millis: f64,
        emit: &js_sys::Function,
    ) -> String {
        let clock = now(now_millis);
        let mut emit = emitter(emit);
        let remote = self.remote.take().unwrap_or_default();
        let outcome = parse(reply_json, "the reply")
            .map_err(text_error)
            .and_then(|r| remote.finish(&r, &mut |t| self.agent.piece(t, &clock, &mut emit)));
        self.ended(outcome, &clock, &mut emit)
    }

    /// The running generation's next id: its settled text streams as `piece` events; true once a stop string ended it.
    pub fn token(
        &mut self,
        chat: &WebChat,
        id: u32,
        now_millis: f64,
        emit: &js_sys::Function,
    ) -> Result<bool, TextWebError> {
        let Some(turn) = self.turn.as_mut() else {
            return Ok(false);
        };
        let shown = turn.token(chat, id)?;
        if !shown.is_empty() {
            self.agent
                .piece(&shown, &now(now_millis), &mut emitter(emit));
        }
        Ok(turn.stopped())
    }

    /// The loop's result as JSON (`finish_reason`, `prompt_tokens`, `time_to_first_token_ms`, `decode_tokens_per_s`),
    /// or `{"error": {"code", "message"}}` for a refusal; gives the progress as `advance` does.
    pub fn generated(
        &mut self,
        result_json: &str,
        now_millis: f64,
        emit: &js_sys::Function,
    ) -> String {
        let clock = now(now_millis);
        let mut emit = emitter(emit);
        let Some(mut web) = self.turn.take() else {
            return json!({"kind": "continue"}).to_string();
        };
        let outcome = parse(result_json, "the result")
            .map_err(text_error)
            .and_then(|r| {
                finished(&mut web, &r, &mut |t| {
                    self.agent.piece(t, &clock, &mut emit)
                })
            });
        self.ended(outcome, &clock, &mut emit)
    }

    /// The last reply as JSON: `text`, `tool_calls`, `finish_reason`, `thinking`, `thinking_chars` and the figures; `null`
    /// before the first one and once a generation failed.
    #[wasm_bindgen(js_name = lastReply)]
    pub fn last_reply(&self) -> String {
        self.last_reply.to_string()
    }

    fn ended(
        &mut self,
        outcome: Result<GenerationResult, TextError>,
        clock: &Now,
        emit: &mut dyn FnMut(&AgentEvent),
    ) -> String {
        self.last_reply = outcome.as_ref().map_or(Value::Null, reply_figures_json);
        progress_json(&self.agent.generated(outcome, clock, emit)).to_string()
    }

    /// The host's answer to the call `call_id`: JSON text, or the error the model reads.
    #[wasm_bindgen(js_name = toolResult)]
    pub fn tool_result(
        &mut self,
        call_id: &str,
        ok: bool,
        content_json: String,
        now_millis: f64,
        emit: &js_sys::Function,
    ) -> String {
        let outcome = if ok {
            Ok(content_json)
        } else {
            Err(content_json)
        };
        progress_json(
            &self
                .agent
                .tool_done(call_id, outcome, &now(now_millis), &mut emitter(emit)),
        )
        .to_string()
    }

    pub fn approve(&self, call_id: &str) {
        self.control.approve(call_id);
    }

    pub fn deny(&self, call_id: &str, reason: Option<String>) {
        self.control.deny(call_id, reason);
    }

    /// Ends the run at its next move; the host aborts a running generation itself.
    pub fn cancel(&self) {
        self.control.cancel();
    }
}

/// The reply of a turn the loop finished, its figures from the loop's result, or the loop's refusal.
fn finished(
    web: &mut WebTurn,
    r: &Value,
    on_text: &mut dyn FnMut(&str),
) -> Result<GenerationResult, TextError> {
    if let Some(error) = r.get("error").filter(|e| !e.is_null()) {
        return Err(loop_error(error));
    }
    let finish = r["finish_reason"].as_str().unwrap_or("length");
    let mut result = web.turn.finish(finish, on_text);
    result.time_to_first_token_ms = r["time_to_first_token_ms"].as_f64().unwrap_or(0.0);
    result.decode_tokens_per_second = r["decode_tokens_per_s"].as_f64().unwrap_or(0.0);
    Ok(result)
}

/// Each event to the host's callback as a plain object.
fn emitter(callback: &js_sys::Function) -> impl FnMut(&AgentEvent) + '_ {
    move |event| {
        let object = js_sys::JSON::parse(&event_json(event).to_string()).unwrap_or(JsValue::NULL);
        let _ = callback.call1(&JsValue::NULL, &object);
    }
}
