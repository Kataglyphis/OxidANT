//! The old binary formats of Word, PowerPoint and Outlook, on files built here record by record.

use std::cell::Cell;
use std::io::{Cursor, Write};

use cfb::{CompoundFile, Version};
use encoding_rs::{UTF_16LE, WINDOWS_1252};

use super::tests::{archive, read, text};
use super::*;

/// A container with these streams; a path makes its folders.
fn ole(streams: &[(&str, &[u8])]) -> Vec<u8> {
    let mut file = CompoundFile::create_with_version(Version::V3, Cursor::new(Vec::new())).unwrap();
    for (path, bytes) in streams {
        if let Some((folder, _)) = path.rsplit_once('/') {
            file.create_storage_all(folder).unwrap();
        }
        file.create_stream(path).unwrap().write_all(bytes).unwrap();
    }
    file.flush().unwrap();
    file.into_inner().into_inner()
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

fn put(bytes: &mut [u8], place: usize, value: &[u8]) {
    bytes[place..place + value.len()].copy_from_slice(value);
}

fn put_all(bytes: &mut [u8], place: usize, values: &[u32]) {
    let values: Vec<u8> = values.iter().flat_map(|n| n.to_le_bytes()).collect();
    put(bytes, place, &values);
}

/// Where the text begins in the files built here.
const TEXT: usize = 0x410;

/// A letter of Word 97.
#[derive(Default)]
struct Letter<'a> {
    /// The text of each piece, and how many bytes a letter takes in it.
    pieces: &'a [(&'a str, usize)],
    /// How many letters each part has; all of them are body when this is empty.
    counts: &'a [u32],
    /// Runs of bytes from the start of the text: where each ends, and its marks.
    runs: &'a [(usize, &'a [u8])],
    flags: u16,
}

impl Letter<'_> {
    fn streams(&self) -> (Vec<u8>, Vec<u8>) {
        let (mut main, mut places) = (vec![0; TEXT], Vec::new());
        // Back to front, so only the table knows the order.
        for (text, width) in self.pieces.iter().rev() {
            places.push(match width {
                1 => (main.len() as u32 * 2) | 0x4000_0000,
                _ => main.len() as u32,
            });
            main.extend(match width {
                1 => WINDOWS_1252.encode(text).0.into_owned(),
                _ => utf16(text),
            });
        }
        let mut ends = vec![0];
        for (text, _) in self.pieces {
            ends.push(ends[ends.len() - 1] + text.encode_utf16().count() as u32);
        }
        // Formats of whole pieces stand before the list.
        let mut table = vec![1, 2, 0, 7, 7, 2];
        table.extend((ends.len() as u32 * 12 - 8).to_le_bytes());
        table.extend(ends.iter().flat_map(|end| end.to_le_bytes()));
        for place in places.iter().rev() {
            table.extend([0, 0]);
            table.extend(place.to_le_bytes());
            table.extend([0, 0]);
        }
        put_all(&mut main, 0x1a2, &[0, table.len() as u32]);
        if !self.runs.is_empty() {
            let page = self.page();
            main.resize(main.len().next_multiple_of(512), 0);
            put_all(&mut main, 0xfa, &[table.len() as u32, 12]);
            table.extend([0; 8]);
            table.extend((main.len() as u32 / 512).to_le_bytes());
            main.extend(page);
        }
        put(&mut main, 2, &193_u16.to_le_bytes());
        put(&mut main, 0x0a, &self.flags.to_le_bytes());
        let all = [ends[ends.len() - 1]];
        put_all(
            &mut main,
            0x4c,
            if self.counts.is_empty() {
                &all
            } else {
                self.counts
            },
        );
        (main, table)
    }

    /// The page that holds the marks of the runs.
    fn page(&self) -> Vec<u8> {
        let mut page = vec![0; 512];
        let mut free = 510;
        put_all(&mut page, 0, &[TEXT as u32]);
        for (i, (end, marks)) in self.runs.iter().enumerate() {
            put_all(&mut page, (i + 1) * 4, &[(TEXT + end) as u32]);
            if !marks.is_empty() {
                free -= (marks.len() + 2) & !1;
                page[free] = marks.len() as u8;
                put(&mut page, free + 1, marks);
                page[(self.runs.len() + 1) * 4 + i] = (free / 2) as u8;
            }
        }
        page[511] = self.runs.len() as u8;
        page
    }

    fn file(&self) -> Vec<u8> {
        let (main, table) = self.streams();
        let name = if self.flags & 0x0200 == 0 {
            "0Table"
        } else {
            "1Table"
        };
        ole(&[
            ("WordDocument", &main),
            (name, &table),
            ("Data", &[1; 5_000]),
        ])
    }
}

