//! Tool calls in the family text contract (hub CON308, `shared/contracts/openai-tool-calls.json`): the tools a
//! request offers, the calls a reply makes, and how a local model's chat-template text reads as calls.

use serde_json::{json, Map, Value};

use crate::{stop_scan, ChatMessage, FinishReason, GenerationOptions, GenerationResult, TextError};

/// One function a model may call; `acts` is the family's consent flag, which never leaves the process.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    /// The arguments' JSON Schema, as JSON text.
    pub parameters: String,
    /// True for a tool that changes something: it runs only once the user approved it.
    pub acts: bool,
}

/// Whether the model may, must or must not call, OpenAI's `tool_choice`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ToolChoice {
    #[default]
    Auto,
    None,
    Required,
    Function(String),
}

/// One call a reply makes; `arguments` is the JSON text as the model wrote it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

impl ToolSpec {
    /// An OpenAI function tool, with the family's `acts` beside `type`.
    pub fn from_openai(tool: &Value) -> Result<Self, TextError> {
        let function = &tool["function"];
        let name = function["name"].as_str().unwrap_or_default();
        if tool["type"] != "function" || name.is_empty() {
            return Err(TextError::InvalidOptions(format!(
                "a tool is not a named function: {tool}"
            )));
        }
        let parameters = match &function["parameters"] {
            Value::Null => json!({"type": "object", "properties": {}}),
            schema => schema.clone(),
        };
        Ok(Self {
            name: name.to_string(),
            description: function["description"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            parameters: parameters.to_string(),
            acts: tool["acts"].as_bool().unwrap_or(false),
        })
    }

    /// The tool as an OpenAI server and a chat template read it, without `acts`, its keys sorted at every level.
    pub fn to_openai(&self) -> Value {
        let parameters: Value =
            serde_json::from_str(&self.parameters).unwrap_or_else(|_| json!({}));
        sorted(json!({"type": "function", "function": {
            "name": self.name, "description": self.description, "parameters": parameters}}))
    }
}

/// `value` with its object keys sorted: on wasm32 llguidance turns on serde_json's `preserve_order`, so the template
/// would print a tool's keys in source order there and sorted natively.
fn sorted(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<_> = map.into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(entries.into_iter().map(|(k, v)| (k, sorted(v))).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sorted).collect()),
        other => other,
    }
}

impl ToolChoice {
    pub fn from_openai(choice: &Value) -> Result<Self, TextError> {
        match choice {
            Value::Null => Ok(Self::Auto),
            Value::String(s) if s == "auto" => Ok(Self::Auto),
            Value::String(s) if s == "none" => Ok(Self::None),
            Value::String(s) if s == "required" => Ok(Self::Required),
            other => other["function"]["name"]
                .as_str()
                .filter(|n| !n.is_empty() && other["type"] == "function")
                .map(|n| Self::Function(n.to_string()))
                .ok_or_else(|| {
                    TextError::InvalidOptions(format!("an unknown tool_choice: {other}"))
                }),
        }
    }

    pub fn to_openai(&self) -> Value {
        match self {
            Self::Auto => json!("auto"),
            Self::None => json!("none"),
            Self::Required => json!("required"),
            Self::Function(name) => json!({"type": "function", "function": {"name": name}}),
        }
    }

    /// The model must call: a local backend forces the call with guidance.
    pub fn forced(&self) -> bool {
        matches!(self, Self::Required | Self::Function(_))
    }
}

impl ToolCall {
    /// The call as OpenAI's assistant message and a chat template hold it.
    pub fn to_openai(&self) -> Value {
        json!({"id": self.id, "type": "function",
               "function": {"name": self.name, "arguments": self.arguments}})
    }
}

impl ToolSpec {
    /// A tool whose `parameters` are the JSON Schema `parameters`.
    pub fn new(name: &str, description: &str, parameters: &Value, acts: bool) -> Self {
        Self {
            name: name.to_owned(),
            description: description.to_owned(),
            parameters: parameters.to_string(),
            acts,
        }
    }
}

/// The schema of a tool that takes no arguments.
pub fn no_parameters() -> Value {
    json!({"type": "object", "properties": {}, "additionalProperties": false})
}

/// A call's arguments as a JSON object; blank text is none. The error is the sentence the model reads.
pub fn call_arguments(call: &ToolCall) -> Result<Map<String, Value>, String> {
    if call.arguments.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str(&call.arguments) {
        Ok(Value::Object(args)) => Ok(args),
        _ => Err(format!(
            "{} takes a JSON object of arguments, not {}",
            call.name, call.arguments
        )),
    }
}

/// A whole number argument in `0..=max`, or `default` when absent or null.
pub fn whole_number(
    args: &Map<String, Value>,
    key: &str,
    default: u64,
    max: u64,
) -> Result<u64, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => value
            .as_u64()
            .filter(|n| *n <= max)
            .ok_or_else(|| format!("{key} is not a whole number from 0 to {max}: {value}")),
    }
}

