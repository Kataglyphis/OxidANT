//! What `knowledge measure --answers` prints: how many answers were right, why the others were not, and how long it took.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use kataglyphis_knowledge::{Expected, Graded, Measured, Miss, Question};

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
    let _ = writeln!(
        text,
        "    took   {}, {} tokens read, {} written",
        seconds(reply.millis),
        reply.prompt_tokens,
        reply.completion_tokens
    );
    text
}
