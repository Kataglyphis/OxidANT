//! `knowledge`: names folders, reads them, and answers questions about them with a model on this computer.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

mod answers;
mod ask;
mod measure;
mod model;
mod read;
mod understand;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use kataglyphis_knowledge::{
    default_dir, Control, Held, Knowledge, KnowledgeError, Missing, NewSource, State, LOG_TALKERS,
};

#[derive(Parser)]
#[command(
    name = "knowledge",
    version,
    about = "Answers questions about your own files, on this computer."
)]
struct Cli {
    /// The folder of the index; the app's own when absent. It must lie on this computer's disk.
    #[arg(long, global = true)]
    index: Option<PathBuf>,
    #[command(flatten)]
    meaning: model::MeaningArgs,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Names a folder. Nothing in it is opened before `approve`.
    Add(AddArgs),
    /// Lists the files of the sources and counts them; opens none.
    Look {
        /// Numbers from `status`; all when absent.
        sources: Vec<u32>,
        /// Believe that files which are gone were deleted, however many they are.
        #[arg(long)]
        accept_missing: bool,
    },
    /// Allows the files of a source to be read.
    Approve {
        source: u32,
        /// Marks one more folder as `add --apart` does; repeatable.
        #[arg(long)]
        apart: Vec<String>,
        /// Marks the mass folders the last `look` proposed.
        #[arg(long)]
        apart_proposed: bool,
    },
    /// Reads every waiting file. Starts itself again after a file that crashes it; Ctrl+C stops it cleanly.
    Read {
        #[arg(long, hide = true)]
        in_process: bool,
    },
    /// Prepares the search by meaning with the model of `--meaning` or `--meaning-dir`; takes days for a large index and
    /// goes on where it was.
    Understand {
        /// Tries again what failed; after a change of the model, forgets the old points and makes all of them new.
        #[arg(long)]
        again: bool,
    },
    /// Counts the files by kind and state.
    Status,
    /// Answers a question from the files, or only lists the passages that fit.
    Ask(ask::AskArgs),
    /// Measures the search with a file of questions, which a model on this computer can write. Prints numbers only.
    Measure(measure::MeasureArgs),
    /// Forgets a source and erases its text from the index. The files themselves are never touched.
    Remove { source: u32 },
}

#[derive(Args)]
struct AddArgs {
    folder: PathBuf,
    /// Shown under an answer; the folder's own name when absent.
    #[arg(long, default_value = "")]
    name: String,
    /// A folder below it nobody shall find anything from; repeatable.
    #[arg(long)]
    skip: Vec<String>,
    /// A folder below it with masses of files, searched beside the letters and contracts; repeatable.
    #[arg(long)]
    apart: Vec<String>,
}

fn main() -> ExitCode {
    let env = env_logger::Env::default().default_filter_or("warn");
    let mut log = env_logger::Builder::from_env(env);
    // RUST_LOG alone does not wake them.
    for talker in LOG_TALKERS {
        log.filter_module(talker, log::LevelFilter::Off);
    }
    log.init();
    let cli = Cli::parse();
    let is_reader = matches!(cli.command, Command::Read { in_process: true });
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("knowledge: {e:#}");
            if is_reader {
                ExitCode::from(read::FAILED)
            } else {
                ExitCode::FAILURE
            }
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let dir = cli.index.or_else(default_dir);
    let dir = dir.context("no folder for the index: name one with --index")?;
    if let Command::Read { in_process: false } = cli.command {
        return read::supervise(&dir);
    }
    let mut knowledge = Knowledge::open(&dir)?;
    if let Some(embedder) = cli.meaning.embedder()? {
        knowledge = knowledge.with_meaning(embedder);
    }
    match cli.command {
        Command::Add(args) => {
            let source = NewSource {
                id: None,
                name: args.name,
                root: args
                    .folder
                    .to_str()
                    .context("the folder's name is no Unicode")?
                    .into(),
                skip: args.skip,
                apart: args.apart,
                approved: false,
            };
            println!("source {}", knowledge.put_source(&source)?);
        }
        Command::Look {
            sources,
            accept_missing,
        } => look(&knowledge, &sources, accept_missing)?,
        Command::Approve {
            source,
            apart,
            apart_proposed,
        } => approve(&knowledge, source, apart, apart_proposed)?,
        Command::Read { .. } => return read::in_process(&knowledge),
        Command::Understand { again } => {
            if again {
                knowledge.forget_meaning(&Control::default())?;
            }
            return understand::understand(&knowledge);
        }
        Command::Status => status(&knowledge)?,
        Command::Ask(args) => ask::ask(&knowledge, args)?,
        Command::Measure(args) => measure::measure(&knowledge, args)?,
        Command::Remove { source } => remove(&knowledge, source)?,
    }
    Ok(ExitCode::SUCCESS)
}