#[test]
fn an_old_letter_is_read_in_the_order_of_its_pieces() {
    let pieces: &[(&str, usize)] = &[
        ("Kündigung – für ", 1),
        ("Łódź und Müller 😀", 2),
        ("\rGrüße", 1),
    ];
    for flags in [0, 0x0200] {
        let letter = Letter {
            pieces,
            flags,
            ..Letter::default()
        };
        for name in ["a.doc", "a.dot"] {
            assert_eq!(
                text(name, letter.file()),
                "Kündigung – für Łódź und Müller 😀\nGrüße"
            );
        }
    }
}

#[test]
fn an_old_letter_shows_results_of_fields_and_rows_of_tables() {
    let body = "\u{13} REF x \u{13} PAGE \u{14}7\u{15}\u{14}Anlage \u{13} DATE \u{14}heute\u{15}\u{15}!\r\
                Miete\u{7}800\u{7}\u{7}Strom\u{7}90\u{7}\u{7}\u{1}Zeilen\u{b}ende Nr.\u{a0}5\u{1e}6 Ver\u{1f}trag\u{15}";
    let letter = Letter {
        pieces: &[(body, 1)],
        ..Letter::default()
    };
    assert_eq!(
        text("a.doc", letter.file()),
        "Anlage heute!\nMiete\t800\nStrom\t90\nZeilen\nende Nr. 5-6 Vertrag"
    );
}

#[test]
fn an_old_letter_drops_deleted_words_and_comments() {
    let marks = [0x08, 0x08, 1, 0x0b, 0x6a, 1, 2, 3, 4, 0x00, 0x08];
    let (new, inverse) = ([&marks[..], &[1]].concat(), [&marks[..], &[0x81]].concat());
    let off = [&marks[..], &[0x80]].concat();
    let letter = Letter {
        pieces: &[("alt neu gut Fußnote Randnotiz Endnote", 1)],
        counts: &[12, 8, 0, 0, 10, 7],
        runs: &[(4, &new), (8, &off), (12, &inverse), (37, &[])],
        ..Letter::default()
    };
    assert_eq!(text("a.doc", letter.file()), "neu Fußnote Endnote");
}

#[test]
fn a_run_without_marks_borrows_none_from_the_places_beside_it() {
    // The two numbers at the start of the page read like the mark of a deleted word.
    let long = "wort ".repeat(0x10800 / 5);
    let letter = Letter {
        pieces: &[(&long, 1)],
        runs: &[(0x1_0800 - TEXT, &[]), (0x1_0900, &[])],
        ..Letter::default()
    };
    assert_eq!(text("a.doc", letter.file()).len(), long.trim_end().len());
}

#[test]
fn an_old_file_under_another_name_is_read_as_what_it_is() {
    let letter = Letter {
        pieces: &[("Text", 1)],
        ..Letter::default()
    };
    assert_eq!(text("a.rtf", letter.file()), "Text");
    assert_eq!(text("a.doc", r"{\rtf1 Text}"), "Text");
    let docx = archive(&[("word/document.xml", "<w:p><w:r><w:t>Text</w:t></w:r></w:p>")]);
    assert_eq!(text("a.doc", docx), "Text");
}

