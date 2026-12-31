//! An OpenAI-compatible server, by URL or by name through the hub's `linux/llm-stack/backends.json`.

use std::fmt;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

use crate::answer::Answer;
use crate::tools::{check_named_results, ToolCallDeltas};
use crate::{
    check_request, decode_rate, messages_json, unit_length, CancelToken, ChatMessage, FinishReason,
    GenerationOptions, GenerationResult, TextBackend, TextError, STREAM_LINE_LIMIT,
};

/// Error bodies are cut here, so a server's HTML page cannot flood a message.
const ERROR_BODY_LIMIT: usize = 2000;

/// How often a generation that waits for the server looks at its cancel token.
const CANCEL_POLL: Duration = Duration::from_millis(20);

/// Lines the reader may hold ahead of a slow callback.
const LINES_AHEAD: usize = 64;

type StreamLine = Result<Option<String>, TextError>;

#[derive(Clone, PartialEq)]
pub struct Endpoint {
    /// Without `/v1`, as `backends.json` spells it.
    pub base_url: String,
    pub model: Option<String>,
    pub api_key: Option<String>,
    pub headers: Vec<(String, String)>,
    /// Body keys the caller's own keys override.
    pub request_extra: Map<String, Value>,
    /// The cap on one whole request, the stream included.
    pub timeout: Duration,
    /// How long the connection may take to open.
    pub connect_timeout: Duration,
    /// How long one read may wait, the response head included: a server silent this long is gone.
    pub read_timeout: Duration,
    /// For private text: takes no proxy from the environment and follows no redirect, so nothing leaves for elsewhere.
    pub local_only: bool,
}

impl fmt::Debug for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Destructured so a new field cannot be printed, or skipped, without a decision here.
        let Self {
            base_url,
            model,
            api_key,
            headers,
            request_extra,
            timeout,
            connect_timeout,
            read_timeout,
            local_only,
        } = self;
        f.debug_struct("Endpoint")
            .field("base_url", base_url)
            .field("model", model)
            .field("api_key", &api_key.as_ref().map(|_| "<redacted>"))
            .field("headers", headers)
            .field("request_extra", request_extra)
            .field("timeout", timeout)
            .field("connect_timeout", connect_timeout)
            .field("read_timeout", read_timeout)
            .field("local_only", local_only)
            .finish()
    }
}

