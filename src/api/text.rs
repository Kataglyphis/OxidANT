//! flutter_rust_bridge surface for language models: `kataglyphis_text` mapped to flat types for Dart, see docs/text.md.

use crate::frb_generated::StreamSink;

pub struct TextMessage {
    /// `system`, `user`, `assistant` or `tool`.
    pub role: String,
    pub content: String,
    /// The calls an assistant turn made.
    pub tool_calls: Vec<TextToolCall>,
    /// The call a `tool` turn answers.
    pub tool_call_id: Option<String>,
}

/// One call a reply made; `arguments` is the model's JSON text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// A function the model may call (hub CON308): `parameters` is its JSON Schema text, `acts` the consent flag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextTool {
    pub name: String,
    pub description: String,
    pub parameters: String,
    /// True for a tool that changes something, which runs only once the user approved it.
    pub acts: bool,
}

/// OpenAI's `tool_choice`; `Function` names its tool in [`TextOptions::tool_choice_name`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextToolChoice {
    Auto,
    None,
    Required,
    Function,
}

pub struct TextOptions {
    pub max_new_tokens: u32,
    /// 0 decodes greedily and ignores `top_p` and `top_k`.
    pub temperature: f64,
    pub top_p: f64,
    pub top_k: u32,
    /// Makes sampling repeatable on one model and execution provider.
    pub seed: Option<u32>,
    /// JSON schema text the answer must match; a lane without llguidance refuses it as `json_schema is unsupported`.
    pub json_schema: Option<String>,
    /// Generation ends before the first of these strings, which the answer leaves out.
    pub stop: Vec<String>,
    pub tools: Vec<TextTool>,
    pub tool_choice: TextToolChoice,
    /// The tool a `Function` choice names.
    pub tool_choice_name: Option<String>,
}

/// Where the answer comes from: `model_dir` runs the chain's GenAI in process (Linux and Windows); without it the
/// endpoint fields resolve as the CLI's do.
pub struct TextSource {
    pub model_dir: Option<String>,
    /// `cpu`, `cuda`, `dml` or `migraphx`, for `model_dir`.
    pub provider: String,
    pub base_url: Option<String>,
    /// A backend named in `backends_path`, or `LLM_BACKENDS`.
    pub backend: Option<String>,
    pub backends_path: Option<String>,
    pub model: Option<String>,
    /// Overrides the key a backend names, for platforms without its environment variable.
    pub api_key: Option<String>,
}

/// What a [`TextEvent`] is: a piece of the answer, the `done` that ends it, or the `failed` that ends it instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextEventKind {
    Piece,
    Done,
    Failed,
}

/// Why the answer ended, as `kataglyphis_text::FinishReason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFinishReason {
    Stop,
    Length,
    Cancelled,
    /// The reply ended in calls, which the `done` event carries.
    ToolCalls,
}

/// `TextError::kind` as a plain enum, so the app words every kind and a new one fails its build; plus `NoAnswer`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFailureKind {
    LibraryUnavailable,
    ModelLoadFailed,
    ProviderUnavailable,
    TokenizerFailed,
    ChatTemplateFailed,
    EncodeFailed,
    InvalidOptions,
    GenerationFailed,
    EndpointUnreachable,
    EndpointStatus,
    EndpointTimedOut,
    StreamLineTooLong,
    JsonSchemaUnsupported,
    EmbeddingsUnsupported,
    ContextLengthExceeded,
    /// The run worked and the model said nothing (`GenerationResult::no_answer`).
    NoAnswer,
}

/// A failed turn: the kind the app words, OxidANT's English detail, and the status of an `EndpointStatus`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextFailure {
    pub kind: TextFailureKind,
    pub message: String,
    pub http_status: Option<u16>,
}

/// A flattened stream event: `piece` sets `text`; the last, `done` or `failed`, sets the figures or the failure.
pub struct TextEvent {
    pub kind: TextEventKind,
    pub text: Option<String>,
    pub finish_reason: Option<TextFinishReason>,
    pub prompt_tokens: Option<u32>,
    pub completion_tokens: Option<u32>,
    pub time_to_first_token_ms: Option<f64>,
    pub decode_tokens_per_second: Option<f64>,
    /// Characters of reasoning the answer leaves out.
    pub thinking_chars: Option<u32>,
    /// The reasoning itself on a `done`, without its tags; the answer leaves it out.
    pub thinking: Option<String>,
    /// The calls of a `done` that ended in calls.
    pub tool_calls: Vec<TextToolCall>,
    pub failure: Option<TextFailure>,
}