/// Refuses tools no backend can offer: unnamed or twice named, parameters that are no object, a choice naming
/// none of them, a tool answer without the call it answers, and a forced call beside a schema.
pub(crate) fn check_tools(
    messages: &[ChatMessage],
    tools: &[ToolSpec],
    choice: &ToolChoice,
    json_schema: bool,
) -> Result<(), TextError> {
    let invalid = |d: String| Err(TextError::InvalidOptions(d));
    let mut names = std::collections::HashSet::new();
    for tool in tools {
        if tool.name.is_empty() || !names.insert(tool.name.as_str()) {
            return invalid(format!(
                "the tool name {:?} is empty or repeated",
                tool.name
            ));
        }
        if !serde_json::from_str::<Value>(&tool.parameters).is_ok_and(|v| v.is_object()) {
            return invalid(format!(
                "the parameters of {} are not a JSON object",
                tool.name
            ));
        }
    }
    match choice {
        ToolChoice::Function(name) if !names.contains(name.as_str()) => {
            return invalid(format!("tool_choice names {name}, which the tools lack"));
        }
        ToolChoice::Required if tools.is_empty() => {
            return invalid("tool_choice is required, and there are no tools".into());
        }
        c if c.forced() && json_schema => {
            return invalid("a forced tool call and json_schema exclude each other".into());
        }
        _ => {}
    }
    let mut asked = std::collections::HashSet::new();
    for message in messages.iter() {
        asked.extend(message.tool_calls.iter().map(|c| c.id.as_str()));
        let answers = match message.tool_call_id.as_deref() {
            Some(id) => asked.contains(id),
            // A chat of plain roles and texts, as AccelerANTgine's C ABI gives one, names no calls at all.
            None => asked.is_empty(),
        };
        if message.role == "tool" && !answers {
            return invalid("a tool message answers no call before it".into());
        }
    }
    Ok(())
}

/// Refuses a `tool` turn without its call's id, which an OpenAI-compatible server needs and a chat template does not.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn check_named_results(messages: &[ChatMessage]) -> Result<(), TextError> {
    match messages
        .iter()
        .any(|m| m.role == "tool" && m.tool_call_id.is_none())
    {
        true => Err(TextError::InvalidOptions(
            "a tool message names no call, which an endpoint needs".into(),
        )),
        false => Ok(()),
    }
}

/// The JSON Schema of the one call a forced choice allows: `{"name": …, "arguments": …}` of one offered tool.
pub fn forced_call_schema(tools: &[ToolSpec], choice: &ToolChoice) -> Value {
    let each = tools
        .iter()
        .filter(|t| !matches!(choice, ToolChoice::Function(n) if *n != t.name))
        .map(|t| {
            let parameters: Value =
                serde_json::from_str(&t.parameters).unwrap_or_else(|_| json!({}));
            json!({"type": "object", "properties": {"name": {"const": t.name}, "arguments": parameters},
                   "required": ["name", "arguments"], "additionalProperties": false})
        })
        .collect::<Vec<_>>();
    let mut schema = match <[Value; 1]>::try_from(each) {
        Ok([one]) => one,
        Err(each) => json!({ "anyOf": each }),
    };
    // llguidance's JSON allows any white space by default, which a small model fills until its budget runs out.
    schema["x-guidance"] = json!({"whitespace_flexible": false});
    schema
}

/// The call of a forced reply, which guidance held to [`forced_call_schema`]; none when the budget cut it.
pub fn forced_call(text: &str) -> Option<ToolCall> {
    call_object(text.trim(), 1)
}

/// `{"name": …, "arguments": …}` as call `call_<n>`, its arguments as compact JSON text.
fn call_object(text: &str, n: usize) -> Option<ToolCall> {
    let obj: Value = serde_json::from_str(text).ok()?;
    let name = obj["name"].as_str().filter(|n| !n.is_empty())?;
    let arguments = match &obj["arguments"] {
        Value::String(s) => s.clone(),
        Value::Null => "{}".into(),
        other => other.to_string(),
    };
    Some(ToolCall {
        id: format!("call_{n}"),
        name: name.to_string(),
        arguments,
    })
}

/// Where a template call may start; text from here on is held back from the reader until the reply ends.
pub(crate) const CALL_TAGS: [&str; 2] = ["<tool_call>", "<function="];

