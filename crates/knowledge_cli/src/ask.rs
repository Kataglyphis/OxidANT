//! `knowledge ask`: the passages first, then the answer as it is written.

use std::io::Write;
use std::path::PathBuf;

use anyhow::Result;
use clap::{Args, ValueEnum};
use kataglyphis_knowledge::{Ask, AskEvent, FileRef, Found, Knowledge, Language, LocalModel};
use kataglyphis_text::endpoint::EndpointChoice;
use kataglyphis_text::genai::{GenaiGenerator, Provider};
use kataglyphis_text::CancelToken;

#[derive(Args)]
pub struct AskArgs {
    question: String,
    /// Only list the passages and files that fit; asks no model.
    #[arg(long)]
    find: bool,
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
    #[arg(long, value_enum, default_value_t = AnswerLanguage::Auto)]
    language: AnswerLanguage,
    /// What the model can hold, the answer included.
    #[arg(long, default_value_t = 4_096)]
    context_tokens: u32,
    #[arg(long, default_value_t = 300)]
    max_new_tokens: u32,
}

#[derive(Clone, Copy, ValueEnum)]
enum AnswerLanguage {
    Auto,
    De,
    En,
}

fn line(file: &FileRef) -> String {
    format!("{}: {}", file.source, file.path)
}

fn show(out: &mut impl Write, found: &Found, excerpts: bool) -> std::io::Result<()> {
    for (i, place) in found.places.iter().enumerate() {
        write!(out, "[{}] {}", i + 1, line(&place.file))?;
        if let Some(page) = place.page {
            write!(out, ", page {page}")?;
        }
        if place.also > 0 {
            write!(out, " (also in {} other places)", place.also)?;
        }
        writeln!(out)?;
        if excerpts {
            writeln!(out, "    {}\n", place.excerpt.replace('\n', "\n    "))?;
        }
    }
    for file in &found.by_name {
        writeln!(out, "name  {}", line(file))?;
    }
    for file in &found.withheld {
        writeln!(
            out,
            "withheld, it gives orders to the model: {}",
            line(file)
        )?;
    }
    writeln!(out)
}

pub fn ask(knowledge: &Knowledge, args: AskArgs) -> Result<()> {
    let mut stdout = std::io::stdout().lock();
    if args.find {
        show(&mut stdout, &knowledge.find(&args.question, None)?, true)?;
        return Ok(());
    }
    let mut in_process = match &args.model_dir {
        Some(dir) => Some(GenaiGenerator::load(dir, Provider::Cpu)?),
        None => None,
    };
    let mut model = match &mut in_process {
        Some(model) => LocalModel::in_process(model),
        None => LocalModel::server(
            EndpointChoice {
                base_url: args.base_url,
                backend: args.backend,
                registry: None,
                model: args.model,
            }
            .resolve()?,
        )?,
    };
    let ask = Ask {
        question: args.question,
        before: None,
        language: match args.language {
            AnswerLanguage::Auto => Language::Auto,
            AnswerLanguage::De => Language::German,
            AnswerLanguage::En => Language::English,
        },
        context_tokens: args.context_tokens,
        max_new_tokens: args.max_new_tokens,
    };
    let cancel = CancelToken::default();
    let mut failed = None;
    let answered = knowledge.ask(&mut model, &ask, &cancel, &mut |event| {
        let written = match event {
            AskEvent::Sources(found) => show(&mut stdout, found, false),
            AskEvent::Piece(piece) => stdout
                .write_all(piece.as_bytes())
                .and_then(|()| stdout.flush()),
        };
        if let Err(e) = written {
            failed.get_or_insert(e);
            cancel.cancel();
        }
    })?;
    if let Some(e) = failed {
        return Err(e.into());
    }
    if answered.shown == 0 {
        writeln!(stdout, "Nothing in your files fits this question.")?;
    }
    writeln!(stdout)?;
    eprintln!(
        "{} of the passages shown, cited {:?}, {} prompt tokens, {} new, finish {}",
        answered.shown,
        answered.cited,
        answered.prompt_tokens,
        answered.completion_tokens,
        answered.finish.as_str()
    );
    Ok(())
}
