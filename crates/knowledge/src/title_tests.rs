//! Points that know the name of their file, with the scripted model of [`crate::meaning_tests`].

use std::fs;
use std::sync::Arc;

use crate::meaning_tests::{done, meaning, paths, read, understand, Model};
use crate::tests::Lab;
use crate::{Control, KnowledgeError};

/// The model that wants a title.
const TITLED: &str = "embeddinggemma-2";
/// Says of itself only that it is a letter: what it is about stands in its folder.
const LETTER: &str = "Sehr geehrte Frau Beispiel, der Betrag steigt zum Mai.";
/// Asks in none of the words of [`LETTER`] or of its path.
const RENT: &str = "Was will der Vermieter?";

const FILES: [(&str, &str); 3] = [
    ("Wohnung/Brief 2024.txt", LETTER),
    ("Arzt/Pass.txt", "Eintrag vom Juni."),
    ("Reise/Plan.txt", "Abfahrt am Montag."),
];

fn understood(model: &Model, files: &[(&str, &str)]) -> Lab {
    let lab = read(files).with_meaning(model.embedder(TITLED));
    assert_eq!(understand(&lab), done(files.len() as u64, 0));
    model.manner().texts.clear();
    lab
}

/// What the model was asked since the last time.
fn asked(model: &Model) -> Vec<String> {
    std::mem::take(&mut model.manner().texts)
}

fn titled(title: &str) -> String {
    format!("title: {title} | text: {LETTER}")
}

fn rename(lab: &Lab, from: &str, to: &str) {
    let to = lab.tree().join(to);
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    fs::rename(lab.tree().join(from), to).unwrap();
    lab.look(1);
}

fn remove(lab: &Lab, path: &str) {
    fs::remove_file(lab.tree().join(path)).unwrap();
    lab.look(1);
}

fn copy(lab: &Lab, from: &str, to: &str) {
    let to = lab.tree().join(to);
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    fs::copy(lab.tree().join(from), to).unwrap();
    lab.look(1);
    lab.read();
}

fn titles(lab: &Lab) -> Vec<String> {
    let db = lab.knowledge.writer();
    let mut rows = db
        .prepare("SELECT path FROM meaning_title ORDER BY path")
        .unwrap();
    let rows = rows.query_map([], |row| row.get(0)).unwrap();
    rows.map(Result::unwrap).collect()
}

#[test]
fn a_letter_is_found_by_what_its_folder_says() {
    let model = Model::start();
    let lab = read(&FILES).with_meaning(model.embedder(TITLED));
    assert_eq!(understand(&lab), done(3, 0));
    assert!(asked(&model).contains(&titled("Wohnung, Brief 2024")));
    assert_eq!(paths(&lab, RENT), ["Wohnung/Brief 2024.txt"]);
}

#[test]
fn only_the_renamed_file_gets_new_points_and_it_is_found_all_the_time() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    let points = "SELECT count(*) FROM meaning";
    rename(&lab, "Wohnung/Brief 2024.txt", "Urlaub/Brief 2024.txt");
    assert_eq!(meaning(&lab).understood, 2, "one is due again");
    assert_eq!(
        paths(&lab, RENT),
        ["Urlaub/Brief 2024.txt"],
        "by its old points"
    );
    model.manner().texts.clear();
    assert_eq!(understand(&lab), done(1, 0));
    assert_eq!(asked(&model), [titled("Urlaub, Brief 2024")]);
    assert_eq!(meaning(&lab).understood, 3);
    assert_eq!(lab.count(points), 3, "in the place of the old ones");
    assert_eq!(
        paths(&lab, "Wie war es am Strand?"),
        ["Urlaub/Brief 2024.txt"]
    );
    assert!(paths(&lab, RENT).is_empty());
    assert_eq!(understand(&lab), done(0, 0));
    // The name somebody changed is gone from the index too.
    let paths = ["Arzt/Pass.txt", "Reise/Plan.txt", "Urlaub/Brief 2024.txt"];
    assert_eq!(titles(&lab), paths);
}

#[test]
fn a_copy_with_another_name_costs_no_new_point() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    copy(
        &lab,
        "Wohnung/Brief 2024.txt",
        "Urlaub/Neuere Kopie von einem Brief.txt",
    );
    assert_eq!(meaning(&lab).understood, 3);
    assert_eq!(understand(&lab), done(0, 0));
    assert_eq!(asked(&model), [""; 0]);
}

#[test]
fn a_copy_gives_its_name_once_the_named_file_is_gone() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    copy(&lab, "Wohnung/Brief 2024.txt", "Urlaub/Kopie.txt");
    remove(&lab, "Wohnung/Brief 2024.txt");
    assert_eq!(understand(&lab), done(1, 0));
    assert_eq!(asked(&model), [titled("Urlaub, Kopie")]);
}

#[test]
fn of_several_copies_the_one_a_hit_shows_gives_the_title() {
    let model = Model::start();
    let lab = Lab::new();
    lab.write("Alt/Brief.txt", LETTER);
    lab.write("Wohnung/Brief.txt", LETTER);
    let old = fs::File::options()
        .write(true)
        .open(lab.tree().join("Alt/Brief.txt"))
        .unwrap();
    let long_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(86_400);
    old.set_modified(long_ago).unwrap();
    drop(old);
    lab.look(lab.add());
    lab.read();
    let lab = lab.with_meaning(model.embedder(TITLED));
    assert_eq!(understand(&lab), done(1, 0));
    assert_eq!(asked(&model), [titled("Wohnung, Brief")]);
    assert_eq!(paths(&lab, RENT), ["Wohnung/Brief.txt"]);
}

