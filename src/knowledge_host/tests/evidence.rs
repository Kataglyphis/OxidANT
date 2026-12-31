//! What a page gets beside an answer: the lines it comes from, and that it is not certain.

use super::*;
use crate::api::knowledge::{KnowledgeMark, KnowledgeUnsureReason};

/// The last event of a question that a model answers with `words`.
fn done(lab: &Lab, asked: &str, words: &str) -> KnowledgeEvent {
    let model = model(&[words]);
    let events = lab.ask(asked, server(&model.base_url));
    let last = std::iter::from_fn(|| events.recv_timeout(BOUND).ok()).last();
    last.expect("no events")
}

/// As Dart cuts it: by UTF-16 units.
fn cut(text: &str, mark: &KnowledgeMark) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    String::from_utf16(&units[mark.start as usize..mark.end as usize]).unwrap()
}

fn read(files: &[(&str, &str)]) -> Lab {
    let lab = Lab::new();
    for (path, text) in files {
        lab.write(&format!("a/{path}"), text);
    }
    lab.add("a");
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    lab
}

#[test]
fn a_mark_counts_letters_as_dart_does() {
    // Two units for the picture, one for each umlaut, and more bytes for both.
    let lab = read(&[(
        "Heizung.txt",
        "🔥 Wärme für drüben\nWartung: jährlich im März\nPreis der Wartung: 184,50 €\n",
    )]);
    let done = done(&lab, "Was kostet die Wartung?", "Sie kostet 184,50 € [1].");
    assert_eq!(done.unsure, None);
    let [evidence] = &done.evidence[..] else {
        panic!("{:?}", done.evidence);
    };
    let marked: Vec<String> = evidence
        .marks
        .iter()
        .map(|mark| cut(&evidence.excerpt, mark))
        .collect();
    assert_eq!(
        (evidence.place, marked),
        (1, vec!["Preis der Wartung: 184,50 €".into()])
    );
}

#[test]
fn a_made_up_number_is_told_and_its_files_are_named() {
    let lab = read(&[("Heizung.txt", "Preis der Wartung: 184,50 €\n")]);
    let done = done(&lab, "Was kostet die Wartung?", "Sie kostet 219,00 € [1].");
    let unsure = done.unsure.expect("a doubt");
    assert_eq!(unsure.reason, KnowledgeUnsureReason::NotInSources);
    assert_eq!(
        (unsure.missing, unsure.places),
        (vec!["219,00".into()], vec![1])
    );
    assert!(unsure.text.contains("Heizung.txt [1]"), "{}", unsure.text);
    assert!(!unsure.text.contains("219"), "{}", unsure.text);
    assert_eq!(done.evidence, []);
    // What the older fields say stays as it was.
    assert_eq!((done.cited, done.shown), (vec![1], 1));
}
