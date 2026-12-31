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

#[test]
fn mails_that_speak_of_the_last_bill_are_not_the_last_bill() {
    let lab = read(&[
        (
            "Strom/Stromrechnung 2021.txt",
            "Betrag: 811,00 EUR. Der Zähler hat 20 EUR gekostet.",
        ),
        (
            "Strom/Stromrechnung 2022.txt",
            "Betrag: 822,00 EUR. Der Zähler hat 21 EUR gekostet.",
        ),
        ("Strom/Stromrechnung 2023.txt", "Betrag: 933,00 EUR"),
        ("Strom/Stromrechnung 2024.txt", "Betrag: 954,00 EUR"),
        (
            "Post/2025-01-02 Oma.txt",
            "Unsere Stromrechnung hat viel gekostet.",
        ),
        (
            "Post/2025-01-09 Paul.txt",
            "Was hat eure Stromrechnung gekostet?",
        ),
        (
            "Post/2025-01-16 Ute.txt",
            "Die Stromrechnung hat zu viel gekostet.",
        ),
        ("Feste/Regatta 2023.txt", "Sieger: Boot Adler"),
        ("Feste/Regatta 2024.txt", "Sieger: Boot Falke"),
        ("Post/2025-02-01 Bo.txt", "Wer hat die Regatta gewonnen?"),
        (
            "Post/2025-02-02 Cleo.txt",
            "Die Regatta haben wir gewonnen!",
        ),
    ]);
    for (question, first) in [
        (
            "Was hat die letzte Stromrechnung gekostet?",
            "Strom/Stromrechnung 2024.txt",
        ),
        (
            "Wie teuer war die letzte Stromrechnung?",
            "Strom/Stromrechnung 2024.txt",
        ),
        (
            "Liste alle Stromrechnungen auf, die viel gekostet haben",
            "Strom/Stromrechnung 2021.txt",
        ),
        (
            "Wer hat die Regatta zuletzt gewonnen?",
            "Feste/Regatta 2024.txt",
        ),
    ] {
        let found = steps(&lab, &[question]);
        assert_eq!(paths(&found)[0], first, "{question}");
    }
    // A verb in the text of some bills does not leave out the others.
    let list = steps(
        &lab,
        &["Liste alle Stromrechnungen auf, die viel gekostet haben"],
    );
    let bills = paths(&list);
    let bills = bills.iter().filter(|path| path.starts_with("Strom/"));
    assert_eq!(bills.count(), 4);
}

#[test]
fn a_verb_in_one_name_does_not_choose_among_the_files_of_a_thing() {
    let lab = read(&[
        ("Auto/Werkstatt 2023.txt", "Bremsen neu"),
        ("Auto/Werkstatt 2024.txt", "Auspuff neu"),
        ("Haus/Fahrrad reparieren.txt", "Mit dem Auto holen"),
        ("Haus/Radio reparieren.txt", "Aus dem alten Auto"),
        ("Haus/Zaun.txt", "Der Zaun ist neu."),
    ]);
    let found = steps(&lab, &["Was wurde am Auto schon alles repariert?"]);
    let wanted = ["Auto/Werkstatt 2023.txt", "Auto/Werkstatt 2024.txt"];
    assert_eq!(paths(&found), wanted);
}

#[test]
fn a_sure_number_counts_no_payslip_and_no_reminder_as_a_bill() {
    let lab = read(&[
        ("Strom/Stromrechnung 2024.txt", "954 EUR"),
        ("Rechnungen/Ofen.txt", "300 EUR"),
        ("Rechnungen/Mahnung Ofen.txt", "Bitte zahlen"),
        ("Rechnungen/Offene Posten.csv", "Ofen;300"),
        ("Arbeit/Lohnabrechnung 2024-01.txt", "Netto 2000 EUR"),
        ("Schule/Zeugnis Emil 2023.txt", "Mathe gut"),
        ("Schule/Zeugnis Emil 2024.txt", "Mathe sehr gut"),
    ]);
    for (question, number) in [
        ("Wie viele Rechnungen haben wir?", "2 "),
        ("Wie viele Zeugnisse haben wir?", "2 "),
    ] {
        let text = told(&steps(&lab, &[question]), question).unwrap();
        assert!(text.starts_with(number), "{text}");
    }
}

