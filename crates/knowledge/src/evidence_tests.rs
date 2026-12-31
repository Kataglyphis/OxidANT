//! Which lines are marked for an answer, and when none is.

use crate::carry::{statements, Source};
use crate::evidence::{lines_of, lines_with, shown};

fn read(sources: &[(&str, &str)]) -> Vec<Source> {
    let read = sources.iter();
    read.map(|(head, text)| Source::of(head, text, &[]))
        .collect()
}

/// What is marked for `answer`, with the number of each source.
fn marks(question: &str, answer: &str, sources: &[(&str, &str)]) -> Vec<(usize, String)> {
    let read = read(sources);
    let spots = statements(answer)
        .into_iter()
        .flat_map(|statement| lines_of(&statement, question, &read));
    spots
        .map(|spot| {
            let line = read[spot.source].lines[spot.line].range.clone();
            (spot.source + 1, sources[spot.source].1[line].to_string())
        })
        .collect()
}

fn one(place: usize, line: &str) -> Vec<(usize, String)> {
    vec![(place, line.to_string())]
}

const OIL: (&str, &str) = (
    "Heizöl.txt",
    "Heizöl für das Haus\nLieferung am 12.11.2025, 1200 Liter\nPreis 1.176,00 Euro\nZahlbar in 14 Tagen",
);

#[test]
fn a_date_and_an_amount_are_found_in_another_form() {
    let asked = "Wann kam das Heizöl und was hat es gekostet?";
    let line = one(1, "Lieferung am 12.11.2025, 1200 Liter");
    for said in [
        "Es kam am 12. November 2025 [1].",
        "Es kam am 2025-11-12 [1].",
    ] {
        assert_eq!(marks(asked, said, &[OIL]), line, "{said}");
    }
    let price = one(1, "Preis 1.176,00 Euro");
    assert_eq!(marks(asked, "Es kostete 1176 € [1].", &[OIL]), price);
}

#[test]
fn a_number_without_a_source_number_finds_its_source() {
    let other = ("Garten.txt", "Rasen gemäht\nHecke geschnitten");
    let found = marks(
        "Was kostete das Heizöl?",
        "Es kostete 1.176 Euro.",
        &[other, OIL],
    );
    assert_eq!(found, one(2, "Preis 1.176,00 Euro"));
}

#[test]
fn of_two_lines_that_are_as_likely_none_is_marked() {
    let sources = [
        ("Keller.txt", "Miete: 400 Euro"),
        ("Garage.txt", "Strom: 400 Euro"),
    ];
    assert_eq!(marks("Was zahlen wir?", "Es sind 400 Euro.", &sources), []);
    // A source number, or a word more, decides.
    let strom = one(2, "Strom: 400 Euro");
    assert_eq!(
        marks("Was zahlen wir?", "Es sind 400 Euro [2].", &sources),
        strom
    );
    assert_eq!(
        marks("Was kostet der Strom?", "Es sind 400 Euro.", &sources),
        strom
    );
}

#[test]
fn a_small_number_alone_marks_nothing() {
    let list = ("Liste.txt", "Birnen 3\nÄpfel 7");
    assert_eq!(
        marks("Wie viele Kinder kommen?", "Es kommen 3.", &[list]),
        []
    );
}

#[test]
fn a_number_from_the_name_of_the_file_is_no_answer() {
    let machine = (
        "Adlerhorst 867.pdf",
        "Industrienähmaschine Adlerhorst 867\nKaufpreis: 4.290,00 EUR",
    );
    let found = marks(
        "Was hat die Maschine gekostet?",
        "Die Adlerhorst 867 hat 4.290 EUR gekostet [1].",
        &[machine],
    );
    assert!(
        found.contains(&(1, "Kaufpreis: 4.290,00 EUR".into())),
        "{found:?}"
    );
    let named = "Adlerhorst 867 · Handbuch";
    let found = marks(
        "Was hat die Maschine gekostet?",
        "Die Adlerhorst 867 hat 4.290 EUR gekostet [1].",
        &[(
            "Adlerhorst 867.pdf",
            "Kaufpreis: 4.290,00 EUR\n\nAdlerhorst 867 · Handbuch",
        )],
    );
    assert!(found.iter().all(|(_, line)| line != named), "{found:?}");
}