fn event(kind: TextEventKind) -> TextEvent {
    TextEvent {
        kind,
        text: None,
        finish_reason: None,
        prompt_tokens: None,
        completion_tokens: None,
        time_to_first_token_ms: None,
        decode_tokens_per_second: None,
        thinking_chars: None,
        thinking: None,
        tool_calls: Vec::new(),
        failure: None,
    }
}

fn failed(failure: TextFailure) -> TextEvent {
    TextEvent {
        failure: Some(failure),
        ..event(TextEventKind::Failed)
    }
}

#[flutter_rust_bridge::frb(sync)]
pub fn text_default_options() -> TextOptions {
    let defaults = kataglyphis_text::GenerationOptions::default();
    TextOptions {
        max_new_tokens: defaults.max_new_tokens,
        temperature: defaults.temperature,
        top_p: defaults.top_p,
        top_k: defaults.top_k,
        seed: defaults.seed,
        json_schema: defaults.json_schema,
        stop: defaults.stop,
        tools: Vec::new(),
        tool_choice: TextToolChoice::Auto,
        tool_choice_name: None,
    }
}

/// The `TextSource.provider` names whose device loads here, from [`crate::api::onnx::inference_devices`]; never sync.
pub fn text_providers() -> Vec<String> {
    text_providers_of(&crate::api::onnx::inference_devices())
}

/// GenAI's name for each device that loads: `cpu`, `cuda`, `migraphx`, and `dml` for `directml`; GenAI runs no other.
/// Its names carry no card, so a `cuda:1` offers nothing: GenAI would run on the default card.
fn text_providers_of(devices: &[crate::api::onnx::InferenceDevice]) -> Vec<String> {
    devices
        .iter()
        .filter(|device| device.loads)
        .filter_map(|device| match device.name.as_str() {
            "cpu" => Some("cpu"),
            "cuda" => Some("cuda"),
            "migraphx" => Some("migraphx"),
            "directml" => Some("dml"),
            _ => None,
        })
        .map(str::to_owned)
        .collect()
}

/// Whether this build can run a model directory in process: the chain GenAI loads here.
#[flutter_rust_bridge::frb(sync)]
pub fn text_local_available() -> bool {
    enabled::local_available()
}

/// Streams the answer into `sink` and returns after its `done` or `failed` event; a second call waits for the first.
pub fn text_generate(
    source: TextSource,
    messages: Vec<TextMessage>,
    options: TextOptions,
    sink: StreamSink<TextEvent>,
) -> Result<(), String> {
    // Through the stream, not the return value: Dart holds only the stream, and a returned error only closes it.
    if let Err(failure) = enabled::generate(source, messages, options, &sink) {
        let _ = sink.add(failed(failure));
    }
    Ok(())
}

/// Ends the running generation after its current token; its `done` event says `cancelled`.
#[flutter_rust_bridge::frb(sync)]
pub fn text_cancel() {
    enabled::cancel();
}

/// Runs `run` on the backend `source` names, under the one-turn lock and with the cached local model (the agent's way in).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn with_text_backend<R>(
    source: &TextSource,
    run: impl FnOnce(&mut dyn kataglyphis_text::TextBackend) -> R,
) -> Result<R, kataglyphis_text::TextError> {
    enabled::with_backend(source, run)
}

/// Runs `run` on the model `source` names, if that runs on this computer. A server takes no turn, so a chat that waits for
/// its answer holds nobody up; a wait for the turn of the model in this process ends with `cancel`, then with `None`.
#[cfg(any(target_os = "linux", windows))]
pub(crate) fn with_local_model<R>(
    source: &TextSource,
    cancel: &kataglyphis_text::CancelToken,
    run: impl FnOnce(&mut kataglyphis_knowledge::LocalModel<'_>) -> R,
) -> Result<Option<R>, kataglyphis_knowledge::KnowledgeError> {
    enabled::with_local_model(source, cancel, run)
}

/// The server `source` names.
#[cfg(any(target_os = "linux", windows))]
pub(crate) fn text_endpoint(
    source: &TextSource,
) -> Result<kataglyphis_text::endpoint::Endpoint, kataglyphis_text::TextError> {
    enabled::endpoint(source)
}

/// The kind and the HTTP status of `err`, for a surface that words them itself.
#[cfg(any(target_os = "linux", windows))]
pub(crate) fn text_failure(err: &kataglyphis_text::TextError) -> TextFailure {
    enabled::failure(err)
}

/// Maps the bridge's messages and options onto the text crate's.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn text_request(
    messages: Vec<TextMessage>,
    options: &TextOptions,
) -> (
    Vec<kataglyphis_text::ChatMessage>,
    kataglyphis_text::GenerationOptions,
) {
    enabled::request(messages, options)
}

