//! Text generation for the Kataglyphis family: the chain's ONNX Runtime GenAI in process, or an OpenAI-compatible
//! endpoint. Both follow the text contract in `third_party/ANTfrastructure/docs/language-ai.md`; see `docs/text.md` here.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

mod answer;
#[cfg(any(target_os = "linux", target_os = "android", target_os = "windows"))]
pub mod download;
#[cfg(not(target_arch = "wasm32"))]
pub mod endpoint;
#[cfg(any(target_os = "linux", target_os = "android", target_os = "windows"))]
pub mod genai;
pub mod reply;
// The hub's exact copy (`loaded-module-rust`), which finds the library this code runs from.
pub mod agent;
pub mod app_tools;
#[cfg(any(target_os = "linux", target_os = "android", target_os = "windows"))]
mod loaded_module;
pub mod tools;

pub use tools::{ToolCall, ToolChoice, ToolSpec};

/// One streamed line may hold this many bytes before its terminator, so a server cannot grow the buffer without bound.
pub const STREAM_LINE_LIMIT: usize = 1 << 20;

/// One turn of a chat; `role` is `system`, `user`, `assistant` or `tool`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    /// The calls an assistant turn made.
    pub tool_calls: Vec<ToolCall>,
    /// The call a `tool` turn answers.
    pub tool_call_id: Option<String>,
}

impl ChatMessage {
    pub fn new(role: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            content: content.into(),
            ..Self::default()
        }
    }

    /// An assistant turn that made `calls`, beside its text.
    pub fn assistant_calls(content: impl Into<String>, calls: Vec<ToolCall>) -> Self {
        Self {
            tool_calls: calls,
            ..Self::new("assistant", content)
        }
    }

    /// A tool's answer to the call `call_id`.
    pub fn tool_result(call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            tool_call_id: Some(call_id.into()),
            ..Self::new("tool", content)
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self::new("user", content)
    }
}

/// Temperature 0, the default, decodes greedily and ignores `top_p` and `top_k`.
#[derive(Debug, Clone, PartialEq)]
pub struct GenerationOptions {
    pub max_new_tokens: u32,
    pub temperature: f64,
    pub top_p: f64,
    pub top_k: u32,
    /// Makes sampling repeatable: the same seed, model and options yield the same tokens.
    pub seed: Option<u32>,
    /// A JSON schema the answer must match, as JSON text.
    pub json_schema: Option<String>,
    /// Generation ends before the first of these strings, which the answer leaves out.
    pub stop: Vec<String>,
    /// The functions the model may call.
    pub tools: Vec<ToolSpec>,
    pub tool_choice: ToolChoice,
    /// The generation's wall time from its call, prefill included; past it the reply ends after its current token
    /// with `finish_reason` length, so an agent's time budget ends the generation on every backend.
    pub max_millis: Option<u64>,
    /// The chat template's `enable_thinking` (Qwen3's); `None` leaves it unset. A local model and the browser pass it,
    /// an endpoint leaves it to its server's `request_extra`.
    pub enable_thinking: Option<bool>,
}

impl Default for GenerationOptions {
    fn default() -> Self {
        Self {
            max_new_tokens: 128,
            temperature: 0.0,
            top_p: 1.0,
            top_k: 50,
            seed: None,
            json_schema: None,
            stop: Vec::new(),
            tools: Vec::new(),
            tool_choice: ToolChoice::Auto,
            max_millis: None,
            enable_thinking: None,
        }
    }
}

