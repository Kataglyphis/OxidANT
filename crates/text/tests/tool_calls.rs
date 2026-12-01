//! The hub's tool-call cases (ANTfrastructure CON308), replayed through this crate's endpoint request, stream reader
//! and chat-template parser; the whole-answer section has no reader here, as the endpoint always streams.

use kataglyphis_text::endpoint::{parse_stream_line, Endpoint, StreamEvent};
use kataglyphis_text::tools::{parse_template_calls, ToolCallDeltas};
use kataglyphis_text::{ChatMessage, GenerationOptions, TextError, ToolCall, ToolChoice, ToolSpec};
use serde_json::{json, Value};

const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../third_party/ANTfrastructure/shared/contracts/openai-tool-calls.json"
));

fn cases(section: &str) -> Vec<Value> {
    let doc: Value = serde_json::from_str(CASES).unwrap();
    let cases = doc[section].as_array().unwrap().clone();
    assert!(!cases.is_empty(), "{section} is empty");
    cases
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// A family-terms message: an assistant's flat calls, a tool's call id.
fn message(m: &Value) -> ChatMessage {
    let calls = m["tool_calls"].as_array().into_iter().flatten();
    ChatMessage {
        role: text(&m["role"]),
        content: text(&m["content"]),
        tool_calls: calls
            .map(|c| ToolCall {
                id: text(&c["id"]),
                name: text(&c["name"]),
                arguments: text(&c["arguments"]),
            })
            .collect(),
        tool_call_id: m["tool_call_id"].as_str().map(str::to_string),
    }
}

fn request(case: &Value) -> Result<Value, TextError> {
    let messages: Vec<ChatMessage> = case["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(message)
        .collect();
    let tools = case["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(ToolSpec::from_openai)
        .collect::<Result<_, _>>()?;
    let options = GenerationOptions {
        tools,
        tool_choice: ToolChoice::from_openai(&case["tool_choice"])?,
        ..GenerationOptions::default()
    };
    let mut endpoint = Endpoint::new("http://127.0.0.1:9");
    endpoint.model = Some("m".into());
    let body = endpoint.chat_body(&messages, &options)?;
    let mut sent = json!({"messages": body["messages"]});
    for key in ["tools", "tool_choice"] {
        if let Some(value) = body.get(key) {
            sent[key] = value.clone();
        }
    }
    Ok(json!({ "body": sent }))
}

fn calls_json(calls: &[ToolCall]) -> Value {
    calls
        .iter()
        .map(|c| json!({"id": c.id, "name": c.name, "arguments": c.arguments}))
        .collect()
}

fn stream(lines: &[Value]) -> Result<Value, TextError> {
    let (mut text, mut thinking, mut finish, mut usage, mut done) = (
        String::new(),
        String::new(),
        Value::Null,
        Value::Null,
        false,
    );
    let mut calls = ToolCallDeltas::default();
    'lines: for line in lines {
        for event in parse_stream_line(line.as_str().unwrap())? {
            match event {
                StreamEvent::Text(piece) => text.push_str(&piece),
                StreamEvent::Thinking(piece) => thinking.push_str(&piece),
                StreamEvent::Finish { raw, .. } => finish = raw.into(),
                StreamEvent::Usage { prompt, completion } => usage = json!([prompt, completion]),
                StreamEvent::ToolCall {
                    index,
                    id,
                    name,
                    arguments,
                } => calls.push(index, id.as_deref(), name.as_deref(), &arguments),
                StreamEvent::Done => {
                    done = true;
                    break 'lines;
                }
            }
        }
    }
    let calls = calls.finish()?;
    Ok(
        json!({"text": text, "thinking": thinking, "finish": finish, "usage": usage, "done": done,
              "tool_calls": calls_json(&calls)}),
    )
}

/// Errors match as substrings of the message, or as the contract's kind for a request.
fn check(name: &str, got: Result<Value, TextError>, expect: &Value) {
    match expect["error"].as_str() {
        Some(want) => match got {
            Err(e) => assert!(
                e.kind() == want || e.to_string().contains(want),
                "{name}: {e} is no {want:?}"
            ),
            Ok(v) => panic!("{name}: expected the error {want:?}, got {v}"),
        },
        None => assert_eq!(
            &got.unwrap_or_else(|e| panic!("{name}: {e}")),
            expect,
            "{name}"
        ),
    }
}

#[test]
fn every_request_case_sends_the_body_the_hub_file_says() {
    for case in cases("requests") {
        check(
            case["name"].as_str().unwrap(),
            request(&case),
            &case["expect"],
        );
    }
}

#[test]
fn every_stream_case_reads_its_calls_as_the_hub_file_says() {
    for case in cases("stream") {
        let name = case["name"].as_str().unwrap();
        check(
            name,
            stream(case["lines"].as_array().unwrap()),
            &case["expect"],
        );
    }
}

#[test]
fn every_template_case_reads_as_the_hub_file_says() {
    for case in cases("template") {
        let name = case["name"].as_str().unwrap();
        let (visible, calls) = parse_template_calls(case["text"].as_str().unwrap());
        let calls: Vec<Value> = calls
            .iter()
            .map(|c| {
                let arguments: Value = serde_json::from_str(&c.arguments).unwrap();
                json!({"id": c.id, "name": c.name, "arguments": arguments})
            })
            .collect();
        assert_eq!(
            json!({"text": visible, "tool_calls": calls}),
            case["expect"],
            "{name}"
        );
    }
}
