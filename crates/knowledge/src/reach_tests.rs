//! Questions whose answer lies in a file that is called otherwise, or in more files than the search shows.

use crate::steps_tests::{ask, paths, read, steps, told};
use crate::tell::Voice;

#[test]
fn the_newest_is_the_newest_that_tells_what_is_asked() {
    let lab = read(&[
        ("Mila/Zettel 2023-02-01.txt", "Mila bekam 40 EUR Trinkgeld."),
        ("Mila/Zettel 2024-02-01.txt", "Mila bekam 50 EUR Trinkgeld."),
        ("Mila/Zettel 2025-02-01.txt", "Mila hat neue Schuhe."),
        ("Paul/Zettel 2025-03-01.txt", "Paul bekam 60 EUR Trinkgeld."),
    ]);
    let found = steps(&lab, &["Wie hoch war Milas letztes Trinkgeld?"]);
    assert_eq!(paths(&found)[0], "Mila/Zettel 2024-02-01.txt");
    let lab = read(&[
        ("Post/Kasse 2023-01-01.txt", "Zuständig ist Frau Adam."),
        ("Post/Kasse 2024-01-01.txt", "Zuständig ist Herr Brand."),
        ("Post/Kasse 2025-01-01.txt", "Bestand 12 EUR."),
    ]);
    let found = steps(&lab, &["Wer ist jetzt für die Kasse zuständig?"]);
    assert_eq!(paths(&found)[0], "Post/Kasse 2024-01-01.txt");
}

#[test]
fn all_files_of_a_thing_no_name_tells_go_to_the_model() {
    let lab = read(&[
        ("Post/Brief 1.txt", "Das Klavier wurde gestimmt."),
        ("Post/Brief 2.txt", "Das Klavier zieht um."),
        ("Post/Brief 3.txt", "Der Zaun ist grün."),
        ("Klavier Noten.txt", "Eine Etüde."),
    ]);
    let question = "Liste alle Briefe über das Klavier auf.";
    let found = steps(&lab, &[question]);
    let mut shown = paths(&found);
    shown.sort_unstable();
    assert_eq!(shown, ["Post/Brief 1.txt", "Post/Brief 2.txt"]);
}

#[test]
fn a_word_no_file_holds_is_met_by_its_everyday_names() {
    let files = [
        ("Hof/Schubkarre.txt", "Das Rad quietscht."),
        ("Hof/Leiter.txt", "Vier Sprossen fehlen."),
    ];
    let lab = read(&files);
    let question = "What is wrong with the wheelbarrow?";
    assert_eq!(paths(&steps(&lab, &[question]))[0], "Hof/Schubkarre.txt");
    // A loose name finds a file and proves no number.
    let count = "How many ladders do we have?";
    let found = steps(&lab, &[count]);
    assert_eq!(told(&found, count), None);
    // What a file does hold says itself what is meant.
    let files = [files[0], ("Hof/Notiz.txt", "The wheelbarrow squeaks.")];
    let found = steps(&read(&files), &[question]);
    assert_eq!(paths(&found), ["Hof/Notiz.txt"]);
}

#[test]
fn a_list_says_how_many_files_only_speak_of_it() {
    let lab = read(&[
        ("Reisen/Fahrschein Kiel.txt", "Hin und zurück."),
        ("Reisen/Fahrschein Rom.txt", "Nur hin."),
        ("Reisen/Mappe.txt", "Hier klebt der Fahrschein nach Oslo."),
        ("Reisen/Hotel.txt", "Zwei Nächte."),
    ]);
    let question = "Zeig mir alle Fahrscheine.";
    let found = steps(&lab, &[question]);
    let text = told(&found, question).unwrap();
    assert!(
        text.contains("2 Dateien passen dazu")
            && text.ends_with("\n1 weitere Datei spricht davon, heißt aber nicht so."),
        "{text}"
    );
    // Under the words of a model it names no number.
    let question = "Welche Fahrscheine sind noch gültig?";
    let found = steps(&lab, &[question]);
    let note = found.notes(Voice::of(&ask(&[question]), &found));
    let own = "Weitere Dateien sprechen davon, heißen aber nicht so.";
    assert_eq!(note.as_deref(), Some(own));
}

#[test]
fn the_second_half_of_a_question_is_searched_for_itself() {
    let long = "Heute war das Wetter schön. ".repeat(20);
    let long = format!("{long}Der Schlüsseldienst kam am Montag.");
    let mut files = vec![("Post/Brief.txt".to_string(), long)];
    files.extend((1..=6).map(|i| {
        let text = format!("Ahornweg: Kaution 900 EUR, Blatt {i}.");
        (format!("Ahornweg/Zettel {i}.txt"), text)
    }));
    // Beside enough other files both words of the first half are rare.
    files.extend((1..=20).map(|i| (format!("Hof/Zaun {i}.txt"), format!("Latte {i} fehlt."))));
    let files: Vec<(&str, &str)> = files.iter().map(|(a, b)| (&**a, &**b)).collect();
    let question = "Wie hoch war die Kaution im Ahornweg und wann kam der Schlüsseldienst?";
    let found = steps(&read(&files), &[question]);
    let shown = paths(&found);
    assert!(shown.contains(&"Post/Brief.txt"), "{shown:?}");
}

#[test]
fn names_that_only_begin_like_the_thing_are_no_list_of_it() {
    let lab = read(&[
        ("Hof/Garten 1.txt", "Gartenplan von Norden."),
        ("Hof/Garten 2.txt", "Die Beete im Mai."),
        ("Hof/Zaun.txt", "Der Zaun ist neu."),
    ]);
    for question in [
        "Wie viele Gartenpläne haben wir?",
        "Welche Gartenpläne haben wir?",
    ] {
        let found = steps(&lab, &[question]);
        assert_eq!(told(&found, question), None, "{question}");
    }
}