impl GenerationOptions {
    /// The schema as JSON; [`check_request`] has refused one that is not an object.
    pub(crate) fn schema_value(&self) -> Option<serde_json::Value> {
        self.json_schema
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishReason {
    /// The model ended its reply.
    Stop,
    /// `max_new_tokens` ran out.
    Length,
    /// A [`CancelToken`] ended the run after its current token.
    Cancelled,
    /// The reply ended in calls, which [`GenerationResult::tool_calls`] holds.
    ToolCalls,
}

/// Runs `run` on what `load` opened, or gives `None` when `cancel` fired while it loaded: a backend clears the
/// token as a run starts, so that cancel would be lost and a whole answer decoded for a caller who had left.
pub fn after_load<B, T>(
    cancel: &CancelToken,
    load: impl FnOnce() -> Result<B, TextError>,
    run: impl FnOnce(B) -> Result<T, TextError>,
) -> Result<Option<T>, TextError> {
    let backend = load()?;
    if cancel.is_cancelled() {
        return Ok(None);
    }
    run(backend).map(Some)
}

impl FinishReason {
    /// The name every surface reports: `stop`, `length`, `cancelled` or `tool_calls`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::Length => "length",
            Self::Cancelled => "cancelled",
            Self::ToolCalls => "tool_calls",
        }
    }

    /// A server's own word `raw`, which was read as this reason, unless it is this one's name.
    pub fn own_word(self, raw: &str) -> Option<String> {
        (raw != self.as_str()).then(|| raw.to_owned())
    }
}

/// An endpoint reports no token ids, so `tokens` is empty there and `completion_tokens` comes from its usage.
#[derive(Debug, Clone, PartialEq)]
pub struct GenerationResult {
    /// The answer, without the model's thinking.
    pub text: String,
    pub tokens: Vec<i32>,
    pub finish_reason: FinishReason,
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
    pub time_to_first_token_ms: f64,
    pub decode_tokens_per_second: f64,
    /// Characters of the reply that were thinking: a server's reasoning deltas, and `<think>` blocks with the tags the
    /// model wrote. An opening tag that the chat template wrote into the prompt does not count.
    pub thinking_chars: usize,
    /// The thinking itself, without its tags: a server's reasoning deltas and what a `<think>` block holds.
    pub thinking: String,
    /// The calls the reply made, in order.
    pub tool_calls: Vec<ToolCall>,
    /// The server's word for the end where [`FinishReason`] has none, such as `content_filter`.
    pub server_reason: Option<String>,
}