impl Endpoint {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            model: None,
            api_key: None,
            headers: Vec::new(),
            request_extra: Map::new(),
            timeout: Duration::from_secs(300),
            connect_timeout: Duration::from_secs(5),
            // Generous: a small server can think long over a big prompt before its first byte.
            read_timeout: Duration::from_secs(120),
            local_only: false,
        }
    }

    /// The entry `name` of a `backends.json` text, or its `default`; the key comes from the variable it names.
    pub fn from_registry(registry: &str, name: Option<&str>) -> Result<Self, TextError> {
        let invalid = |d: String| TextError::InvalidOptions(format!("backends.json: {d}"));
        let root: Value = serde_json::from_str(registry).map_err(|e| invalid(e.to_string()))?;
        let name = match name {
            Some(n) => n.to_string(),
            None => root["default"]
                .as_str()
                .ok_or_else(|| invalid("no default backend".into()))?
                .to_string(),
        };
        let entry = root["backends"]
            .get(&name)
            .ok_or_else(|| invalid(format!("no backend named '{name}'")))?;
        let base_url = entry["base_url"]
            .as_str()
            .ok_or_else(|| invalid(format!("'{name}' has no base_url")))?;
        let mut endpoint = Self::new(base_url);
        endpoint.model = entry["model"].as_str().map(str::to_string);
        if let Some(var) = entry["api_key_env"].as_str() {
            let key = std::env::var(var).ok().filter(|k| !k.is_empty());
            endpoint.api_key =
                Some(key.ok_or_else(|| invalid(format!("'{name}' needs its key in ${var}")))?);
        }
        if let Some(headers) = entry["headers"].as_object() {
            endpoint.headers = headers
                .iter()
                .filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string())))
                .collect();
        }
        if let Some(extra) = entry["request_extra"].as_object() {
            endpoint.request_extra = extra.clone();
        }
        Ok(endpoint)
    }

    /// The lines of a streamed chat, read on a thread of their own: a read cannot be interrupted, so a cancel
    /// during a server's silence would wait for its next line. The thread ends at that line, or at the timeout.
    fn stream_lines(&self, body: Value) -> Result<mpsc::Receiver<StreamLine>, TextError> {
        let (lines, incoming) = mpsc::sync_channel::<StreamLine>(LINES_AHEAD);
        let endpoint = self.clone();
        std::thread::Builder::new()
            .name("text-endpoint".into())
            .spawn(move || {
                let response = match endpoint.post("/v1/chat/completions", &body) {
                    Ok(response) => response,
                    Err(e) => {
                        let _ = lines.send(Err(e));
                        return;
                    }
                };
                let mut reader = BufReader::new(response.into_body().into_reader());
                loop {
                    let line = read_stream_line(&mut reader);
                    let last = !matches!(line, Ok(Some(_)));
                    if lines.send(line).is_err() || last {
                        return;
                    }
                }
            })
            .map_err(|e| TextError::GenerationFailed(format!("no thread for the stream: {e}")))?;
        Ok(incoming)
    }

    fn post(
        &self,
        path: &str,
        body: &Value,
    ) -> Result<ureq::http::Response<ureq::Body>, TextError> {
        let url = format!("{}{path}", self.base_url);
        let request = self
            .prepared(ureq::post(&url))
            .header("Content-Type", "application/json");
        self.checked(&url, request.send(body.to_string()))
    }

    fn get(&self, path: &str) -> Result<ureq::http::Response<ureq::Body>, TextError> {
        let url = format!("{}{path}", self.base_url);
        self.checked(&url, self.prepared(ureq::get(&url)).call())
    }

    /// A request with this endpoint's limits, headers and key.
    fn prepared<B>(&self, request: ureq::RequestBuilder<B>) -> ureq::RequestBuilder<B> {
        let mut config = request
            .config()
            .timeout_global(Some(self.timeout))
            .timeout_connect(Some(self.connect_timeout))
            .timeout_per_read(Some(self.read_timeout))
            .http_status_as_error(false);
        if self.local_only {
            config = config
                .proxy(None)
                .max_redirects(0)
                .max_redirects_will_error(false);
        }
        let mut request = config.build();
        for (name, value) in &self.headers {
            request = request.header(name, value);
        }
        if let Some(key) = &self.api_key {
            request = request.header("Authorization", format!("Bearer {key}"));
        }
        request
    }

    /// The response, or the error that its status or the way to it means.
    fn checked(
        &self,
        url: &str,
        response: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<ureq::http::Response<ureq::Body>, TextError> {
        let mut response = response.map_err(|e| match e {
            ureq::Error::Timeout(_) => TextError::EndpointTimedOut(format!("{url}: {e}")),
            e => TextError::EndpointUnreachable(format!("{url}: {e}")),
        })?;
        let status = response.status().as_u16();
        if status >= 400 || (self.local_only && status >= 300) {
            // Bytes first: read_to_string keeps nothing of a body cut inside a character or sent in another charset.
            let mut bytes = Vec::new();
            let _ = response
                .body_mut()
                .as_reader()
                .take(ERROR_BODY_LIMIT as u64)
                .read_to_end(&mut bytes);
            let text = String::from_utf8_lossy(&bytes).into_owned();
            return Err(if says_too_long(status, &text) {
                TextError::ContextLengthExceeded(text)
            } else {
                TextError::EndpointStatus(status, text)
            });
        }
        Ok(response)
    }

    /// Where an Ollama server passes this model's requests on, which its address on this computer does not show.
    /// `None` for a model it runs itself and for every other server.
    pub fn passes_on_to(&self) -> Result<Option<String>, TextError> {
        let model = self.model()?;
        // Ollama runs such a name in its cloud even before it was ever pulled.
        if model.ends_with(":cloud") || model.ends_with("-cloud") {
            return Ok(Some("Ollama's cloud".into()));
        }
        let text = match self.post("/api/show", &json!({ "model": model })) {
            // An answer that breaks off may have named the host in the part that is missing.
            Ok(mut response) => response
                .body_mut()
                .read_to_string()
                .map_err(|e| broke("the model's description", &e.into_io()))?,
            // Another server does not know the address.
            Err(TextError::EndpointStatus(..=499, _)) => return Ok(None),
            Err(e) => return Err(e),
        };
        let shown: Value = serde_json::from_str(&text).unwrap_or_default();
        let named = |key: &str| shown[key].as_str().filter(|v| !v.is_empty());
        Ok(named("remote_host")
            .or(named("remote_model"))
            .map(str::to_string))
    }

    /// The digest an Ollama server lists for this model, another one after every update of it. `None` from every other server.
    pub fn digest(&self) -> Result<Option<String>, TextError> {
        let model = self.model()?;
        let mut response = match self.get("/api/tags") {
            Ok(response) => response,
            Err(TextError::EndpointStatus(..=499, _)) => return Ok(None),
            Err(e) => return Err(e),
        };
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| broke("the list of models", &e.into_io()))?;
        let listed: Value = serde_json::from_str(&text).unwrap_or_default();
        // The list spells out the tag that a name may leave out.
        let latest = format!("{model}:latest");
        let models = listed["models"].as_array().into_iter().flatten();
        let mut same = models.filter(|listed| {
            let name = listed["name"].as_str();
            name == Some(model) || name == Some(&latest)
        });
        Ok(same
            .next()
            .and_then(|model| model["digest"].as_str())
            .map(str::to_string))
    }

    fn model(&self) -> Result<&str, TextError> {
        self.model.as_deref().ok_or_else(|| {
            TextError::InvalidOptions("no model: name one, or give the backend a model".into())
        })
    }

    /// The chat request, the backend's `request_extra` first so the caller's own keys win.
    pub fn chat_body(
        &self,
        messages: &[ChatMessage],
        options: &GenerationOptions,
    ) -> Result<Value, TextError> {
        check_request(messages, options)?;
        check_named_results(messages)?;
        let mut body = self.request_extra.clone();
        body.insert("model".into(), json!(self.model()?));
        body.insert("messages".into(), messages_json(messages));
        body.insert("max_tokens".into(), json!(options.max_new_tokens));
        body.insert("temperature".into(), json!(options.temperature));
        body.insert("stream".into(), json!(true));
        body.insert("stream_options".into(), json!({ "include_usage": true }));
        if options.temperature > 0.0 {
            // Only what the caller moved: a strict server refuses a knob it does not know, and the web client sends the same.
            let defaults = GenerationOptions::default();
            if (options.top_p - defaults.top_p).abs() > f64::EPSILON {
                body.insert("top_p".into(), json!(options.top_p));
            }
            if options.top_k != defaults.top_k {
                body.insert("top_k".into(), json!(options.top_k));
            }
        }
        if let Some(seed) = options.seed {
            body.insert("seed".into(), json!(seed));
        }
        if !options.stop.is_empty() {
            body.insert("stop".into(), json!(options.stop));
        }
        if let Some(schema) = options.schema_value() {
            body.insert("response_format".into(), response_format(schema));
        }
        // No tools sends neither key: a server without tool support refuses one it does not know.
        if !options.tools.is_empty() {
            let tools: Vec<Value> = options.tools.iter().map(|t| t.to_openai()).collect();
            body.insert("tools".into(), tools.into());
            body.insert("tool_choice".into(), options.tool_choice.to_openai());
        }
        Ok(Value::Object(body))
    }

    /// One L2-normalised vector per text, in the order given.
    pub fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, TextError> {
        if texts.is_empty() {
            return Err(TextError::InvalidOptions("no texts".into()));
        }
        let mut response = self.post(
            "/v1/embeddings",
            &json!({ "model": self.model()?, "input": texts }),
        )?;
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| broke("the embeddings answer", &e.into_io()))?;
        let answer: Value = serde_json::from_str(&text)
            .map_err(|e| TextError::GenerationFailed(format!("the embeddings answer: {e}")))?;
        parse_embeddings(&answer, texts.len())
    }
}

