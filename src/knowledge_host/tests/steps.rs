//! The steps after the first search, as a page gets them.

use super::*;
use crate::api::knowledge::KnowledgeStepKind;

fn with_bills() -> Lab {
    let lab = Lab::new();
    for year in [2022, 2023, 2024] {
        lab.write(
            &format!("a/Stromrechnung {year}.txt"),
            &format!("Betrag für {year}: 1.{year} EUR"),
        );
    }
    lab.add("a");
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    lab
}

#[test]
fn a_number_of_files_reaches_the_page_without_a_model() {
    let lab = with_bills();
    // A request to it would fail.
    let nobody = server("http://127.0.0.1:9");
    let events = lab.ask("Wie viele Stromrechnungen haben wir?", nobody);
    let first = next(&events).found.unwrap();
    assert!(first.steps.is_empty() && first.counted.is_none());
    let last = next(&events).found.unwrap();
    assert_eq!(last.steps[0].kind, KnowledgeStepKind::Count);
    assert_eq!((last.steps[0].files, last.counted), (3, Some(3)));
    assert_eq!(last.places.len(), 3);
    let said = next(&events).text.unwrap();
    assert!(said.starts_with("3 Dateien passen dazu"), "{said}");
    let done = next(&events);
    assert_eq!(
        (done.kind, done.shown),
        (KnowledgeEventKind::Done, 3),
        "{done:?}"
    );
    assert_eq!(done.cited, [1, 2, 3]);
}

#[test]
fn a_chain_of_questions_is_followed_back() {
    let lab = with_bills();
    let model = model(&["1.2022 EUR [1]."]);
    let chain = KnowledgeQuestion {
        before: Some(KnowledgeTurn {
            question: "Und 2023?".into(),
            answer: "1.2023 EUR [1].".into(),
            earlier: vec!["Wie hoch war die Stromrechnung 2024?".into()],
        }),
        ..question("Und davor?")
    };
    let events = lab.ask_all(chain, server(&model.base_url));
    let events: Vec<_> = events.iter().collect();
    let mut sources = events.iter().filter_map(|event| event.found.as_ref());
    let last = sources.next_back().unwrap();
    assert_eq!(last.places[0].file.path, "Stromrechnung 2022.txt");
    assert_eq!(last.steps[0].kind, KnowledgeStepKind::Search);
    let is_ordered = events.windows(2).all(|pair| {
        pair[1].kind != KnowledgeEventKind::Sources || pair[0].kind == KnowledgeEventKind::Sources
    });
    assert!(is_ordered, "all sources come before the first word");
    model.request();
    assert!(model
        .request()
        .contains("Wie hoch war die Stromrechnung 2022?"));
}