impl GenerationResult {
    /// The result of a run its caller cancelled before the model wrote anything.
    pub fn cancelled() -> Self {
        Self {
            text: String::new(),
            tokens: Vec::new(),
            finish_reason: FinishReason::Cancelled,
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

    /// Why a reply has no words, naming `budget_knob` when a larger budget would help; `None` for words, or a run its
    /// caller cancelled, which owes no answer (owner D5 and the oxidation roadmap step 2).
    pub fn no_answer(&self, budget_knob: &str) -> Option<String> {
        // A call is an answer: the agent loop runs it.
        if self.tool_calls.is_empty() {
            self.no_words(budget_knob)
        } else {
            None
        }
    }

    /// [`Self::no_answer`] where nothing runs a call, as in a chat without tools: only words are an answer.
    pub fn no_words(&self, budget_knob: &str) -> Option<String> {
        if self.finish_reason == FinishReason::Cancelled || !self.text.trim().is_empty() {
            return None;
        }
        let own = self.server_reason.as_deref();
        let reason = own.unwrap_or(self.finish_reason.as_str());
        let mut text = format!("the model gave no answer (finish_reason {reason})");
        if self.thinking_chars > 0 {
            text.push_str(&self.thinking_hint(budget_knob));
        }
        Some(text)
    }

    /// Why a reply that was only thinking has no words, and the ways out; a larger budget helps only a reply it cut.
    fn thinking_hint(&self, budget_knob: &str) -> String {
        let (what, way_out) = match self.finish_reason {
            FinishReason::Length => (
                "it spent its budget thinking",
                format!("set a larger {budget_knob} or switch thinking off"),
            ),
            FinishReason::Stop | FinishReason::Cancelled | FinishReason::ToolCalls => {
                ("it only thought", "switch thinking off".to_owned())
            }
        };
        format!(
            ": {what} ({} characters of thinking, {} tokens); {way_out}",
            self.thinking_chars, self.completion_tokens
        )
    }
}

/// Each failure of the contract, never an empty answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextError {
    LibraryUnavailable(String),
    ModelLoadFailed(String),
    ProviderUnavailable(String),
    TokenizerFailed(String),
    ChatTemplateFailed(String),
    EncodeFailed(String),
    InvalidOptions(String),
    GenerationFailed(String),
    EndpointUnreachable(String),
    EndpointStatus(u16, String),
    /// The connection, one read or the whole request outlasted its limit: a server that is slow, not one that is gone.
    EndpointTimedOut(String),
    /// The byte limit one streamed line exceeded.
    StreamLineTooLong(usize),
    /// This GenAI build has no llguidance, so it cannot hold an answer to a schema.
    JsonSchemaUnsupported(String),
    /// This model directory was exported without the `hidden_states` output embeddings read.
    EmbeddingsUnsupported(String),
    /// The prompt's tokens and the budget pass the model's context (owner D7, hub CON288).
    ContextLengthExceeded(String),
}

impl TextError {
    /// A fixed word per variant, which a caller maps to a status or a translated sentence instead of matching text.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::LibraryUnavailable(_) => "library_unavailable",
            Self::ModelLoadFailed(_) => "model_load_failed",
            Self::ProviderUnavailable(_) => "provider_unavailable",
            Self::TokenizerFailed(_) => "tokenizer_failed",
            Self::ChatTemplateFailed(_) => "chat_template_failed",
            Self::EncodeFailed(_) => "encode_failed",
            Self::InvalidOptions(_) => "invalid_options",
            Self::GenerationFailed(_) => "generation_failed",
            Self::EndpointUnreachable(_) => "endpoint_unreachable",
            Self::EndpointStatus(..) => "endpoint_status",
            Self::EndpointTimedOut(_) => "endpoint_timed_out",
            Self::StreamLineTooLong(_) => "stream_line_too_long",
            Self::JsonSchemaUnsupported(_) => "json_schema_unsupported",
            Self::EmbeddingsUnsupported(_) => "embeddings_unsupported",
            Self::ContextLengthExceeded(_) => "context_length_exceeded",
        }
    }
}

impl fmt::Display for TextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LibraryUnavailable(d) => {
                write!(f, "the ONNX Runtime GenAI library could not be loaded: {d}")
            }
            Self::ModelLoadFailed(d) => write!(f, "the model directory could not be loaded: {d}"),
            Self::ProviderUnavailable(d) => {
                write!(f, "the execution provider is not available: {d}")
            }
            Self::TokenizerFailed(d) => write!(f, "the tokenizer failed: {d}"),
            Self::ChatTemplateFailed(d) => write!(f, "the chat template could not be applied: {d}"),
            Self::EncodeFailed(d) => write!(f, "the prompt could not be encoded: {d}"),
            Self::InvalidOptions(d) => write!(f, "the messages or options are invalid: {d}"),
            Self::GenerationFailed(d) => write!(f, "generation failed: {d}"),
            Self::EndpointUnreachable(d) => write!(f, "the endpoint is unreachable: {d}"),
            Self::EndpointStatus(code, d) => write!(f, "the endpoint answered HTTP {code}: {d}"),
            Self::EndpointTimedOut(d) => write!(f, "the endpoint did not answer in time: {d}"),
            Self::StreamLineTooLong(limit) => {
                write!(f, "the endpoint streamed a line longer than {limit} bytes")
            }
            Self::JsonSchemaUnsupported(d) => {
                write!(f, "json_schema is unsupported on this lane: {d}")
            }
            Self::EmbeddingsUnsupported(d) => {
                write!(f, "this model cannot embed: {d}")
            }
            Self::ContextLengthExceeded(d) => {
                write!(f, "the prompt and the budget pass the context: {d}")
            }
        }
    }
}

impl std::error::Error for TextError {}