/// A reply's visible text and the calls its chat template wrote: Qwen's `<tool_call>{json}</tool_call>`, or the
/// coder form `<function=name><parameter=key>value</parameter></function>` (OrchestrANT's GenieX shim). Markdown
/// is never a call, and a call cut mid-template runs nothing and shows no markup.
pub fn parse_template_calls(text: &str) -> (String, Vec<ToolCall>) {
    let mut visible = String::new();
    let mut calls = Vec::new();
    let mut rest = text;
    while let (Some(at), _) = stop_scan(rest, &CALL_TAGS) {
        visible.push_str(&rest[..at]);
        let block = &rest[at..];
        let Some((body, after)) = call_block(block) else {
            // Cut before its closing tag: nothing to run, and its markup is not the user's.
            rest = "";
            break;
        };
        if let Some(call) = template_call(body, calls.len() + 1) {
            calls.push(call);
        }
        rest = after;
    }
    visible.push_str(rest);
    (visible.trim().to_string(), calls)
}

/// The inside of one call block and the text after it, or `None` when the block never closed.
fn call_block(block: &str) -> Option<(&str, &str)> {
    if let Some(inner) = block.strip_prefix("<tool_call>") {
        let end = inner.find("</tool_call>")?;
        return Some((&inner[..end], &inner[end + "</tool_call>".len()..]));
    }
    let end = block.find("</function>")? + "</function>".len();
    Some((&block[..end], &block[end..]))
}

/// One call from a block's inside: JSON, or the coder form, whose values lose only the template's newlines.
fn template_call(body: &str, n: usize) -> Option<ToolCall> {
    let body = body.trim();
    if body.starts_with('{') {
        return call_object(body, n);
    }
    let after = body.strip_prefix("<function=")?;
    let (name, mut params) = after.split_once('>')?;
    let mut arguments = serde_json::Map::new();
    while let Some(start) = params.find("<parameter=") {
        let (key, value) = params[start + "<parameter=".len()..].split_once('>')?;
        let end = value.find("</parameter>")?;
        arguments.insert(
            key.trim().to_string(),
            Value::String(value[..end].trim_matches('\n').to_string()),
        );
        params = &value[end + "</parameter>".len()..];
    }
    Some(ToolCall {
        id: format!("call_{n}"),
        name: name.trim().to_string(),
        arguments: Value::Object(arguments).to_string(),
    })
}

/// The reply must be one call of the offered tools.
pub fn forces_call(options: &GenerationOptions) -> bool {
    options.tool_choice.forced() && !options.tools.is_empty()
}

/// The tools the chat template shows the model: none under `tool_choice` none.
pub fn template_tools(options: &GenerationOptions) -> Option<String> {
    let offered = !options.tools.is_empty() && options.tool_choice != ToolChoice::None;
    offered.then(|| {
        let tools: Vec<_> = options.tools.iter().map(|t| t.to_openai()).collect();
        serde_json::Value::Array(tools).to_string()
    })
}

/// What a reader sees of a reply that may hold calls: all of it, none of a forced one, or the text before a call's tag.
#[derive(Debug)]
pub struct CallHold {
    mode: Hold,
    text: String,
    shown: usize,
    found: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hold {
    Off,
    Template,
    Silent,
}

impl CallHold {
    pub fn new(options: &GenerationOptions) -> Self {
        let mode = if forces_call(options) {
            Hold::Silent
        } else if template_tools(options).is_some() {
            Hold::Template
        } else {
            Hold::Off
        };
        Self {
            mode,
            text: String::new(),
            shown: 0,
            found: false,
        }
    }

    pub fn show(&mut self, piece: &str, on_text: &mut dyn FnMut(&str)) {
        match self.mode {
            Hold::Off => on_text(piece),
            Hold::Silent => {}
            Hold::Template if self.found => {}
            Hold::Template => {
                self.text.push_str(piece);
                let (at, safe) = stop_scan(&self.text, &CALL_TAGS);
                if safe > self.shown {
                    on_text(&self.text[self.shown..safe]);
                    self.shown = safe;
                }
                self.found = at.is_some();
            }
        }
    }

    /// Gives what was held for a tag that never came, and turns the result's text into its calls.
    pub fn finish(&mut self, on_text: &mut dyn FnMut(&str), result: &mut GenerationResult) {
        if self.mode == Hold::Template && !self.found && self.shown < self.text.len() {
            on_text(&self.text[self.shown..]);
        }
        let calls = match self.mode {
            Hold::Off => return,
            Hold::Silent => {
                let call = forced_call(&result.text);
                result.text.clear();
                call.into_iter().collect()
            }
            Hold::Template => {
                let (visible, calls) = parse_template_calls(&result.text);
                result.text = visible;
                calls
            }
        };
        if !calls.is_empty() {
            result.tool_calls = calls;
            result.finish_reason = FinishReason::ToolCalls;
        }
    }
}

/// A streamed reply's calls, from deltas that join by `index` (OpenAI's `delta.tool_calls`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ToolCallDeltas {
    slots: std::collections::BTreeMap<u64, ToolCall>,
}