#[test]
fn an_old_file_with_a_password_is_named() {
    let letter = Letter {
        pieces: &[("xxxx", 1)],
        flags: 0x0100,
        ..Letter::default()
    };
    assert_eq!(read("a.doc", letter.file()).state, State::Locked);
    let slides = |token, edit| read("a.ppt", powerpoint("", &one_slide(), token, edit)).state;
    assert_eq!(slides(PLAIN, 28), State::Read);
    assert_eq!(slides(0xf3d1_c4df, 28), State::Locked);
    assert_eq!(slides(PLAIN, 32), State::Locked);
}

#[test]
fn a_newer_file_with_a_password_is_named_under_an_old_name_too() {
    let bytes = ole(&[("EncryptionInfo", b"x"), ("EncryptedPackage", b"x")]);
    for name in ["a.doc", "a.dot", "a.ppt", "a.pps", "a.docx"] {
        assert_eq!(read(name, bytes.clone()).state, State::Locked, "{name}");
    }
}

/// A letter of Word 95 in one row, with fonts of these character sets.
fn older(text: &[u8], fonts: &[u8], charset: u16, flags: u16) -> Vec<u8> {
    let mut main = vec![0; TEXT];
    put(&mut main, 2, &101_u16.to_le_bytes());
    put(&mut main, 0x0a, &flags.to_le_bytes());
    put(&mut main, 0x14, &charset.to_le_bytes());
    let width = if flags & 0x1000 == 0 { 1 } else { 2 };
    put_all(&mut main, 0x18, &[TEXT as u32]);
    put_all(&mut main, 0x34, &[(text.len() / width) as u32]);
    main.extend(text);
    let mut list = vec![0, 0];
    for font in fonts {
        list.extend([8, 0, 0, 0, *font, 0, b'A', b'b', 0]);
    }
    let place = main.len() as u32;
    put_all(&mut main, 0xd0, &[place, list.len() as u32]);
    main.extend(list);
    ole(&[("WordDocument", &main)])
}

#[test]
fn a_letter_of_word_95_is_read_in_its_code_page() {
    let german = b"Gr\xfc\xdfe, m\xb2";
    let russian = b"\xcf\xf0\xe8\xe2\xe5\xf2 Welt";
    let read = |bytes, fonts: &[u8], charset| text("a.doc", older(bytes, fonts, charset, 0));
    assert_eq!(read(german, &[0, 2, 0], 0), "Grüße, m²");
    assert_eq!(read(russian, &[0, 2, 1, 204], 0), "Привет Welt");
    // A Russian font that is only listed changes no umlaut.
    assert_eq!(read(german, &[0, 204], 0), "Grüße, m²");
    assert_eq!(read(b"p\xf8ed \xfcber", &[0, 238], 0), "před über");
    assert_eq!(read(b"l\xd5\x8ae", &[77], 256), "l’äe");
    let wide = older(&utf16("Grüße Łódź"), &[], 0, 0x1000);
    assert_eq!(text("a.doc", wide), "Grüße Łódź");
}

#[test]
fn a_letter_of_word_95_in_pieces_is_read_in_their_order() {
    let file = older(b"zwei eins ", &[], 0, 0x0004);
    let mut main = ole::Ole::open(file)
        .unwrap()
        .stream("WordDocument")
        .unwrap()
        .unwrap();
    let list = [
        &[2, 28, 0, 0, 0][..],
        &[0, 5, 10].map(u32::to_le_bytes).concat(),
        &[0, 0],
        &(TEXT as u32 + 5).to_le_bytes(),
        &[0, 0, 0, 0],
        &(TEXT as u32).to_le_bytes(),
        &[0, 0],
    ]
    .concat();
    let place = main.len() as u32;
    put_all(&mut main, 0x160, &[place, list.len() as u32]);
    main.extend(list);
    assert_eq!(text("a.doc", ole(&[("WordDocument", &main)])), "eins zwei");
}