/// Shared between the generating thread and any other; cloning keeps one flag.
#[derive(Debug, Clone, Default)]
pub struct CancelToken {
    cancelled: Arc<AtomicBool>,
    lasts: bool,
}

impl CancelToken {
    /// A token for one answer: no `reset` clears it, so a cancel holds even when it comes just before the run.
    pub fn for_one_answer() -> Self {
        Self {
            lasts: true,
            ..Self::default()
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// A backend clears it as a run starts, so a cancel applies to the running generation only.
    pub fn reset(&self) {
        if !self.lasts {
            self.cancelled.store(false, Ordering::SeqCst);
        }
    }
}

/// An `on_text` that writes each piece to `out` and cancels the generation at the first write that fails: once the
/// reader has left (`chat | head`), the rest of the answer would be decoded for nobody.
pub fn write_pieces<'a, W: std::io::Write>(
    out: &'a mut W,
    cancel: &'a CancelToken,
    failed: &'a mut Option<std::io::Error>,
) -> impl FnMut(&str) + 'a {
    move |piece| {
        if failed.is_some() {
            return;
        }
        if let Err(e) = out.write_all(piece.as_bytes()).and_then(|()| out.flush()) {
            *failed = Some(e);
            cancel.cancel();
        }
    }
}

/// What every backend offers: messages in, text through `on_text` as it is generated.
pub trait TextBackend {
    fn generate(
        &mut self,
        messages: &[ChatMessage],
        options: &GenerationOptions,
        cancel: &CancelToken,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<GenerationResult, TextError>;
}

/// The message roles a request may hold, as the hub's fixture names them.
const ROLES: [&str; 4] = ["system", "user", "assistant", "tool"];

/// Refuses what no backend can answer, so every backend reports it the same way.
pub fn check_request(
    messages: &[ChatMessage],
    options: &GenerationOptions,
) -> Result<(), TextError> {
    if messages.is_empty() {
        return Err(TextError::InvalidOptions("no messages".into()));
    }
    if options.max_new_tokens == 0 {
        return Err(TextError::InvalidOptions("max_new_tokens is 0".into()));
    }
    // GenAI reads the seed as a 32-bit signed integer and takes -1 for a random one.
    if options.seed.is_some_and(|s| s > i32::MAX as u32) {
        return Err(TextError::InvalidOptions(format!(
            "seed is above {}",
            i32::MAX
        )));
    }
    if options.stop.iter().any(String::is_empty) {
        return Err(TextError::InvalidOptions("a stop string is empty".into()));
    }
    // The roles every binding's chat template knows (hub CON288 (c)); GenAI would pass another one through.
    if let Some(message) = messages.iter().find(|m| !ROLES.contains(&m.role.as_str())) {
        return Err(TextError::InvalidOptions(format!(
            "the role {:?} is not one of {ROLES:?}",
            message.role
        )));
    }
    // The C ABI under both backends' parity reads text up to its first NUL byte.
    if messages.iter().any(|m| m.content.contains('\0'))
        || options.stop.iter().any(|s| s.contains('\0'))
    {
        return Err(TextError::InvalidOptions(
            "a message or a stop string holds a NUL byte".into(),
        ));
    }
    if !options.temperature.is_finite() || !options.top_p.is_finite() {
        return Err(TextError::InvalidOptions(
            "temperature and top_p must be finite".into(),
        ));
    }
    if options.json_schema.is_some() && !options.schema_value().is_some_and(|v| v.is_object()) {
        return Err(TextError::InvalidOptions(
            "json_schema is not a JSON object".into(),
        ));
    }
    tools::check_tools(
        messages,
        &options.tools,
        &options.tool_choice,
        options.json_schema.is_some(),
    )
}

/// Where a stop string first starts in `text`, and how much of `text` is safe to show: the rest may begin one.
pub(crate) fn stop_scan<S: AsRef<str>>(text: &str, stops: &[S]) -> (Option<usize>, usize) {
    let each = || stops.iter().map(AsRef::<str>::as_ref);
    if let Some(at) = each().filter_map(|stop| text.find(stop)).min() {
        return (Some(at), at);
    }
    let held = each()
        .flat_map(|stop| {
            stop.char_indices()
                .skip(1)
                .map(move |(i, _)| &stop[..i])
                .filter(|prefix| text.ends_with(prefix))
                .map(str::len)
        })
        .max()
        .unwrap_or(0);
    (None, text.len() - held)
}

/// Messages as the OpenAI chat format, which GenAI's chat template reads too.
pub fn messages_json(messages: &[ChatMessage]) -> serde_json::Value {
    serde_json::Value::Array(messages.iter().map(message_json).collect())
}

/// One message; an assistant's calls without text send `content` null, as OpenAI does.
fn message_json(m: &ChatMessage) -> serde_json::Value {
    let mut json = serde_json::json!({ "role": m.role, "content": m.content });
    if !m.tool_calls.is_empty() {
        let calls: Vec<_> = m.tool_calls.iter().map(ToolCall::to_openai).collect();
        json["tool_calls"] = calls.into();
        if m.content.is_empty() {
            json["content"] = serde_json::Value::Null;
        }
    }
    if let Some(id) = &m.tool_call_id {
        json["tool_call_id"] = id.clone().into();
    }
    json
}

/// `vector` scaled to length 1, or `None` when it has no direction: empty, all zero or not finite.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn unit_length(vector: Vec<f32>) -> Option<Vec<f32>> {
    let norm = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
    (norm.is_finite() && norm > 0.0).then(|| vector.into_iter().map(|v| v / norm).collect())
}

