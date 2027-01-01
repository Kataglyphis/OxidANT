//! Which model on this computer a command asks.

use std::path::PathBuf;

use anyhow::Result;
use clap::Args;
use kataglyphis_knowledge::{LocalEmbedder, LocalModel};
use kataglyphis_text::endpoint::{Endpoint, EndpointChoice};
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

/// The model for search by meaning. It stays the one the index was understood with.
#[derive(Args)]
pub struct MeaningArgs {
    /// A model for embeddings on this computer's server; without this or `--meaning-dir` a search knows words only.
    #[arg(long, global = true, value_name = "MODEL")]
    meaning: Option<String>,
    /// The folder of a model for embeddings that runs in this program, called as its archive unpacks it.
    #[arg(
        long,
        global = true,
        value_name = "FOLDER",
        conflicts_with_all = ["meaning", "meaning_url"]
    )]
    meaning_dir: Option<PathBuf>,
    /// The server of `--meaning`.
    #[arg(
        long,
        global = true,
        default_value = "http://127.0.0.1:11434",
        value_name = "URL"
    )]
    meaning_url: String,
}

impl MeaningArgs {
    pub fn embedder(self) -> Result<Option<LocalEmbedder>> {
        if let Some(folder) = self.meaning_dir {
            // "." has no name of its own.
            let folder = std::path::absolute(folder)?;
            let name = folder.file_name().unwrap_or_default();
            let model = LocalEmbedder::inside(&name.to_string_lossy(), &folder)?;
            return Ok(Some(model));
        }
        let Some(model) = self.meaning else {
            return Ok(None);
        };
        let mut endpoint = Endpoint::new(self.meaning_url);
        endpoint.model = Some(model);
        Ok(Some(LocalEmbedder::server(endpoint)?))
    }
}

impl ModelArgs {
    /// The model of `--model-dir`, for [`Self::local`].
    pub fn load(&self) -> Result<Option<GenaiGenerator>> {
        let Some(dir) = &self.model_dir else {
            return Ok(None);
        };
        Ok(Some(GenaiGenerator::load(dir, Provider::Cpu)?))
    }

    /// The folder's name of `--model-dir`.
    pub fn dir_name(&self) -> Option<String> {
        let name = self.model_dir.as_ref()?.file_name()?;
        Some(name.to_string_lossy().into_owned())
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
