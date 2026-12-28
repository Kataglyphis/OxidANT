//! One chat turn over the browser's own decode loop (hub `ort-web-generate.mjs`): the request in family terms, the
//! prompt ids through the model's template with the tools, the schema the guide holds the answer to, and the reply's
//! visible text and calls as GenAI's turn makes them ([`kataglyphis_text::reply::ReplyStream`]). An endpoint's reply
//! goes through the same stream.

use kataglyphis_text::reply::ReplyStream;
use kataglyphis_text::tools::{forced_call_schema, forces_call, template_tools};
use kataglyphis_text::{
    check_request, messages_json, ChatMessage, FinishReason, GenerationOptions, GenerationResult,
    TextError, ToolCall, ToolChoice, ToolSpec, STREAM_LINE_LIMIT,
};
use serde_json::{json, Value};

use crate::{ChatTokenizer, TextWebError};

fn invalid(what: impl Into<String>) -> TextError {
    TextError::InvalidOptions(what.into())
}

/// OpenAI chat messages as the family's: `content` null is empty text, an assistant's `tool_calls` keep their ids.
pub fn chat_messages(messages: &Value) -> Result<Vec<ChatMessage>, TextError> {
    let list = messages
        .as_array()
        .ok_or_else(|| invalid("messages are not a JSON array"))?;
    list.iter()
        .enumerate()
        .map(|(i, m)| {
            let role = m["role"]
                .as_str()
                .ok_or_else(|| invalid(format!("message {i} has no string role")))?;
            let content = match &m["content"] {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                _ => return Err(invalid(format!("message {i} has no string content"))),
            };
            let tool_calls = m["tool_calls"]
                .as_array()
                .map(|calls| calls.iter().map(openai_call).collect())
                .unwrap_or_default();
            Ok(ChatMessage {
                tool_calls,
                tool_call_id: m["tool_call_id"].as_str().map(str::to_owned),
                ..ChatMessage::new(role, content)
            })
        })
        .collect()
}

fn openai_call(call: &Value) -> ToolCall {
    let function = &call["function"];
    let arguments = match &function["arguments"] {
        Value::String(s) => s.clone(),
        Value::Null => "{}".into(),
        other => other.to_string(),
    };
    ToolCall {
        id: call["id"].as_str().unwrap_or_default().to_owned(),
        name: function["name"].as_str().unwrap_or_default().to_owned(),
        arguments,
    }
}

fn number<T: TryFrom<u64>>(options: &Value, key: &str) -> Result<Option<T>, TextError> {
    match &options[key] {
        Value::Null => Ok(None),
        v => v
            .as_u64()
            .and_then(|n| T::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| invalid(format!("{key} is {v}, not a whole number in range"))),
    }
}

fn float(options: &Value, key: &str, default: f64) -> Result<f64, TextError> {
    match &options[key] {
        Value::Null => Ok(default),
        v => v
            .as_f64()
            .ok_or_else(|| invalid(format!("{key} is {v}, not a number"))),
    }
}

/// The text contract's options (as OxidANT's `GenerationOptions` holds them) and OpenAI tools in family form.
pub fn generation_options(options: &Value, tools: &Value) -> Result<GenerationOptions, TextError> {
    let defaults = GenerationOptions::default();
    let tools = match tools {
        Value::Null => Vec::new(),
        Value::Array(list) => list
            .iter()
            .map(ToolSpec::from_openai)
            .collect::<Result<_, _>>()?,
        _ => return Err(invalid("tools are not a JSON array")),
    };
    let stop = match &options["stop"] {
        Value::Null => Vec::new(),
        Value::Array(list) => list
            .iter()
            .map(|s| {
                s.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| invalid("a stop is not a string"))
            })
            .collect::<Result<_, _>>()?,
        _ => return Err(invalid("stop is not a JSON array")),
    };
    let json_schema = match &options["json_schema"] {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        _ => return Err(invalid("json_schema is not JSON text")),
    };
    Ok(GenerationOptions {
        max_new_tokens: number(options, "max_new_tokens")?.unwrap_or(defaults.max_new_tokens),
        temperature: float(options, "temperature", defaults.temperature)?,
        top_p: float(options, "top_p", defaults.top_p)?,
        top_k: number(options, "top_k")?.unwrap_or(defaults.top_k),
        seed: number(options, "seed")?,
        json_schema,
        stop,
        tools,
        tool_choice: ToolChoice::from_openai(&options["tool_choice"])?,
        max_millis: number(options, "max_millis")?,
        enable_thinking: match &options["enable_thinking"] {
            Value::Null => None,
            Value::Bool(on) => Some(*on),
            _ => return Err(invalid("enable_thinking is not a boolean")),
        },
    })
}

