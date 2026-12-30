//! What a page shows of the index: folders to choose from, what is not read, and the text behind a source.

use crate::tests::Lab;
use crate::{Kind, KnowledgeError, NewSource, PageText, Place, Unread};

#[test]
fn folders_are_counted_with_all_below_them() {
    let lab = Lab::new();
    lab.write("Briefe/a.txt", "eins");
    lab.write("Briefe/2024/b.txt", "zwei");
    lab.write("Briefe/2024/bild.jpg", "jpg");
    // Sorted between "Briefe/" and "Briefe0" a careless range would take this one along.
    lab.write("Briefe-alt/c.txt", "drei");
    lab.write("lose.txt", "vier");
    let id = lab.add();
    lab.look(id);
    let folders = |below: &str| {
        let folders = lab.knowledge.folders(id, below).unwrap().into_iter();
        let folders = folders.map(|f| (f.path, f.files, f.documents, f.bytes));
        folders.collect::<Vec<_>>()
    };
    let old = ("Briefe-alt".into(), 1, 1, 4);
    assert_eq!(folders(""), [("Briefe".into(), 3, 2, 11), old.clone()]);
    assert_eq!(folders("Briefe"), [("Briefe/2024".into(), 2, 1, 7)]);
    assert_eq!(folders("\\Briefe\\"), folders("Briefe"));
    assert_eq!(folders("Briefe/2024"), []);
    let skipped = NewSource {
        id: Some(id),
        skip: vec!["Briefe".into()],
        ..lab.source()
    };
    lab.knowledge.put_source(&skipped).unwrap();
    assert_eq!(folders(""), [old]);
    let nobody = lab.knowledge.folders(id + 1, "");
    assert_eq!(nobody, Err(KnowledgeError::NoSuchSource(id + 1)));
}

#[test]
fn every_file_without_text_has_its_reason() {
    let lab = Lab::new();
    lab.write("gut.txt", "Der Vertrag endet.");
    lab.write("leer.txt", "");
    lab.write("bild.jpg", "jpg");
    lab.write("programm.exe", "MZ");
    lab.write("kaputt.pdf", "%PDF-1.7 und dann nichts");
    let id = lab.add();
    lab.look(id);
    let reasons = || {
        let unread = lab.knowledge.unread(id).unwrap().into_iter();
        let mut unread: Vec<_> = unread.map(|n| (n.why, n.kind, n.files, n.bytes)).collect();
        unread.sort_by_key(|(why, kind, ..)| (*why, *kind));
        unread
    };
    assert_eq!(reasons()[0], (Unread::Waiting, Kind::Pdf, 1, 24));
    lab.knowledge.read(&std::sync::Arc::default()).unwrap();
    assert_eq!(
        reasons(),
        [
            (Unread::Empty, Kind::Text, 1, 0),
            (Unread::Later, Kind::Photo, 1, 3),
            (Unread::Unsupported, Kind::Other, 1, 2),
            (Unread::Broken, Kind::Pdf, 1, 24),
        ]
    );
    for (detail, why) in [
        ("too_slow", Unread::TooSlow),
        ("denied", Unread::Denied),
        ("crashed", Unread::Crashed),
        ("the reader panicked", Unread::Broken),
    ] {
        let set = "UPDATE file SET detail = ?1 WHERE state = 'error'";
        lab.knowledge.writer().execute(set, [detail]).unwrap();
        assert_eq!(reasons().last().unwrap().0, why, "{detail}");
        let files = lab.knowledge.unread_files(id, why, 10).unwrap();
        let paths: Vec<_> = files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(paths, ["kaputt.pdf"], "{detail}");
    }
    let waiting = lab.knowledge.unread_files(id, Unread::Waiting, 10);
    assert_eq!(waiting, Ok(Vec::new()));
    assert_eq!(lab.knowledge.unread_files(id, Unread::Later, 0), Ok(vec![]));
}

#[test]
fn a_read_file_with_pages_nobody_could_read_is_not_kept_quiet() {
    let lab = Lab::new();
    lab.write("halb.txt", "Eine Seite davon ist nur ein Bild.");
    let id = lab.add();
    lab.look(id);
    lab.read();
    assert_eq!(lab.knowledge.unread(id), Ok(Vec::new()));
    let picture = "INSERT INTO page_todo SELECT id, 2, 'scan' FROM content";
    lab.knowledge.writer().execute(picture, []).unwrap();
    let unread = lab.knowledge.unread(id).unwrap();
    assert_eq!((unread[0].why, unread[0].files), (Unread::SomePages, 1));
}

#[test]
fn a_place_leads_to_its_text_and_to_no_other() {
    let lab = Lab::new();
    // Longer than one piece, so what stands beside the hit is shown too.
    let filler = "Der Wald ist still und die Wiese auch. ".repeat(150);
    let text = format!("{filler}Der Mietvertrag endet am 31.12.2027. {filler}");
    lab.write("brief.txt", &text);
    lab.write("anderer.txt", "Etwas ganz anderes.");
    let id = lab.add();
    lab.look(id);
    lab.read();
    let show = |file, place: &Place| lab.knowledge.page_text(file, place.content, place.passage);
    let found = lab.knowledge.find("Wann endet der Mietvertrag?", None);
    let place = found.unwrap().places.remove(0);
    let PageText { page, text } = show(place.file.id, &place).unwrap();
    assert_eq!(page, None);
    assert!(text.contains("Mietvertrag endet am 31.12.2027"));
    assert!(text.chars().count() > 2 * place.text.chars().count());
    // As from a format with pages: then it is the whole page, however many pieces it has, and nothing beside it.
    let pages =
        "UPDATE passage SET page = 1 + (part > 1), part = part - 2 * (part > 1) WHERE content_id IN
        (SELECT content_id FROM file WHERE path = 'brief.txt')";
    lab.knowledge.writer().execute(pages, []).unwrap();
    let pieces = lab.count("SELECT count(*) FROM passage WHERE page = 2");
    let paged = show(place.file.id, &place).unwrap();
    assert_eq!((paged.page, pieces), (Some(2), 3));
    assert!(paged.text.contains("Mietvertrag endet am 31.12.2027"));
    assert!(paged.text.trim_end().ends_with("und die Wiese auch."));
    let other = u32::try_from(lab.number_of("anderer.txt")).unwrap();
    assert_eq!(show(other, &place), Err(KnowledgeError::NoSuchFile(other)));
}

#[test]
fn an_old_place_never_shows_what_its_file_says_now() {
    let lab = Lab::new();
    lab.write("brief.txt", "Der Mietvertrag endet im Mai.");
    let id = lab.add();
    let read = || {
        lab.look(id);
        lab.read();
        let found = lab.knowledge.find("Mietvertrag", None);
        found.unwrap().places.remove(0)
    };
    let old = read();
    lab.write("brief.txt", "Der Mietvertrag ist verlängert.");
    let new = read();
    assert_eq!(old.passage, new.passage, "the number is used again");
    let page = |place: &Place| {
        let page = (place.file.id, place.content, place.passage);
        let page = lab.knowledge.page_text(page.0, page.1, page.2);
        page.map(|page| page.text)
    };
    assert_eq!(page(&new), Ok("Der Mietvertrag ist verlängert.".into()));
    assert_eq!(page(&old), Err(KnowledgeError::NoSuchFile(old.file.id)));
}
