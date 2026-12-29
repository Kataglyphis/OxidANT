//! `knowledge measure`: how often a question finds its file, in numbers, and whether another search finds it more often.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::Args;
use kataglyphis_knowledge::{
    Author, Draw, FileRef, Found, Knowledge, LocalModel, Measured, Outcome, Question, QuestionKind,
    Ranking,
};
use kataglyphis_text::CancelToken;

use crate::model::ModelArgs;

#[derive(Args)]
pub struct MeasureArgs {
    /// The file of questions, one a line as JSON.
    questions: PathBuf,
    /// First has a model on this computer write so many questions into that file, which must not exist yet.
    #[arg(long, value_name = "NUMBER")]
    write: Option<usize>,
    /// Another number draws other files to ask about; the same one repeats the draw on an unchanged index.
    #[arg(long, default_value_t = 1, requires = "write")]
    seed: u64,
    /// Tries another order of the passages, such as `names=off,damping=60`.
    #[arg(long, default_value_t = Ranking::default(), value_name = "SETTINGS")]
    ranking: Ranking,
    /// Saves the numbers in a new file for a later `--against`.
    #[arg(long, value_name = "FILE")]
    save: Option<PathBuf>,
    /// Compares with saved numbers, question by question.
    #[arg(long, value_name = "FILE")]
    against: Option<PathBuf>,
    /// Writes each question with the files it found into a new file. They quote your files.
    #[arg(long, value_name = "FILE")]
    details: Option<PathBuf>,
    /// Asks the model after each miss whether another passage answers the question.
    #[arg(long)]
    judge: bool,
    #[command(flatten)]
    model: ModelArgs,
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| path.display().to_string())
}

fn write_new(path: &Path, text: &str) -> Result<()> {
    let written = File::create_new(path).and_then(|mut file| file.write_all(text.as_bytes()));
    written.with_context(|| path.display().to_string())
}

fn write_questions(
    knowledge: &Knowledge,
    model: &mut LocalModel<'_>,
    draw: Draw,
    path: &Path,
) -> Result<()> {
    let cancel = CancelToken::default();
    let (mut count, mut failed) = (0, None);
    let written = knowledge.write_questions(model, draw, &cancel, &mut |question| {
        // Half an hour is long: each question is kept at once.
        let file = File::options().create(true).append(true).open(path);
        if let Err(e) = file.and_then(|mut file| writeln!(file, "{}", question.line())) {
            failed.get_or_insert(e);
            cancel.cancel();
        }
        count += 1;
        eprintln!("{count} of {} questions written", draw.questions);
    })?;
    if let Some(e) = failed {
        return Err(e).with_context(|| path.display().to_string());
    }
    println!(
        "{} questions written, {} of them by name; {} files declined, {} without a passage",
        written.questions, written.by_name, written.declined, written.without_passage
    );
    Ok(())
}

/// What was measured, for the first line and for the earlier result.
fn setting(measured: &Measured) -> String {
    let ranking = &measured.ranking;
    match &measured.meaning {
        None => format!("words only, ranking {ranking}"),
        Some(model) => format!(
            "words and {model} with {} of {} passages understood, ranking {ranking}",
            measured.understood, measured.passages
        ),
    }
}

/// One line of numbers about questions of one kind, or about all that have a right file.
fn row(name: &str, outcomes: &[&Outcome]) -> String {
    let count = |is_so: &dyn Fn(&Outcome) -> bool| outcomes.iter().filter(|o| is_so(o)).count();
    let all = outcomes.len();
    if outcomes.iter().all(|outcome| outcome.found().is_none()) {
        let silent = count(&|outcome| outcome.silent() == Some(true));
        return format!("{name}: {all} questions, nothing shown for {silent}\n");
    }
    format!(
        "{name}: {all} questions, right file first {}, among the five {}, among fifty {}, answer in its excerpt {} of {}\n",
        count(&|outcome| outcome.place == Some(1)),
        count(&|outcome| outcome.found() == Some(true)),
        count(&|outcome| outcome.place.is_some()),
        count(&|outcome| outcome.answer_shown == Some(true)),
        count(&|outcome| outcome.answer_shown.is_some()),
    )
}