/// One L2-normalised vector per text, from the model directory or the endpoint the source names.
pub fn text_embed(source: TextSource, texts: Vec<String>) -> Result<Vec<Vec<f32>>, String> {
    enabled::embed(source, texts).map_err(enabled::describe)
}

#[cfg(not(target_arch = "wasm32"))]
mod enabled {
    use std::sync::{Mutex, OnceLock};

    use kataglyphis_text::endpoint::{Endpoint, EndpointChoice};
    use kataglyphis_text::{
        CancelToken, ChatMessage, FinishReason, GenerationOptions, GenerationResult, TextBackend,
        TextError, ToolCall, ToolChoice, ToolSpec,
    };

    use super::{
        event, failed, TextEvent, TextEventKind, TextFailure, TextFailureKind, TextFinishReason,
        TextMessage, TextOptions, TextSource, TextToolCall, TextToolChoice,
    };
    use crate::frb_generated::StreamSink;

    /// `kind: text` for `text_embed`'s plain error (`TextError::kind`); a turn's failure is typed.
    pub(super) fn describe(err: TextError) -> String {
        format!("{}: {err}", err.kind())
    }

    /// The kind, the English detail and an endpoint's HTTP status of `err`.
    pub(super) fn failure(err: &TextError) -> TextFailure {
        use TextFailureKind as K;
        let (kind, http_status) = match err {
            TextError::LibraryUnavailable(_) => (K::LibraryUnavailable, None),
            TextError::ModelLoadFailed(_) => (K::ModelLoadFailed, None),
            TextError::ProviderUnavailable(_) => (K::ProviderUnavailable, None),
            TextError::TokenizerFailed(_) => (K::TokenizerFailed, None),
            TextError::ChatTemplateFailed(_) => (K::ChatTemplateFailed, None),
            TextError::EncodeFailed(_) => (K::EncodeFailed, None),
            TextError::InvalidOptions(_) => (K::InvalidOptions, None),
            TextError::GenerationFailed(_) => (K::GenerationFailed, None),
            TextError::EndpointUnreachable(_) => (K::EndpointUnreachable, None),
            TextError::EndpointStatus(code, _) => (K::EndpointStatus, Some(*code)),
            TextError::EndpointTimedOut(_) => (K::EndpointTimedOut, None),
            TextError::StreamLineTooLong(_) => (K::StreamLineTooLong, None),
            TextError::JsonSchemaUnsupported(_) => (K::JsonSchemaUnsupported, None),
            TextError::EmbeddingsUnsupported(_) => (K::EmbeddingsUnsupported, None),
            TextError::ContextLengthExceeded(_) => (K::ContextLengthExceeded, None),
        };
        TextFailure {
            kind,
            message: err.to_string(),
            http_status,
        }
    }