/// The decode rate after the first token, 0 when fewer than two arrived.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn decode_rate(tokens: usize, first_to_last_seconds: f64) -> f64 {
    if tokens < 2 || first_to_last_seconds <= 0.0 {
        return 0.0;
    }
    (tokens - 1) as f64 / first_to_last_seconds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_messages_and_a_zero_budget_are_refused() {
        let options = GenerationOptions::default();
        assert!(matches!(
            check_request(&[], &options),
            Err(TextError::InvalidOptions(_))
        ));
        let zero = GenerationOptions {
            max_new_tokens: 0,
            ..options.clone()
        };
        assert!(matches!(
            check_request(&[ChatMessage::user("a")], &zero),
            Err(TextError::InvalidOptions(_))
        ));
        assert_eq!(check_request(&[ChatMessage::user("a")], &options), Ok(()));
    }

    #[test]
    fn the_defaults_are_the_contracts() {
        let options = GenerationOptions::default();
        assert_eq!(options.max_new_tokens, 128);
        assert_eq!(options.temperature, 0.0);
        assert_eq!((options.seed, options.json_schema), (None, None));
        assert!(options.stop.is_empty());
    }

    #[test]
    fn a_large_seed_an_empty_stop_and_a_schema_that_is_no_object_are_refused() {
        let one = [ChatMessage::user("a")];
        for options in [
            GenerationOptions {
                seed: Some(i32::MAX as u32 + 1),
                ..GenerationOptions::default()
            },
            GenerationOptions {
                stop: vec![String::new()],
                ..GenerationOptions::default()
            },
            GenerationOptions {
                json_schema: Some("[1]".into()),
                ..GenerationOptions::default()
            },
            GenerationOptions {
                json_schema: Some("{".into()),
                ..GenerationOptions::default()
            },
        ] {
            assert!(
                matches!(
                    check_request(&one, &options),
                    Err(TextError::InvalidOptions(_))
                ),
                "{options:?}"
            );
        }
        let fine = GenerationOptions {
            seed: Some(i32::MAX as u32),
            json_schema: Some(r#"{"type":"object"}"#.into()),
            stop: vec!["x".into()],
            ..GenerationOptions::default()
        };
        assert_eq!(check_request(&one, &fine), Ok(()));
    }

    #[test]
    fn a_stop_scan_cuts_at_the_earliest_stop_and_holds_back_a_partial_one() {
        let stops = vec!["fg".to_string(), "e".to_string()];
        assert_eq!(stop_scan("abcdefg", &stops), (Some(4), 4));
        assert_eq!(stop_scan("abcf", &stops), (None, 3));
        assert_eq!(stop_scan("abc", &stops), (None, 3));
        assert_eq!(
            stop_scan("x\u{e9}", &["\u{e9}t\u{e9}".to_string()]),
            (None, 1)
        );
        assert_eq!(stop_scan::<String>("anything", &[]), (None, 8));
    }

    #[test]
    fn messages_become_the_openai_chat_format() {
        let json = messages_json(&[
            ChatMessage::new("system", "be brief"),
            ChatMessage::user("hi \"there\""),
        ]);
        assert_eq!(
            json.to_string(),
            r#"[{"content":"be brief","role":"system"},{"content":"hi \"there\"","role":"user"}]"#
        );
    }

    #[test]
    fn a_cancel_is_shared_by_clones_and_cleared_by_reset() {
        let token = CancelToken::default();
        let other = token.clone();
        other.cancel();
        assert!(token.is_cancelled());
        token.reset();
        assert!(!other.is_cancelled());
        let token = CancelToken::for_one_answer();
        let other = token.clone();
        other.cancel();
        token.reset();
        assert!(token.is_cancelled());
    }

    #[test]
    fn the_decode_rate_counts_tokens_after_the_first() {
        assert_eq!(decode_rate(0, 1.0), 0.0);
        assert_eq!(decode_rate(1, 1.0), 0.0);
        assert_eq!(decode_rate(5, 2.0), 2.0);
        assert_eq!(decode_rate(5, 0.0), 0.0);
    }

    #[test]
    fn a_vector_scales_to_unit_length_and_one_without_a_direction_is_refused() {
        assert_eq!(unit_length(vec![3.0, 4.0]), Some(vec![0.6, 0.8]));
        for none in [
            vec![],
            vec![0.0, 0.0],
            vec![f32::NAN, 1.0],
            vec![f32::INFINITY],
        ] {
            assert_eq!(unit_length(none.clone()), None, "{none:?}");
        }
    }

    #[test]
    fn a_run_cancelled_before_the_first_word_is_empty_and_owes_no_answer() {
        let left = GenerationResult::cancelled();
        assert_eq!(left.finish_reason, FinishReason::Cancelled);
        assert_eq!((left.text.as_str(), left.completion_tokens), ("", 0));
        assert_eq!(left.no_answer("knob"), None);
    }

    fn wordless(finish_reason: FinishReason, thinking_chars: usize) -> GenerationResult {
        GenerationResult {
            text: " \n".into(),
            tokens: Vec::new(),
            finish_reason,
            prompt_tokens: 3,
            completion_tokens: 128,
            time_to_first_token_ms: 0.0,
            decode_tokens_per_second: 0.0,
            thinking_chars,
            thinking: String::new(),
            tool_calls: Vec::new(),
            server_reason: None,
        }
    }

    #[test]
    fn a_reply_without_words_names_why_and_a_cancelled_one_owes_nothing() {
        let blank = wordless(FinishReason::Length, 0);
        assert_eq!(
            blank.no_answer("knob").as_deref(),
            Some("the model gave no answer (finish_reason length)")
        );
        assert_eq!(
            wordless(FinishReason::Cancelled, 412).no_answer("knob"),
            None
        );
        let mut answered = wordless(FinishReason::Stop, 412);
        answered.text = "Twice.".into();
        assert_eq!(
            answered.no_answer("knob"),
            None,
            "thinking beside an answer is no refusal"
        );
        let mut called = wordless(FinishReason::ToolCalls, 0);
        called.tool_calls = vec![ToolCall::default()];
        assert_eq!(called.no_answer("knob"), None, "a call is an answer");
        assert_eq!(
            called.no_words("knob").as_deref(),
            Some("the model gave no answer (finish_reason tool_calls)"),
            "not where nothing runs it"
        );
        called.text = "Twice.".into();
        assert_eq!(called.no_words("knob"), None);
    }

    #[test]
    fn a_reply_that_a_server_emptied_names_the_servers_own_reason() {
        let mut filtered = wordless(FinishReason::Stop, 0);
        filtered.server_reason = FinishReason::Stop.own_word("content_filter");
        assert_eq!(
            filtered.no_answer("knob").as_deref(),
            Some("the model gave no answer (finish_reason content_filter)")
        );
        assert_eq!(FinishReason::Stop.own_word("stop"), None);
    }

    #[test]
    fn the_thinking_hint_names_the_count_the_tokens_and_the_budget_only_when_it_cut() {
        let cut = wordless(FinishReason::Length, 412)
            .no_answer("llm_max_new_tokens")
            .unwrap();
        assert_eq!(
            cut,
            "the model gave no answer (finish_reason length): it spent its budget thinking (412 characters of \
             thinking, 128 tokens); set a larger llm_max_new_tokens or switch thinking off"
        );
        let stopped = wordless(FinishReason::Stop, 412)
            .no_answer("llm_max_new_tokens")
            .unwrap();
        assert!(
            stopped.contains("it only thought (412 characters of thinking, 128 tokens)"),
            "{stopped}"
        );
        assert!(
            !stopped.contains("llm_max_new_tokens"),
            "a model that ended by itself had budget left: {stopped}"
        );
    }

    #[test]
    fn every_error_names_its_kind() {
        let errors = [
            TextError::LibraryUnavailable("x".into()),
            TextError::ModelLoadFailed("x".into()),
            TextError::ProviderUnavailable("x".into()),
            TextError::TokenizerFailed("x".into()),
            TextError::ChatTemplateFailed("x".into()),
            TextError::EncodeFailed("x".into()),
            TextError::InvalidOptions("x".into()),
            TextError::GenerationFailed("x".into()),
            TextError::EndpointUnreachable("x".into()),
            TextError::EndpointStatus(503, "x".into()),
            TextError::EndpointTimedOut("x".into()),
            TextError::StreamLineTooLong(1),
            TextError::JsonSchemaUnsupported("x".into()),
            TextError::EmbeddingsUnsupported("x".into()),
            TextError::ContextLengthExceeded("x".into()),
        ];
        let texts: std::collections::HashSet<String> =
            errors.iter().map(ToString::to_string).collect();
        assert_eq!(texts.len(), errors.len());
        let kinds: std::collections::HashSet<&str> = errors.iter().map(TextError::kind).collect();
        assert_eq!(kinds.len(), errors.len());
        assert!(kinds
            .iter()
            .all(|k| k.chars().all(|c| c.is_ascii_lowercase() || c == '_')));
        assert!(TextError::EndpointStatus(503, "busy".into())
            .to_string()
            .contains("HTTP 503"));
    }

    #[test]
    fn after_load_skips_the_run_on_a_cancel_while_the_model_loads() {
        let cancel = CancelToken::default();
        let ran = std::cell::Cell::new(false);
        let load = || {
            cancel.cancel();
            Ok(())
        };
        let answered = after_load(&cancel, load, |()| {
            ran.set(true);
            Ok(1)
        });
        assert_eq!((answered.unwrap(), ran.get()), (None, false));
        assert_eq!(
            after_load(&CancelToken::default(), || Ok(()), |()| Ok(2)).unwrap(),
            Some(2)
        );
    }

    #[test]
    fn each_finish_reason_has_the_name_every_surface_reports() {
        assert_eq!(
            [
                FinishReason::Stop,
                FinishReason::Length,
                FinishReason::Cancelled,
                FinishReason::ToolCalls
            ]
            .map(FinishReason::as_str),
            ["stop", "length", "cancelled", "tool_calls"]
        );
    }
}