/// What `ort-web-generate.mjs` takes for a turn: sampling, budget, time and the schema; stop strings stay here,
/// where the answer splits off thinking first, as GenAI's turn does.
pub fn loop_options(options: &GenerationOptions, json_schema: Option<&str>) -> Value {
    let mut out = json!({"max_new_tokens": options.max_new_tokens, "temperature": options.temperature,
                         "top_p": options.top_p, "top_k": options.top_k});
    if let Some(seed) = options.seed {
        out["seed"] = seed.into();
    }
    if let Some(millis) = options.max_millis {
        out["max_millis"] = millis.into();
    }
    if let Some(schema) = json_schema {
        out["json_schema"] = schema.into();
    }
    out
}

fn template_error(e: TextWebError) -> TextError {
    match e {
        TextWebError::Template(m) => TextError::ChatTemplateFailed(m),
        other => TextError::EncodeFailed(other.to_string()),
    }
}

/// One turn: its prompt ids, the schema the guide holds it to, and its reply as the decode loop's ids arrive.
pub struct Turn {
    pub prompt_ids: Vec<u32>,
    pub json_schema: Option<String>,
    reply: Option<ReplyStream>,
    ids: Vec<u32>,
    decoded: String,
    stopped: bool,
}

impl ChatTokenizer {
    /// Checks the request as every backend does, renders it with its tools and encodes it.
    pub fn turn(
        &self,
        messages: &[ChatMessage],
        options: &GenerationOptions,
    ) -> Result<Turn, TextError> {
        check_request(messages, options)?;
        let tools = template_tools(options);
        let render = |messages: &[ChatMessage]| {
            self.render(
                &messages_json(messages).to_string(),
                true,
                tools.as_deref(),
                options.enable_thinking,
            )
            .map_err(template_error)
        };
        let text = render(messages)?;
        let reply = ReplyStream::to_prompt(options, messages, &text, render)?;
        let prompt_ids = self.encode(&text).map_err(template_error)?;
        // llguidance holds a forced reply to one call's JSON; check_request refused a schema beside it.
        let json_schema = if forces_call(options) {
            Some(forced_call_schema(&options.tools, &options.tool_choice).to_string())
        } else {
            options.json_schema.clone()
        };
        Ok(Turn {
            prompt_ids,
            json_schema,
            reply: Some(reply),
            ids: Vec::new(),
            decoded: String::new(),
            stopped: false,
        })
    }
}

