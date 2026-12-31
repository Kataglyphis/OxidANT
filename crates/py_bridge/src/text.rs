//! The chain GenAI's generation pulled piece by piece on the caller's thread, as AccelerANTgine's bridge drives it: a
//! Python iterator is a pull, and a cancel token reaches it from any thread. An [`endpoint`] answers a whole turn instead.

use std::path::Path;

use kataglyphis_text::genai::{self, GenaiGenerator, Pulled};
use kataglyphis_text::ChatMessage;

pub use kataglyphis_text::endpoint::Endpoint;
pub use kataglyphis_text::genai::Provider;
pub use kataglyphis_text::{
    CancelToken, FinishReason, GenerationOptions, GenerationResult, TextBackend, TextError,
};

/// The providers GenAI has a route to, as `TextSource::provider` names them.
pub const PROVIDERS: [&str; 3] = ["cpu", "cuda", "dml"];

/// Whether the chain GenAI is found, verified and bound in this process; the first call loads it.
pub fn available() -> bool {
    GenaiGenerator::library_available()
}

/// GenAI's own words for the last failure on this thread, `<step>: <message>`, once.
pub fn take_genai_failure() -> Option<String> {
    genai::take_genai_failure()
}

/// One loaded model directory, one generation at a time.
pub struct Generator {
    engine: GenaiGenerator,
    cancel: CancelToken,
}

impl Generator {
    /// Loads `model_dir` on `provider` (`cpu`, `cuda`, `dml` or `migraphx`); another name is refused before the library loads.
    pub fn load(model_dir: &Path, provider: &str) -> Result<Self, TextError> {
        let name = provider.trim().to_ascii_lowercase();
        let provider: Provider = name.parse()?;
        #[cfg(any(target_os = "linux", windows))]
        kataglyphis_text::genai::set_plugin_registrar(kataglyphis_inference::ort_plugin::register);
        // Only Linux and Windows have a registrar; elsewhere GenAI would load and read the model before refusing the name.
        if cfg!(not(any(target_os = "linux", windows))) && provider.plugin().is_some() {
            return Err(TextError::ProviderUnavailable(format!(
                "{name} needs a plugin module, and only Linux and Windows register one"
            )));
        }
        Ok(Self {
            engine: GenaiGenerator::load(model_dir, provider)?,
            cancel: CancelToken::default(),
        })
    }

    /// Starts a generation over `(role, content)` turns, dropping one left unfinished.
    pub fn start(
        &mut self,
        messages: &[(String, String)],
        options: &GenerationOptions,
    ) -> Result<(), TextError> {
        self.engine.start(&chat(messages), options, &self.cancel)
    }

    /// Decodes up to the answer's next text, or to the end, whose pull carries the result.
    pub fn pull(&mut self) -> Result<Pulled, TextError> {
        self.engine.pull()
    }

    /// The loaded model as the backend an agent's run drives; it drops a generation left unfinished.
    pub fn backend(&mut self) -> &mut dyn TextBackend {
        &mut self.engine
    }

    /// A token that ends this generator's generations at their next pull, from any thread.
    pub fn cancel_token(&self) -> CancelToken {
        self.cancel.clone()
    }
}

/// `(role, content)` turns as the backends take them.
pub(crate) fn chat(messages: &[(String, String)]) -> Vec<ChatMessage> {
    messages
        .iter()
        .map(|(role, content)| ChatMessage::new(role.clone(), content.clone()))
        .collect()
}

/// A server with OpenAI's chat API, such as `orchestrant-serve`; `base_url` ends before its `/v1`.
pub fn endpoint(base_url: &str, model: Option<String>, api_key: Option<String>) -> Endpoint {
    Endpoint {
        model,
        api_key,
        ..Endpoint::new(base_url)
    }
}

/// One whole turn of `backend`, each piece through `on_text`; `cancel` ends it after its current one.
pub fn generate(
    backend: &mut dyn TextBackend,
    messages: &[(String, String)],
    options: &GenerationOptions,
    cancel: &CancelToken,
    on_text: &mut dyn FnMut(&str),
) -> Result<GenerationResult, TextError> {
    backend.generate(&chat(messages), options, cancel, on_text)
}

/// The finish reason's name, as the app's `TextFinishReason` spells it.
pub fn finish_name(reason: FinishReason) -> &'static str {
    reason.as_str()
}

/// The error kind's name, snake case as the app's `TextFailureKind`.
pub fn error_kind(error: &TextError) -> &'static str {
    error.kind()
}

#[cfg(test)]
mod tests;