    fn cancel_token() -> &'static CancelToken {
        static TOKEN: OnceLock<CancelToken> = OnceLock::new();
        TOKEN.get_or_init(CancelToken::default)
    }

    pub(super) fn cancel() {
        cancel_token().cancel();
    }

    pub(super) fn endpoint(source: &TextSource) -> Result<Endpoint, TextError> {
        let mut endpoint = EndpointChoice {
            base_url: source.base_url.clone(),
            backend: source.backend.clone(),
            registry: source.backends_path.as_ref().map(Into::into),
            model: source.model.clone(),
        }
        .resolve()?;
        if source.api_key.is_some() {
            endpoint.api_key.clone_from(&source.api_key);
        }
        Ok(endpoint)
    }

    pub(super) fn embed(
        source: TextSource,
        texts: Vec<String>,
    ) -> Result<Vec<Vec<f32>>, TextError> {
        match &source.model_dir {
            Some(dir) => {
                let mut cached = turn();
                let vectors = local::embed(&mut cached, dir, &source.provider, &texts);
                local::touch(&mut cached);
                vectors
            }
            None => endpoint(&source)?.embed(&texts),
        }
    }

    fn piece(text: &str) -> TextEvent {
        TextEvent {
            text: Some(text.into()),
            ..event(TextEventKind::Piece)
        }
    }

    pub(super) fn done(result: &GenerationResult) -> TextEvent {
        let reason = match result.finish_reason {
            FinishReason::Stop => TextFinishReason::Stop,
            FinishReason::Length => TextFinishReason::Length,
            FinishReason::Cancelled => TextFinishReason::Cancelled,
            FinishReason::ToolCalls => TextFinishReason::ToolCalls,
        };
        TextEvent {
            finish_reason: Some(reason),
            tool_calls: result.tool_calls.iter().map(text_call).collect(),
            prompt_tokens: Some(result.prompt_tokens as u32),
            completion_tokens: Some(result.completion_tokens as u32),
            time_to_first_token_ms: Some(result.time_to_first_token_ms),
            decode_tokens_per_second: Some(result.decode_tokens_per_second),
            thinking_chars: Some(result.thinking_chars as u32),
            thinking: Some(result.thinking.clone()),
            ..event(TextEventKind::Done)
        }
    }

    /// The last event: `done`, or the kind `no_answer` for a reply without words, which the app words (owner D13). A call
    /// is an answer only where tools were `offered`.
    pub(super) fn last(result: &GenerationResult, offered: bool) -> TextEvent {
        let why = if offered {
            result.no_answer("max_new_tokens")
        } else {
            result.no_words("max_new_tokens")
        };
        match why {
            Some(message) => failed(TextFailure {
                kind: TextFailureKind::NoAnswer,
                message,
                http_status: None,
            }),
            None => done(result),
        }
    }

    pub(super) fn text_call(call: &ToolCall) -> TextToolCall {
        TextToolCall {
            id: call.id.clone(),
            name: call.name.clone(),
            arguments: call.arguments.clone(),
        }
    }

    pub(super) fn tool_call(call: TextToolCall) -> ToolCall {
        ToolCall {
            id: call.id,
            name: call.name,
            arguments: call.arguments,
        }
    }

    pub(super) fn request(
        messages: Vec<TextMessage>,
        options: &TextOptions,
    ) -> (Vec<ChatMessage>, GenerationOptions) {
        let messages = messages
            .into_iter()
            .map(|m| ChatMessage {
                tool_calls: m.tool_calls.into_iter().map(tool_call).collect(),
                tool_call_id: m.tool_call_id,
                ..ChatMessage::new(m.role, m.content)
            })
            .collect();
        let tool_choice = match options.tool_choice {
            TextToolChoice::Auto => ToolChoice::Auto,
            TextToolChoice::None => ToolChoice::None,
            TextToolChoice::Required => ToolChoice::Required,
            // An empty name names no tool, which the request check refuses.
            TextToolChoice::Function => {
                ToolChoice::Function(options.tool_choice_name.clone().unwrap_or_default())
            }
        };
        let options = GenerationOptions {
            max_new_tokens: options.max_new_tokens,
            temperature: options.temperature,
            top_p: options.top_p,
            top_k: options.top_k,
            seed: options.seed,
            json_schema: options.json_schema.clone(),
            stop: options.stop.clone(),
            tools: options
                .tools
                .iter()
                .map(|t| ToolSpec {
                    name: t.name.clone(),
                    description: t.description.clone(),
                    parameters: t.parameters.clone(),
                    acts: t.acts,
                })
                .collect(),
            tool_choice,
            max_millis: None,
            enable_thinking: None,
        };
        (messages, options)
    }

    /// One generation at a time: the app has one conversation running, and a local model is too large to hold twice.
    static TURN: Mutex<Option<local::Cached>> = Mutex::new(None);

    fn turn() -> std::sync::MutexGuard<'static, Option<local::Cached>> {
        TURN.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// A local model nobody asked for this long is unloaded (owner decision, as ObservANT's default).
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    pub(super) const IDLE_UNLOAD: std::time::Duration = std::time::Duration::from_secs(600);

    /// Whether a model last used at `used` has rested at least `idle` by `now`.
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    pub(super) fn rested(
        used: std::time::Instant,
        now: std::time::Instant,
        idle: std::time::Duration,
    ) -> bool {
        now.saturating_duration_since(used) >= idle
    }

    pub(super) fn with_backend<R>(
        source: &TextSource,
        run: impl FnOnce(&mut dyn TextBackend) -> R,
    ) -> Result<R, TextError> {
        let mut cached = turn();
        let out = match &source.model_dir {
            Some(dir) => local::backend(&mut cached, dir, &source.provider).map(|b| run(b)),
            None => endpoint(source).map(|mut e| run(&mut e)),
        };
        local::touch(&mut cached);
        out
    }

    /// How soon a question that waits for its turn sees that it was stopped.
    #[cfg(any(target_os = "linux", windows))]
    const LOOK_AGAIN: std::time::Duration = std::time::Duration::from_millis(50);

    #[cfg(any(target_os = "linux", windows))]
    pub(super) fn with_local_model<R>(
        source: &TextSource,
        cancel: &CancelToken,
        run: impl FnOnce(&mut kataglyphis_knowledge::LocalModel<'_>) -> R,
    ) -> Result<Option<R>, kataglyphis_knowledge::KnowledgeError> {
        use std::sync::TryLockError;

        use kataglyphis_knowledge::LocalModel;

        let Some(dir) = &source.model_dir else {
            let mut model = LocalModel::server(endpoint(source)?)?;
            return Ok(Some(run(&mut model)));
        };
        let mut cached = loop {
            // Even when it is free: the loading of a model cannot be interrupted.
            if cancel.is_cancelled() {
                return Ok(None);
            }
            match TURN.try_lock() {
                Ok(turn) => break turn,
                Err(TryLockError::Poisoned(poisoned)) => break poisoned.into_inner(),
                Err(TryLockError::WouldBlock) => std::thread::sleep(LOOK_AGAIN),
            }
        };
        let out = local::backend(&mut cached, dir, &source.provider)
            .map(|model| run(&mut LocalModel::in_process(model)));
        local::touch(&mut cached);
        Ok(Some(out?))
    }

    pub(super) fn generate(
        source: TextSource,
        messages: Vec<TextMessage>,
        options: TextOptions,
        sink: &StreamSink<TextEvent>,
    ) -> Result<(), TextFailure> {
        let (messages, options) = request(messages, &options);
        let mut cached = turn();
        let mut on_text = |text: &str| {
            let _ = sink.add(piece(text));
        };
        let result = match &source.model_dir {
            Some(dir) => after_load(
                cancel_token(),
                || local::backend(&mut cached, dir, &source.provider),
                |backend| backend.generate(&messages, &options, cancel_token(), &mut on_text),
            ),
            None => endpoint(&source).and_then(|mut endpoint| {
                endpoint.generate(&messages, &options, cancel_token(), &mut on_text)
            }),
        };
        local::touch(&mut cached);
        let result = result.map_err(|err| failure(&err))?;
        let _ = sink.add(last(&result, !options.tools.is_empty()));
        Ok(())
    }

    /// Generates unless a cancel came while the model loaded: a backend clears the token as it starts, so that
    /// cancel was lost and the whole answer decoded for a user who had already left.
    pub(super) fn after_load<B>(
        cancel: &CancelToken,
        load: impl FnOnce() -> Result<B, TextError>,
        generate: impl FnOnce(B) -> Result<GenerationResult, TextError>,
    ) -> Result<GenerationResult, TextError> {
        // A cancel from before this turn ended the turn before, or nothing.
        cancel.reset();
        let answered = kataglyphis_text::after_load(cancel, load, generate)?;
        Ok(answered.unwrap_or_else(GenerationResult::cancelled))
    }

    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    mod local {
        use std::sync::Once;
        use std::time::{Duration, Instant};

        use kataglyphis_text::genai::{GenaiGenerator, Provider};
        use kataglyphis_text::TextError;

        /// The last model loaded, kept for the next turn of the conversation until it rests IDLE_UNLOAD.
        pub(super) struct Cached {
            key: (String, Provider),
            generator: GenaiGenerator,
            used: Instant,
        }

        /// Marks the cached model as just used.
        pub(super) fn touch(cached: &mut Option<Cached>) {
            if let Some(cached) = cached.as_mut() {
                cached.used = Instant::now();
            }
        }

        /// Drops a cached model that rested IDLE_UNLOAD; the turn's lock keeps a running one.
        fn unload_if_idle(cached: &mut Option<Cached>, now: Instant) {
            if cached
                .as_ref()
                .is_some_and(|c| super::rested(c.used, now, super::IDLE_UNLOAD))
            {
                *cached = None;
                log::info!(
                    "text: unloaded the local model after {} s unused",
                    super::IDLE_UNLOAD.as_secs()
                );
            }
        }

        /// One watcher for the bridge's life, from the first load: a turn in flight holds the lock, so try_lock skips it.
        fn watch_idle() {
            static WATCHER: Once = Once::new();
            WATCHER.call_once(|| {
                let watcher = std::thread::Builder::new()
                    .name("text-idle-unload".into())
                    .spawn(|| loop {
                        std::thread::sleep(Duration::from_secs(60));
                        if let Ok(mut cached) = super::TURN.try_lock() {
                            unload_if_idle(&mut cached, Instant::now());
                        }
                    });
                if let Err(err) = watcher {
                    log::warn!("text: no idle-unload watcher ({err}); the model stays loaded");
                }
            });
        }

        pub(super) fn provider(name: &str) -> Result<Provider, TextError> {
            name.parse()
        }

        pub(super) fn backend<'a>(
            cached: &'a mut Option<Cached>,
            dir: &str,
            provider_name: &str,
        ) -> Result<&'a mut GenaiGenerator, TextError> {
            let key = (dir.to_string(), provider(provider_name)?);
            if cached.as_ref().is_none_or(|c| c.key != key) {
                *cached = None;
                #[cfg(any(target_os = "linux", windows))]
                kataglyphis_text::genai::set_plugin_registrar(
                    kataglyphis_inference::ort_plugin::register,
                );
                let generator = GenaiGenerator::load(std::path::Path::new(dir), key.1)?;
                *cached = Some(Cached {
                    key,
                    generator,
                    used: Instant::now(),
                });
                watch_idle();
            }
            Ok(&mut cached.as_mut().expect("loaded above").generator)
        }

        pub(super) fn embed(
            cached: &mut Option<Cached>,
            dir: &str,
            provider_name: &str,
            texts: &[String],
        ) -> Result<Vec<Vec<f32>>, TextError> {
            backend(cached, dir, provider_name)?.embed(texts)
        }

        pub(super) fn available() -> bool {
            GenaiGenerator::library_available()
        }

        #[cfg(all(test, target_os = "linux"))]
        mod tests {
            /// The image has no AMD module: the refusal names it before GenAI or the model directory is read.
            #[test]
            fn migraphx_without_its_module_is_refused_and_never_runs_on_the_cpu() {
                let loaded = kataglyphis_inference::ort_runtime::ensure_ort_loaded().is_ok();
                let module = kataglyphis_inference::ort_plugin::module(
                    &kataglyphis_inference::ort_plugin::MIGRAPHX,
                );
                if !loaded || module.is_ok() {
                    return;
                }
                let mut cached = None;
                let refused = super::backend(&mut cached, "/no/such/model", "migraphx")
                    .err()
                    .expect("migraphx loaded without its module");
                assert!(
                    matches!(&refused, super::TextError::ProviderUnavailable(d) if d.contains("libmigraphx-ep.so")),
                    "{refused}"
                );
                assert!(cached.is_none());
            }
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
    mod local {
        use kataglyphis_text::{TextBackend, TextError};

        pub(super) enum Cached {}

        pub(super) fn touch(_: &mut Option<Cached>) {}

        fn unavailable() -> TextError {
            TextError::LibraryUnavailable(
                "the chain's ONNX Runtime GenAI exists for Linux, Windows and Android only; use an endpoint"
                    .into(),
            )
        }

        pub(super) fn backend<'a>(
            _: &'a mut Option<Cached>,
            _: &str,
            _: &str,
        ) -> Result<&'a mut dyn TextBackend, TextError> {
            Err(unavailable())
        }

        pub(super) fn embed(
            _: &mut Option<Cached>,
            _: &str,
            _: &str,
            _: &[String],
        ) -> Result<Vec<Vec<f32>>, TextError> {
            Err(unavailable())
        }

        pub(super) fn available() -> bool {
            false
        }
    }

    pub(super) fn local_available() -> bool {
        local::available()
    }
}

