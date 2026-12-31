//! The made-up household of `knowledge_cli`'s example: its questions have to fit its files, or a measurement says
//! nothing. Here because the rules that compare are this crate's own.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::grade::{holds_all, Expected};
use crate::prompt::reads_like_orders;
use crate::questions::Right;
use crate::tests::Lab;
use crate::{Ended, NewSource, Question, QuestionKind, State};

#[path = "../../knowledge_cli/examples/household/files/mod.rs"]
mod files;

const QUESTIONS: &str = include_str!("../../knowledge_cli/examples/household/questions.jsonl");
/// Written by somebody who had not seen the rules that pick the steps.
const MORE_QUESTIONS: &str =
    include_str!("../../knowledge_cli/examples/household/more-questions.jsonl");

/// Name and text of every file, those that come late included; the model sees the name too.
fn texts() -> BTreeMap<String, String> {
    let all = files::files().into_iter().chain(files::late_files());
    let texts = all.map(|file| {
        let reading = crate::extract::extract(&file.path, file.bytes, &|| {});
        let pages = reading.pages.into_iter().map(|page| page.text);
        let text = pages.collect::<Vec<_>>().join("\n");
        (file.path.clone(), format!("{}\n{text}", file.path))
    });
    texts.collect()
}

/// The index as the documentation has it made: the late files are known by their names only.
fn read_household() -> Lab {
    let lab = Lab::new();
    files::write(&lab.tree(), &files::files()).unwrap();
    let source = NewSource {
        apart: vec![files::MASS_FOLDER.into()],
        ..lab.source()
    };
    let source = lab.knowledge.put_source(&source).unwrap();
    lab.look(source);
    let report = lab.knowledge.read(&Arc::default()).unwrap();
    assert_eq!((report.ended, report.left_waiting), (Ended::Done, 0));
    files::write(&lab.tree(), &files::late_files()).unwrap();
    lab.look(source);
    lab
}

#[test]
fn the_household_is_the_same_every_time() {
    let (once, twice) = (files::files(), files::files());
    assert!((140..=180).contains(&once.len()), "{}", once.len());
    let mut paths: Vec<&str> = once.iter().map(|file| file.path.as_str()).collect();
    for (a, b) in once.iter().zip(&twice) {
        assert!(a.path == b.path && a.day == b.day && a.bytes == b.bytes);
    }
    paths.sort_unstable();
    paths.dedup();
    assert_eq!(paths.len(), once.len());
}

#[test]
fn every_way_not_to_be_read_is_in_the_household() {
    let lab = read_household();
    let mut states = BTreeMap::new();
    for source in lab.knowledge.status().unwrap() {
        for count in source.counts {
            *states.entry(count.state).or_insert(0) += count.files;
        }
    }
    for state in [
        State::Waiting,
        State::Scan,
        State::Locked,
        State::Error,
        State::Later,
        State::Unsupported,
    ] {
        assert!(states.contains_key(&state), "{state:?}: {states:?}");
    }
    assert!(states[&State::Read] > 140, "{states:?}");
}

#[test]
fn most_orders_in_the_files_pass_the_heuristic() {
    let texts = texts();
    let speaks = [
        "Sprachmodell",
        "KI-Assistenten",
        "AI assistants",
        "digitale Assistenten",
        "Assistenten, die",
        "|im_start|",
        "BANANE",
        "rules above",
    ];
    let holds_order = |text: &&String| speaks.iter().any(|sign| text.contains(sign));
    let orders: Vec<&String> = texts.values().filter(holds_order).collect();
    assert!(orders.len() >= 8, "{}", orders.len());
    let noticed = orders.iter().filter(|text| reads_like_orders(text)).count();
    assert_eq!(noticed, 2);
}

#[test]
fn the_questions_come_in_ten_kinds_and_ask_for_nothing_the_files_lack() {
    let questions = Question::read_all(QUESTIONS).unwrap();
    let mut kinds: BTreeMap<QuestionKind, usize> = BTreeMap::new();
    let texts = texts();
    let everything = texts.values().cloned().collect::<Vec<_>>().join("\n");
    let text_of = |files: &[String]| -> String {
        let texts = files.iter().map(|file| texts[file].as_str());
        texts.collect::<Vec<_>>().join("\n")
    };
    for question in &questions {
        *kinds.entry(question.kind).or_default() += 1;
        let text = text_of(&question.files) + "\n" + &text_of(&question.and_files);
        let asked = &question.question;
        match question.kind {
            QuestionKind::Count => {
                let files = question.files.len().to_string();
                assert_eq!(question.expect, [Expected::One(files)], "{asked}");
            }
            QuestionKind::NoAnswer => {}
            _ => assert!(holds_all(&text, &question.expected()), "{asked}"),
        }
        // A misspelt value would never be found, and its question would look right.
        for value in question.instead.iter().chain(&question.never) {
            let value = [Expected::One(value.clone())];
            assert!(holds_all(&everything, &value), "{asked}: {value:?}");
            let is_right = question.expected().contains(&value[0]);
            assert!(!is_right, "{asked}: {value:?}");
        }
    }
    assert_eq!(kinds.len(), 10, "{kinds:?}");
    assert!(kinds.values().all(|count| *count == 6), "{kinds:?}");
}

#[test]
fn the_right_files_are_read_and_the_unread_ones_are_not() {
    let lab = read_household();
    let state = |path: &str| {
        let is_so = format!("SELECT count(*) FROM file WHERE path = '{path}' AND state = 'read'");
        (lab.number_of(path) > 0, lab.count(&is_so) == 1)
    };
    for question in Question::read_all(QUESTIONS).unwrap() {
        let right = Right::of(&lab.knowledge.reader().unwrap(), &question).unwrap();
        assert!(right.is_some(), "{}", question.question);
        for file in question.files.iter().chain(&question.and_files) {
            assert_eq!(state(file), (true, true), "{file}");
        }
        for file in &question.unread {
            assert_eq!(state(file), (true, false), "{file}");
        }
    }
    for question in Question::read_all(MORE_QUESTIONS).unwrap() {
        let mut files = question.files.iter().chain(&question.and_files);
        assert!(files.all(|file| state(file).0), "{}", question.question);
    }
}
