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
    let turns = ["a", "Kaufvertrag", "Bücher/c", "b", "Bücher/d"];
    assert_eq!(places("default"), turns);
    // Behind every passage, those of the other shelf too.
    let free = ["a", "b", "Bücher/c", "Bücher/d", "Kaufvertrag"];
    assert_eq!(places("names=free"), free);
    assert_eq!(places("names=off"), free[..4]);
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
fn a_merge_per_document_gives_each_a_place_before_a_second_page() {
    let page = "Die Hausratversicherung deckt alles im Haushalt. ".repeat(48);
    let book = format!("{page}{page}{page}");
    let short = "Hausratversicherung, und dann viele Worte über ganz andere Dinge im Leben.";
    let lab = read(&[("Handbuch.txt", &book), ("Brief.txt", short)], &[]);
    assert!(lab.count("SELECT count(*) FROM passage") >= 4);
    let places = |ranking: &str| places(&lab, ranking, "Hausratversicherung Haushalt");
    assert_eq!(places("names=off"), ["Handbuch", "Handbuch", "Brief"]);
    let once = ["Handbuch", "Brief", "Handbuch"];
    assert_eq!(places("merge=documents"), once);
}

#[test]
fn a_name_lifts_a_document_that_the_words_found_too() {
    let files = [
        ("Reise 1.txt", "Tickets für die Bahn, Tickets und Tickets."),
        ("Reise 2.txt", "Tickets für die Bahn und Tickets."),
        ("Tickets 3.txt", "Eine Anlage."),
        ("Tickets 4.txt", "Eine zweite Anlage."),
        (
            "Tickets und noch viel mehr.txt",
            "Hier stehen neben den Tickets auch viele andere Dinge.",
        ),
    ];
    let lab = read(&files, &[]);
    let places = |ranking: &str| places(&lab, ranking, "Tickets");
    // The third of the names is looked through for no page, but the words found one.
    let lifted = "Tickets und noch viel mehr";
    assert_eq!(places("merge=documents,names=off")[2], lifted);
    assert_eq!(places("merge=documents")[0], lifted);
}

#[test]
fn one_score_per_word_does_not_prefer_the_word_with_more_spellings() {
    let mut files = vec![
        (
            "x/Rechnungen alt.txt",
            "Rechnungen liegen im blauen Ordner.",
        ),
        ("x/Stromab.txt", "Stromab liegen Ordner."),
    ];
    let others: Vec<(String, String)> = (0..20)
        .map(|i| (format!("y/{i}.txt"), format!("Blatt {i} ohne Belang.")))
        .collect();
    files.extend(others.iter().map(|(a, b)| (a.as_str(), b.as_str())));
    let lab = read(&files, &[]);
    let question = "Rechnungen Stromab";
    let [spelling, word] = ["names=off", "names=off,score=word"];
    assert_eq!(
        places(&lab, spelling, question),
        ["x/Rechnungen alt", "x/Stromab"]
    );
    assert_eq!(
        places(&lab, word, question),
        ["x/Stromab", "x/Rechnungen alt"]
    );
    // The names too.
    assert_eq!(places(&lab, "words=0", question)[0], "x/Rechnungen alt");
    assert_eq!(places(&lab, "words=0,score=word", question)[0], "x/Stromab");
}

#[test]
fn a_name_with_more_of_the_words_comes_first_by_either_score() {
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
    for ranking in ["default", "score=word"] {
        let first = &places(&lab, ranking, "Mietvertrag Garage")[0];
        assert_eq!(first, "Mietvertrag Garage", "{ranking}");
    }
}

#[test]
fn a_file_found_by_its_name_is_shown_and_not_a_copy_of_it() {
    let text = format!("{}Am Ende steht der Zählerstand.", "Wort ".repeat(400));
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
    for ranking in [
        "default",
        "names=free",
        "names=2",
        "merge=documents",
        "score=word",
    ] {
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
