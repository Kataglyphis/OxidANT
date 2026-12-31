//! What `knowledge measure --answers` prints: how many answers were right, why the others were not, and how long it took.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use kataglyphis_knowledge::{
    Expected, Graded, Measured, Miss, Question, QuestionKind, Unsure, Why,
};

/// Sources have to stand on the page by then, and the answer by its limit.
const SOURCES_MILLIS: u64 = 3_000;
const ANSWER_MILLIS: u64 = 60_000;

fn seconds(millis: u64) -> String {
    format!("{:.1} s", millis as f64 / 1_000.0)
}

/// The one in the middle, and the longest.
fn times(mut millis: Vec<u64>) -> Option<(u64, u64)> {
    millis.sort_unstable();
    Some((*millis.get(millis.len() / 2)?, *millis.last()?))
}

fn row(name: &str, replies: &[&Graded]) -> String {
    let right = replies.iter().filter(|reply| reply.miss.is_none()).count();
    let mut text = format!("answers, {name}: right {right} of {}", replies.len());
    let words = replies.iter().filter_map(|reply| reply.words_millis);
    let all = replies.iter().map(|reply| reply.millis);
    if let (Some((words, _)), Some((all, _))) = (times(words.collect()), times(all.collect())) {
        let (words, all) = (seconds(words), seconds(all));
        let _ = write!(text, ", first word after {words}, last after {all}");
    }
    text + "\n"
}

/// How many right answers were doubted, and how many wrong ones. That nothing answers a question is no doubt.
fn doubts(measured: &Measured) -> String {
    let outcomes = measured.outcomes.iter();
    let with_answer = outcomes.filter(|outcome| outcome.kind != QuestionKind::NoAnswer);
    let replies = with_answer.filter_map(|outcome| outcome.reply.as_ref());
    let (right, wrong): (Vec<_>, Vec<_>) = replies.partition(|reply| reply.miss.is_none());
    let doubted = |replies: &[&Graded]| {
        let doubted = replies.iter().filter(|reply| reply.doubt.is_some());
        format!("{} of {}", doubted.count(), replies.len())
    };
    format!(
        "in doubt: {} right answers, {} wrong ones\n",
        doubted(&right),
        doubted(&wrong)
    )
}

/// The lines about the answers; none when no model was asked.
pub fn summary(measured: &Measured) -> String {
    let outcomes = measured.outcomes.iter();
    let replies = outcomes.filter_map(|o| Some((o.kind, o.reply.as_ref()?)));
    let mut kinds: BTreeMap<_, Vec<&Graded>> = BTreeMap::new();
    for (kind, reply) in replies {
        kinds.entry(kind).or_default().push(reply);
    }
    let mut text = String::new();
    for (kind, replies) in &kinds {
        text += &row(&kind.to_string(), replies);
    }
    let all: Vec<&Graded> = kinds.into_values().flatten().collect();
    if all.is_empty() {
        return text;
    }
    text += &row("all", &all);
    let mut misses: BTreeMap<Miss, usize> = BTreeMap::new();
    for miss in all.iter().filter_map(|reply| reply.miss) {
        *misses.entry(miss).or_default() += 1;
    }
    for (miss, count) in misses {
        let _ = writeln!(text, "wrong, {miss}: {count}");
    }
    text += &doubts(measured);
    let sources: Vec<u64> = all.iter().map(|reply| reply.sources_millis).collect();
    let answers = all.iter().map(|reply| reply.millis).collect();
    for (name, limit, taken) in [
        ("sources", SOURCES_MILLIS, sources),
        ("answers", ANSWER_MILLIS, answers),
    ] {
        let late = taken.iter().filter(|millis| **millis > limit).count();
        if let Some((_, longest)) = times(taken) {
            let (limit, longest) = (seconds(limit), seconds(longest));
            let _ = writeln!(
                text,
                "{name} later than {limit}: {late}, the last {longest}"
            );
        }
    }
    text
}

/// Why an answer is not certain, for a line of its own.
fn reason(why: Why) -> &'static str {
    match why {
        Why::SaysSo => "it says so itself",
        Why::NotInSources => "it states what no source holds",
        Why::FromOrders => "it comes from an order to a model",
        Why::OtherFits => "another place fits the question better",
    }
}

/// What to read under an answer that is not certain.
pub fn not_certain(unsure: &Unsure) -> String {
    let mut text = format!("NOT CERTAIN, {}", reason(unsure.why));
    if !unsure.missing.is_empty() {
        let _ = write!(text, ": {}", unsure.missing.join(", "));
    }
    format!("{text}\n{}", unsure.text)
}

/// How the details begin about one answer.
pub fn verdict(reply: &Graded) -> String {
    match reply.miss {
        None => "right".into(),
        Some(miss) => format!("wrong, {miss}"),
    }
}

/// What was said, and what should have been.
pub fn detail(question: &Question, reply: &Graded, answer: &str) -> String {
    let mut text = String::new();
    let mut expected: Vec<String> = question.expect.iter().map(Expected::to_string).collect();
    expected.extend(question.answer.clone().filter(|_| expected.is_empty()));
    if !expected.is_empty() {
        let _ = writeln!(text, "    wanted {}", expected.join(" + "));
    }
    let said = answer.trim().replace('\n', "\n           ");
    let said = if said.is_empty() { "(nothing)" } else { &said };
    let _ = writeln!(text, "    said   {said}");
    if let Some(why) = reply.doubt {
        let _ = writeln!(text, "    doubt  {}", reason(why));
    }
    let _ = writeln!(
        text,
        "    took   {}, {} tokens read, {} written",
        seconds(reply.millis),
        reply.prompt_tokens,
        reply.completion_tokens
    );
    text
}