#[test]
fn pieces_that_lie_over_each_other_give_no_more_than_the_file_holds() {
    let letter = Letter {
        pieces: &[("abcdefgh ", 1); 40],
        ..Letter::default()
    };
    let (main, mut table) = letter.streams();
    // Every piece claims the whole stream from its start on.
    let places = table.len() - 40 * 8;
    for i in 0..40 {
        put_all(&mut table, places + i * 8 + 2, &[0x4000_0000]);
        put_all(&mut table, 10 + i * 4, &[i as u32 * 5_000]);
    }
    put_all(&mut table, 10 + 40 * 4, &[u32::MAX]);
    let mut wide = main.clone();
    put_all(&mut wide, 0x4c, &[u32::MAX; 8]);
    for main in [main, wide] {
        let reading = read("a.doc", ole(&[("WordDocument", &main), ("0Table", &table)]));
        let bytes: usize = reading.pages.iter().map(|page| page.text.len()).sum();
        assert!(bytes <= main.len(), "{bytes} of {}", main.len());
    }
}

const PLAIN: u32 = 0xe391_c05f;
const DOCUMENT: u32 = 1;

fn record(instance: u16, kind: u16, body: &[u8]) -> Vec<u8> {
    // These hold records and not data of their own.
    let is_container = matches!(
        kind,
        1000 | 1006 | 1008 | 1036 | 4057 | 4080 | 0xf002..=0xf004 | 0xf00d
    );
    let head = instance << 4 | if is_container { 0xf } else { 0 };
    let mut out = [head.to_le_bytes(), kind.to_le_bytes()].concat();
    out.extend((body.len() as u32).to_le_bytes());
    out.extend(body);
    out
}

fn numbers(numbers: &[u32]) -> Vec<u8> {
    numbers.iter().flat_map(|n| n.to_le_bytes()).collect()
}

/// The entry of a slide in the document's list: its part, its own number, and its texts in the outline.
fn entry(part: u32, id: u32, outline: &[&str]) -> Vec<u8> {
    let mut out = record(0, 1011, &numbers(&[part, 0, 0, id, 0]));
    for text in outline {
        out.extend(record(0, 3999, &[0; 4]));
        out.extend(record(0, 4000, &utf16(text)));
    }
    out
}

fn document(slides: &[Vec<u8>], notes: &[Vec<u8>], foot: &[u8]) -> Vec<u8> {
    let lists = [
        record(1, 4080, &entry(99, 99, &["Vorlage"])),
        record(0, 4080, &slides.concat()),
        record(2, 4080, &notes.concat()),
    ];
    record(0, 1000, &[foot, &lists.concat()].concat())
}

/// A text box, as deep in its slide as PowerPoint puts it.
fn boxed(text: Vec<u8>) -> Vec<u8> {
    [0xf00d, 0xf004, 0xf003, 0xf002, 1036]
        .into_iter()
        .fold(text, |inner, kind| record(0, kind, &inner))
}

fn letters(text: &str) -> Vec<u8> {
    record(0, 4008, &WINDOWS_1252.encode(text).0)
}

fn foot(which: u16, shown: bool, text: &str) -> Vec<u8> {
    let flags = [0, 0, if shown { 0x25 } else { 0x05 }, 0];
    let lines = [
        record(0, 4026, &utf16("Datum")),
        record(2, 4026, &utf16(text)),
    ]
    .concat();
    record(which, 4057, &[record(0, 4058, &flags), lines].concat())
}

type Save = Vec<(u32, Vec<u8>)>;

fn one_slide() -> Vec<Save> {
    let slide = record(0, 1006, &boxed(letters("Text")));
    vec![vec![
        (DOCUMENT, document(&[entry(2, 256, &[])], &[], &[])),
        (2, slide),
    ]]
}

/// The saves one after another, and where the last one lies.
fn stream(saves: &[Save], edit_length: usize) -> (Vec<u8>, u32) {
    let (mut out, mut last) = (Vec::new(), 0);
    for parts in saves {
        let mut list = Vec::new();
        for (part, bytes) in parts {
            list.extend(numbers(&[1 << 20 | part, out.len() as u32]));
            out.extend(bytes);
        }
        let place = out.len() as u32;
        out.extend(record(0, 6002, &list));
        let mut edit = numbers(&[0, 0, last, place, DOCUMENT, 0, 0]);
        edit.resize(edit_length, 0);
        last = out.len() as u32;
        out.extend(record(0, 4085, &edit));
    }
    (out, last)
}