fn summary(measured: &Measured) -> String {
    let mut text = format!("{}\n", setting(measured));
    let mut kinds: BTreeMap<_, Vec<&Outcome>> = BTreeMap::new();
    for outcome in &measured.outcomes {
        kinds.entry(outcome.kind).or_default().push(outcome);
    }
    for (kind, outcomes) in &kinds {
        text += &row(&kind.to_string(), outcomes);
    }
    let with_file = measured.outcomes.iter().filter(|o| o.found().is_some());
    let with_file: Vec<&Outcome> = with_file.collect();
    let mut with_file_kinds = kinds.keys().filter(|kind| **kind != QuestionKind::NoAnswer);
    if with_file_kinds.nth(1).is_some() {
        text += &row("all with a file", &with_file);
    }
    for (name, by) in [
        ("by a person", Author::Person),
        ("by a model", Author::Model),
    ] {
        let theirs = with_file.iter().copied().filter(|o| o.by == by);
        let theirs: Vec<&Outcome> = theirs.collect();
        if !theirs.is_empty() && theirs.len() < with_file.len() {
            text += &row(name, &theirs);
        }
    }
    let by_name = with_file
        .iter()
        .filter(|o| o.found() == Some(false) && o.by_name);
    let _ = writeln!(text, "missed, but listed by name: {}", by_name.count());
    if measured.without_file > 0 {
        let _ = writeln!(
            text,
            "left out, for the index holds none of their files: {}",
            measured.without_file
        );
    }
    let mut times: Vec<u64> = measured.outcomes.iter().map(|o| o.millis).collect();
    times.sort_unstable();
    if let (Some(middle), Some(longest)) = (times.get(times.len() / 2), times.last()) {
        let _ = writeln!(
            text,
            "a search: {middle} ms in the middle, {longest} ms at most"
        );
    }
    text
}

fn comparison(now: &Measured, earlier: &Measured) -> String {
    let mut text = format!("against {}\n", setting(earlier));
    for (what, compared) in [
        ("among the five", now.against(earlier, Outcome::found)),
        ("earlier place", now.against(earlier, Outcome::height)),
        (
            "answer in the excerpt",
            now.against(earlier, |outcome| outcome.answer_shown),
        ),
        ("nothing shown", now.against(earlier, Outcome::silent)),
    ] {
        if compared.won + compared.lost + compared.unchanged > 0 {
            let _ = writeln!(
                text,
                "{what}: won {}, lost {}, unchanged {}, p = {:.3}",
                compared.won,
                compared.lost,
                compared.unchanged,
                compared.p_value()
            );
        }
    }
    let in_both = now.against(earlier, |_| Some(0)).unchanged;
    let alone = now.outcomes.len() + earlier.outcomes.len() - 2 * in_both;
    if alone > 0 {
        let _ = writeln!(
            text,
            "not compared, for only one of the two asked them: {alone}"
        );
    }
    if now.passages != earlier.passages {
        let _ = writeln!(
            text,
            "the index changed, from {} passages to {}: a part of the difference may come from that",
            earlier.passages, now.passages
        );
    }
    text
}