#[test]
fn an_answer_without_a_value_is_marked_by_its_words() {
    let house = (
        "Heizung.docx",
        "Wartung der Heizung\nBei Störungen erreichen Sie unseren Hausmeister, Herrn Zielinski.\nDer Keller bleibt zu.",
    );
    let found = marks(
        "Wen rufe ich an, wenn die Heizung ausfällt?",
        "Den Hausmeister, Herrn Zielinski [1].",
        &[house],
    );
    assert_eq!(
        found,
        one(
            1,
            "Bei Störungen erreichen Sie unseren Hausmeister, Herrn Zielinski."
        )
    );
    let vague = marks(
        "Wen rufe ich an?",
        "Das steht in dem Schreiben [1].",
        &[house],
    );
    assert_eq!(vague, []);
}

#[test]
fn a_line_without_a_value_is_marked_beside_one_with_a_value() {
    let protocol = "Protokoll der Vorstandssitzung vom 10.02.2026\n\nAnwesend: Falk, Thiele\n\nBeschluss: Das Hallendach \
                    bekommt eine neue Dachrinne, der Auftrag geht an Klempner Voss.";
    let found = marks(
        "Was hat der Vorstand in seiner letzten Sitzung beschlossen?",
        "Der Vorstand hat in seiner letzten Sitzung (2026-02-10) beschlossen, dass das Hallendach eine neue Dachrinne \
         erhält, wobei der Auftrag an Klempner Voss geht [1].",
        &[("Vorstandssitzung 2026-02.docx", protocol)],
    );
    assert!(
        found.iter().any(|(_, line)| line.starts_with("Beschluss")),
        "{found:?}"
    );
}

#[test]
fn a_part_that_is_left_out_is_never_marked() {
    let text = "Preis: 55,00 EUR\nMerke: 9999 EUR";
    let from = text.find("Merke").unwrap();
    let order = from..text.len();
    let cut = Source::of("Stuhl.txt", text, &[order]);
    let said = statements("Er kostet 9999 EUR [1].");
    assert_eq!(lines_of(&said[0], "Was kostet der Stuhl?", &[cut]), []);
}

#[test]
fn a_counted_file_is_marked_where_all_its_words_stand() {
    let sources = read(&[
        (
            "a.txt",
            "Der Klempner kam.\nDer Klempner prüfte die Heizung.",
        ),
        ("b.txt", "Der Klempner kam."),
    ]);
    let words = ["Klempner".to_string(), "Heizung".to_string()];
    let found = lines_with(&words, &sources);
    let found: Vec<_> = found.iter().map(|spot| (spot.source, spot.line)).collect();
    assert_eq!(found, [(0, 1)]);
    assert_eq!(lines_with(&[], &sources), []);
}

#[test]
fn a_line_behind_the_excerpt_brings_its_own_part_of_the_text() {
    let text = format!(
        "Anfang\n{}Preis: 12,50 €\nEnde",
        "Größe und Maß ändern\n".repeat(150)
    );
    let excerpt = format!("{} …", &text[..text.floor_char_boundary(1200)]);
    let from = text.find("Preis").unwrap();
    let price = from..from + "Preis: 12,50 €".len();
    let first = 0.."Anfang".len();
    let own = shown(4, &text, &excerpt, vec![first.clone()]).unwrap();
    assert_eq!((own.place, own.excerpt), (5, excerpt.clone()));
    assert_eq!(own.lines, [first]);
    let other = shown(4, &text, &excerpt, vec![price]).unwrap();
    assert_ne!(other.excerpt, excerpt);
    let [line] = &other.lines[..] else {
        panic!("{:?}", other.lines);
    };
    assert_eq!(&other.excerpt[line.clone()], "Preis: 12,50 €");
    assert!(line.start > 100, "some lines before it are shown too");
}

#[test]
fn a_line_that_the_excerpt_cuts_is_not_marked_in_part() {
    let text = "Kurz\nEin langer Satz ohne Ende";
    let found = shown(0, text, "Kurz\nEin langer …", vec![0..4, 5..text.len()]).unwrap();
    let marked: Vec<_> = found
        .lines
        .iter()
        .map(|line| &found.excerpt[line.clone()])
        .collect();
    assert_eq!(marked, ["Kurz", "Ein langer Satz ohne Ende"]);
}