fn user(token: u32, last: u32) -> Vec<u8> {
    numbers(&[0, 0, 20, token, last, 0])
}

fn powerpoint(folder: &str, saves: &[Save], token: u32, edit_length: usize) -> Vec<u8> {
    let (stream, last) = stream(saves, edit_length);
    ole(&[
        (&format!("{folder}/PowerPoint Document"), &stream),
        (&format!("{folder}/Current User"), &user(token, last)),
    ])
}

/// Three slides, shown in another order than they are saved in, with notes and texts in the outline.
fn show() -> Vec<Save> {
    let slides = [
        entry(4, 300, &["Titel aus der Gliederung", "Punkt für Łódź"]),
        entry(3, 200, &[]),
        entry(2, 100, &["nur dort"]),
    ];
    let notes = [entry(5, 0, &[]), entry(6, 0, &[])];
    let page = |slide, text| {
        let atom = record(0, 1009, &numbers(&[slide, 0]));
        record(0, 1008, &[atom, boxed(letters(text))].concat())
    };
    let link = |index: u32| boxed(record(0, 3998, &index.to_le_bytes()));
    vec![vec![
        (
            DOCUMENT,
            document(&slides, &notes, &foot(3, true, "Fuß für alle")),
        ),
        (
            2,
            record(
                0,
                1006,
                &[foot(0, true, "eigener Fuß"), boxed(letters("*"))].concat(),
            ),
        ),
        (
            3,
            record(
                0,
                1006,
                &[foot(0, false, "ohne"), boxed(letters("Größe\rund Maß"))].concat(),
            ),
        ),
        (
            4,
            record(0, 1006, &[link(1), link(0), link(0), link(9)].concat()),
        ),
        (5, page(300, "Spickzettel")),
        (6, page(100, "Zum Schluss")),
    ]]
}

#[test]
fn old_slides_come_as_they_are_shown_with_their_notes() {
    let done = Cell::new(0);
    for (name, folder) in [("a.ppt", ""), ("a.pps", "PP97_DUALSTORAGE")] {
        let bytes = powerpoint(folder, &show(), PLAIN, 28);
        let reading = extract(name, bytes, &|| done.set(done.get() + 1));
        let pages: Vec<(Option<u32>, &str)> = reading
            .pages
            .iter()
            .map(|page| (page.number, page.text.as_str()))
            .collect();
        assert_eq!(
            pages,
            [
                (
                    Some(1),
                    "Punkt für Łódź\nTitel aus der Gliederung\nFuß für alle\nSpickzettel"
                ),
                (Some(2), "Größe\nund Maß"),
                (Some(3), "nur dort\neigener Fuß\nZum Schluss"),
            ]
        );
        assert_eq!(reading.page_count, 3);
    }
    assert_eq!(done.get(), 6);
}

#[test]
fn only_the_last_save_of_a_slide_counts() {
    let mut saves = show();
    saves.push(vec![(3, record(0, 1006, &boxed(letters("Neu"))))]);
    let read = text("a.ppt", powerpoint("", &saves, PLAIN, 28));
    assert!(
        read.contains("\n--\nNeu\n--\n") && !read.contains("Größe"),
        "{read}"
    );
    assert!(read.starts_with("Punkt für Łódź"), "{read}");
}

#[test]
fn a_chain_of_saves_that_turns_back_ends() {
    let (stream, last) = stream(&show(), 28);
    for earlier in [last, last + 1, u32::MAX] {
        let mut stream = stream.clone();
        put_all(&mut stream, last as usize + 16, &[earlier]);
        let bytes = ole(&[
            ("PowerPoint Document", &stream),
            ("Current User", &user(PLAIN, last)),
        ]);
        assert!(text("a.ppt", bytes).starts_with("Punkt"), "{earlier}");
    }
}