/// One question of the details: what became of it, now and in the earlier result, and the files it found.
fn detail(
    question: &Question,
    outcome: &Outcome,
    found: &Found,
    earlier: Option<&Measured>,
) -> String {
    let place = |outcome: &Outcome| match (outcome.found(), outcome.place) {
        (None, _) if outcome.anything_shown => "something shown".to_owned(),
        (None, _) => "nothing shown".to_owned(),
        (_, Some(place)) => format!("place {place}"),
        (_, None) => "not found".to_owned(),
    };
    let earlier = earlier.and_then(|earlier| {
        let mut earlier = earlier.outcomes.iter();
        earlier.find(|earlier| earlier.id == outcome.id)
    });
    let mut text = String::new();
    if let Some(earlier) = earlier {
        text += match outcome.found().cmp(&earlier.found()) {
            Ordering::Greater => "won: ",
            Ordering::Less => "lost: ",
            Ordering::Equal => "",
        };
    }
    text += &place(outcome);
    if outcome.answer_shown == Some(false) {
        text += ", the answer not in the excerpt";
    }
    if let Some(earlier) = earlier {
        let _ = write!(text, " (before: {})", place(earlier));
    }
    let _ = writeln!(text, "  {}", question.question);
    for right in &question.files {
        let _ = writeln!(text, "    right  {right}");
    }
    let name = |file: &FileRef| format!("{}: {}", file.source, file.path);
    for (at, shown) in found.places.iter().enumerate() {
        let _ = writeln!(text, "    [{}]    {}", at + 1, name(&shown.file));
    }
    for file in &found.by_name {
        let _ = writeln!(text, "    name   {}", name(file));
    }
    text
}

/// The questions that were not asked: a file named by hand is easily misspelt.
fn left_out(questions: &[Question], measured: &Measured) -> String {
    let asked: HashSet<&str> = measured.outcomes.iter().map(|o| o.id.as_str()).collect();
    let mut text = String::new();
    for question in questions {
        if !asked.contains(question.id().as_str()) {
            let files = question.files.join(", ");
            let _ = writeln!(
                text,
                "left out, not in the index: {files}  {}",
                question.question
            );
        }
    }
    text
}

pub fn measure(knowledge: &Knowledge, args: MeasureArgs) -> Result<()> {
    knowledge.check_outside(&args.questions)?;
    let new = args.write.map(|_| &args.questions);
    for path in [new, args.save.as_ref(), args.details.as_ref()]
        .into_iter()
        .flatten()
    {
        knowledge.check_outside(path)?;
        if path.exists() {
            bail!("{} exists already: name a new file", path.display());
        }
        // Said now: the file is written after the last question, and they may take an hour.
        let folder = path.parent().filter(|folder| *folder != Path::new(""));
        if let Some(folder) = folder.filter(|folder| !folder.is_dir()) {
            bail!("there is no folder {}: make it first", folder.display());
        }
    }
    let earlier = match &args.against {
        Some(path) => Some(Measured::read(&read(path)?)?),
        None => None,
    };
    let mut in_process = args.model.load()?;
    let mut model = match args.write.is_some() || args.judge {
        true => Some(args.model.local(&mut in_process)?),
        false => None,
    };
    if let (Some(questions), Some(model)) = (args.write, &mut model) {
        let draw = Draw {
            questions,
            seed: args.seed,
        };
        write_questions(knowledge, model, draw, &args.questions)?;
    }
    let questions = Question::read_all(&read(&args.questions)?)?;
    let mut judge = model.filter(|_| args.judge);
    let (mut missed, mut answered, mut failed) = (0, 0, None);
    let mut details = String::new();
    let measured = knowledge.measure(
        &questions,
        &args.ranking,
        &mut |question, outcome, found| {
            details += &detail(question, outcome, found, earlier.as_ref());
            let (Some(model), Some(false)) = (&mut judge, outcome.found()) else {
                return;
            };
            missed += 1;
            match knowledge.is_answered(model, &question.question, found, &CancelToken::default()) {
                Ok(is_answered) => answered += usize::from(is_answered),
                Err(e) => (judge, failed) = (None, Some(e)),
            }
        },
    )?;
    print!("{}", summary(&measured));
    if judge.is_some() {
        println!(
            "missed, but another passage answers, as the model judges it: {answered} of {missed}"
        );
    }
    if let Some(earlier) = &earlier {
        print!("{}", comparison(&measured, earlier));
    }
    if let Some(path) = &args.save {
        write_new(path, &measured.text())?;
    }
    if let Some(path) = &args.details {
        write_new(path, &(details + &left_out(&questions, &measured)))?;
    }
    match failed {
        Some(e) => Err(e).context("measured, but the model that judges the misses failed"),
        None => Ok(()),
    }
}
