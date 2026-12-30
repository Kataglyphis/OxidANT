//! What each setting of a ranking does to the places of a search over real folders.

use std::fs::File;
use std::time::{Duration, UNIX_EPOCH};

use crate::meaning_tests::Model;
use crate::tests::Lab;
use crate::{Control, NewSource};

/// The first five places of a question, by the names of their files without the ending.
fn places(lab: &Lab, ranking: &str, question: &str) -> Vec<String> {
    let embedder = lab.knowledge.embedder.as_ref();
    let point = embedder.map(|embedder| lab.knowledge.point_of(embedder, question, None).unwrap());
    let ranking = ranking.parse().unwrap();
    let found = lab.knowledge.search(question, None, point, &ranking, 5);
    let places = found.unwrap().places.into_iter();
    let names = places.map(|place| place.file.path.trim_end_matches(".txt").to_owned());
    names.collect()
}

fn read(files: &[(&str, &str)], apart: &[&str]) -> Lab {
    let lab = Lab::new();
    // Of two names that fit equally well the newer file comes first, and files written at once may share their time.
    for (second, (path, text)) in (0..).zip(files) {
        lab.write(path, text);
        let file = File::options().write(true).open(lab.tree().join(path));
        let date = UNIX_EPOCH + Duration::from_secs(second);
        file.unwrap().set_modified(date).unwrap();
    }
    let source = NewSource {
        apart: apart.iter().map(ToString::to_string).collect(),
        ..lab.source()
    };
    lab.look(lab.knowledge.put_source(&source).unwrap());
    lab.read();
    lab
}

#[test]
fn files_found_by_name_get_the_places_their_ranking_gives_them() {
    let lab = read(
        &[
            ("Kaufvertrag.txt", "Siehe Anlage."),
            ("a.txt", "Der Kaufvertrag über den Kaufvertrag."),
            ("b.txt", "Ein Kaufvertrag mit vielen anderen Worten."),
            ("Bücher/c.txt", "Was ein Kaufvertrag im Handbuch ist."),
            (
                "Bücher/d.txt",
                "Noch ein Kaufvertrag im Handbuch, aber viel weiter hinten.",
            ),
        ],
        &["Bücher"],
    );
    let places = |ranking: &str| places(&lab, ranking, "Kaufvertrag");
    let beside = ["a", "Kaufvertrag", "Bücher/c", "b", "Bücher/d"];
    assert_eq!(places("default"), beside);
    let without = ["a", "b", "Bücher/c", "Bücher/d"];
    assert_eq!(places("names=off"), without);
    let first = ["Kaufvertrag", "a", "Bücher/c", "b", "Bücher/d"];
    assert_eq!(places("names=1.5"), first);
    let last = ["a", "b", "Bücher/c", "Kaufvertrag", "Bücher/d"];
    assert_eq!(places("names=0.5"), last);
}

#[test]
fn words_and_meaning_each_stand_alone() {
    let model = Model::start();
    let files = [
        ("words.txt", "Was wir für die Allianz zahlen."),
        ("meaning.txt", "Die Kfz-Haftpflicht kostet 412 Euro."),
    ];
    let lab = read(&files, &[]).with_meaning(model.embedder("m"));
    lab.knowledge.understand(&Control::default()).unwrap();
    let places = |ranking: &str| places(&lab, ranking, "Allianz Auto");
    assert_eq!(places("default"), ["words", "meaning"]);
    assert_eq!(places("words=off"), ["meaning"]);
    assert_eq!(places("words=0.5"), ["meaning", "words"]);
    assert_eq!(places("words=0,meaning=0"), [""; 0]);
}

#[test]
fn a_name_lifts_a_page_that_the_words_found_too() {
    let files = [
        ("Reise 1.txt", "Tickets für die Bahn, Tickets und Tickets."),
        ("Reise 2.txt", "Tickets für die Bahn und Tickets."),
        (
            "Tickets.txt",
            "Hier stehen neben den Tickets auch viele andere Dinge.",
        ),
    ];
    let lab = read(&files, &[]);
    let places = |ranking: &str| places(&lab, ranking, "Tickets");
    assert_eq!(places("names=off"), ["Reise 1", "Reise 2", "Tickets"]);
    assert_eq!(places("default"), ["Tickets", "Reise 1", "Reise 2"]);
}

#[test]
fn files_of_one_fitting_name_leave_the_answer_among_the_five() {
    let letter =
        "Wir bestätigen die Kündigung: Ihr Stromvertrag endet, die Kündigung wirkt zum 31.03.2026.";
    // Of the files with a fitting name or folder two are lifted, however many there are.
    let counts = [(1, 2), (3, 4), (6, 4), (40, 4)];
    let paths = ["Stromvertrag ", "Stromvertrag/Scan "];
    for (path, (count, place)) in paths
        .iter()
        .flat_map(|path| counts.map(|count| (path, count)))
    {
        let contract = |i| {
            let text = format!("Stromvertrag Nummer {i}. Lieferstelle Hausnummer {i}.");
            (format!("{path}{}.txt", 1980 + i), text)
        };
        let manual = |i| {
            let text = format!("Blatt {i}: der Stromvertrag regelt den Strom.");
            (format!("Bücher/Blatt {i}.txt"), text)
        };
        let files = (0..count).map(contract).chain((0..6).map(manual));
        let files: Vec<(String, String)> = files.collect();
        let mut files: Vec<(&str, &str)> = files.iter().map(|(a, b)| (&**a, &**b)).collect();
        files.push(("Brief 17.txt", letter));
        let lab = read(&files, &["Bücher"]);
        let question = "Wann wirkt die Kündigung vom Stromvertrag?";
        let found = places(&lab, "default", question);
        assert_eq!(found[place - 1], "Brief 17", "{path}{count}: {found:?}");
        // With one file by name the letter is second behind any number of them.
        assert_eq!(places(&lab, "named=1", question)[1], "Brief 17");
    }
}

