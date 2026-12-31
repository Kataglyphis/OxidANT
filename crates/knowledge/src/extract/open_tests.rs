//! Formats whose description is open: LibreOffice's, electronic books, Rich Text, boxes of mails, and binary sheets.

use std::cell::Cell;

use super::tests::{archive, read, text};
use super::*;

/// A letter or a presentation of LibreOffice around `body`.
fn odf(body: &str, styles: &str) -> Vec<u8> {
    archive(&[
        ("META-INF/manifest.xml", "<manifest:manifest/>"),
        ("content.xml", &format!("<x>{body}</x>")),
        ("styles.xml", &format!("<x>{styles}</x>")),
    ])
}

#[test]
fn a_free_letter_keeps_words_rows_and_notes_and_drops_what_is_not_on_paper() {
    let row = |a: &str, b: &str| {
        format!(
            "<table:table-row><table:table-cell><text:p>{a}</text:p></table:table-cell>\
             <table:table-cell><text:p>{b}</text:p></table:table-cell></table:table-row>"
        )
    };
    let body = format!(
        "<text:tracked-changes><text:p>gestrichen</text:p></text:tracked-changes>\
         <text:h>K&#252;n<text:span>di</text:span>gung</text:h>\
         <text:p>zum<text:s/>31.<text:tab/>März<text:line-break/>2024\
         <text:note><text:note-citation>1</text:note-citation><text:note-body><text:p>Siehe Anlage</text:p>\
         </text:note-body></text:note> &amp; später\
         <office:annotation><text:p>Randnotiz</text:p></office:annotation>\
         <draw:frame><svg:title>Bildname</svg:title><draw:text-box><text:p>Kasten</text:p></draw:text-box>\
         </draw:frame></text:p>{}{}",
        row("Miete", "800"),
        row("Strom", "90")
    );
    let read = text("a.odt", odf(&body, "<text:p>Kundennummer 77</text:p>"));
    assert_eq!(
        read,
        "Kündigung\nzum 31.\tMärz\n2024 & später\nKasten\n\nMiete \t800\nStrom \t90\n\nSiehe Anlage\n\nKundennummer 77"
    );
}

#[test]
fn free_slides_are_numbered_and_carry_their_notes() {
    let slide = |text: &str, notes: &str| {
        format!(
            "<draw:page><text:p>{text}</text:p><presentation:notes><text:p>{notes}</text:p></presentation:notes>\
             </draw:page>"
        )
    };
    let body = [
        "<presentation:footer-decl>Fuß</presentation:footer-decl>",
        &slide("Eins", "Spickzettel"),
        "<draw:page/>",
        &slide("Drei", ""),
    ];
    let reading = read("a.odp", odf(&body.concat(), "<text:p>Vorlage</text:p>"));
    let pages: Vec<(Option<u32>, &str)> = reading
        .pages
        .iter()
        .map(|page| (page.number, page.text.as_str()))
        .collect();
    assert_eq!(pages, [(Some(1), "Eins\nSpickzettel"), (Some(3), "Drei")]);
    assert_eq!(reading.page_count, 3);
}

#[test]
fn a_flood_of_empty_slides_is_refused() {
    let slides = |count: usize| read("a.odp", odf(&"<draw:page/>".repeat(count), ""));
    let honest = slides(5_000);
    assert_eq!((honest.state, honest.page_count), (State::Empty, 5_000));
    let flood = slides(200_000);
    assert_eq!(flood.state, State::Error);
    assert!(flood.detail.contains("more slides"), "{}", flood.detail);
}

#[test]
fn a_free_document_with_a_password_is_named() {
    let list = r#"<m><manifest:file-entry manifest:full-path="content.xml"><manifest:encryption-data/></manifest:file-entry></m>"#;
    for name in ["a.odt", "a.odp"] {
        let bytes = archive(&[("META-INF/manifest.xml", list), ("content.xml", "\u{1}")]);
        assert_eq!(read(name, bytes).state, State::Locked, "{name}");
    }
}