/// Nobody finds the source from now on. A job of another program may go on for hours, so its text may have to stay until then.
fn remove(knowledge: &Knowledge, source: u32) -> Result<()> {
    knowledge.remove_source(source)?;
    match knowledge.settle(&Control::default()) {
        Err(KnowledgeError::IndexBusy) => println!(
            "source {source} is taken out; another program is using the index, so the next `look` erases its text"
        ),
        report => {
            let report = report?;
            println!(
                "{} files and {} texts erased",
                report.files_erased, report.texts_erased
            );
        }
    }
    Ok(())
}

fn look(knowledge: &Knowledge, only: &[u32], accept_missing: bool) -> Result<()> {
    let known = knowledge.sources()?;
    let missing = if accept_missing {
        Missing::Forget
    } else {
        Missing::Ask
    };
    for source in known
        .iter()
        .filter(|s| only.is_empty() || only.contains(&s.id))
    {
        let report = knowledge.look(source.id, missing, &Control::default())?;
        println!("{} {}: {} files", source.id, source.name, report.files);
        match report.held {
            Some(Held::NothingFound) => println!("  nothing found where files were; kept them all"),
            Some(Held::ManyMissing { missing, known }) => {
                println!(
                    "  {missing} of {known} files are gone; kept them. If you deleted them: look --accept-missing"
                );
            }
            Some(Held::Stopped) | None => {}
        }
        for folder in &report.crowded {
            let folder = if folder.is_empty() {
                "the whole source"
            } else {
                folder
            };
            println!("  a mass folder, better approved with --apart-proposed: {folder}");
        }
    }
    knowledge.settle(&Control::default())?;
    Ok(())
}

fn approve(knowledge: &Knowledge, id: u32, mut more: Vec<String>, proposed: bool) -> Result<()> {
    if proposed {
        let known = knowledge.sources()?.into_iter();
        more.extend(
            known
                .filter(|source| source.id == id)
                .flat_map(|source| source.crowded),
        );
    }
    knowledge.change_source(id, |source| {
        source.apart.extend_from_slice(&more);
        source.approved = true;
    })?;
    Ok(())
}

fn status(knowledge: &Knowledge) -> Result<()> {
    let meaning = knowledge.meaning()?;
    if let Some(model) = &meaning.model {
        println!(
            "{model} understood {} of {} passages",
            meaning.understood, meaning.passages
        );
    }
    for (why, passages) in &meaning.failed {
        println!("  no point for {passages} passages: {why}");
    }
    for status in knowledge.status()? {
        let source = &status.source;
        let approved = if source.approved {
            ""
        } else {
            " (not approved)"
        };
        println!("{} {}{approved}: {}", source.id, source.name, source.root);
        if !source.apart.is_empty() {
            println!("  {} folders apart", source.apart.len());
        }
        for count in &status.counts {
            println!(
                "  {:?} {:?}: {} files, {} MB",
                count.kind,
                count.state,
                count.files,
                count.bytes >> 20
            );
        }
        if status
            .counts
            .iter()
            .any(|count| count.state == State::Error)
        {
            for (why, files) in knowledge.problems(source.id)? {
                println!("  error {why}: {files}");
            }
        }
    }
    Ok(())
}