/// The web build has no file system for a model and no blocking socket for an endpoint; Dart talks to it there.
#[cfg(target_arch = "wasm32")]
mod enabled {
    use super::{TextEvent, TextFailure, TextFailureKind, TextMessage, TextOptions, TextSource};
    use crate::frb_generated::StreamSink;

    const WEB: &str = "the web build reaches language models from Dart, not through this bridge";

    /// The native build's `kind: text` form; this build has no library to run one.
    pub(super) fn describe(err: String) -> String {
        format!("library_unavailable: {err}")
    }

    pub(super) fn cancel() {}

    pub(super) fn local_available() -> bool {
        false
    }

    pub(super) fn generate(
        _: TextSource,
        _: Vec<TextMessage>,
        _: TextOptions,
        _: &StreamSink<TextEvent>,
    ) -> Result<(), TextFailure> {
        Err(TextFailure {
            kind: TextFailureKind::LibraryUnavailable,
            message: WEB.into(),
            http_status: None,
        })
    }

    pub(super) fn embed(_: TextSource, _: Vec<String>) -> Result<Vec<Vec<f32>>, String> {
        Err(WEB.into())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use kataglyphis_text::{FinishReason, GenerationResult};

    #[test]
    fn text_providers_are_genai_s_names_for_the_devices_that_load() {
        let device = |name: &str, loads: bool| crate::api::onnx::InferenceDevice {
            name: name.into(),
            kind: "gpu".into(),
            adapter: None,
            loads,
            reason: (!loads).then(|| "absent".into()),
        };
        let devices = [
            device("cpu", true),
            device("cuda", false),
            device("directml", true),
            device("xnnpack", true),
            device("migraphx", true),
        ];
        assert_eq!(text_providers_of(&devices), ["cpu", "dml", "migraphx"]);
        assert_eq!(
            text_providers_of(&[device("cuda", true)]),
            ["cuda"],
            "a loading CUDA is offered"
        );
        assert!(
            text_providers_of(&[device("cuda", false), device("cuda:1", true)]).is_empty(),
            "GenAI cannot be told to take the second card"
        );
        #[cfg(any(target_os = "linux", target_os = "android", windows))]
        for name in text_providers() {
            assert!(
                name.parse::<kataglyphis_text::genai::Provider>().is_ok(),
                "{name}"
            );
        }
    }

    #[test]
    #[cfg(any(target_os = "linux", target_os = "android", windows))]
    fn a_local_model_counts_as_rested_from_the_idle_time_on() {
        let used = std::time::Instant::now();
        let idle = enabled::IDLE_UNLOAD;
        assert!(!enabled::rested(used, used, idle));
        assert!(!enabled::rested(
            used,
            used + idle - std::time::Duration::from_secs(1),
            idle
        ));
        assert!(enabled::rested(used, used + idle, idle));
        // A clock read before the use is no rest at all.
        assert!(!enabled::rested(used + idle, used, idle));
    }

    #[test]
    fn the_default_options_are_the_contracts() {
        let options = text_default_options();
        assert_eq!(
            (options.max_new_tokens, options.temperature, options.top_k),
            (128, 0.0, 50)
        );
        assert_eq!((options.seed, options.json_schema), (None, None));
        assert!(options.stop.is_empty());
    }

    #[test]
    fn a_cancel_while_the_model_loads_ends_the_turn_before_a_token_is_decoded() {
        use kataglyphis_text::CancelToken;
        let cancel = CancelToken::default();
        // Left over from a press while nothing ran: it must not end this turn.
        cancel.cancel();
        let stale = enabled::after_load(
            &cancel,
            || Ok(()),
            |()| {
                Ok(GenerationResult {
                    text: "x".into(),
                    tokens: vec![1],
                    finish_reason: FinishReason::Stop,
                    prompt_tokens: 1,
                    completion_tokens: 1,
                    time_to_first_token_ms: 0.0,
                    decode_tokens_per_second: 0.0,
                    thinking_chars: 0,
                    thinking: String::new(),
                    tool_calls: Vec::new(),
                    server_reason: None,
                })
            },
        )
        .unwrap();
        assert_eq!(stale.finish_reason, FinishReason::Stop);

        let during = enabled::after_load(
            &cancel,
            || {
                cancel.cancel();
                Ok(())
            },
            |()| panic!("generated for a user who cancelled while the model loaded"),
        )
        .unwrap();
        assert_eq!(during.finish_reason, FinishReason::Cancelled);
        assert_eq!(
            enabled::done(&during).finish_reason,
            Some(TextFinishReason::Cancelled)
        );
    }

    #[test]
    fn the_done_event_carries_the_finish_reason_and_the_figures() {
        let result = GenerationResult {
            text: "x".into(),
            tokens: vec![1],
            finish_reason: FinishReason::Cancelled,
            prompt_tokens: 3,
            completion_tokens: 1,
            time_to_first_token_ms: 2.5,
            decode_tokens_per_second: 0.0,
            thinking_chars: 4,
            thinking: String::new(),
            tool_calls: Vec::new(),
            server_reason: None,
        };
        let event = enabled::last(&result, false);
        assert_eq!(event.kind, TextEventKind::Done);
        assert_eq!(event.finish_reason, Some(TextFinishReason::Cancelled));
        assert_eq!(
            (event.prompt_tokens, event.completion_tokens),
            (Some(3), Some(1))
        );
        assert_eq!((event.thinking_chars, event.failure), (Some(4), None));
    }

    #[test]
    fn a_reply_without_words_ends_as_the_kind_no_answer() {
        let mut result = GenerationResult {
            text: " ".into(),
            tokens: vec![1],
            finish_reason: FinishReason::Length,
            prompt_tokens: 3,
            completion_tokens: 1,
            time_to_first_token_ms: 2.5,
            decode_tokens_per_second: 0.0,
            thinking_chars: 0,
            thinking: String::new(),
            tool_calls: Vec::new(),
            server_reason: None,
        };
        let event = enabled::last(&result, true);
        assert_eq!(event.kind, TextEventKind::Failed);
        let failure = event.failure.unwrap();
        assert_eq!(
            (failure.kind, failure.message),
            (
                TextFailureKind::NoAnswer,
                result.no_answer("max_new_tokens").unwrap()
            )
        );
        result.tool_calls = vec![kataglyphis_text::ToolCall::default()];
        assert_eq!(enabled::last(&result, true).kind, TextEventKind::Done);
        assert_eq!(
            enabled::last(&result, false).kind,
            TextEventKind::Failed,
            "nobody runs the call of a chat without tools"
        );
    }

    #[test]
    fn a_failure_keeps_its_kind_its_sentence_and_an_endpoints_status() {
        use kataglyphis_text::TextError;
        let status = TextError::EndpointStatus(503, "busy".into());
        assert_eq!(
            enabled::failure(&status),
            TextFailure {
                kind: TextFailureKind::EndpointStatus,
                message: "the endpoint answered HTTP 503: busy".into(),
                http_status: Some(503),
            }
        );
        let load = enabled::failure(&TextError::ModelLoadFailed("x".into()));
        assert_eq!(
            (load.kind, load.message.as_str(), load.http_status),
            (
                TextFailureKind::ModelLoadFailed,
                "the model directory could not be loaded: x",
                None
            )
        );
        let long = enabled::failure(&TextError::ContextLengthExceeded("y".into()));
        assert_eq!(long.kind, TextFailureKind::ContextLengthExceeded);
    }

    fn endpoint_source(base_url: &str) -> TextSource {
        TextSource {
            model_dir: None,
            provider: "cpu".into(),
            base_url: Some(base_url.into()),
            backend: None,
            backends_path: None,
            model: Some("m".into()),
            api_key: Some("app-key".into()),
        }
    }

    #[test]
    fn an_endpoint_source_keeps_its_url_model_and_key() {
        let endpoint = enabled::endpoint(&endpoint_source("http://127.0.0.1:18200/")).unwrap();
        assert_eq!(endpoint.base_url, "http://127.0.0.1:18200");
        assert_eq!(endpoint.model.as_deref(), Some("m"));
        assert_eq!(endpoint.api_key.as_deref(), Some("app-key"));
    }

    #[test]
    fn embedding_from_a_closed_port_is_an_error_not_an_empty_answer() {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let refused = text_embed(
            endpoint_source(&format!("http://127.0.0.1:{port}")),
            vec!["a".into()],
        )
        .unwrap_err();
        assert!(refused.contains("unreachable"), "{refused}");
    }

    #[test]
    fn embedding_with_a_model_directory_never_falls_back_to_the_endpoint() {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let source = TextSource {
            model_dir: Some("/absent/model".into()),
            ..endpoint_source(&format!("http://127.0.0.1:{port}"))
        };
        let refused = text_embed(source, vec!["a".into()]).unwrap_err();
        assert!(!refused.contains("unreachable"), "{refused}");
    }

    #[test]
    fn availability_and_cancel_answer_without_a_running_generation() {
        let _ = text_local_available();
        text_cancel();
    }

    #[test]
    fn messages_and_options_map_onto_the_text_crate() {
        let (messages, options) = enabled::request(
            vec![
                TextMessage {
                    role: "system".into(),
                    content: "be brief".into(),
                    tool_calls: Vec::new(),
                    tool_call_id: None,
                },
                TextMessage {
                    role: "assistant".into(),
                    content: String::new(),
                    tool_calls: vec![TextToolCall {
                        id: "call_1".into(),
                        name: "look".into(),
                        arguments: "{}".into(),
                    }],
                    tool_call_id: None,
                },
                TextMessage {
                    role: "tool".into(),
                    content: "a cat".into(),
                    tool_calls: Vec::new(),
                    tool_call_id: Some("call_1".into()),
                },
            ],
            &TextOptions {
                max_new_tokens: 7,
                temperature: 0.5,
                top_p: 0.9,
                top_k: 3,
                seed: Some(11),
                json_schema: Some(r#"{"type":"object"}"#.into()),
                stop: vec!["END".into()],
                tools: vec![super::TextTool {
                    name: "look".into(),
                    description: "What the camera sees.".into(),
                    parameters: r#"{"type":"object"}"#.into(),
                    acts: false,
                }],
                tool_choice: TextToolChoice::Function,
                tool_choice_name: Some("look".into()),
            },
        );
        assert_eq!(messages[1].tool_calls[0].name, "look");
        assert_eq!(messages[2].tool_call_id.as_deref(), Some("call_1"));
        assert_eq!(options.tools[0].name, "look");
        assert_eq!(
            options.tool_choice,
            kataglyphis_text::ToolChoice::Function("look".into())
        );
        assert_eq!(
            (messages[0].role.as_str(), messages[0].content.as_str()),
            ("system", "be brief")
        );
        assert_eq!((options.max_new_tokens, options.top_k), (7, 3));
        assert_eq!(options.seed, Some(11));
        assert_eq!(options.json_schema.as_deref(), Some(r#"{"type":"object"}"#));
        assert_eq!(options.stop, ["END"]);
    }
}
