//! Which model on this computer a command asks.

use std::path::PathBuf;

use anyhow::Result;
use clap::Args;
use kataglyphis_knowledge::LocalModel;
use kataglyphis_text::endpoint::EndpointChoice;
use kataglyphis_text::genai::{GenaiGenerator, Provider};

#[derive(Args)]
pub struct ModelArgs {
    /// The model server on this computer; LLM_BASE_URL, OLLAMA_BASE_URL or backends.json when absent.
    #[arg(long, conflicts_with = "model_dir")]
    base_url: Option<String>,
    /// A backend named in backends.json.
    #[arg(long, conflicts_with = "model_dir")]
    backend: Option<String>,
    #[arg(long)]
    model: Option<String>,
    /// A GenAI model directory, run in this process.
    #[arg(long)]
    model_dir: Option<PathBuf>,
}

impl ModelArgs {
    /// The model of `--model-dir`, for [`Self::local`].
    pub fn load(&self) -> Result<Option<GenaiGenerator>> {
        let Some(dir) = &self.model_dir else {
            return Ok(None);
        };
        Ok(Some(GenaiGenerator::load(dir, Provider::Cpu)?))
    }

    pub fn local(self, in_process: &mut Option<GenaiGenerator>) -> Result<LocalModel<'_>> {
        if let Some(model) = in_process {
            return Ok(LocalModel::in_process(model));
        }
        let choice = EndpointChoice {
            base_url: self.base_url,
            backend: self.backend,
            registry: None,
            model: self.model,
        };
        Ok(LocalModel::server(choice.resolve()?)?)
    }
}