#[test]
fn a_deleted_file_leaves_no_name_behind() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    remove(&lab, "Wohnung/Brief 2024.txt");
    assert_eq!(lab.count("SELECT count(*) FROM content"), 2);
    assert_eq!(titles(&lab), ["Arzt/Pass.txt", "Reise/Plan.txt"]);
}

#[test]
fn a_stopped_renewal_goes_on_where_it_was() {
    let model = Model::start();
    // Each with a length of its own: a look takes a file for a renamed one only when no other fits as well.
    let pages: Vec<String> = (0..50)
        .map(|i| format!("Blatt vom Vermieter {}", "und so ".repeat(i)))
        .collect();
    let files: Vec<(String, &str)> = pages
        .iter()
        .enumerate()
        .map(|(i, text)| (format!("Alt/{i}.txt"), text.as_str()))
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(a, b)| (&**a, *b)).collect();
    let lab = understood(&model, &files);
    fs::rename(lab.tree().join("Alt"), lab.tree().join("Neu")).unwrap();
    lab.look(1);
    let control = Arc::new(Control::default());
    model.manner().texts.clear();
    model.manner().stops = Some(control.clone());
    assert!(lab.knowledge.understand(&control).unwrap().stopped);
    model.manner().stops = None;
    let left = 50 - meaning(&lab).understood;
    assert!((1..50).contains(&left), "{left}");
    assert_eq!(understand(&lab), done(left, 0));
    assert_eq!(meaning(&lab).understood, 50);
}

#[test]
fn new_texts_come_before_new_titles() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    lab.write("Neu/Brief.txt", "Ein neuer Brief.");
    rename(&lab, "Wohnung/Brief 2024.txt", "Urlaub/Brief 2024.txt");
    lab.read();
    assert_eq!(understand(&lab), done(2, 0));
    let new = "title: Neu, Brief | text: Ein neuer Brief.".to_owned();
    assert_eq!(asked(&model), [new, titled("Urlaub, Brief 2024")]);
}

#[test]
fn a_passage_the_model_breaks_on_under_its_new_name_keeps_its_old_points() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    rename(&lab, "Wohnung/Brief 2024.txt", "Urlaub/Brief 2024.txt");
    model.manner().breaks_on = Some("Urlaub, ");
    assert_eq!(understand(&lab), done(0, 1));
    let now = meaning(&lab);
    assert_eq!((now.understood, now.failed.values().sum::<u64>()), (2, 1));
    assert_eq!(understand(&lab), done(0, 0), "it is not tried for ever");
    assert_eq!(paths(&lab, RENT), ["Urlaub/Brief 2024.txt"]);
    model.manner().breaks_on = None;
    lab.knowledge.forget_meaning(&Control::default()).unwrap();
    assert_eq!(understand(&lab), done(1, 0));
}

#[test]
fn a_model_that_wants_no_title_never_hears_of_a_renaming() {
    let model = Model::start();
    let lab = read(&FILES).with_meaning(model.embedder("bge-m3"));
    assert_eq!(understand(&lab), done(3, 0));
    assert!(asked(&model).contains(&LETTER.into()));
    rename(&lab, "Wohnung/Brief 2024.txt", "Urlaub/Brief 2024.txt");
    assert_eq!(meaning(&lab).understood, 3);
    assert_eq!(understand(&lab), done(0, 0));
    assert_eq!(titles(&lab), [""; 0]);
}

/// Turns the index into one of the version before the titles.
fn without_titles(lab: &Lab) {
    let db = lab.knowledge.writer();
    db.execute_batch(
        "DROP TABLE meaning_title; ALTER TABLE meaning DROP COLUMN title; PRAGMA user_version = 2;",
    )
    .unwrap();
}

#[test]
fn points_made_without_the_name_have_to_be_made_anew() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    without_titles(&lab);
    let older = "UPDATE meaning_model SET passage_prefix = 'title: none | text: '";
    lab.knowledge.writer().execute_batch(older).unwrap();
    let lab = lab.reopened().with_meaning(model.embedder(TITLED));
    let before = meaning(&lab);
    assert!(before.is_outdated, "the page says so before anybody asks");
    assert_eq!(before.model.as_deref(), Some(TITLED));
    let changed = KnowledgeError::MeaningChanged(TITLED.into());
    assert_eq!(understand(&lab), Err(changed.clone()));
    let found = lab.knowledge.find("Betrag im Mai", None).unwrap();
    assert_eq!(found.words_only, Some(changed));
    assert_eq!(found.places[0].file.path, "Wohnung/Brief 2024.txt");
    lab.knowledge.forget_meaning(&Control::default()).unwrap();
    assert_eq!(understand(&lab), done(3, 0));
    assert!(!meaning(&lab).is_outdated);
    assert_eq!(paths(&lab, RENT), ["Wohnung/Brief 2024.txt"]);
}

#[test]
fn points_of_a_model_without_titles_survive_the_new_layout() {
    let model = Model::start();
    let lab = read(&FILES).with_meaning(model.embedder("bge-m3"));
    assert_eq!(understand(&lab), done(3, 0));
    without_titles(&lab);
    let lab = lab.reopened().with_meaning(model.embedder("bge-m3"));
    let now = meaning(&lab);
    assert_eq!((now.understood, now.is_outdated), (3, false));
    assert_eq!(understand(&lab), done(0, 0));
    lab.write("Neu/Brief.txt", "Die Wohnung ist kalt.");
    lab.look(1);
    lab.read();
    assert_eq!(understand(&lab), done(1, 0));
    assert_eq!(paths(&lab, RENT), ["Neu/Brief.txt"]);
}