impl Turn {
    /// Takes the loop's next id and passes on the answer text it settles.
    pub fn token(
        &mut self,
        tok: &ChatTokenizer,
        id: u32,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<(), TextError> {
        self.ids.push(id);
        let text = tok
            .decode(&self.ids, true)
            .map_err(|e| TextError::TokenizerFailed(e.to_string()))?;
        // A piece that ends inside a UTF-8 character waits for the rest, as GenAI's stream does.
        if text.ends_with('\u{FFFD}') || !text.starts_with(&self.decoded) {
            return Ok(());
        }
        let piece = text[self.decoded.len()..].to_owned();
        self.decoded = text;
        if let Some(reply) = self.reply.as_mut() {
            self.stopped |= reply.push(&piece, on_text);
        }
        Ok(())
    }

    /// A stop string ended the answer: the loop should stop.
    pub fn stopped(&self) -> bool {
        self.stopped
    }

    /// The reply once the loop ended with `finish` (`stop` for an end token, `length` or `cancelled`).
    pub fn finish(&mut self, finish: &str, on_text: &mut dyn FnMut(&str)) -> GenerationResult {
        let mut result = GenerationResult {
            text: String::new(),
            tokens: self
                .ids
                .iter()
                .map(|&id| i32::try_from(id).unwrap_or(i32::MAX))
                .collect(),
            finish_reason: if finish == "cancelled" {
                FinishReason::Cancelled
            } else {
                FinishReason::Length
            },
            prompt_tokens: self.prompt_ids.len(),
            completion_tokens: self.ids.len(),
            time_to_first_token_ms: 0.0,
            decode_tokens_per_second: 0.0,
            thinking_chars: 0,
            thinking: String::new(),
            tool_calls: Vec::new(),
            server_reason: None,
        };
        if let Some(reply) = self.reply.take() {
            reply.finish(&mut result, finish == "stop", on_text);
        }
        result
    }
}

/// The reply as the browser reports it: OpenAI-style calls, the contract's finish name.
pub fn reply_json(result: &GenerationResult) -> Value {
    let calls: Vec<Value> = result
        .tool_calls
        .iter()
        .map(|c| json!({"id": c.id, "name": c.name, "arguments": c.arguments}))
        .collect();
    json!({"text": result.text, "tool_calls": calls, "finish_reason": result.finish_reason.as_str(),
           "thinking_chars": result.thinking_chars, "thinking": result.thinking})
}

/// [`reply_json`] with the figures, named as `ort-web-generate.mjs` and `endpoint-generate.mjs` name them.
pub fn reply_figures_json(result: &GenerationResult) -> Value {
    let mut out = reply_json(result);
    out["prompt_tokens"] = result.prompt_tokens.into();
    out["completion_tokens"] = result.completion_tokens.into();
    out["time_to_first_token_ms"] = result.time_to_first_token_ms.into();
    out["decode_tokens_per_s"] = result.decode_tokens_per_second.into();
    out
}

/// One endpoint turn: the conversation with its calls as `{id, name, arguments}`, the OpenAI tools and the options.
pub fn endpoint_move(messages: &[ChatMessage], options: &GenerationOptions) -> Value {
    let mut messages = messages_json(messages);
    for call in messages
        .as_array_mut()
        .into_iter()
        .flatten()
        // An index would write a null into every message without calls, which a strict server refuses.
        .filter_map(|m| m.get_mut("tool_calls")?.as_array_mut())
        .flatten()
    {
        let function = &call["function"];
        *call =
            json!({"id": call["id"], "name": function["name"], "arguments": function["arguments"]});
    }
    let tools: Vec<Value> = options.tools.iter().map(ToolSpec::to_openai).collect();
    let mut out = loop_options(options, options.json_schema.as_deref());
    if !options.stop.is_empty() {
        out["stop"] = json!(options.stop);
    }
    json!({"kind": "generate", "messages": messages, "tools": tools,
           "tool_choice": options.tool_choice.to_openai(), "options": out})
}

/// An endpoint's reply as its words arrive. Its server ends it at a stop string and sends the calls apart, so the
/// stream only splits the thinking off, as the native client does.
pub struct EndpointReply {
    words: ReplyStream,
    streamed: bool,
}

impl Default for EndpointReply {
    fn default() -> Self {
        Self {
            words: ReplyStream::new(&GenerationOptions::default()),
            streamed: false,
        }
    }
}

impl EndpointReply {
    /// Takes the next words and passes on the answer text they settle.
    pub fn push(&mut self, piece: &str, on_text: &mut dyn FnMut(&str)) {
        self.streamed = true;
        self.words.push(piece, on_text);
    }

