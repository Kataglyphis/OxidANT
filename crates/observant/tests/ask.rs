//! `/ask` against the backends for real: the chain GenAI on the hub's tiny model, and an endpoint that plays back a
//! script of turns, tool calls included.

#[path = "../../text/tests/common/mod.rs"]
mod common;

use std::sync::Arc;

use kataglyphis_observant::ask::Assistant;
use kataglyphis_observant::config::Config;
use kataglyphis_observant::static_files::GzipCache;
use kataglyphis_observant::status::Status;
use kataglyphis_observant::web::{serve, Site};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};

async fn start(config: &Config) -> std::net::SocketAddr {
    let site = Site {
        web_root: None,
        signalling: ("127.0.0.1".into(), 9),
        status: Arc::new(Status::new("Cam", false, 4, 4)),
        gzip: GzipCache::default(),
        allowed_hosts: Vec::new(),
        max_viewers: 1,
        peers: Vec::new(),
        read_origins: Vec::new(),
        assistant: Assistant::from_config(config).map(Arc::new),
        devices: || &[],
    };
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(serve(listener, Arc::new(site), None));
    addr
}

async fn ask(addr: std::net::SocketAddr, question: &str) -> (String, serde_json::Value) {
    let body = serde_json::json!({ "question": question }).to_string();
    let request = format!(
        "POST /ask HTTP/1.1\r\nhost: cat.local\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    );
    let mut stream = TcpStream::connect(addr).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = Vec::new();
    stream.read_to_end(&mut response).await.unwrap();
    let reply = String::from_utf8_lossy(&response).into_owned();
    let text = &reply[reply.find("\r\n\r\n").unwrap() + 4..];
    let json = serde_json::from_str(text).unwrap_or(serde_json::Value::Null);
    (reply, json)
}

#[cfg(any(target_os = "linux", windows))]
#[tokio::test(flavor = "multi_thread")]
async fn the_chain_genai_answers_with_the_oracles_tokens_after_the_facts() {
    use kataglyphis_text::genai::GenaiGenerator;
    if !GenaiGenerator::library_available() && !common::genai_required() {
        eprintln!("SKIP: no chain GenAI loads here; CI sets KATAGLYPHIS_REQUIRE_GENAI=1");
        return;
    }
    let (prompt, continuation, ids) = common::tiny_fixture();
    let addr = start(&Config {
        llm_model_dir: Some(common::tiny_model_dir().to_path_buf()),
        llm_max_new_tokens: ids.len() as u32,
        ..Config::default()
    })
    .await;
    let (reply, json) = ask(addr, &prompt).await;
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert_eq!(json["answer"], continuation.as_str());
    assert_eq!(json["finish_reason"], "length");
    assert_eq!(
        (json["answered_by"].as_str(), json["steps"].as_u64()),
        (Some("local"), Some(1))
    );
    let dir_name = common::tiny_model_dir()
        .file_name()
        .unwrap()
        .to_string_lossy();
    assert_eq!(json["model"], dir_name.as_ref());
    // The template joins the contents, so each byte of the facts must have reached the model as a token.
    let facts = json["facts"].as_str().unwrap();
    let prompt_tokens = json["prompt_tokens"].as_u64().unwrap() as usize;
    assert!(prompt_tokens > facts.len() + prompt.len(), "{json}");
    let (_, again) = ask(addr, &prompt).await;
    assert_eq!(again["answer"], continuation.as_str());
}

#[cfg(any(target_os = "linux", windows))]
#[tokio::test(flavor = "multi_thread")]
async fn a_missing_model_directory_is_the_replys_error_and_the_service_lives() {
    use kataglyphis_text::genai::GenaiGenerator;
    if !GenaiGenerator::library_available() && !common::genai_required() {
        eprintln!("SKIP: no chain GenAI loads here; CI sets KATAGLYPHIS_REQUIRE_GENAI=1");
        return;
    }
    let addr = start(&Config {
        llm_model_dir: Some("/absent/model".into()),
        ..Config::default()
    })
    .await;
    let (reply, _) = ask(addr, "abc").await;
    // A model that cannot load is this service's fault, not a gateway's.
    assert!(reply.starts_with("HTTP/1.1 503"), "{reply}");
    assert!(reply.contains("could not be loaded"), "{reply}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_endpoint_receives_the_facts_and_the_question() {
    let server = common::FakeServer::answer(
        200,
        "text/event-stream",
        common::chat_stream(&["Once", "."], "stop", 30),
    );
    let addr = start(&Config {
        llm_base_url: Some(server.base_url.clone()),
        llm_model: Some("m".into()),
        ..Config::default()
    })
    .await;
    let (reply, json) = ask(addr, "How often?").await;
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert_eq!(json["answer"], "Once.");
    assert_eq!(json["finish_reason"], "stop");
    assert_eq!(json["prompt_tokens"], 30);
    let request = server.request();
    assert!(
        request.contains("No visits in the last 7 days."),
        "{request}"
    );
    assert!(request.contains("How often?"), "{request}");
}

/// `/ask` against an endpoint that streams `deltas` and then ends with `finish`.
async fn ask_endpoint(deltas: &[serde_json::Value], finish: &str) -> (String, serde_json::Value) {
    let server = common::FakeServer::answer(
        200,
        "text/event-stream",
        common::delta_stream(deltas, finish, 30),
    );
    let addr = start(&Config {
        llm_base_url: Some(server.base_url.clone()),
        llm_model: Some("m".into()),
        ..Config::default()
    })
    .await;
    ask(addr, "How often?").await
}

#[tokio::test(flavor = "multi_thread")]
async fn an_endpoint_that_only_thinks_is_a_502_that_names_thinking_in_each_dialect() {
    use serde_json::json;
    for deltas in [
        vec![
            json!({"reasoning_content": "Let me count"}),
            json!({"reasoning_content": " the visits"}),
        ],
        vec![json!({"content": "", "reasoning": "Let me count the visits"})],
        vec![
            json!({"content": "<think>Let me count"}),
            json!({"content": " the visits"}),
        ],
    ] {
        let (reply, _) = ask_endpoint(&deltas, "length").await;
        assert!(reply.starts_with("HTTP/1.1 502"), "{deltas:?}: {reply}");
        assert!(
            reply.contains("no answer (finish_reason length): it spent its budget thinking"),
            "{deltas:?}: {reply}"
        );
        assert!(reply.contains("llm_max_new_tokens"), "{deltas:?}: {reply}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_endpoint_that_thinks_first_gives_its_answer_without_the_thinking() {
    use serde_json::json;
    for (deltas, thinking_chars) in [
        (
            vec![
                json!({"reasoning_content": "One visit."}),
                json!({"content": "Once."}),
            ],
            10,
        ),
        (
            vec![
                json!({"content": "<think>One visit.</th"}),
                json!({"content": "ink>Once."}),
            ],
            25,
        ),
    ] {
        let (reply, json) = ask_endpoint(&deltas, "stop").await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{deltas:?}: {reply}");
        assert_eq!(json["answer"], "Once.", "{deltas:?}");
        assert_eq!(json["thinking_chars"], thinking_chars, "{deltas:?}");
    }
}

/// `llm_timeout_s` bounds a server that takes the question and never answers: a 504, long before the 120 s per read.
#[tokio::test(flavor = "multi_thread")]
async fn a_silent_endpoint_is_a_504_after_llm_timeout_s() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let held = std::thread::spawn(move || listener.accept().map(|(stream, _)| stream));
    let addr = start(&Config {
        llm_base_url: Some(format!("http://127.0.0.1:{port}")),
        llm_model: Some("m".into()),
        llm_timeout_s: 1,
        ..Config::default()
    })
    .await;
    let started = std::time::Instant::now();
    let (reply, _) = ask(addr, "How often?").await;
    assert!(reply.starts_with("HTTP/1.1 504"), "{reply}");
    assert!(
        started.elapsed() < std::time::Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    drop(held.join());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unreachable_endpoint_is_the_replys_error() {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let addr = start(&Config {
        llm_base_url: Some(format!("http://127.0.0.1:{port}")),
        llm_model: Some("m".into()),
        ..Config::default()
    })
    .await;
    let (reply, _) = ask(addr, "How often?").await;
    assert!(reply.starts_with("HTTP/1.1 502"), "{reply}");
    assert!(reply.contains("unreachable"), "{reply}");
}

/// One endpoint turn that calls `calls` (name, arguments) instead of answering.
fn calling_turn(calls: &[(&str, &str)]) -> String {
    let deltas: Vec<serde_json::Value> = calls
        .iter()
        .enumerate()
        .map(|(i, (name, arguments))| {
            serde_json::json!({"tool_calls": [{"index": i, "id": format!("call{i}"), "type": "function",
                "function": {"name": name, "arguments": arguments}}]})
        })
        .collect();
    common::delta_stream(&deltas, "tool_calls", 40)
}

fn sse(body: String) -> (u16, String, String) {
    (200, "text/event-stream".into(), body)
}

/// The JSON a request carried.
fn body_of(request: &str) -> serde_json::Value {
    serde_json::from_str(&request[request.find("\r\n\r\n").unwrap() + 4..]).unwrap()
}

/// A model server reuses what it read up to the first change: the tools and the system text stay the same.
#[tokio::test(flavor = "multi_thread")]
async fn two_questions_share_all_that_stands_before_the_question() {
    let answer = || sse(common::chat_stream(&["Once."], "stop", 30));
    let server = common::FakeServer::script(vec![answer(), answer()]);
    let addr = start(&Config {
        llm_base_url: Some(server.base_url.clone()),
        llm_model: Some("m".into()),
        ..Config::default()
    })
    .await;
    let mut sent = Vec::new();
    for question in ["How often?", "And today?"] {
        let (reply, _) = ask(addr, question).await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        let body = body_of(&server.request());
        let last = body["messages"][1]["content"].as_str().unwrap().to_owned();
        assert!(
            last.starts_with("Now ") && last.ends_with(&format!("\n\n{question}")),
            "{last}"
        );
        sent.push(body);
    }
    assert_eq!(sent[0]["messages"][0], sent[1]["messages"][0]);
    assert_eq!(sent[0]["tools"], sent[1]["tools"]);
    let system = sent[0]["messages"][0]["content"].as_str().unwrap();
    assert!(!system.contains("In view now"), "{system}");
}

/// The owner's done-when for TP-W6.8, on a scripted endpoint: a question that needs two tool calls.
#[tokio::test(flavor = "multi_thread")]
async fn an_endpoint_answers_after_two_read_tools_and_the_reply_names_it() {
    let server = common::FakeServer::script(vec![
        sse(calling_turn(&[
            ("visits", r#"{"days":3}"#),
            ("day_summary", "{}"),
        ])),
        sse(common::chat_stream(
            &["No visits", " this week."],
            "stop",
            90,
        )),
    ]);
    let addr = start(&Config {
        llm_base_url: Some(server.base_url.clone()),
        llm_model: Some("m".into()),
        ..Config::default()
    })
    .await;
    let (reply, json) = ask(addr, "How often this week, and today?").await;
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert_eq!(json["answer"], "No visits this week.");
    assert_eq!(
        (json["answered_by"].as_str(), json["model"].as_str()),
        (Some("endpoint"), Some("m"))
    );
    assert_eq!(
        (json["steps"].as_u64(), json["finish_reason"].as_str()),
        (Some(2), Some("stop"))
    );
    let calls = json["tool_calls"].as_array().unwrap();
    let ran: Vec<(&str, bool)> = calls
        .iter()
        .map(|c| (c["name"].as_str().unwrap(), c["ok"].as_bool().unwrap()))
        .collect();
    assert_eq!(ran, [("visits", true), ("day_summary", true)], "{json}");
    assert_eq!(calls[0]["arguments"]["days"], 3);
    let first = server.request();
    for tool in [
        "camera_status",
        "visits",
        "day_summary",
        "detection_history",
    ] {
        assert!(
            first.contains(&format!("\"name\":\"{tool}\"")),
            "{tool}: {first}"
        );
    }
    // The second turn carries both answers, the visits' own window among them.
    let body = body_of(&server.request());
    let answers: Vec<&serde_json::Value> = body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["role"] == "tool")
        .collect();
    assert_eq!(answers.len(), 2, "{body}");
    assert_eq!(answers[0]["tool_call_id"], "call0");
    let visits: serde_json::Value =
        serde_json::from_str(answers[0]["content"].as_str().unwrap()).unwrap();
    assert_eq!(
        (visits["days"].as_u64(), visits["count"].as_u64()),
        (Some(3), Some(0))
    );
    assert_eq!(visits["older_visits"], 0, "{visits}");
    assert!(visits["first_day"].is_string(), "{visits}");
    let day: serde_json::Value =
        serde_json::from_str(answers[1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(day["visits"], 0, "{day}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_local_model_that_does_not_load_leaves_the_question_to_the_endpoint() {
    let server = common::FakeServer::script(vec![sse(common::chat_stream(&["Once."], "stop", 30))]);
    let addr = start(&Config {
        llm_model_dir: Some("/absent/model".into()),
        llm_base_url: Some(server.base_url.clone()),
        llm_model: Some("m".into()),
        ..Config::default()
    })
    .await;
    let (reply, json) = ask(addr, "How often?").await;
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert_eq!(
        (json["answer"].as_str(), json["answered_by"].as_str()),
        (Some("Once."), Some("endpoint"))
    );
    assert!(server.request().contains("How often?"));
}

/// Qwen3-0.6B answers at the default `llm_max_new_tokens`, since `/ask` switches its thinking off (owner 2026-12-02).
#[cfg(any(target_os = "linux", windows))]
#[cfg_attr(
    target_arch = "riscv64",
    ignore = "Qwen3-0.6B under QEMU on scalar MLAS"
)]
#[tokio::test(flavor = "multi_thread")]
async fn qwen3_answers_at_the_default_budget() {
    use kataglyphis_text::genai::GenaiGenerator;
    if !GenaiGenerator::library_available() && !common::genai_required() {
        eprintln!("SKIP: no chain GenAI loads here; CI sets KATAGLYPHIS_REQUIRE_GENAI=1");
        return;
    }
    let Some(dir) = common::llm_model("qwen3_0_6b-cpu") else {
        return;
    };
    let config = Config {
        llm_model_dir: Some(dir),
        ..Config::default()
    };
    assert_eq!(config.llm_max_new_tokens, 128);
    let addr = start(&config).await;
    let (reply, json) = ask(addr, "Is the camera working, and what does it watch for?").await;
    eprintln!("{json}");
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
    assert_eq!(json["thinking_chars"], 0, "{json}");
    assert_eq!(json["answered_by"], "local");
    assert!(
        !json["answer"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .is_empty(),
        "{json}"
    );
}