/// The refusals of a prompt past the context: OpenAI's and GenieX's word, then llama-server's.
fn says_too_long(status: u16, body: &str) -> bool {
    status == 400
        && (body.contains("context_length_exceeded") || body.contains("exceed_context_size_error"))
}

/// OpenAI's structured output: the answer must match `schema`.
fn response_format(schema: Value) -> Value {
    json!({
        "type": "json_schema",
        "json_schema": { "name": "response", "schema": schema, "strict": true },
    })
}

/// Where an endpoint comes from, in the hub tools' order: a URL, `LLM_BASE_URL` or `OLLAMA_BASE_URL`, a named
/// backend, the registry's default. The registry is `registry` or `LLM_BACKENDS`.
#[derive(Debug, Default, Clone)]
pub struct EndpointChoice {
    pub base_url: Option<String>,
    pub backend: Option<String>,
    pub registry: Option<PathBuf>,
    /// Overrides the backend's own model.
    pub model: Option<String>,
}

impl EndpointChoice {
    pub fn resolve(&self) -> Result<Endpoint, TextError> {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
        let env_url = var("LLM_BASE_URL").or_else(|| var("OLLAMA_BASE_URL"));
        self.resolve_with(env_url, var("LLM_BACKENDS").map(PathBuf::from))
    }

    /// [`Self::resolve`] with the environment passed in.
    pub fn resolve_with(
        &self,
        env_url: Option<String>,
        env_registry: Option<PathBuf>,
    ) -> Result<Endpoint, TextError> {
        let mut endpoint = match self.base_url.clone().or(env_url) {
            Some(url) => Endpoint::new(url),
            None => {
                let path = self.registry.clone().or(env_registry).ok_or_else(|| {
                    TextError::InvalidOptions(
                        "no endpoint: give a URL, set LLM_BASE_URL, or name a backends.json through LLM_BACKENDS".into(),
                    )
                })?;
                let registry = std::fs::read_to_string(&path)
                    .map_err(|e| TextError::InvalidOptions(format!("{}: {e}", path.display())))?;
                Endpoint::from_registry(&registry, self.backend.as_deref())?
            }
        };
        if self.model.is_some() {
            endpoint.model.clone_from(&self.model);
        }
        Ok(endpoint)
    }
}