    /// The loop's result from `r`, the reply `endpoint-generate.mjs` gives; an unknown finish reason or a nameless
    /// call is a failure.
    pub fn finish(
        mut self,
        r: &Value,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<GenerationResult, TextError> {
        if let Some(error) = r.get("error").filter(|e| !e.is_null()) {
            return Err(loop_error(error));
        }
        let finish_reason = endpoint_finish(r)?;
        let count = |key: &str| usize::try_from(r[key].as_u64().unwrap_or(0)).unwrap_or(usize::MAX);
        let mut result = GenerationResult {
            text: String::new(),
            tokens: Vec::new(),
            finish_reason,
            prompt_tokens: count("prompt_tokens"),
            completion_tokens: count("completion_tokens"),
            time_to_first_token_ms: r["time_to_first_token_ms"].as_f64().unwrap_or(0.0),
            decode_tokens_per_second: r["decode_tokens_per_s"].as_f64().unwrap_or(0.0),
            thinking_chars: 0,
            thinking: String::new(),
            tool_calls: endpoint_calls(r)?,
            server_reason: r["raw_finish_reason"]
                .as_str()
                .and_then(|raw| finish_reason.own_word(raw)),
        };
        // A host that streamed nothing hands the whole text over here.
        if !self.streamed {
            self.push(r["text"].as_str().unwrap_or_default(), on_text);
        }
        self.words.finish(&mut result, true, on_text);
        // The stream knows neither the server's `length` nor that it sent calls.
        result.finish_reason = finish_reason;
        let apart = r["thinking"].as_str().unwrap_or_default();
        result.thinking_chars += apart.chars().count();
        result.thinking.insert_str(0, apart);
        Ok(result)
    }
}

fn endpoint_finish(r: &Value) -> Result<FinishReason, TextError> {
    match r["finish_reason"].as_str() {
        Some("stop") => Ok(FinishReason::Stop),
        Some("length") => Ok(FinishReason::Length),
        Some("cancelled") => Ok(FinishReason::Cancelled),
        Some("tool_calls") => Ok(FinishReason::ToolCalls),
        other => Err(TextError::GenerationFailed(format!(
            "the endpoint's reply has no known finish_reason: {other:?}"
        ))),
    }
}

fn endpoint_calls(r: &Value) -> Result<Vec<ToolCall>, TextError> {
    r["tool_calls"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| match c["name"].as_str().filter(|n| !n.is_empty()) {
            Some(name) => Ok(ToolCall {
                id: c["id"].as_str().unwrap_or_default().to_owned(),
                name: name.to_owned(),
                arguments: c["arguments"].as_str().unwrap_or("{}").to_owned(),
            }),
            None => Err(TextError::GenerationFailed(format!(
                "the endpoint's call has no name: {c}"
            ))),
        })
        .collect()
}

/// A refusal of `ort-web-generate.mjs` or `endpoint-generate.mjs` by its contract name.
pub fn loop_error(error: &Value) -> TextError {
    let message = error["message"].as_str().unwrap_or_default().to_owned();
    match error["code"].as_str().unwrap_or_default() {
        "invalid_options" | "stop_unsupported" => TextError::InvalidOptions(message),
        "json_schema_unsupported" => TextError::JsonSchemaUnsupported(message),
        "context_length_exceeded" => TextError::ContextLengthExceeded(message),
        "invalid_model" => TextError::ModelLoadFailed(message),
        "endpoint_unreachable" => TextError::EndpointUnreachable(message),
        "endpoint_timed_out" => TextError::EndpointTimedOut(message),
        "stream_line_too_long" => TextError::StreamLineTooLong(STREAM_LINE_LIMIT),
        "endpoint_status" => match error["status"].as_u64().and_then(|s| u16::try_from(s).ok()) {
            Some(status) => TextError::EndpointStatus(status, message),
            None => TextError::GenerationFailed(message),
        },
        _ => TextError::GenerationFailed(message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A word-level vocabulary: each word one id; the template prints the tools' names before the messages.
    const TOKENIZER: &str = r###"{"version":"1.0","truncation":null,"padding":null,
      "added_tokens":[{"id":0,"content":"<s>","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true}],
      "normalizer":null,"pre_tokenizer":{"type":"Whitespace"},"post_processor":null,"decoder":{"type":"WordPiece","prefix":"##","cleanup":false},
      "model":{"type":"WordLevel","vocab":{"<s>":0,"hello":1,"world":2,"pick":3,"<think>":4,"</think>":5,"7":6,"[unk]":7,"</th":8,"##ink>":9},"unk_token":"[unk]"}}"###;
    const TEMPLATE: &str =
        "{% if tools %}{% for t in tools %}{{ t.function.name }} {% endfor %}{% endif %}\
        {% for m in messages %}{{ m.content }} {% endfor %}";

    fn tok() -> ChatTokenizer {
        ChatTokenizer::new(TOKENIZER.as_bytes(), TEMPLATE).unwrap()
    }

    fn pick() -> Value {
        json!([{"type": "function", "function": {"name": "pick", "parameters": {"type": "object",
            "properties": {"n": {"enum": [7]}}, "required": ["n"]}}}])
    }

    fn options(o: Value, tools: Value) -> GenerationOptions {
        generation_options(&o, &tools).unwrap()
    }

    /// Native serde_json sorts keys and wasm32's (llguidance's `preserve_order`) keeps them: the tools print one way.
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
    #[cfg_attr(not(target_arch = "wasm32"), test)]
    fn a_tool_prints_its_keys_in_one_order_on_every_target() {
        let tools = json!([{"type": "function", "function": {"name": "pick", "description": "d",
            "parameters": {"type": "object", "properties": {"z": {"type": "integer"}, "a": {"enum": [7]}}}}}]);
        let options = options(json!({}), tools);
        let tok = ChatTokenizer::new(TOKENIZER.as_bytes(), "{{ tools | tojson }}").unwrap();
        let text = tok
            .render("[]", false, template_tools(&options).as_deref(), None)
            .unwrap();
        assert_eq!(
            text,
            r#"[{"function": {"description": "d", "name": "pick", "parameters": {"properties": {"a": {"enum": [7]}, "z": {"type": "integer"}}, "type": "object"}}, "type": "function"}]"#
        );
    }

    #[test]
    fn enable_thinking_reaches_the_template_only_when_set() {
        // Qwen3's switch in small: the off branch prints a word the vocabulary knows.
        let template = "{% if enable_thinking is defined and enable_thinking is false %}world {% endif %}            {% for m in messages %}{{ m.content }} {% endfor %}";
        let tok = ChatTokenizer::new(TOKENIZER.as_bytes(), template).unwrap();
        let messages = chat_messages(&json!([{"role": "user", "content": "hello"}])).unwrap();
        let off = tok
            .turn(
                &messages,
                &options(json!({"enable_thinking": false}), Value::Null),
            )
            .unwrap();
        assert_eq!(off.prompt_ids, vec![2, 1]);
        let unset = tok
            .turn(&messages, &options(json!({}), Value::Null))
            .unwrap();
        assert_eq!(unset.prompt_ids, vec![1]);
        let on = tok
            .turn(
                &messages,
                &options(json!({"enable_thinking": true}), Value::Null),
            )
            .unwrap();
        assert_eq!(on.prompt_ids, vec![1]);
        assert!(generation_options(&json!({"enable_thinking": "no"}), &Value::Null).is_err());
    }

    #[test]
    fn a_turn_renders_the_tools_and_forces_a_call_through_the_schema() {
        let messages = chat_messages(&json!([{"role": "user", "content": "hello"}])).unwrap();
        let auto = tok().turn(&messages, &options(json!({}), pick())).unwrap();
        assert_eq!(auto.prompt_ids, vec![3, 1], "the template sees the tools");
        assert_eq!(auto.json_schema, None, "auto forces nothing");
        let forced = tok()
            .turn(
                &messages,
                &options(json!({"tool_choice": "required"}), pick()),
            )
            .unwrap();
        let schema: Value = serde_json::from_str(forced.json_schema.as_deref().unwrap()).unwrap();
        assert_eq!(schema["properties"]["name"]["const"], "pick");
        assert_eq!(schema["x-guidance"]["whitespace_flexible"], false);
        let none = tok()
            .turn(&messages, &options(json!({"tool_choice": "none"}), pick()))
            .unwrap();
        assert_eq!(none.prompt_ids, vec![1], "tool_choice none shows no tools");
    }

    #[test]
    fn the_request_is_refused_as_every_backend_refuses_it() {
        let user = chat_messages(&json!([{"role": "user", "content": "hello"}])).unwrap();
        let kind = |m: &[ChatMessage], o: Value, t: Value| {
            tok().turn(m, &options(o, t)).err().map(|e| e.kind())
        };
        assert_eq!(kind(&[], json!({}), Value::Null), Some("invalid_options"));
        let robot = chat_messages(&json!([{"role": "robot", "content": "hi"}])).unwrap();
        assert_eq!(
            kind(&robot, json!({}), Value::Null),
            Some("invalid_options")
        );
        assert_eq!(
            kind(&user, json!({"json_schema": "[]"}), Value::Null),
            Some("invalid_options")
        );
        let rm = json!({"tool_choice": {"type": "function", "function": {"name": "rm"}}});
        assert_eq!(kind(&user, rm, pick()), Some("invalid_options"));
        assert!(generation_options(&json!({"max_new_tokens": -1}), &Value::Null).is_err());
        assert!(generation_options(&json!({}), &json!({})).is_err());
    }

    #[test]
    fn the_reply_streams_its_answer_and_reads_its_calls() {
        let user = chat_messages(&json!([{"role": "user", "content": "hello"}])).unwrap();
        let mut shown = String::new();
        let mut turn = tok().turn(&user, &options(json!({}), Value::Null)).unwrap();
        for id in [4, 2, 5, 1] {
            turn.token(&tok(), id, &mut |t| shown.push_str(t)).unwrap();
        }
        let result = turn.finish("stop", &mut |t| shown.push_str(t));
        assert_eq!(
            (result.text.as_str(), result.finish_reason),
            ("hello", FinishReason::Stop)
        );
        assert!(result.thinking_chars > 0, "the think block is split off");
        assert_eq!(shown.trim(), "hello");
        let mut forced = tok()
            .turn(&user, &options(json!({"tool_choice": "required"}), pick()))
            .unwrap();
        forced.ids = Vec::new();
        forced.decoded = r#"{"name":"pick","arguments":{"n":7}}"#.into();
        let mut quiet = String::new();
        forced
            .reply
            .as_mut()
            .unwrap()
            .push(&forced.decoded.clone(), &mut |t| quiet.push_str(t));
        let call = forced.finish("stop", &mut |t| quiet.push_str(t));
        assert_eq!(quiet, "", "a forced call shows no text");
        assert_eq!(call.finish_reason, FinishReason::ToolCalls);
        assert_eq!(
            reply_json(&call)["tool_calls"][0]["arguments"],
            r#"{"n":7}"#
        );
        let mut cut = tok().turn(&user, &options(json!({}), Value::Null)).unwrap();
        assert_eq!(
            cut.finish("cancelled", &mut |_| {}).finish_reason,
            FinishReason::Cancelled
        );
    }

    /// Qwen3.5's template in small: the block is open in the prompt, or closed and empty with `enable_thinking` false.
    const OPENING: &str = "{% for m in messages %}{{ m.content }}\n{% endfor %}{% if add_generation_prompt %}<think>\n\
        {% if enable_thinking is defined and enable_thinking is false %}\n</think>\n\n{% endif %}{% endif %}";

    /// What a page saw of `ids` as the reply to the user's `content` under `template`, and the reply.
    fn replied(
        template: &str,
        content: &str,
        options: &GenerationOptions,
        ids: &[u32],
    ) -> (String, GenerationResult) {
        let tok = ChatTokenizer::new(TOKENIZER.as_bytes(), template).unwrap();
        let mut turn = tok.turn(&[ChatMessage::user(content)], options).unwrap();
        let mut shown = String::new();
        for id in ids {
            turn.token(&tok, *id, &mut |t| shown.push_str(t)).unwrap();
        }
        let result = turn.finish("stop", &mut |t| shown.push_str(t));
        (shown, result)
    }

    #[test]
    fn a_reply_starts_inside_the_block_its_template_opened() {
        let plain = options(json!({}), Value::Null);
        // "world", then the closing tag in two tokens, then "hello".
        let (shown, result) = replied(OPENING, "hello", &plain, &[2, 8, 9, 1]);
        assert_eq!((shown.as_str(), result.text.as_str()), ("hello", "hello"));
        assert_eq!(result.thinking.trim(), "world");
        assert_eq!(
            result.thinking_chars,
            "world </think>".len(),
            "the prompt's own tag is not the model's"
        );
        let (shown, result) = replied(OPENING, "hello <think>", &plain, &[2, 1]);
        assert_eq!((shown.as_str(), result.text.as_str()), ("", ""));
        let why = result.no_answer("max_new_tokens").unwrap();
        assert!(why.contains("it only thought (11 characters"), "{why}");
        let off = options(json!({"enable_thinking": false}), Value::Null);
        let (shown, result) = replied(OPENING, "hello", &off, &[2, 1]);
        assert_eq!((shown.as_str(), result.thinking_chars), ("world hello", 0));
    }

    #[test]
    fn a_users_tag_or_a_schema_does_not_start_the_reply_inside() {
        let plain = options(json!({}), Value::Null);
        let (shown, _) = replied(TEMPLATE, "hello <think>", &plain, &[2, 1]);
        assert_eq!(shown, "world hello");
        let guided = options(json!({"json_schema": "{\"enum\":[7]}"}), Value::Null);
        assert_eq!(replied(OPENING, "hello", &guided, &[6]).0, "7");
        let forced = options(json!({"tool_choice": "required"}), pick());
        assert_eq!(replied(OPENING, "hello", &forced, &[6]).1.thinking_chars, 0);
    }

    #[test]
    fn a_stop_string_ends_the_answer_before_it() {
        let user = chat_messages(&json!([{"role": "user", "content": "hello"}])).unwrap();
        let mut turn = tok()
            .turn(&user, &options(json!({"stop": ["world"]}), Value::Null))
            .unwrap();
        turn.token(&tok(), 1, &mut |_| {}).unwrap();
        assert!(!turn.stopped());
        turn.token(&tok(), 2, &mut |_| {}).unwrap();
        assert!(turn.stopped(), "the loop is told to stop");
        let result = turn.finish("cancelled", &mut |_| {});
        assert_eq!(
            (result.text.trim(), result.finish_reason),
            ("hello", FinishReason::Stop)
        );
        let opts = loop_options(
            &options(json!({"stop": ["x"], "seed": 3}), Value::Null),
            Some("{}"),
        );
        assert_eq!(opts["seed"], 3);
        assert_eq!(opts["json_schema"], "{}");
        assert!(
            opts.get("stop").is_none(),
            "stop strings stay with the answer"
        );
    }

    #[test]
    fn an_endpoint_turn_carries_messages_tools_and_options() {
        let tools = json!([{"type": "function", "acts": true, "function": {"name": "act", "description": "Acts.",
            "parameters": {"type": "object", "properties": {}}}}]);
        let messages = chat_messages(&json!([{"role": "user", "content": "hello"},
            {"role": "assistant", "content": null, "tool_calls": [{"id": "c1", "type": "function",
                "function": {"name": "act", "arguments": "{}"}}]},
            {"role": "tool", "tool_call_id": "c1", "content": "{\"ok\":true}"}]))
        .unwrap();
        let opts = options(
            json!({"max_new_tokens": 9, "stop": ["x"], "tool_choice": "required"}),
            tools,
        );
        let out = endpoint_move(&messages, &opts);
        assert_eq!(out["kind"], "generate");
        assert_eq!(
            out["messages"][1]["tool_calls"][0],
            json!({"id": "c1", "name": "act", "arguments": "{}"}),
            "calls in the family's flat shape, as endpoint-generate.mjs reads them"
        );
        assert_eq!(
            out["messages"][0],
            json!({"role": "user", "content": "hello"}),
            "a message without calls has no tool_calls key"
        );
        assert_eq!(out["messages"][2]["tool_call_id"], "c1");
        assert_eq!(out["tools"][0]["function"]["name"], "act");
        assert!(
            out["tools"][0].get("acts").is_none(),
            "the consent bit stays here"
        );
        assert_eq!(out["tool_choice"], "required");
        assert_eq!(
            (&out["options"]["max_new_tokens"], &out["options"]["stop"]),
            (&json!(9), &json!(["x"]))
        );
    }

    /// What the page saw of `pieces` and the loop's result once the endpoint gave `reply`.
    fn endpoint_result(
        pieces: &[&str],
        reply: Value,
    ) -> (String, Result<GenerationResult, TextError>) {
        let mut shown = String::new();
        let mut words = EndpointReply::default();
        for piece in pieces {
            words.push(piece, &mut |t| shown.push_str(t));
        }
        let result = words.finish(&reply, &mut |t| shown.push_str(t));
        (shown, result)
    }

    #[test]
    fn an_endpoints_thinking_reaches_neither_the_page_nor_the_answer() {
        let pieces = ["<think>plan</th", "ink>\n\nHi <"];
        let raw = pieces.concat();
        let reply =
            json!({"text": raw, "thinking": "hm", "finish_reason": "length", "prompt_tokens": 9});
        let (shown, result) = endpoint_result(&pieces, reply.clone());
        let result = result.unwrap();
        assert_eq!((shown.as_str(), result.text.as_str()), ("Hi <", "Hi <"));
        assert_eq!(
            (result.finish_reason, result.prompt_tokens),
            (FinishReason::Length, 9),
            "the server's own reason and count"
        );
        assert_eq!(
            (result.thinking.as_str(), result.thinking_chars),
            ("hmplan", 2 + "<think>plan</think>".len()),
            "what the server sent apart, then the block"
        );
        // A host that streamed nothing leaves the split to the end.
        assert_eq!(endpoint_result(&[], reply), ("Hi <".into(), Ok(result)));
    }

    #[test]
    fn an_endpoint_reply_is_the_loops_result() {
        let (_, r) = endpoint_result(
            &["hi"],
            json!({"text": "hi", "thinking": "hmm", "finish_reason": "tool_calls",
            "tool_calls": [{"id": "c1", "name": "act", "arguments": "{\"a\":1}"}], "prompt_tokens": 5,
            "completion_tokens": 3, "time_to_first_token_ms": 12.5, "decode_tokens_per_s": null,
            "answered_by": "endpoint"}),
        );
        let r = r.unwrap();
        assert_eq!(
            (
                r.text.as_str(),
                r.finish_reason,
                r.prompt_tokens,
                r.completion_tokens,
                r.thinking_chars
            ),
            ("hi", FinishReason::ToolCalls, 5, 3, 3)
        );
        assert_eq!(r.time_to_first_token_ms, 12.5);
        assert_eq!(
            r.tool_calls,
            vec![ToolCall {
                id: "c1".into(),
                name: "act".into(),
                arguments: "{\"a\":1}".into()
            }]
        );
        let figures = reply_figures_json(&r);
        assert_eq!(
            (
                &figures["prompt_tokens"],
                &figures["completion_tokens"],
                &figures["time_to_first_token_ms"],
                &figures["decode_tokens_per_s"]
            ),
            (&json!(5), &json!(3), &json!(12.5), &json!(0.0))
        );
        let refused = |reply: Value| endpoint_result(&[], reply).1.unwrap_err();
        assert_eq!(
            refused(
                json!({"error": {"code": "endpoint_status", "status": 503, "message": "down"}})
            ),
            TextError::EndpointStatus(503, "down".into())
        );
        assert_eq!(
            refused(json!({"error": {"code": "endpoint_unreachable", "message": "no"}})).kind(),
            "endpoint_unreachable"
        );
        assert_eq!(
            refused(json!({"error": {"code": "endpoint_timed_out", "message": "slow"}})).kind(),
            "endpoint_timed_out"
        );
        assert_eq!(
            refused(json!({"text": "", "finish_reason": "content_filter"})).kind(),
            "generation_failed"
        );
        let filtered =
            json!({"text": "", "finish_reason": "stop", "raw_finish_reason": "content_filter"});
        assert_eq!(
            endpoint_result(&[], filtered)
                .1
                .unwrap()
                .no_words("knob")
                .as_deref(),
            Some("the model gave no answer (finish_reason content_filter)"),
            "the server's own word"
        );
        assert_eq!(
            refused(json!({"finish_reason": "tool_calls", "tool_calls": [{"id": "c1", "arguments": "{}"}]}))
                .kind(),
            "generation_failed",
            "a call without a name"
        );
    }

    #[test]
    fn a_message_or_option_of_the_wrong_shape_is_refused_by_name() {
        let refused = |m: Value| chat_messages(&m).unwrap_err().to_string();
        assert!(refused(json!({})).contains("not a JSON array"));
        assert!(refused(json!([{"content": "hi"}])).contains("message 0 has no string role"));
        assert!(refused(json!([{"role": "user", "content": 7}]))
            .contains("message 0 has no string content"));
        for (options, name) in [
            (json!({"top_k": "many"}), "top_k"),
            (json!({"temperature": "hot"}), "temperature"),
            (json!({"stop": "x"}), "stop is not a JSON array"),
            (json!({"stop": [1]}), "a stop is not a string"),
            (json!({"json_schema": {}}), "json_schema is not JSON text"),
        ] {
            let error = generation_options(&options, &Value::Null).unwrap_err();
            assert_eq!(error.kind(), "invalid_options");
            assert!(error.to_string().contains(name), "{error}");
        }
    }

    #[test]
    fn a_calls_arguments_become_json_text() {
        let call = |arguments: Value| {
            let messages = json!([{"role": "assistant", "content": null, "tool_calls": [{"id": "c1",
                "function": {"name": "act", "arguments": arguments}}]}]);
            chat_messages(&messages).unwrap()[0].tool_calls[0]
                .arguments
                .clone()
        };
        assert_eq!(call(Value::Null), "{}");
        assert_eq!(call(json!({"n": 7})), r#"{"n":7}"#);
        assert_eq!(call(json!("{}")), "{}");
    }

    #[test]
    fn the_time_limit_reaches_the_loop() {
        let limited = options(json!({"max_millis": 250}), Value::Null);
        assert_eq!(loop_options(&limited, None)["max_millis"], 250);
    }

    #[test]
    fn a_template_that_fails_is_the_requests_error() {
        let user = chat_messages(&json!([{"role": "user", "content": "hello"}])).unwrap();
        let tok = ChatTokenizer::new(TOKENIZER.as_bytes(), "{{ messages.nope() }}").unwrap();
        let error = tok
            .turn(&user, &options(json!({}), Value::Null))
            .err()
            .unwrap();
        assert!(matches!(error, TextError::ChatTemplateFailed(_)), "{error}");
        let other = template_error(TextWebError::Tokenizer("broken".into()));
        assert!(matches!(other, TextError::EncodeFailed(_)), "{other}");
    }

    #[test]
    fn the_loops_refusals_keep_their_contract_names() {
        for code in [
            "invalid_options",
            "json_schema_unsupported",
            "context_length_exceeded",
            "endpoint_unreachable",
            "endpoint_timed_out",
            "generation_failed",
        ] {
            let error = loop_error(&json!({"code": code, "message": "why"}));
            assert_eq!(error.kind(), code);
            assert!(error.to_string().contains("why"), "{error}");
        }
        let error = |e: Value| loop_error(&e);
        assert!(matches!(
            error(json!({"code": "invalid_model", "message": "m"})),
            TextError::ModelLoadFailed(_)
        ));
        assert!(matches!(
            error(json!({"code": "endpoint_status", "message": "no status"})),
            TextError::GenerationFailed(_)
        ));
        assert_eq!(
            error(json!({"code": "stream_line_too_long", "message": "over 1 MiB"})),
            TextError::StreamLineTooLong(STREAM_LINE_LIMIT)
        );
    }
}