#[test]
fn one_slide_named_a_thousand_times_is_not_read_a_thousand_times() {
    let slides: Vec<Vec<u8>> = (0..1_000).map(|id| entry(2, id, &[])).collect();
    let slide = record(0, 1006, &boxed(letters(&"wort ".repeat(10_000))));
    let saves = [vec![(DOCUMENT, document(&slides, &[], &[])), (2, slide)]];
    let (stream, _) = stream(&saves, 28);
    let reading = read("a.ppt", powerpoint("", &saves, PLAIN, 28));
    let bytes: usize = reading.pages.iter().map(|page| page.text.len()).sum();
    assert!(bytes <= stream.len(), "{bytes} of {}", stream.len());
}

/// The properties of a mail or a person: the head of the list has this many bytes.
fn properties(head: usize, rows: &[(u16, u64)]) -> Vec<u8> {
    let mut out = vec![0; head];
    for (property, value) in rows {
        out.extend([0, 0]);
        out.extend(property.to_le_bytes());
        out.extend([0; 4]);
        out.extend(value.to_le_bytes());
    }
    out
}

fn mail(rows: &[(u16, u64)], streams: &[(&str, &[u8])]) -> Vec<u8> {
    let list = properties(32, rows);
    let mut all: Vec<(String, &[u8])> = vec![("/__properties_version1.0".into(), &list)];
    for (path, bytes) in streams {
        let (folder, property) = path.rsplit_once('/').unwrap_or(("", path));
        let name = match property {
            "list" => format!("{folder}/__properties_version1.0"),
            _ => format!("{folder}/__substg1.0_{property}"),
        };
        all.push((name, bytes));
    }
    let all: Vec<(&str, &[u8])> = all.iter().map(|(n, b)| (n.as_str(), *b)).collect();
    ole(&all)
}

/// 2024-03-05 09:00 as Outlook counts.
const DATE: u64 = (1_709_629_200 + 11_644_473_600) * 10_000_000;

#[test]
fn a_mail_of_outlook_gives_its_people_its_date_and_its_attachments_names() {
    let (to, copy) = (properties(8, &[(0x0c15, 1)]), properties(8, &[(0x0c15, 2)]));
    let subject = utf16("Kündigung für Łódź\0");
    let (jan, path) = (utf16("Jan Müller"), utf16("/O=FIRMA/CN=JAN"));
    let (address, eva) = (utf16("jan@example.com"), utf16("eva@example.com"));
    let (short, long) = (utf16("VERTRA~1.PDF"), utf16("Vertrag für März.pdf"));
    let body = utf16("Sehr geehrte Frau Groß\r\n\r\nbis bald");
    let bytes = mail(
        &[(0x0e06, 1), (0x0039, DATE)],
        &[
            ("0037001F", &subject),
            ("0C1A001F", &jan),
            ("0C1F001F", &path),
            ("5D01001F", &address),
            ("1000001F", &body),
            ("10130102", b"<p>doppelt</p>"),
            ("__recip_version1.0_#00000000/list", &to),
            ("__recip_version1.0_#00000000/3001001F", &eva),
            ("__recip_version1.0_#00000000/3003001F", &eva),
            ("__recip_version1.0_#00000001/list", &copy),
            ("__recip_version1.0_#00000001/3001001F", &jan),
            ("__recip_version1.0_#00000001/3003001F", &path),
            ("__attach_version1.0_#00000000/3704001F", &short),
            ("__attach_version1.0_#00000000/3707001F", &long),
            ("__attach_version1.0_#00000001/3704001F", &short),
        ],
    );
    assert_eq!(
        text("a.msg", bytes),
        "Subject: Kündigung für Łódź\nFrom: Jan Müller jan@example.com\nTo: eva@example.com\nCc: Jan Müller\n\
         Date: 2024-03-05T09:00:00Z\nAttachments: Vertrag für März.pdf, VERTRA~1.PDF\n\n\
         Sehr geehrte Frau Groß\n\nbis bald"
    );
}