/// A read that failed: a ureq timeout under the io error is a server that went quiet, anything else a broken line.
fn broke(what: &str, e: &std::io::Error) -> TextError {
    let late = e.kind() == std::io::ErrorKind::TimedOut
        || e.get_ref()
            .and_then(|inner| inner.downcast_ref::<ureq::Error>())
            .is_some_and(|inner| matches!(inner, ureq::Error::Timeout(_)));
    if late {
        TextError::EndpointTimedOut(format!("{what} stalled: {e}"))
    } else {
        TextError::EndpointUnreachable(format!("{what} broke: {e}"))
    }
}

/// The next streamed line without its `\n` or `\r\n`, `None` at the end; reads at most [`STREAM_LINE_LIMIT`] + 2 bytes.
pub fn read_stream_line(reader: &mut impl BufRead) -> Result<Option<String>, TextError> {
    let mut buffer = Vec::new();
    let read = reader
        .take(STREAM_LINE_LIMIT as u64 + 2)
        .read_until(b'\n', &mut buffer)
        .map_err(|e| broke("the stream", &e))?;
    if read == 0 {
        return Ok(None);
    }
    if buffer.last() == Some(&b'\n') {
        buffer.pop();
        if buffer.last() == Some(&b'\r') {
            buffer.pop();
        }
    }
    if buffer.len() > STREAM_LINE_LIMIT {
        return Err(TextError::StreamLineTooLong(STREAM_LINE_LIMIT));
    }
    String::from_utf8(buffer)
        .map(Some)
        .map_err(|e| TextError::EndpointUnreachable(format!("the stream broke: {e}")))
}

/// What one server-sent line of a streamed chat carries.
#[derive(Debug, Clone, PartialEq)]
pub enum StreamEvent {
    Text(String),
    /// `raw` is the server's `finish_reason` as sent (owner D8); `reason` reads `length` and `tool_calls` as
    /// theirs, any other as Stop.
    Finish {
        reason: FinishReason,
        raw: String,
    },
    Usage {
        prompt: usize,
        completion: usize,
    },
    Done,
    /// A thinking model's reasoning, which the server sends apart from the answer text.
    Thinking(String),
    /// A piece of call `index`: its id and name once, its arguments in order (hub CON308).
    ToolCall {
        index: u64,
        id: Option<String>,
        name: Option<String>,
        arguments: String,
    },
}

/// A delta's thinking: llama-server and vLLM name it `reasoning_content`, Ollama `reasoning`.
fn delta_thinking(delta: &Value) -> Option<&str> {
    ["reasoning_content", "reasoning"]
        .iter()
        .filter_map(|key| delta[*key].as_str())
        .find(|thinking| !thinking.is_empty())
}

/// An error's words: the error or its `message` when either is a non-empty string, else its JSON (owner D8).
fn error_text(error: &Value) -> String {
    error
        .as_str()
        .or_else(|| error["message"].as_str())
        .filter(|message| !message.is_empty())
        .map_or_else(|| error.to_string(), str::to_string)
}

/// A usage count: a whole, non-negative number, 7.0 among them; anything else is missing (owner D8).
fn token_count(value: &Value) -> Option<usize> {
    if let Some(count) = value.as_u64() {
        return usize::try_from(count).ok();
    }
    // A float cast saturates, and NaN never passes the filter.
    value
        .as_f64()
        .filter(|c| *c >= 0.0 && c.fract() == 0.0)
        .map(|c| c as usize)
}

/// The events of one `data:` line; other lines, keep-alives and empty deltas carry none.
pub fn parse_stream_line(line: &str) -> Result<Vec<StreamEvent>, TextError> {
    // Some servers end a stream with a bare `error:` line; read as nothing, the reply looked merely cut (owner, CON237).
    if let Some(message) = line.strip_prefix("error:") {
        return Err(TextError::GenerationFailed(message.trim().to_string()));
    }
    let Some(data) = line.strip_prefix("data:").map(str::trim) else {
        return Ok(Vec::new());
    };
    if data == "[DONE]" {
        return Ok(vec![StreamEvent::Done]);
    }
    let chunk: Value = serde_json::from_str(data).map_err(|e| {
        TextError::GenerationFailed(format!("an unreadable stream chunk ({e}): {data}"))
    })?;
    // Skipped, a chunk that is no object hid whatever it meant (owner D8, ANTfrastructure CON288).
    if !chunk.is_object() {
        return Err(TextError::GenerationFailed(format!(
            "a stream chunk that is not an object: {data}"
        )));
    }
    // OpenAI nests the message, Ollama sends it as the error itself; false, "" and {} fail too (owner D8).
    let error = &chunk["error"];
    if !error.is_null() {
        return Err(TextError::GenerationFailed(error_text(error)));
    }
    let mut events = Vec::new();
    if let Some(choice) = chunk["choices"].get(0) {
        if let Some(thinking) = delta_thinking(&choice["delta"]) {
            events.push(StreamEvent::Thinking(thinking.to_string()));
        }
        if let Some(text) = choice["delta"]["content"]
            .as_str()
            .filter(|t| !t.is_empty())
        {
            events.push(StreamEvent::Text(text.to_string()));
        }
        events.extend(tool_call_deltas(&choice["delta"]));
        if let Some(raw) = choice["finish_reason"].as_str() {
            let reason = match raw {
                "length" => FinishReason::Length,
                "tool_calls" => FinishReason::ToolCalls,
                _ => FinishReason::Stop,
            };
            events.push(StreamEvent::Finish {
                reason,
                raw: raw.to_string(),
            });
        }
    }
    // Both counts or none: a server's usage with one count missing is no usage (owner D8).
    let usage = &chunk["usage"];
    if let (Some(prompt), Some(completion)) = (
        token_count(&usage["prompt_tokens"]),
        token_count(&usage["completion_tokens"]),
    ) {
        events.push(StreamEvent::Usage { prompt, completion });
    }
    Ok(events)
}

