//! `knowledge measure`: how often a question finds its file, in numbers.

use std::io::Write;
use std::time::Instant;

use anyhow::Result;
use clap::Args;
use kataglyphis_knowledge::{Knowledge, Measure, Measured, Probe};
use kataglyphis_text::CancelToken;

use crate::model::ModelArgs;

#[derive(Args)]
pub struct MeasureArgs {
    /// How many questions the model writes, each from another file.
    #[arg(long, default_value_t = 20)]
    questions: usize,
    /// Another number draws other files; the same one repeats the draw on an unchanged index.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Also print each question with its file. They quote your files.
    #[arg(long)]
    show: bool,
    #[command(flatten)]
    model: ModelArgs,
}

fn line(number: usize, probe: &Probe) -> String {
    let result = match probe.place {
        Some(place) => format!("place {place}"),
        None if probe.answered_elsewhere => "missed, another passage answers".into(),
        None => "missed".into(),
    };
    format!("{number}: {result}")
}

fn summary(measured: &Measured) -> String {
    let Measured {
        questions,
        found,
        first,
        answered_elsewhere,
        by_name,
        declined,
        without_passage,
    } = measured;
    let missed = questions - found;
    format!(
        "{questions} questions: right file among the places {found}, in the first place {first}\n\
         {missed} missed: another passage answers {answered_elsewhere}, listed by name {by_name}\n\
         not asked: {declined} passages the model declined, {without_passage} files without a passage"
    )
}

pub fn measure(knowledge: &Knowledge, args: MeasureArgs) -> Result<()> {
    let start = Instant::now();
    let mut stdout = std::io::stdout().lock();
    let mut in_process = args.model.load()?;
    let mut model = args.model.local(&mut in_process)?;
    let measure = Measure {
        questions: args.questions,
        seed: args.seed,
    };
    let cancel = CancelToken::default();
    let (mut number, mut failed) = (0, None);
    let measured = knowledge.measure(&mut model, measure, &cancel, &mut |probe| {
        number += 1;
        let mut text = line(number, probe);
        if args.show {
            text.push_str(&format!("\n    {}\n    {}", probe.question, probe.path));
        }
        // Half an hour is long: each result shows at once.
        if let Err(e) = writeln!(stdout, "{text}").and_then(|()| stdout.flush()) {
            failed.get_or_insert(e);
            cancel.cancel();
        }
    })?;
    if let Some(e) = failed {
        return Err(e.into());
    }
    writeln!(stdout, "{}", summary(&measured))?;
    eprintln!("{} s", start.elapsed().as_secs());
    Ok(())
}