#[test]
fn a_mail_in_8_bit_text_follows_its_code_page() {
    let body =
        |rows: &[(u16, u64)], bytes: &[u8]| text("a.msg", mail(rows, &[("1000001E", bytes)]));
    assert_eq!(
        body(&[(0x3ffd, 1251)], b"\xcf\xf0\xe8\xe2\xe5\xf2"),
        "Привет"
    );
    assert_eq!(body(&[(0x3ffd, 1252)], b"Gr\xfc\xdfe"), "Grüße");
    assert_eq!(body(&[(0x3fde, 65001)], "Grüße".as_bytes()), "Grüße");
    assert_eq!(body(&[(0x3ffd, 850)], b"Gr\x81\xe1e"), "Grüße");
    // A mark at the start says more than the number.
    assert_eq!(body(&[(0x3ffd, 1252)], "\u{feff}Grüße".as_bytes()), "Grüße");
    // An even number of bytes would pass for 16-bit text without a complaint.
    assert_eq!(body(&[(0x3ffd, 1200)], b"f\xfcr "), "für");
    // Upper half of the number is rubbish; a wrong or a missing page leaves it to the bytes.
    assert_eq!(body(&[(0x3ffd, 0xffff_ffff_0000_04e3)], b"\xcf"), "П");
    for rows in [
        &[(0x3ffd, 65001)][..],
        &[(0x3ffd, 1200)],
        &[(0x3ffd, 4)],
        &[(1, 1)],
    ] {
        assert_eq!(body(rows, b"Gr\xfc\xdfe"), "Grüße", "{rows:?}");
        assert_eq!(body(rows, "Grüße".as_bytes()), "Grüße", "{rows:?}");
    }
}

/// The two examples of Microsoft's description of the packing.
const HELLO: &str = "2d0000002b0000004c5a4675f1c5c7a703000a007263706731323542320af32068656c \
                     090020627705b06c647d0a800fa0";
const CIRCLE: &str = "1a0000001c0000004c5a4675e2d44b51410004205758595a0d6e7d010eb0";