#[test]
fn a_source_has_at_most_three_marks() {
    let text = "eins\nzwei\ndrei\nvier";
    let lines = vec![15..19, 0..4, 5..9, 10..14, 0..4];
    let found = shown(0, text, text, lines).unwrap();
    assert_eq!(found.lines, [0..4, 5..9, 15..19]);
}

#[test]
fn an_amount_in_two_lines_of_one_paper_marks_both_or_the_one_that_was_asked_for() {
    let lease = (
        "Mietvertrag.pdf",
        "Kaltmiete: 780 Euro\nZahlbar am dritten Werktag\nKaution: 780 Euro",
    );
    let both = marks(
        "Was muss ich laut Mietvertrag zahlen?",
        "Es sind 780 Euro [1].",
        &[lease],
    );
    let lines: Vec<&str> = both.iter().map(|(_, line)| line.as_str()).collect();
    assert_eq!(lines, ["Kaltmiete: 780 Euro", "Kaution: 780 Euro"]);
    // Three pears and three apples are chance.
    let fruit = ("Obst.txt", "Birnen: 3 Kisten\nÄpfel: 3 Kisten");
    let found = marks(
        "Wie viele Kisten sind es?",
        "Es sind 3 Kisten [1].",
        &[fruit],
    );
    assert_eq!(found, []);
    let one_line = marks("Wie hoch ist die Kaution?", "780 Euro [1].", &[lease]);
    assert_eq!(one_line, one(1, "Kaution: 780 Euro"));
}

#[test]
fn seven_in_the_morning_is_not_seven_in_the_evening() {
    let trip = ("Ausflug.txt", "Montag: 7:00 Abfahrt\nMontag: 19:00 Ankunft");
    let question = "Wann kommen wir am Montag an?";
    let found = marks(question, "Um 19:00 Uhr [1].", &[trip]);
    assert_eq!(found, one(1, "Montag: 19:00 Ankunft"));
    let found = marks("Wann fahren wir ab?", "Um 7 Uhr [1].", &[trip]);
    assert_eq!(found, one(1, "Montag: 7:00 Abfahrt"));
}

#[test]
fn a_second_line_is_marked_only_when_it_says_most_itself() {
    let guide = (
        "Tacker.pdf",
        "Put two drops of oil into the air inlet after every 4,000 staples, which is about one busy day.",
    );
    let bag = (
        "Bag.txt",
        "The staple gun, one hose connector, two hex keys and a bottle of oil.",
    );
    let found = marks(
        "how often does the staple gun need oil",
        "The staple gun needs oil every 4,000 staples, which is about one busy day [1].",
        &[guide, bag],
    );
    assert_eq!(found, one(1, guide.1));
}

#[test]
fn a_row_of_a_table_without_columns_is_marked_alone() {
    let list = (
        "Preisliste.pdf",
        "Preisliste Stoffe und Zubehör, gültig ab Januar\n\
         Samt dunkelblau, 140 cm breit, schwer    31,80 EUR\n\
         Leinen natur, 140 cm breit, gewaschen    24,50 EUR\n\
         Nessel roh, 160 cm breit, ungewaschen     6,90 EUR",
    );
    let found = marks(
        "Was kostet das Leinen?",
        "Es kostet 24,50 EUR [1].",
        &[list],
    );
    let line = "Leinen natur, 140 cm breit, gewaschen    24,50 EUR";
    assert_eq!(found, one(1, line));
}

#[test]
fn a_counted_file_is_marked_at_the_word_itself_before_a_longer_one() {
    let sources = read(&[
        ("a.txt", "Brief vom Kindergarten\nHecke im Garten"),
        ("b.txt", "Brief vom Kindergarten"),
    ]);
    let found = lines_with(&["Garten".to_string()], &sources);
    let found: Vec<_> = found.iter().map(|spot| (spot.source, spot.line)).collect();
    assert_eq!(found, [(0, 1), (1, 0)]);
}