#[test]
fn books_of_a_fitting_name_take_no_place_of_a_paper() {
    let files = [
        ("Vertrag.txt", "Eine Anlage."),
        ("Bücher/Vertrag 1.txt", "Ein Blatt."),
        ("Bücher/Vertrag 2.txt", "Ein zweites Blatt."),
    ];
    let places = places(&read(&files, &["Bücher"]), "default", "Vertrag");
    assert_eq!(places, ["Vertrag", "Bücher/Vertrag 2", "Bücher/Vertrag 1"]);
}

#[test]
fn a_file_with_a_fitting_name_is_shown_or_listed() {
    let model = Model::start();
    // Words and meaning both find each letter, so it counts more than a name alone.
    let letters: Vec<(String, String)> = (0..5)
        .map(|i| {
            let text = format!("Brief {i}: die Impfung zahlt die Kasse.");
            (format!("Brief {i}.txt"), text)
        })
        .collect();
    let mut files: Vec<(&str, &str)> = letters.iter().map(|(a, b)| (&**a, &**b)).collect();
    files.push(("Impfung Hund.txt", "Tetanus am 03.05.2021, Charge 4711."));
    let lab = read(&files, &[]).with_meaning(model.embedder("m"));
    lab.knowledge.understand(&Control::default()).unwrap();
    let found = lab.knowledge.find("Wo ist die Impfung vom Hund?", None);
    let found = found.unwrap();
    let shown = found.places.iter().map(|place| &place.file);
    let mut files = shown.chain(&found.by_name);
    assert!(
        files.any(|file| file.path == "Impfung Hund.txt"),
        "{found:?}"
    );
}

#[test]
fn a_name_with_more_of_the_words_comes_first() {
    let mut files = vec![
        ("Mietvertrag Garage.txt", "Eine Anlage."),
        ("Mietvertrag.txt", "Eine zweite Anlage."),
        ("Garage.txt", "Eine dritte Anlage."),
    ];
    // A word in half of all names is worth nothing.
    let others: Vec<(String, String)> = (0..20)
        .map(|i| (format!("{i}.txt"), format!("Blatt {i} ohne Belang.")))
        .collect();
    files.extend(others.iter().map(|(a, b)| (a.as_str(), b.as_str())));
    let lab = read(&files, &[]);
    let first = &places(&lab, "default", "Mietvertrag Garage")[0];
    assert_eq!(first, "Mietvertrag Garage");
}

#[test]
fn copies_of_one_file_count_as_one_name() {
    let files = [
        ("Vertrag alt.txt", "Eine Anlage."),
        ("Vertrag.txt", "Eine zweite Anlage."),
        ("Kopie/Vertrag.txt", "Eine zweite Anlage."),
    ];
    let places = places(&read(&files, &[]), "default", "Vertrag");
    assert_eq!(places, ["Kopie/Vertrag", "Vertrag alt"]);
}

#[test]
fn a_file_found_by_its_name_is_shown_and_not_a_copy_of_it() {
    let text = "Wort ".repeat(400);
    // The words of the first question find the page too, and there the newer copy.
    let text = format!("Ablesung vom Mai. {text}Am Ende steht der Zählerstand.");
    let files = [("Ablesung.txt", &*text), ("Kopie.txt", &*text)];
    let lab = read(&files, &[]);
    for (question, name) in [("Ablesung", "Ablesung"), ("Kopie", "Kopie")] {
        assert_eq!(places(&lab, "default", question), [name]);
    }
    let ranking = "default".parse().unwrap();
    let found = lab.knowledge.search("Zählerstand", None, None, &ranking, 5);
    let excerpt = &found.unwrap().places[0].excerpt;
    assert!(excerpt.contains("Zählerstand"), "{excerpt}");
}

#[test]
fn a_longer_list_begins_with_the_places_a_user_sees() {
    let files: Vec<(String, String)> = (0..30)
        .map(|i| {
            let folder = if i % 3 == 0 { "Bücher/" } else { "" };
            let name = if i % 7 == 0 { "Vertrag" } else { "Blatt" };
            let text = format!("Der Vertrag Nummer {i}. {}", "Wort ".repeat(i));
            (format!("{folder}{name} {i}.txt"), text)
        })
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(a, b)| (&**a, &**b)).collect();
    let lab = read(&files, &["Bücher"]);
    for ranking in ["default", "names=2", "names=off"] {
        let ranking = ranking.parse().unwrap();
        let find = |most| {
            let found = lab.knowledge.search("Vertrag", None, None, &ranking, most);
            found.unwrap()
        };
        let (short, long) = (find(5), find(50));
        assert_eq!((short.places.len(), long.places.len()), (5, 30));
        assert_eq!(short.places, long.places[..5], "{ranking}");
        assert_eq!(short.by_name, long.by_name, "{ranking}");
    }
}