fn hex(digits: &str) -> Vec<u8> {
    let digits: Vec<u8> = digits
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    digits
        .chunks(2)
        .map(|two| u8::from_str_radix(std::str::from_utf8(two).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn a_mail_without_plain_text_gives_its_web_page_or_its_rich_text() {
    let mail = |streams: &[(&str, &[u8])]| text("a.msg", mail(&[(0x3fde, 1252)], streams));
    let page = mail(&[
        ("10130102", b"<style>p{}</style><p>Gr\xfc\xdfe</p>"),
        ("10090102", b""),
    ]);
    assert_eq!(page, "Grüße");
    assert_eq!(mail(&[("1013001E", b"<p>Gr&uuml;&szlig;e</p>")]), "Grüße");
    assert_eq!(mail(&[("10090102", &hex(HELLO))]), "hello world");
    // The reference reaches into what it is writing itself.
    assert_eq!(mail(&[("10090102", &hex(CIRCLE))]), "WXYZWXYZWXYZWXYZWXYZ");
    let plain = [&[0; 8][..], b"MELA", &[0; 4], br"{\rtf1 Gr\'fc\'dfe}"].concat();
    assert_eq!(mail(&[("10090102", &plain)]), "Grüße");
}

#[test]
fn a_container_of_another_program_is_an_error() {
    let other = ole(&[("Irgendwas", b"x")]);
    for name in ["a.doc", "a.ppt", "a.msg"] {
        let reading = read(name, other.clone());
        assert_eq!(reading.state, State::Error, "{name}");
        assert!(!reading.detail.is_empty(), "{name}");
    }
}

/// One file of each kind, small and with everything a reader looks at.
fn one_of_each() -> [(&'static str, Vec<u8>); 4] {
    let marks = [0x00, 0x08, 1];
    let letter = Letter {
        pieces: &[("alt neu ", 1), ("für Łódź", 2)],
        runs: &[(4, &marks), (24, &[])],
        ..Letter::default()
    };
    let list = properties(8, &[(0x0c15, 2)]);
    let mail = mail(
        &[(0x3ffd, 1252), (0x0039, DATE)],
        &[
            ("0037001E", b"Betreff"),
            ("10090102", &hex(HELLO)),
            ("__recip_version1.0_#00000000/list", &list),
            ("__recip_version1.0_#00000000/3001001E", b"Jan"),
        ],
    );
    [
        ("a.doc", letter.file()),
        ("b.doc", older(b"\xcf\xf0\xe8", &[0, 204], 0, 0)),
        ("a.ppt", powerpoint("", &show(), PLAIN, 28)),
        ("a.msg", mail),
    ]
}

#[test]
fn a_damaged_file_gives_an_error_or_less_text_but_no_panic() {
    for (name, bytes) in one_of_each() {
        assert_eq!(read(name, bytes.clone()).state, State::Read, "{name}");
        for place in 0..bytes.len() {
            // Padding tells nothing.
            if bytes[place] == 0 && place % 7 > 0 {
                continue;
            }
            for value in [0xff, bytes[place] ^ 0x80] {
                let mut bytes = bytes.clone();
                bytes[place] = value;
                read(name, bytes);
            }
        }
        for length in (0..bytes.len()).step_by(61) {
            read(name, bytes[..length].to_vec());
        }
    }
}

#[test]
fn a_circle_of_sectors_ends() {
    for (name, bytes) in one_of_each() {
        let number = |place: usize| ole::u32_at(&bytes, place).unwrap();
        let mut refused = 0;
        // The first table of sectors lies where the head says; each entry names the sector after it.
        let table = (number(76) as usize + 1) * 512;
        for entry in 0..128 {
            if number(table + entry * 4) > 0xffff_fffa && number(table + entry * 4) != 0xffff_fffe {
                continue;
            }
            for next in [entry as u32, 0, 1] {
                let mut bytes = bytes.clone();
                put_all(&mut bytes, table + entry * 4, &[next]);
                refused += usize::from(read(name, bytes).state == State::Error);
            }
        }
        assert!(refused > 0, "{name}");
    }
}

#[test]
fn streams_that_share_their_sectors_give_no_more_than_the_file_holds() {
    let long = "wort ".repeat(2_000);
    let names: Vec<String> = (0..60)
        .map(|i| format!("__attach_version1.0_#{i:08X}/3707001E"))
        .collect();
    let mut streams: Vec<(&str, &[u8])> = vec![("1000001E", long.as_bytes())];
    streams.extend(names.iter().map(|name| (name.as_str(), &b"x"[..])));
    let mut bytes = mail(&[(1, 1)], &streams);
    // Each attachment's name is pointed at the sectors of the long text.
    let entry_of = |bytes: &[u8], name: &str, from: usize| {
        let name = utf16(name);
        (from..bytes.len() - 128)
            .step_by(128)
            .find(|place| bytes[*place..].starts_with(&name))
    };
    let text_entry = entry_of(&bytes, "__substg1.0_1000001E", 0).unwrap();
    let place = bytes[text_entry + 116..text_entry + 124].to_vec();
    let mut from = 0;
    while let Some(entry) = entry_of(&bytes, "__substg1.0_3707001E", from) {
        put(&mut bytes, entry + 116, &place);
        from = entry + 128;
    }
    assert!(from > 0);
    let size = bytes.len();
    let reading = read("a.msg", bytes);
    let read: usize = reading.pages.iter().map(|page| page.text.len()).sum();
    assert!(
        read <= size && reading.state != State::Read,
        "{read} of {size}"
    );
}

#[test]
fn letters_beyond_the_first_page_of_unicode_survive_every_reader() {
    // Two halves of one letter must not be cut apart at the edge of a piece.
    let letter = Letter {
        pieces: &[("a😀", 2), ("b", 1)],
        ..Letter::default()
    };
    assert_eq!(text("a.doc", letter.file()), "a😀b");
    assert_eq!(UTF_16LE.decode(&utf16("😀")).0, "😀");
}
