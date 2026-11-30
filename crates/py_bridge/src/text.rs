//! The chain GenAI's generation pulled piece by piece on the caller's thread, as AccelerANTgine's bridge drives it: a
//! Python iterator is a pull, and a cancel token reaches it from any thread.

use std::path::Path;

use kataglyphis_text::genai::{self, GenaiGenerator, Pulled};
use kataglyphis_text::ChatMessage;

pub use kataglyphis_text::genai::Provider;
pub use kataglyphis_text::{
    CancelToken, FinishReason, GenerationOptions, GenerationResult, TextError,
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
    /// Loads `model_dir` on `provider` (`cpu`, `cuda` or `dml`); another name is refused before the library loads.
    pub fn load(model_dir: &Path, provider: &str) -> Result<Self, TextError> {
        let provider: Provider = provider.trim().to_ascii_lowercase().parse()?;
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
        let chat: Vec<ChatMessage> = messages
            .iter()
            .map(|(role, content)| ChatMessage::new(role.clone(), content.clone()))
            .collect();
        self.engine.start(&chat, options, &self.cancel)
    }

    /// Decodes up to the answer's next text, or to the end, whose pull carries the result.
    pub fn pull(&mut self) -> Result<Pulled, TextError> {
        self.engine.pull()
    }

    /// A token that ends this generator's generations at their next pull, from any thread.
    pub fn cancel_token(&self) -> CancelToken {
        self.cancel.clone()
    }
}

/// The finish reason's name, as the app's `TextFinishReason` spells it.
pub fn finish_name(reason: FinishReason) -> &'static str {
    match reason {
        FinishReason::Stop => "stop",
        FinishReason::Length => "length",
        FinishReason::Cancelled => "cancelled",
    }
}

/// The error kind's name, snake case as the app's `TextFailureKind`; a new kind fails to compile here.
pub fn error_kind(error: &TextError) -> &'static str {
    match error {
        TextError::LibraryUnavailable(_) => "library_unavailable",
        TextError::ModelLoadFailed(_) => "model_load_failed",
        TextError::ProviderUnavailable(_) => "provider_unavailable",
        TextError::TokenizerFailed(_) => "tokenizer_failed",
        TextError::ChatTemplateFailed(_) => "chat_template_failed",
        TextError::EncodeFailed(_) => "encode_failed",
        TextError::InvalidOptions(_) => "invalid_options",
        TextError::GenerationFailed(_) => "generation_failed",
        TextError::EndpointUnreachable(_) => "endpoint_unreachable",
        TextError::EndpointStatus(..) => "endpoint_status",
        TextError::EndpointTimedOut(_) => "endpoint_timed_out",
        TextError::StreamLineTooLong(_) => "stream_line_too_long",
        TextError::JsonSchemaUnsupported(_) => "json_schema_unsupported",
        TextError::EmbeddingsUnsupported(_) => "embeddings_unsupported",
        TextError::ContextLengthExceeded(_) => "context_length_exceeded",
    }
}

#[cfg(test)]
mod tests;