/// A book whose list of files stands in the folder `OPS`.
fn book(files: &[(&str, &str, &str)], order: &[&str], locks: &str) -> Vec<u8> {
    let items: Vec<String> = files
        .iter()
        .enumerate()
        .map(|(i, (link, kind, _))| {
            format!(r#"<item id="i{i}" href="{link}" media-type="{kind}"/>"#)
        })
        .collect();
    let order: Vec<String> = order
        .iter()
        .map(|id| format!(r#"<itemref idref="{id}"/>"#))
        .collect();
    let list = format!(
        "<package><manifest>{}</manifest><spine>{}</spine></package>",
        items.concat(),
        order.concat()
    );
    let mut parts = vec![
        (
            "META-INF/container.xml".to_string(),
            r#"<c><rootfiles><rootfile full-path="OPS/list.opf"/></rootfiles></c>"#,
        ),
        ("OPS/list.opf".into(), &list),
        ("META-INF/encryption.xml".into(), locks),
    ];
    for (link, _, text) in files {
        parts.push((format!("OPS/{}", link.replace("%20", " ")), text));
    }
    let parts: Vec<(&str, &str)> = parts.iter().map(|(n, t)| (n.as_str(), *t)).collect();
    archive(&parts)
}

const PAGE: &str = "application/xhtml+xml";

#[test]
fn a_book_is_read_in_its_order_and_each_chapter_once() {
    let files = [
        (
            "b.xhtml",
            PAGE,
            "<html><head><script src='x'/></head><body><p>Zweites</p></body></html>",
        ),
        (
            "teil%20a.xhtml",
            PAGE,
            "<html><body><p>Erstes&nbsp;Kapitel f&#252;r</p></body></html>",
        ),
        ("bild.jpg", "image/jpeg", "\u{0}\u{1}\u{2}"),
        ("toc.xhtml", PAGE, "<p>Inhalt</p>"),
        (
            "bild.svg",
            "image/svg+xml",
            "<svg><text>Skizze</text></svg>",
        ),
    ];
    let bytes = book(&files, &["i1", "i2", "i0", "i1", "weg", "i4"], "<e/>");
    let done = Cell::new(0);
    let reading = extract("a.epub", bytes, &|| done.set(done.get() + 1));
    let pages: Vec<&str> = reading.pages.iter().map(|page| page.text.trim()).collect();
    assert_eq!(pages, ["Erstes Kapitel für", "Zweites", "Skizze"]);
    assert_eq!(done.get(), 3);
}

#[test]
fn a_chapter_keeps_its_text_behind_what_is_closed_at_once() {
    for empty in [
        r#"<script src="a>b"/>"#,
        "<script src='a>b' />",
        "<style type='x'/>",
        "<template/>",
    ] {
        let page = format!("<html><body>{empty}<p>Text</p></body></html>");
        let bytes = book(&[("a.xhtml", PAGE, &page)], &["i0"], "<e/>");
        assert_eq!(text("a.epub", bytes), "Text", "{empty}");
    }
    let page = "<script src='x'>if (a>b/>c) {}</script><p>Text</p>";
    let bytes = book(&[("a.xhtml", PAGE, page)], &["i0"], "<e/>");
    assert_eq!(text("a.epub", bytes), "Text");
}

#[test]
fn a_book_is_locked_only_when_its_chapters_are() {
    let files = [
        ("a.xhtml", PAGE, "<p>Text</p>"),
        ("s%20t.ttf", "font/ttf", "x"),
    ];
    let lock = |link: &str| {
        let lock = format!(r#"<e><CipherReference URI="OPS/{link}"/></e>"#);
        read("a.epub", book(&files, &["i0"], &lock)).state
    };
    assert_eq!(lock("a.xhtml"), State::Locked);
    assert_eq!(lock("s%20t.ttf"), State::Read);
}

#[test]
fn many_parts_together_unpack_no_more_than_one_archive_may() {
    let bytes = archive(&[("a", "12345"), ("b", "12345")]);
    let mut parts = office::open(&bytes).unwrap();
    parts.left = 7;
    assert_eq!(office::part(&mut parts, "a"), Ok(Some("12345".into())));
    let refused = office::part(&mut parts, "b");
    assert_eq!(
        refused,
        Err(Refusal::broken("b unpacks to more than 2 bytes"))
    );
}

#[test]
fn a_box_of_mails_gives_one_page_for_each() {
    let mails = "From eva@example.com Tue Mar  5 10:00:00 2024\nSubject: =?utf-8?Q?K=C3=BCndigung?=\nTo: a@example.com\n\
                 Cc: Jan <jan@example.com>\n\nErster Text\n>From oben zitiert\n\n\
                 From jan@example.com Wed Mar  6 10:00:00 2024\nSubject: Re\n\nZweiter Text\n";
    let done = Cell::new(0);
    let reading = extract("Post.mbox", mails.into(), &|| done.set(done.get() + 1));
    assert_eq!(
        (reading.state, reading.pages.len(), done.get()),
        (State::Read, 2, 2)
    );
    let first = &reading.pages[0].text;
    assert!(first.starts_with("Subject: Kündigung\nTo: a@example.com\nCc: Jan jan@example.com"));
    assert!(
        first.ends_with("\n\nErster Text\nFrom oben zitiert"),
        "{first}"
    );
    assert!(reading.pages[1].text.ends_with("Zweiter Text"));
}

#[test]
fn a_line_of_a_mail_that_begins_like_a_separator_stays_in_it() {
    let first = "From a@example.com Tue Mar  5 10:00:00 2024\nSubject: Eins\n\nHallo,\n\n";
    let line = "From here on: neue Miete\nBetrag: 800 Euro\n\nGruss";
    let mails = |rest: &str| read("a.mbox", format!("{first}{rest}\n")).pages;
    let pages = mails(line);
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].text, format!("Subject: Eins\n\nHallo,\n\n{line}"));
    // No blank line before it, so this is no head of a mail.
    assert_eq!(mails("Zitat\nFrom Eva:\nSubject: Zwei").len(), 1);
    for second in [
        "From b Wed Mar  6 10:00:00 2024\n\nZwei",
        "From b Wed Mar  6 10:00:00 CET 2024\n\nZwei",
        "From b 2024-03-06\nReceived: x\n\nZwei",
        "From b\r\nX-Status: x\r\n\r\nZwei",
    ] {
        let pages = mails(second);
        assert_eq!(pages.len(), 2, "{second}");
        assert_eq!(pages[1].text.trim(), "Zwei", "{second}");
    }
}

#[test]
fn a_box_of_mails_may_begin_with_a_mark_or_blank_lines() {
    let mail = "From a@example.com Tue Mar  5 10:00:00 2024\nSubject: Eins\n\nHallo\n";
    for start in ["", "\n", "\r\n\r\n", "\u{feff}", "\u{feff}\n"] {
        let text = text("a.mbox", format!("{start}{mail}"));
        assert_eq!(text, "Subject: Eins\n\nHallo", "{start:?}");
    }
}

fn rtf(body: &str) -> String {
    let fonts = r"{\fonttbl{\f0\fnil\fcharset0 Arial;}{\f1\fnil\fcharset204{\*\fname Arial;}Arial Cyr;}{\f2\fnil\fcharset128 Mincho;}{\f3\fnil Sans;}}";
    text(
        "a.rtf",
        format!(r"{{\rtf1\ansi\ansicpg1252\deff0{fonts}{body}}}"),
    )
}

#[test]
fn letters_of_rich_text_follow_the_code_page_and_the_font() {
    assert_eq!(
        rtf(r"K\'fcndigung f\'FCr Stra\'dfe"),
        "Kündigung für Straße"
    );
    // The font names another page, and only inside its group.
    assert_eq!(rtf(r"{\f1 \'cf\'f0\'e8\'e2\'e5\'f2} \'e4"), "Привет ä");
    assert_eq!(rtf(r"\f1\'cf\plain\'cf"), "ПÏ");
    // Two bytes are one letter here, split over an escape and a plain sign.
    assert_eq!(rtf(r"\f2\'83\'65\'83X\f0 x"), "テスx");
    // A font without a character set follows the file.
    assert_eq!(rtf(r"\f3\'e4"), "ä");
    let eastern = text("a.rtf", r"{\rtf1\ansi\ansicpg1250 p\'f8ed \'fcber}");
    assert_eq!(eastern, "před über");
    assert_eq!(text("a.rtf", r"{\rtf1\mac \'8a}"), "ä");
}

#[test]
fn rich_text_of_dos_keeps_its_umlauts() {
    for page in [r"\pc", r"\pca", r"\ansi\ansicpg437", r"\ansi\ansicpg850"] {
        let file = format!(r"{{\rtf1{page} \'9abung Gr\'81\'e1e}}");
        assert_eq!(text("a.rtf", file), "Übung Grüße", "{page}");
    }
    // Where the two differ.
    assert_eq!(text("a.rtf", r"{\rtf1\pc \'e0}"), "α");
    assert_eq!(text("a.rtf", r"{\rtf1\pca \'e0}"), "Ó");
    let font = |charset: u8| {
        let head = r"{\rtf1\ansi{\fonttbl{\f1\fcharset";
        text(
            "a.rtf",
            format!(r"{head}{charset} T;}}}}\'fc \f1\'81\'e0}}"),
        )
    };
    assert_eq!((font(254).as_str(), font(255).as_str()), ("ü üα", "ü üÓ"));
}

#[test]
fn a_unicode_letter_in_rich_text_takes_the_place_of_its_fallback() {
    assert_eq!(rtf(r"f\u252?r"), "für");
    assert_eq!(rtf(r"f\u252\'fcr"), "für");
    assert_eq!(
        rtf(r"\uc0 f\u252 r {\uc2 f\u252 uer} f\u252 r"),
        "für für für"
    );
    // Letters beyond 32767 are negative, and those beyond 65535 are two halves.
    assert_eq!(rtf(r"\u-3913?"), "\u{f0b7}");
    assert_eq!(rtf(r"\u-10179?\u-8704?"), "😀");
    // The fallback ends with its group.
    assert_eq!(rtf(r"{a\u8364}b"), "a€b");
    assert_eq!(rtf(r"\u8364\~b"), "€b");
}

#[test]
fn rich_text_gives_only_what_stands_on_paper() {
    let body = r"{\info{\title Titel}}{\stylesheet{\s1 Stil;}}{\*\unbekannt fort}{\header Kopf\par}{\headerf Kopf\par}Text\~eins\line {\deleted weg}zwei{\footnote Fu\'dfnote}{\pict\bin4 }}{{}{\field{\*\fldinst HYPERLINK x}{\fldrslt Anlage}}{\*\shpinst{\sp{\sn n}{\sv 1}}{\shptxt Kasten}}\par\trowd\intbl a\par b\cell\intbl c\cell\row\pard d\emdash e\{\}\\";
    assert_eq!(
        rtf(body),
        "Text eins\nzweiAnlageKasten\na b\tc\t\nd—e{}\\\nKopf\n\nFußnote".replace("\t\n", "\n")
    );
}

#[test]
fn hostile_rich_text_ends() {
    // Honest until the end is missing.
    assert_eq!(text("a.rtf", r"{\rtf1 offen{\b fett"), "offenfett");
    for broken in [
        r"{\rtf1 a\",
        r"{\rtf1 a\'",
        r"{\rtf1 a\'e",
        r"{\rtf1 a\'zz",
        r"{\rtf1 a\bin99999999999 x",
    ] {
        assert_eq!(text("a.rtf", broken), "a", "{broken}");
    }
    let nested = |depth: usize| read("a.rtf", format!(r"{{\rtf1 {}x", "{".repeat(depth))).state;
    assert_eq!(
        (nested(5_000), nested(1_000_000)),
        (State::Read, State::Error)
    );
    let honest = br"{\rtf1\ansicpg932{\fonttbl{\f1\fcharset204 A;}}\uc2 \f1\'83\u-3 ab{\footnote\bin2 xy}\par}";
    for place in 0..honest.len() {
        for byte in [b'{', b'}', b'\\', b'-', b'9', 0xff] {
            let mut bytes = honest.to_vec();
            bytes[place] = byte;
            read("a.rtf", bytes);
        }
    }
    // What follows the outermost group belongs to no text.
    assert_eq!(text("a.rtf", r"{\rtf1 a}b"), "a");
}

#[test]
fn a_note_inside_a_note_is_a_part_of_it() {
    // As notes of their own they would each be kept with all the text inside them.
    assert_eq!(rtf(r"a{\footnote b{\footnote c}d}e"), "ae\nbcd");
    // A list of fonts between the two changes nothing.
    assert_eq!(rtf(r"a{\footnote b{\fonttbl{\footnote c}}d}e"), "ae\nbd");
}

fn units(text: &str) -> Vec<u8> {
    let count = text.encode_utf16().count() as u32;
    let units = text.encode_utf16().flat_map(u16::to_le_bytes);
    count.to_le_bytes().into_iter().chain(units).collect()
}

/// One record of a binary sheet: kind and length in seven bits a byte.
fn brt(kind: u16, body: &[u8]) -> Vec<u8> {
    let mut out = match kind {
        0..0x80 => vec![kind as u8],
        _ => vec![(kind & 0x7f) as u8 | 0x80, (kind >> 7) as u8],
    };
    let mut length = body.len();
    while length >= 0x80 {
        out.push((length & 0x7f) as u8 | 0x80);
        length >>= 7;
    }
    out.push(length as u8);
    out.extend(body);
    out
}

/// A workbook with one sheet, whose rows are `cells`, and one shared text.
fn xlsb(cells: &[u8], shared: &str) -> Vec<u8> {
    workbook("Ausgaben", &[], "", &[], cells, shared)
}

/// The same, with the sheet's name, more records behind the list of sheets, more links, and another workbook's sheets.
fn workbook(
    name: &str,
    records: &[u8],
    links: &str,
    other: &[u8],
    cells: &[u8],
    shared: &str,
) -> Vec<u8> {
    let sheet = [&[0; 8][..], &units("r1"), &units(name)].concat();
    let sheets = [
        &brt(0x8f, &[])[..],
        &brt(0x9c, &sheet),
        &brt(0x90, &[]),
        records,
        &brt(0x84, &[]),
    ]
    .concat();
    let table = [
        brt(0x94, &[0; 16]),
        brt(0x91, &[]),
        cells.to_vec(),
        brt(0x92, &[]),
    ]
    .concat();
    let text = [
        brt(0x9f, &[1, 0, 0, 0, 1, 0, 0, 0]),
        brt(0x13, &[&[0], units(shared).as_slice()].concat()),
        brt(0xa0, &[]),
    ]
    .concat();
    let links = format!(
        r#"<Relationships><Relationship Id="r1" Target="worksheets/sheet1.bin"/>{links}</Relationships>"#
    );
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in [
        ("xl/_rels/workbook.bin.rels", links.as_bytes()),
        ("xl/workbook.bin", &sheets),
        ("xl/worksheets/sheet1.bin", &table),
        ("xl/SharedStrings.bin", &text),
        ("xl/externalLinks/externalLink1.bin", other),
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut zip, bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// A row, a cell with its own text and one with the shared text.
fn row(number: u32, own: &str, value: f64) -> Vec<u8> {
    let cell = |column: u32| [column.to_le_bytes(), [0; 4]].concat();
    [
        brt(0, &[&number.to_le_bytes()[..], &[0; 13]].concat()),
        brt(6, &[cell(0), units(own)].concat()),
        brt(5, &[cell(1), value.to_le_bytes().to_vec()].concat()),
        brt(7, &[cell(2), vec![0; 4]].concat()),
    ]
    .concat()
}

#[test]
fn a_binary_sheet_gives_its_cells_row_by_row() {
    let cells = [row(0, "Gebühr", 0.1 + 0.2), row(1_048_575, "unten", 1234.5)].concat();
    assert_eq!(
        text("a.xlsb", xlsb(&cells, "für März")),
        "Ausgaben\nGebühr\t0.3\tfür März\nunten\t1234.5\tfür März"
    );
}

#[test]
fn a_shared_text_in_many_cells_does_not_fill_the_memory() {
    let cells: Vec<u8> = (0..3_000).flat_map(|n| row(n, "", 1.0)).collect();
    let reading = read("a.xlsb", xlsb(&cells, &"wort ".repeat(20_000)));
    assert_eq!(
        (reading.state, reading.detail.as_str()),
        (State::Read, "cut")
    );
    let bytes: usize = reading.pages.iter().map(|page| page.text.len()).sum();
    assert!(bytes <= MAX_TEXT_BYTES, "{bytes}");
}

#[test]
fn a_binary_sheet_that_claims_more_than_it_holds_is_refused_before_it_is_read() {
    // A record of 268 MB in a file of 1 KB.
    let cells = [row(0, "a", 1.0), vec![6, 0xff, 0xff, 0xff, 0x7f]].concat();
    let reading = read("a.xlsb", xlsb(&cells, "x"));
    assert_eq!(reading.state, State::Error);
    assert!(reading.detail.contains("claims more"), "{}", reading.detail);
}

/// The sheets that formulas refer to: all of them the first sheet of the first other workbook, or of this one.
fn references(count: usize) -> Vec<u8> {
    brt(
        0x16a,
        &[&(count as u32).to_le_bytes()[..], &vec![0; 12 * count]].concat(),
    )
}

#[test]
fn a_long_name_that_a_binary_workbook_repeats_does_not_fill_the_memory() {
    let cells = row(0, "a", 1.0);
    let long = "n".repeat(100_000);
    let name = |marks: usize| {
        let formula = [0x23, 1, 0, 0, 0].repeat(marks);
        let length = (formula.len() as u32).to_le_bytes();
        brt(
            0x27,
            &[&[0; 9][..], &units(&long), &length, &formula].concat(),
        )
    };
    // Rubbish behind the last name claims to be a very long one.
    let tabs = |count: u32, name: &str| {
        let names = units(name).repeat(count as usize);
        brt(
            0x167,
            &[&count.to_le_bytes()[..], &names, &[0xff; 4]].concat(),
        )
    };
    let link = |id: usize| {
        format!(r#"<Relationship Id="x{id}" Target="externalLinks/externalLink1.bin"/>"#)
    };
    let links: String = (0..2_000).map(link).collect();
    let floods = [
        workbook(&long, &references(20_000), "", &[], &cells, "x"),
        workbook("a", &[name(0), name(20_000)].concat(), "", &[], &cells, "x"),
        workbook(
            "a",
            &references(20_000),
            &link(1),
            &tabs(1, &long),
            &cells,
            "x",
        ),
        workbook("a", &[], &links, &tabs(100_000, ""), &cells, "x"),
        workbook(
            "a",
            &brt(0x99, &[0]).repeat(9_000_000),
            "",
            &[],
            &cells,
            "x",
        ),
    ];
    for (i, flood) in floods.into_iter().enumerate() {
        let reading = read("a.xlsb", flood);
        assert_eq!(reading.state, State::Error, "{i}");
        assert!(
            reading.detail.contains("fill the memory"),
            "{i}: {}",
            reading.detail
        );
    }
    // As many as a real workbook may have, under names as long as a program allows.
    let honest = "n".repeat(31);
    let book = [brt(0x163, &units("x1")), references(65_535)].concat();
    let honest = workbook(&honest, &book, &link(1), &tabs(255, &honest), &cells, "x");
    assert!(text("a.xlsb", honest).ends_with("a\t1\tx"));
}