impl ToolCallDeltas {
    /// Takes one delta: an id or a name sets it, arguments append.
    pub fn push(&mut self, index: u64, id: Option<&str>, name: Option<&str>, arguments: &str) {
        let slot = self.slots.entry(index).or_default();
        if let Some(id) = id.filter(|s| !s.is_empty()) {
            slot.id = id.to_string();
        }
        if let Some(name) = name.filter(|s| !s.is_empty()) {
            slot.name = name.to_string();
        }
        slot.arguments.push_str(arguments);
    }

    /// The calls in index order; a call whose name never arrived fails the reply.
    pub fn finish(self) -> Result<Vec<ToolCall>, TextError> {
        self.slots
            .into_iter()
            .map(|(index, call)| {
                if call.name.is_empty() {
                    Err(TextError::GenerationFailed(format!(
                        "tool call {index} has no name"
                    )))
                } else {
                    Ok(call)
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(name: &str) -> ToolSpec {
        ToolSpec {
            name: name.into(),
            parameters: r#"{"type":"object"}"#.into(),
            ..ToolSpec::default()
        }
    }

    #[test]
    fn a_forced_schema_names_one_tool_or_any_of_them() {
        let tools = [tool("a"), tool("b")];
        let one = forced_call_schema(&tools, &ToolChoice::Function("b".into()));
        assert_eq!(one["properties"]["name"]["const"], "b");
        let any = forced_call_schema(&tools, &ToolChoice::Required);
        assert_eq!(any["anyOf"].as_array().map(Vec::len), Some(2));
        assert_eq!(
            any["x-guidance"]["whitespace_flexible"], false,
            "a compact call"
        );
    }

    #[test]
    fn a_forced_reply_reads_as_its_call_and_a_cut_one_as_none() {
        let call = forced_call(r#"{"name":"pick","arguments":{"n":7}}"#).unwrap();
        assert_eq!(
            (
                call.id.as_str(),
                call.name.as_str(),
                call.arguments.as_str()
            ),
            ("call_1", "pick", r#"{"n":7}"#)
        );
        assert_eq!(forced_call(r#"{"name":"pick","argu"#), None);
    }

    #[test]
    fn a_choice_round_trips_and_an_unknown_one_is_refused() {
        for choice in [
            ToolChoice::Auto,
            ToolChoice::None,
            ToolChoice::Required,
            ToolChoice::Function("f".into()),
        ] {
            assert_eq!(ToolChoice::from_openai(&choice.to_openai()), Ok(choice));
        }
        assert_eq!(ToolChoice::from_openai(&Value::Null), Ok(ToolChoice::Auto));
        assert!(ToolChoice::from_openai(&json!("sometimes")).is_err());
    }

    #[test]
    fn checks_refuse_parameters_that_are_no_object_and_a_schema_beside_a_forced_call() {
        let mut bad = tool("a");
        bad.parameters = "[1]".into();
        assert!(check_tools(&[], &[bad], &ToolChoice::Auto, false).is_err());
        assert!(check_tools(&[], &[], &ToolChoice::Required, false).is_err());
        assert!(check_tools(&[], &[tool("a")], &ToolChoice::Required, true).is_err());
        assert_eq!(
            check_tools(&[], &[tool("a")], &ToolChoice::Required, false),
            Ok(())
        );
    }

    /// A chat of plain roles and texts names no calls, so its tool turn stands; one that names calls must match them.
    #[test]
    fn a_tool_turn_without_an_id_stands_only_where_no_call_is_named() {
        let check = |messages: &[ChatMessage]| check_tools(messages, &[], &ToolChoice::Auto, false);
        let plain = [ChatMessage::user("abc"), ChatMessage::new("tool", "d")];
        assert_eq!(check(&plain), Ok(()));
        let call = ToolCall {
            id: "c1".into(),
            name: "pick".into(),
            arguments: "{}".into(),
        };
        let asked = ChatMessage::assistant_calls("", vec![call]);
        assert_eq!(
            check(&[asked.clone(), ChatMessage::tool_result("c1", "d")]),
            Ok(())
        );
        assert!(check(&[asked, ChatMessage::new("tool", "d")]).is_err());
        assert!(check(&[ChatMessage::tool_result("c1", "d")]).is_err());
        // A server refuses the plain one, so the endpoint does before it asks.
        assert!(check_named_results(&plain).is_err());
        assert_eq!(
            check_named_results(&[ChatMessage::tool_result("c1", "d")]),
            Ok(())
        );
    }

    #[test]
    fn a_tool_without_parameters_takes_an_empty_object() {
        let spec = ToolSpec::from_openai(&json!({"type": "function", "function": {"name": "now"}}))
            .unwrap();
        assert_eq!(spec.parameters, r#"{"properties":{},"type":"object"}"#);
        assert!(!spec.acts);
    }
}