/// The call pieces of one delta; a server that sends a whole call in one delta (the GenieX shim) sends one piece.
fn tool_call_deltas(delta: &Value) -> Vec<StreamEvent> {
    let text = |v: &Value| v.as_str().map(str::to_string);
    delta["tool_calls"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(position, part)| StreamEvent::ToolCall {
            index: part["index"].as_u64().unwrap_or(position as u64),
            id: text(&part["id"]),
            name: text(&part["function"]["name"]),
            arguments: part["function"]["arguments"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        })
        .collect()
}

/// The vectors of an `/v1/embeddings` answer, by index, each scaled to unit length.
pub fn parse_embeddings(answer: &Value, expected: usize) -> Result<Vec<Vec<f32>>, TextError> {
    let bad = |d: &str| TextError::GenerationFailed(format!("the embeddings answer {d}"));
    let data = answer["data"]
        .as_array()
        .ok_or_else(|| bad("has no data"))?;
    if data.len() != expected {
        return Err(bad(&format!(
            "holds {} vectors for {expected} texts",
            data.len()
        )));
    }
    let mut vectors = vec![Vec::new(); expected];
    for (position, item) in data.iter().enumerate() {
        let index = item["index"].as_u64().map_or(position, |i| i as usize);
        let values = item["embedding"]
            .as_array()
            .ok_or_else(|| bad("has an item without an embedding"))?;
        let vector: Vec<f32> = values
            .iter()
            .filter_map(Value::as_f64)
            .map(|v| v as f32)
            .collect();
        let unit = (vector.len() == values.len())
            .then(|| unit_length(vector))
            .flatten()
            .ok_or_else(|| bad("has a vector that is not a nonzero list of numbers"))?;
        let slot = vectors
            .get_mut(index)
            .ok_or_else(|| bad("has an index out of range"))?;
        *slot = unit;
    }
    if vectors.iter().any(Vec::is_empty) {
        return Err(bad("repeats an index"));
    }
    Ok(vectors)
}

/// The result a stream fills in; one that ends without a finish reason is refused.
fn unread() -> GenerationResult {
    GenerationResult {
        text: String::new(),
        tokens: Vec::new(),
        finish_reason: FinishReason::Length,
        prompt_tokens: 0,
        completion_tokens: 0,
        time_to_first_token_ms: 0.0,
        decode_tokens_per_second: 0.0,
        thinking_chars: 0,
        thinking: String::new(),
        tool_calls: Vec::new(),
        server_reason: None,
    }
}

impl TextBackend for Endpoint {
    fn generate(
        &mut self,
        messages: &[ChatMessage],
        options: &GenerationOptions,
        cancel: &CancelToken,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<GenerationResult, TextError> {
        check_request(messages, options)?;
        cancel.reset();
        let deadline = time_budget_end(options);
        let body = self.chat_body(messages, options)?;
        let start = Instant::now();
        let incoming = self.stream_lines(body)?;
        let mut result = unread();
        // The server ends the reply at a stop string itself, so none is looked for here.
        let mut answer = Answer::new(&[]);
        let mut calls = ToolCallDeltas::default();
        let (mut pieces, mut first, mut finished, mut usage) = (0usize, start, false, None);
        'read: loop {
            let line = incoming.recv_timeout(CANCEL_POLL);
            if let Some(reason) = cut_short(cancel, deadline) {
                if reason == FinishReason::Cancelled || !finished {
                    result.finish_reason = reason;
                }
                finished |= reason == FinishReason::Length;
                break;
            }
            let line = match line {
                Ok(line) => line?,
                Err(RecvTimeoutError::Timeout) => continue,
                // The reader sends an end or an error before it leaves, so this is a panic there.
                Err(RecvTimeoutError::Disconnected) => None,
            };
            let Some(line) = line else { break };
            for event in parse_stream_line(&line)? {
                // Thinking is a piece too: the first one ends the wait for the first token.
                if matches!(event, StreamEvent::Text(_) | StreamEvent::Thinking(_)) {
                    pieces += 1;
                    if pieces == 1 {
                        first = Instant::now();
                        result.time_to_first_token_ms =
                            first.duration_since(start).as_secs_f64() * 1000.0;
                    }
                }
                match event {
                    StreamEvent::Text(text) => {
                        answer.push(&text, on_text);
                    }
                    StreamEvent::Thinking(thinking) => answer.push_thinking(&thinking),
                    StreamEvent::Finish { reason, raw } => {
                        result.finish_reason = reason;
                        result.server_reason = reason.own_word(&raw);
                        finished = true;
                    }
                    StreamEvent::Usage { prompt, completion } => usage = Some((prompt, completion)),
                    StreamEvent::ToolCall {
                        index,
                        id,
                        name,
                        arguments,
                    } => calls.push(index, id.as_deref(), name.as_deref(), &arguments),
                    // Nothing after [DONE] is read (owner D8): a late line cannot fail a finished reply.
                    StreamEvent::Done => break 'read,
                }
            }
        }
        if !finished && result.finish_reason != FinishReason::Cancelled {
            return Err(TextError::GenerationFailed(
                "the stream ended without a finish reason".into(),
            ));
        }
        answer.finish(on_text, &mut result);
        result.tool_calls = calls.finish()?;
        // A server without usage reports leaves the piece count, which undercounts merged tokens.
        let (prompt, completion) = usage.unwrap_or((0, pieces));
        result.prompt_tokens = prompt;
        result.completion_tokens = completion;
        result.decode_tokens_per_second = decode_rate(completion, first.elapsed().as_secs_f64());
        Ok(result)
    }
}

/// When the options' `max_millis`, counted from now, runs out.
fn time_budget_end(options: &GenerationOptions) -> Option<Instant> {
    options
        .max_millis
        .map(|millis| Instant::now() + Duration::from_millis(millis))
}

/// Why a stream ends before its next line: a cancel, or the time budget, which ends it as length. Checked each poll,
/// so a silent server cannot hold the run past its time.
fn cut_short(cancel: &CancelToken, deadline: Option<Instant>) -> Option<FinishReason> {
    if cancel.is_cancelled() {
        return Some(FinishReason::Cancelled);
    }
    deadline
        .is_some_and(|d| Instant::now() >= d)
        .then_some(FinishReason::Length)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGISTRY: &str = r#"{"default": "local", "backends": {
        "local": {"base_url": "http://127.0.0.1:11434/", "note": "x"},
        "paid": {"base_url": "https://api.example", "model": "m", "api_key_env": "OXIDANT_TEXT_TEST_KEY_UNSET",
                 "headers": {"X-Lane": "a"}, "request_extra": {"num_ctx": 4096, "max_tokens": 1}}}}"#;

    #[test]
    fn the_default_backend_is_taken_without_a_name_and_its_slash_dropped() {
        let endpoint = Endpoint::from_registry(REGISTRY, None).unwrap();
        assert_eq!(endpoint.base_url, "http://127.0.0.1:11434");
        assert_eq!(endpoint.model, None);
    }

    #[test]
    fn a_backend_whose_key_variable_is_empty_is_refused_by_name() {
        let refused = Endpoint::from_registry(REGISTRY, Some("paid")).unwrap_err();
        assert!(
            refused.to_string().contains("$OXIDANT_TEXT_TEST_KEY_UNSET"),
            "{refused}"
        );
        assert!(Endpoint::from_registry(REGISTRY, Some("absent"))
            .unwrap_err()
            .to_string()
            .contains("'absent'"));
        assert!(Endpoint::from_registry("{", None).is_err());
    }

    #[test]
    fn the_callers_keys_win_over_request_extra() {
        let mut endpoint = Endpoint::new("http://x");
        endpoint.model = Some("m".into());
        endpoint.request_extra =
            serde_json::from_str(r#"{"num_ctx": 4096, "max_tokens": 1}"#).unwrap();
        let body = endpoint
            .chat_body(&[ChatMessage::user("hi")], &GenerationOptions::default())
            .unwrap();
        assert_eq!(body["max_tokens"], 128);
        assert_eq!(body["num_ctx"], 4096);
        assert_eq!(body["stream"], true);
        assert!(
            body.get("top_k").is_none(),
            "greedy sends no sampling knobs"
        );
        let sampled = GenerationOptions {
            temperature: 0.7,
            ..GenerationOptions::default()
        };
        let untouched = endpoint
            .chat_body(&[ChatMessage::user("hi")], &sampled)
            .unwrap();
        assert!(
            untouched.get("top_k").is_none() && untouched.get("top_p").is_none(),
            "knobs left at their defaults are the server's to choose"
        );
        let moved = |options: GenerationOptions| {
            endpoint
                .chat_body(&[ChatMessage::user("hi")], &options)
                .unwrap()
        };
        let narrower = moved(GenerationOptions {
            top_k: 40,
            ..sampled.clone()
        });
        assert_eq!(narrower["top_k"], 40);
        assert!(narrower.get("top_p").is_none());
        let nucleus = moved(GenerationOptions {
            top_p: 0.9,
            ..sampled.clone()
        });
        assert_eq!(nucleus["top_p"], 0.9);
        assert!(nucleus.get("top_k").is_none());
        // Greedy sends neither, moved or not.
        let greedy = moved(GenerationOptions {
            top_k: 40,
            top_p: 0.9,
            ..GenerationOptions::default()
        });
        assert!(greedy.get("top_k").is_none() && greedy.get("top_p").is_none());
        endpoint.model = None;
        assert!(matches!(
            endpoint.chat_body(&[ChatMessage::user("hi")], &sampled),
            Err(TextError::InvalidOptions(_))
        ));
    }

    #[test]
    fn a_url_beats_the_environment_which_beats_a_named_backend() {
        let dir =
            std::env::temp_dir().join(format!("oxidant-endpoint-choice-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let registry = dir.join("backends.json");
        std::fs::write(&registry, REGISTRY).unwrap();
        let named = EndpointChoice {
            backend: Some("local".into()),
            model: Some("chosen".into()),
            ..EndpointChoice::default()
        };
        let from_registry = named.resolve_with(None, Some(registry.clone())).unwrap();
        assert_eq!(
            (
                from_registry.base_url.as_str(),
                from_registry.model.as_deref()
            ),
            ("http://127.0.0.1:11434", Some("chosen"))
        );
        let from_env = named
            .resolve_with(Some("http://env".into()), Some(registry.clone()))
            .unwrap();
        assert_eq!(from_env.base_url, "http://env");
        let explicit = EndpointChoice {
            base_url: Some("http://flag/".into()),
            ..named.clone()
        };
        assert_eq!(
            explicit
                .resolve_with(Some("http://env".into()), None)
                .unwrap()
                .base_url,
            "http://flag"
        );
        let nothing = EndpointChoice::default()
            .resolve_with(None, None)
            .unwrap_err();
        assert!(nothing.to_string().contains("no endpoint"), "{nothing}");
        let missing = EndpointChoice::default()
            .resolve_with(None, Some(dir.join("absent.json")))
            .unwrap_err();
        assert!(missing.to_string().contains("absent.json"), "{missing}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn stream_lines_become_events() {
        let text = r#"data: {"choices":[{"delta":{"content":"Pa"},"finish_reason":null}]}"#;
        assert_eq!(
            parse_stream_line(text).unwrap(),
            vec![StreamEvent::Text("Pa".into())]
        );
        let end = r#"data: {"choices":[{"delta":{},"finish_reason":"length"}],"usage":{"prompt_tokens":7,"completion_tokens":3}}"#;
        assert_eq!(
            parse_stream_line(end).unwrap(),
            vec![
                StreamEvent::Finish {
                    reason: FinishReason::Length,
                    raw: "length".into()
                },
                StreamEvent::Usage {
                    prompt: 7,
                    completion: 3
                }
            ]
        );
        assert_eq!(
            parse_stream_line("data: [DONE]").unwrap(),
            vec![StreamEvent::Done]
        );
        assert_eq!(parse_stream_line(": keep-alive").unwrap(), vec![]);
        assert!(parse_stream_line("data: {broken").is_err());
        assert!(
            parse_stream_line(r#"data: {"error":{"message":"model gone"}}"#)
                .unwrap_err()
                .to_string()
                .contains("model gone")
        );
    }

    #[test]
    fn stream_lines_of_other_servers_read_the_same() {
        // No space after the colon, as the event-stream format allows.
        assert_eq!(
            parse_stream_line(r#"data:{"choices":[{"delta":{"content":"a"}}]}"#).unwrap(),
            vec![StreamEvent::Text("a".into())]
        );
        // The usage chunk of `include_usage` has no choice at all.
        assert_eq!(
            parse_stream_line(
                r#"data: {"choices":[],"usage":{"prompt_tokens":2,"completion_tokens":5}}"#
            )
            .unwrap(),
            vec![StreamEvent::Usage {
                prompt: 2,
                completion: 5
            }]
        );
        // The last piece and the finish reason in one chunk, and an empty piece that is no text.
        assert_eq!(
            parse_stream_line(
                r#"data: {"choices":[{"delta":{"content":"."},"finish_reason":"stop"}]}"#
            )
            .unwrap(),
            vec![
                StreamEvent::Text(".".into()),
                StreamEvent::Finish {
                    reason: FinishReason::Stop,
                    raw: "stop".into()
                }
            ]
        );
        assert_eq!(
            parse_stream_line(r#"data: {"choices":[{"delta":{"content":""}}]}"#).unwrap(),
            vec![]
        );
        assert_eq!(parse_stream_line("event: message").unwrap(), vec![]);
        assert_eq!(parse_stream_line("").unwrap(), vec![]);
        // Ollama's error is the text itself, not an object with a message.
        assert!(
            parse_stream_line(r#"data: {"error":"model 'x' not found"}"#)
                .unwrap_err()
                .to_string()
                .contains("not found")
        );
    }

    #[test]
    fn a_thinking_delta_is_its_own_event_under_either_name() {
        // llama-server and vLLM.
        assert_eq!(
            parse_stream_line(
                r#"data: {"choices":[{"finish_reason":null,"index":0,"delta":{"reasoning_content":"Okay"}}]}"#
            )
            .unwrap(),
            vec![StreamEvent::Thinking("Okay".into())]
        );
        // Ollama, which sends an empty content beside it.
        assert_eq!(
            parse_stream_line(
                r#"data: {"choices":[{"index":0,"delta":{"role":"assistant","content":"","reasoning":"Okay"},"finish_reason":null}]}"#
            )
            .unwrap(),
            vec![StreamEvent::Thinking("Okay".into())]
        );
        // Thinking and text in one delta: the thinking came first.
        assert_eq!(
            parse_stream_line(
                r#"data: {"choices":[{"delta":{"reasoning_content":"so","content":"Yes"}}]}"#
            )
            .unwrap(),
            vec![
                StreamEvent::Thinking("so".into()),
                StreamEvent::Text("Yes".into())
            ]
        );
        // A server that sends one piece under both names means it once.
        assert_eq!(
            parse_stream_line(
                r#"data: {"choices":[{"delta":{"reasoning":"Okay","reasoning_content":"Okay"}}]}"#
            )
            .unwrap(),
            vec![StreamEvent::Thinking("Okay".into())]
        );
        // An empty or null one carries nothing.
        assert_eq!(
            parse_stream_line(
                r#"data: {"choices":[{"delta":{"reasoning_content":"","reasoning":null}}]}"#
            )
            .unwrap(),
            vec![]
        );
    }

    #[test]
    fn the_debug_output_never_shows_the_api_key() {
        let planted = "sk-planted-6f1d0c9e-never-printed";
        let mut endpoint = Endpoint::new("https://api.example");
        endpoint.api_key = Some(planted.into());
        for shown in [format!("{endpoint:?}"), format!("{endpoint:#?}")] {
            assert!(!shown.contains(planted), "{shown}");
            assert!(shown.contains("<redacted>"), "{shown}");
            assert!(shown.contains("https://api.example"), "{shown}");
        }
        endpoint.api_key = None;
        assert!(format!("{endpoint:?}").contains("api_key: None"));
    }

    #[test]
    fn a_streamed_line_over_the_limit_is_refused_and_one_at_it_is_read() {
        let at_limit = "a".repeat(STREAM_LINE_LIMIT);
        let under = "b".repeat(STREAM_LINE_LIMIT - 1);
        let stream = format!("{at_limit}\r\n{under}\nlast");
        let mut reader = std::io::Cursor::new(stream.into_bytes());
        for expected in [at_limit.as_str(), under.as_str(), "last"] {
            let line = read_stream_line(&mut reader).unwrap().unwrap();
            assert!(line == expected, "a line of {} bytes", line.len());
        }
        assert_eq!(read_stream_line(&mut reader).unwrap(), None);
        for over in [
            format!("{}\n", "c".repeat(STREAM_LINE_LIMIT + 1)),
            "d".repeat(4 * STREAM_LINE_LIMIT),
        ] {
            let mut reader = std::io::Cursor::new(over.into_bytes());
            assert_eq!(
                read_stream_line(&mut reader),
                Err(TextError::StreamLineTooLong(STREAM_LINE_LIMIT))
            );
            assert!(reader.position() <= STREAM_LINE_LIMIT as u64 + 2);
        }
    }

    #[test]
    fn embeddings_are_ordered_by_index_and_normalised() {
        let answer = json!({"data": [{"index": 1, "embedding": [0.0, 2.0]}, {"index": 0, "embedding": [3.0, 4.0]}]});
        let vectors = parse_embeddings(&answer, 2).unwrap();
        assert_eq!(vectors, vec![vec![0.6, 0.8], vec![0.0, 1.0]]);
        assert!(parse_embeddings(&answer, 3).is_err());
        let zero = json!({"data": [{"embedding": [0.0, 0.0]}]});
        assert!(parse_embeddings(&zero, 1).is_err());
        let repeated =
            json!({"data": [{"index": 0, "embedding": [1.0]}, {"index": 0, "embedding": [1.0]}]});
        assert!(parse_embeddings(&repeated, 2).is_err());
    }
}
