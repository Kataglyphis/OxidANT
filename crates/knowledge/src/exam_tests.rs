//! Whole answers, asked for and graded, against a scripted model.

use crate::measure_tests::{lab, question, server};
use crate::{Ask, Expected, KnowledgeError, Measured, Miss, Question, QuestionKind};

fn expecting(asked: &str, files: &[&str], value: &str) -> Question {
    Question {
        expect: vec![Expected::One(value.into())],
        ..question(asked, files)
    }
}

/// Each question with the answer and why it is wrong.
type Seen = Vec<(String, Option<Miss>)>;

fn graded(
    questions: &[Question],
    reply: impl Fn(&str) -> String + Send + 'static,
) -> (Result<Measured, KnowledgeError>, Seen) {
    let lab = lab(&[
        (
            "Strom/2022.txt",
            "Der Strom kostete 2022 im Jahr 1.187,64 EUR.",
        ),
        (
            "Strom/2023.txt",
            "Der Strom kostete 2023 im Jahr 1.342,18 EUR.",
        ),
        ("Hund.txt", "Der Hund heißt Balu."),
    ]);
    let (mut model, _) = server(reply);
    let mut seen = Seen::new();
    let measured = lab.knowledge.measure_answers(
        questions,
        &mut model,
        &Ask::default(),
        &mut |_, outcome, _, answer| {
            let miss = outcome.reply.as_ref().unwrap().miss;
            seen.push((answer.to_owned(), miss));
        },
    );
    (measured, seen)
}

#[test]
fn answers_are_graded_with_times_and_the_saved_file_quotes_none() {
    let questions = [
        expecting(
            "Was kostete der Strom 2022?",
            &["Strom/2022.txt"],
            "1187,64",
        ),
        expecting(
            "Was kostete der Strom 2023?",
            &["Strom/2023.txt"],
            "1342,18",
        ),
        expecting("Wie heißt der Hund?", &["Hund.txt"], "Bello"),
        Question {
            kind: QuestionKind::NoAnswer,
            ..question("Wer gewann die Weltmeisterschaft?", &[])
        },
        // Without a value to compare with, and without its file.
        question("Wie heißt der Hund?", &["Hund.txt"]),
        expecting("Was kostete das Gas?", &["Gas.txt"], "1"),
    ];
    let (measured, seen) = graded(&questions, |_| "2022 waren es 1.187,64 €.".into());
    let measured = measured.unwrap();
    let why: Vec<Option<Miss>> = seen.iter().map(|(_, miss)| *miss).collect();
    // The made-up name of the dog stands in no text that the model saw.
    let expected = [None, Some(Miss::Misread), Some(Miss::NotShown), None];
    assert_eq!(why, expected);
    assert_eq!(seen[0].0, "2022 waren es 1.187,64 €.");
    // Nothing was found, so no model was asked.
    assert_eq!(seen[3].0, "");
    assert_eq!(measured.without_file, 2);
    let reply = measured.outcomes[0].reply.clone().unwrap();
    assert!(reply.sources_millis <= reply.words_millis.unwrap());
    assert!(reply.words_millis.unwrap() <= reply.millis);
    assert_eq!(
        measured.outcomes[3].reply.as_ref().unwrap().words_millis,
        None
    );
    let saved = measured.text();
    assert!(!saved.contains("1.187") && !saved.contains("Strom") && !saved.contains("waren"));
    assert_eq!(Measured::read(&saved).unwrap(), measured);
}

#[test]
fn a_better_answer_is_a_question_won() {
    let questions = [
        expecting(
            "Was kostete der Strom 2022?",
            &["Strom/2022.txt"],
            "1187,64",
        ),
        expecting(
            "Was kostete der Strom 2023?",
            &["Strom/2023.txt"],
            "1342,18",
        ),
    ];
    let (before, _) = graded(&questions, |_| "Es waren 1.187,64 €.".into());
    let (now, _) = graded(&questions, |prompt| {
        let year = prompt.contains("Frage: Was kostete der Strom 2023");
        if year { "1.342,18 €" } else { "1.187,64 €" }.into()
    });
    let compared = now.unwrap().against(&before.unwrap(), |o| o.right());
    assert_eq!((compared.won, compared.lost, compared.unchanged), (1, 0, 1));
}

#[test]
fn a_follow_up_goes_on_from_the_answer_before() {
    let follow_up = |before_answer: Option<&str>| Question {
        kind: QuestionKind::FollowUp,
        before: Some("Was kostete der Strom 2022?".into()),
        before_answer: before_answer.map(Into::into),
        ..expecting("Und 2023?", &["Strom/2023.txt"], "1342,18")
    };
    let reply = |prompt: &str| {
        let is_next = prompt.contains("Und 2023?");
        let knows = prompt.contains("Es waren 1.187,64 €") || prompt.contains("laut Akte");
        match (is_next, knows) {
            (true, true) => "1.342,18 €",
            (true, false) => "Das weiß ich nicht.",
            _ => "Es waren 1.187,64 €.",
        }
        .into()
    };
    // Told by the file, or asked for first.
    for before_answer in [Some("1.187,64 € laut Akte"), None] {
        let (measured, seen) = graded(&[follow_up(before_answer)], reply);
        assert!(measured.is_ok());
        assert_eq!(seen, [("1.342,18 €".into(), None)], "{before_answer:?}");
    }
}

#[test]
fn a_model_that_fails_costs_its_question_and_one_that_is_gone_the_measurement() {
    let ask = |name: &str| {
        expecting(
            &format!("{name}: Strom 2022?"),
            &["Strom/2022.txt"],
            "1187,64",
        )
    };
    let questions = ["Eins", "Zwei", "Drei", "Vier"].map(ask);
    let (measured, seen) = graded(&questions, |prompt| {
        let fails = prompt.contains("Eins") || prompt.contains("Vier");
        if fails { "" } else { "1.187,64 €" }.into()
    });
    assert!(measured.is_ok());
    assert_eq!(seen[0], (String::new(), Some(Miss::NoWords)));
    assert_eq!((seen[1].1, seen[3].1), (None, Some(Miss::NoWords)));
    let (measured, seen) = graded(&questions, |_| String::new());
    assert!(matches!(measured, Err(KnowledgeError::Model(_))));
    assert_eq!(seen.len(), 2);
}