#[test]
fn a_file_that_holds_more_of_a_question_stays_beside_the_things_it_counts() {
    let lab = read(&[
        ("Chor/Sänger/Ada 2026.txt", "Alt"),
        ("Chor/Sänger/Bo 2026.txt", "Bass"),
        ("Chor/Sängertreffen Kiel 2026.txt", "Es kamen 38."),
        ("Chor/Noten.txt", "Eine Messe"),
    ]);
    let found = steps(&lab, &["Wie viele Sänger kamen 2026 nach Kiel?"]);
    assert_eq!(paths(&found)[0], "Chor/Sängertreffen Kiel 2026.txt");
}

#[test]
fn a_loose_name_finds_no_common_word_and_no_longer_one() {
    let lab = read(&[
        ("Post/Gas.txt", "We read the meter. Kind regards"),
        (
            "Haus/Geburtsurkunde.txt",
            "Unsere Kinder: Lena, 4. März 2019",
        ),
        ("Haus/Sommerfest.txt", "Am 6. Juni, mit Musik"),
        ("Sport/Trainingsplan.txt", "Montag 18 Uhr"),
        ("Bahn/Fahrkarte.txt", "Der Zug nach Bern, Gleis 7"),
    ]);
    for (question, first) in [
        ("How old is our child?", "Haus/Geburtsurkunde.txt"),
        ("When is the summer party?", "Haus/Sommerfest.txt"),
    ] {
        assert_eq!(paths(&steps(&lab, &[question])), [first], "{question}");
    }
    // Another file only holds a longer word, so the everyday names are asked too.
    let found = steps(&lab, &["When does the train leave?"]);
    assert!(paths(&found).contains(&"Bahn/Fahrkarte.txt"));
}

#[test]
fn a_loose_name_finds_its_plural() {
    let lab = read(&[
        ("Maison/Jardin.txt", "Les échelles sont dans le garage."),
        ("Maison/Toit.txt", "Le toit est refait."),
    ]);
    let found = steps(&lab, &["Where is the ladder?"]);
    assert_eq!(paths(&found), ["Maison/Jardin.txt"]);
}

#[test]
fn a_short_english_word_finds_its_plural_and_ends_no_other_word() {
    let lab = read(&[
        ("House/Lamp desk.txt", "20 watt"),
        ("House/Lamp hall.txt", "40 watt"),
        ("House/Rent 2023.txt", "880 pounds"),
        ("House/Rent 2024.txt", "900 pounds"),
        ("Family/Grandparents 2025.txt", "They come in May."),
    ]);
    let question = "How many lamps do we have?";
    let text = told(&steps(&lab, &[question]), question).unwrap();
    assert!(text.starts_with("2 "), "{text}");
    let found = steps(&lab, &["How high was the last rent?"]);
    assert_eq!(
        paths(&found),
        ["House/Rent 2024.txt", "House/Rent 2023.txt"]
    );
}

#[test]
fn a_question_that_names_whom_it_means_takes_nothing_along() {
    let lab = read(&[
        ("Reisen/Rental car.txt", "Rental car in Spain, 7 days."),
        ("Haus/Rent increase 2023.txt", "The rent is 900 pounds."),
        ("Haus/Dentist 2023.txt", "The dentist took 90 pounds."),
    ]);
    let before = "What did the dentist cost in 2023?";
    let found = steps(&lab, &[before, "How much is it to rent a car?"]);
    assert!(
        paths(&found).contains(&"Reisen/Rental car.txt"),
        "{:?}",
        paths(&found)
    );
}

#[test]
fn what_two_names_mean_together_keeps_its_place() {
    let mut files = vec![(
        "Post/Einladung.txt".to_string(),
        "Eva und Paul kommen am 3. Mai.".to_string(),
    )];
    for name in ["Eva", "Paul"] {
        files.extend((1..=6).map(|i| {
            (
                format!("{name}/Notiz {i}.txt"),
                format!("{name} kauft {i} Eier, {name} geht."),
            )
        }));
    }
    let files: Vec<(&str, &str)> = files.iter().map(|(a, b)| (&**a, &**b)).collect();
    let found = steps(&read(&files), &["When do Eva and Paul come to dinner?"]);
    assert!(
        paths(&found).contains(&"Post/Einladung.txt"),
        "{:?}",
        paths(&found)
    );
}
