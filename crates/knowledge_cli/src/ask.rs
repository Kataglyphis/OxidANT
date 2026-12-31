//! `knowledge ask`: the passages first, then the answer as it is written.

use std::io::Write;

use anyhow::Result;
use clap::{Args, ValueEnum};
use kataglyphis_knowledge::{
    Answered, Ask, AskEvent, FileRef, Found, Knowledge, Language, Step, StepKind,
};
use kataglyphis_text::CancelToken;

use crate::answers::not_certain;
use crate::model::ModelArgs;

#[derive(Args)]
pub struct AskArgs {
    question: String,
    /// Only list the passages and files that fit; asks no model.
    #[arg(long)]
    find: bool,
    #[command(flatten)]
    model: ModelArgs,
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

/// What a step did, in one line.
fn step_line(step: &Step) -> String {
    let Step { about, files, .. } = step;
    match step.kind {
        StepKind::Search => format!("searched again: {about}"),
        StepKind::Count => format!("counted: {files} files, {about}"),
        StepKind::List => format!("listed: {files} files, {about}"),
        StepKind::Newest => format!("the newest of {files} files first: {about}"),
        StepKind::Oldest => format!("the oldest of {files} files first: {about}"),
        StepKind::ReadOn => format!("read on in [{}]", step.place.unwrap_or(1)),
    }
}

fn show(out: &mut impl Write, found: &Found, excerpts: bool) -> std::io::Result<()> {
    if let Some(step) = found.steps.last() {
        writeln!(out, "{}", step_line(step))?;
    }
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
    if let Some(why) = &found.words_only {
        writeln!(out, "searched by words only: {why}")?;
    }
    writeln!(out)
}

/// Under an answer: the lines it comes from, or that it is not certain.
fn show_check(out: &mut impl Write, answered: &Answered) -> std::io::Result<()> {
    if let Some(unsure) = &answered.unsure {
        return writeln!(out, "\n{}", not_certain(unsure));
    }
    for evidence in &answered.evidence {
        for line in &evidence.lines {
            let line = evidence.excerpt[line.clone()].replace('\n', " ");
            writeln!(out, "    [{}] {line}", evidence.place)?;
        }
    }
    Ok(())
}

pub fn ask(knowledge: &Knowledge, args: AskArgs) -> Result<()> {
    let mut stdout = std::io::stdout().lock();
    if args.find {
        show(&mut stdout, &knowledge.find(&args.question, None)?, true)?;
        return Ok(());
    }
    let mut in_process = args.model.load()?;
    let mut model = args.model.local(&mut in_process)?;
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
        ..Ask::default()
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
    if answered.text.is_empty() && answered.shown == 0 {
        writeln!(stdout, "\nNothing in your files fits this question.")?;
    }
    writeln!(stdout)?;
    show_check(&mut stdout, &answered)?;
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
