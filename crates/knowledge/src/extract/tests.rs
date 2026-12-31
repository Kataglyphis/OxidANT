//! One test per way a file used to lose text, on files built here piece by piece.

use std::cell::Cell;
use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;

use super::*;

pub(super) fn read(name: &str, bytes: impl Into<Vec<u8>>) -> Reading {
    extract(name, bytes.into(), &|| {})
}

pub(super) fn text(name: &str, bytes: impl Into<Vec<u8>>) -> String {
    let reading = read(name, bytes);
    assert_eq!(reading.state, State::Read, "{}", reading.detail);
    let texts: Vec<String> = reading.pages.into_iter().map(|page| page.text).collect();
    texts.join("\n--\n")
}

pub(super) fn archive(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in parts {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn docx(body: &str) -> Vec<u8> {
    archive(&[(
        "word/document.xml",
        &format!(
            r#"<?xml version="1.0"?><w:document xmlns:w="w"><w:body>{body}</w:body></w:document>"#
        ),
    )])
}

/// A PDF whose pages each run the given drawing commands; `P` is a picture, `F` a font.
fn pdf(pages: &[&str]) -> Vec<u8> {
    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 5 + i * 2))
        .collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), pages.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        "<< /Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceGray /BitsPerComponent 8 \
         /Length 1 >>\nstream\n0\nendstream"
            .into(),
    ];
    for (i, commands) in pages.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents {} 0 R \
             /Resources << /Font << /F 3 0 R >> /XObject << /P 4 0 R >> >> >>",
            6 + i * 2
        ));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{commands}\nendstream",
            commands.len()
        ));
    }
    let (mut out, mut places) = (b"%PDF-1.4\n".to_vec(), Vec::new());
    for (i, object) in objects.iter().enumerate() {
        places.push(out.len());
        write!(out, "{} 0 obj\n{object}\nendobj\n", i + 1).unwrap();
    }
    let start = out.len();
    write!(out, "xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).unwrap();
    for place in places {
        writeln!(out, "{place:010} 00000 n ").unwrap();
    }
    let size = objects.len() + 1;
    write!(
        out,
        "trailer << /Size {size} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n"
    )
    .unwrap();
    out
}

fn line(text: &str) -> String {
    format!("BT /F 12 Tf 72 700 Td ({text}) Tj ET")
}

const LONG: &str =
    "Dieser Vertrag beginnt am ersten Januar und endet nach zwei Jahren ohne Kuendigung.";
const PICTURE: &str = "q 595 0 0 842 0 0 cm /P Do Q";

#[test]
fn split_word_runs_are_one_word() {
    let body = "<w:p><w:r><w:t>Rech</w:t></w:r><w:r><w:rPr/><w:t>nung 47</w:t></w:r><w:r><w:t>11</w:t></w:r></w:p>\
                <w:p><w:r><w:t>M&#252;ller &amp; S&#xF6;hne</w:t></w:r></w:p>";
    assert_eq!(text("a.docx", docx(body)), "Rechnung 4711\nMüller & Söhne");
}

#[test]
fn a_word_table_keeps_its_rows_and_a_tab_stop_is_no_tab() {
    let cell = |text: &str| format!("<w:tc><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc>");
    let row = |a: &str, b: &str| format!("<w:tr>{}{}</w:tr>", cell(a), cell(b));
    let body = format!(
        "<w:tbl>{}{}</w:tbl><w:p><w:pPr><w:tabs><w:tab w:val=\"left\"/></w:tabs></w:pPr><w:r><w:t>Summe</w:t><w:tab/><w:t>9</w:t></w:r></w:p>",
        row("Miete", "800"),
        row("Strom", "90")
    );
    let read = text("a.docx", docx(&body));
    let rows: Vec<Vec<&str>> = read
        .lines()
        .map(|l| l.split_whitespace().collect())
        .collect();
    assert_eq!(rows, [["Miete", "800"], ["Strom", "90"], ["Summe", "9"]]);
    assert!(read.ends_with("\nSumme\t9"), "{read:?}");
}

#[test]
fn a_text_box_is_read_once_and_deleted_words_never() {
    let boxed = |text: &str| {
        format!("<w:txbxContent><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:txbxContent>")
    };
    let body = format!(
        "<w:p><w:r><mc:AlternateContent><mc:Choice>{0}</mc:Choice><mc:Fallback>{0}</mc:Fallback></mc:AlternateContent></w:r>\
         <w:del><w:r><w:delText>gestrichen</w:delText></w:r></w:del></w:p>",
        boxed("Hinweis")
    );
    assert_eq!(text("a.docx", docx(&body)), "Hinweis");
}

#[test]
fn heads_feet_and_notes_of_a_letter_are_read_once() {
    let part = |text: &str| format!("<w:x><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:x>");
    let bytes = archive(&[
        ("word/document.xml", &part("Text")),
        ("word/header1.xml", &part("Kundennummer 77")),
        ("word/header2.xml", &part("Kundennummer 77")),
        ("word/footnotes.xml", &part("Siehe Anlage")),
        ("word/styles.xml", &part("Formatvorlage")),
    ]);
    assert_eq!(
        text("a.docx", bytes),
        "Text\n\nSiehe Anlage\n\nKundennummer 77"
    );
}

fn show(slides: usize, order: &[usize]) -> Vec<u8> {
    let slide =
        |i: usize| format!("<p:sld><a:p><a:r><a:t>Folie Nummer {i}</a:t></a:r></a:p></p:sld>");
    let ids: Vec<String> = order
        .iter()
        .map(|i| format!(r#"<p:sldId id="{i}" r:id="r{i}"/>"#))
        .collect();
    let links: Vec<String> = (1..=slides)
        .map(|i| format!(r#"<Relationship Id="r{i}" Target="slides/slide{i}.xml"/>"#))
        .collect();
    let mut parts = vec![
        (
            "ppt/presentation.xml".to_string(),
            format!("<p:p><p:sldIdLst>{}</p:sldIdLst></p:p>", ids.concat()),
        ),
        (
            "ppt/_rels/presentation.xml.rels".into(),
            format!("<R>{}</R>", links.concat()),
        ),
        (
            "ppt/slides/_rels/slide1.xml.rels".into(),
            r#"<R><Relationship Id="n" Target="../notesSlides/notesSlide1.xml"/></R>"#.into(),
        ),
        (
            "ppt/notesSlides/notesSlide1.xml".into(),
            "<n><a:p><a:t>Spickzettel</a:t></a:p></n>".into(),
        ),
    ];
    parts.extend((1..=slides).map(|i| (format!("ppt/slides/slide{i}.xml"), slide(i))));
    let parts: Vec<(&str, &str)> = parts
        .iter()
        .map(|(n, t)| (n.as_str(), t.as_str()))
        .collect();
    archive(&parts)
}

#[test]
fn slides_come_as_they_are_shown_with_their_notes() {
    let order: Vec<usize> = (2..=11).chain([1]).collect();
    let reading = read("a.pptx", show(11, &order));
    let first = |page: &Page| page.text.lines().next().unwrap().to_string();
    let shown: Vec<String> = reading.pages.iter().map(first).collect();
    let expected: Vec<String> = order.iter().map(|i| format!("Folie Nummer {i}")).collect();
    assert_eq!(shown, expected);
    assert_eq!(
        (reading.page_count, reading.pages[10].number),
        (11, Some(11))
    );
    assert!(reading.pages[10].text.ends_with("Spickzettel"));
}

fn xlsx(rows: &str) -> Vec<u8> {
    archive(&[
        (
            "_rels/.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="b" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#,
        ),
        (
            "xl/workbook.xml",
            r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Ausgaben" sheetId="1" r:id="r1"/></sheets></workbook>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#,
        ),
        (
            "xl/styles.xml",
            r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><cellXfs count="2"><xf numFmtId="0"/><xf numFmtId="14"/></cellXfs></styleSheet>"#,
        ),
        (
            "xl/worksheets/sheet1.xml",
            &format!(
                r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{rows}</sheetData></worksheet>"#
            ),
        ),
    ])
}

fn word_cell(at: &str, text: &str) -> String {
    format!(r#"<c r="{at}" t="inlineStr"><is><t>{text}</t></is></c>"#)
}

#[test]
fn a_sheet_keeps_its_name_its_numbers_and_its_dates() {
    let rows = format!(
        r#"<row r="1">{}{}{}</row><row r="2">{}<c r="B2"><v>1234.5</v></c><c r="C2" s="1"><v>45356</v></c></row>
           <row r="3">{}<c r="B3"><v>0.30000000000000004</v></c></row>"#,
        word_cell("A1", "Posten"),
        word_cell("B1", "Betrag"),
        word_cell("C1", "Datum"),
        word_cell("A2", "Miete"),
        word_cell("A3", "Porto"),
    );
    let expected = "Ausgaben\nPosten\tBetrag\tDatum\nMiete\t1234.5\t2024-03-05\nPorto\t0.3";
    assert_eq!(text("a.xlsx", xlsx(&rows)), expected);
}

#[test]
fn every_piece_of_a_long_table_carries_its_first_row() {
    let rows: String = (1..=600)
        .map(|r| match r {
            1 => format!(
                r#"<row r="1">{}{}</row>"#,
                word_cell("A1", "Kunde"),
                word_cell("B1", "Umsatz")
            ),
            r => format!(
                r#"<row r="{r}">{}<c r="B{r}"><v>{r}</v></c></row>"#,
                word_cell(&format!("A{r}"), "Firma")
            ),
        })
        .collect();
    let reading = read("a.xlsx", xlsx(&rows));
    assert!(reading.pages.len() > 2);
    for page in &reading.pages {
        assert!(
            page.text.starts_with("Ausgaben\nKunde\tUmsatz\n"),
            "{}",
            page.text
        );
        assert!(page.text.len() < crate::intake::PART_CHARS + 100);
    }
    assert!(reading.pages.last().unwrap().text.ends_with("Firma\t600"));
}

#[test]
fn a_cell_in_the_last_row_reserves_no_million_rows() {
    let rows = format!(
        r#"<row r="1">{}</row><row r="1048576">{}</row>"#,
        word_cell("A1", "oben"),
        word_cell("XFD1048576", "unten")
    );
    assert_eq!(text("a.xlsx", xlsx(&rows)), "Ausgaben\noben\nunten");
}

#[test]
fn a_mail_gives_its_people_its_text_and_its_attachments_names() {
    let mail = "From: =?utf-8?Q?J=C3=BCrgen?= <j@example.com>\r\nTo: Eva <eva@example.com>\r\n\
        Subject: =?iso-8859-1?Q?K=FCndigung?=\r\nDate: Tue, 05 Mar 2024 10:00:00 +0100\r\n\
        MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=x\r\n\r\n--x\r\n\
        Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n\
        V2lyIGvDvG5kaWdlbiBkZW4gU3Ryb212ZXJ0cmFnLg==\r\n--x\r\nContent-Type: application/pdf\r\n\
        Content-Disposition: attachment; filename=\"Vertrag.pdf\"\r\n\r\n%PDF\r\n--x--\r\n";
    let read = text("a.eml", mail);
    for part in [
        "Kündigung",
        "Jürgen j@example.com",
        "eva@example.com",
        "2024-03-05",
        "Vertrag.pdf",
    ] {
        assert!(read.contains(part), "{part}: {read}");
    }
    assert!(read.ends_with("Wir kündigen den Stromvertrag."), "{read}");
}

#[test]
fn a_web_page_and_a_mail_in_html_give_only_their_words() {
    let html = "<html><head><style>p{color:red}</style><script>var geheim=1</script></head>\
                <body><p>Gr&uuml;&szlig;e</p><p>aus K&ouml;ln</p></body></html>";
    let page = text("a.html", html);
    assert!(page.contains("Grüße") && page.contains("Köln"), "{page}");
    assert!(
        !page.contains("geheim") && !page.contains("color") && !page.contains('<'),
        "{page}"
    );
    let mail = format!("Subject: x\r\nContent-Type: text/html; charset=utf-8\r\n\r\n{html}");
    let mail = text("a.eml", mail);
    assert!(mail.contains("Grüße") && !mail.contains("geheim"), "{mail}");
}

#[test]
fn old_and_new_text_files_decode() {
    let word = "Kündigungsgründe";
    let utf16: Vec<u8> = word.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let with_mark = [&[0xff, 0xfe], utf16.as_slice()].concat();
    let old: Vec<u8> = word
        .chars()
        .map(|c| u8::try_from(u32::from(c)).unwrap())
        .collect();
    for bytes in [
        word.as_bytes().to_vec(),
        format!("\u{feff}{word}").into(),
        utf16,
        with_mark,
        old,
    ] {
        assert_eq!(text("a.txt", bytes), word);
    }
    let program = read("a.txt", vec![0x7f, b'E', b'L', b'F', 0, 0, 1, 0, 9, 9]);
    assert_eq!(program.state, State::Error);
}

#[test]
fn a_soft_hyphen_and_a_ligature_do_not_cut_a_word() {
    assert_eq!(
        clean("Vertrags\u{ad}ende o\u{fb03}ziell"),
        "Vertragsende offiziell"
    );
    let ligatures = "\u{fb00} \u{fb01} \u{fb02} \u{fb03} \u{fb04} \u{fb05} \u{fb06}";
    assert_eq!(clean(ligatures), "ff fi fl ffi ffl st st");
    assert_eq!(
        clean("  a     b \r\n\r\n\r\n\r\n c\t\td\u{1}e  "),
        "a  b\n\n c\t\td e"
    );
    assert_eq!(clean("\n\n \u{0}"), "");
}

#[test]
fn a_pdf_keeps_its_page_numbers_and_umlauts() {
    let first = line("Stromvertrag f\\374r das Haus");
    let reading = read("a.pdf", pdf(&[&first, "", &line(LONG)]));
    assert_eq!((reading.state, reading.page_count), (State::Read, 3));
    assert_eq!(reading.pages[0].text, "Stromvertrag für das Haus");
    let numbers: Vec<Option<u32>> = reading.pages.iter().map(|page| page.number).collect();
    assert_eq!(numbers, [Some(1), Some(3)]);
    assert!(reading.todo.is_empty(), "an empty page is no scan");
}

#[test]
fn a_scan_is_named_and_not_taken_for_read() {
    let strips = format!("{PICTURE} {PICTURE} {}", line("Seite 1"));
    let reading = read(
        "a.pdf",
        pdf(&[PICTURE, &strips, &format!("{PICTURE} {}", line(LONG))]),
    );
    assert_eq!(reading.state, State::Read);
    assert_eq!(reading.todo, [(1, "picture".into()), (2, "picture".into())]);
    let only = read("a.pdf", pdf(&[PICTURE]));
    assert_eq!(
        (only.state, only.pages.len(), only.todo.len()),
        (State::Scan, 0, 1)
    );
    assert_eq!(read("a.pdf", pdf(&[""])).state, State::Empty);
}

#[test]
fn a_letter_that_forbids_copying_is_read_and_a_locked_one_is_named() {
    for bytes in [
        &include_bytes!("../../tests/files/no-copying-rc4.pdf")[..],
        &include_bytes!("../../tests/files/no-copying-aes.pdf")[..],
    ] {
        assert!(text("a.pdf", bytes).contains("Kontoauszug"));
    }
    let locked = &include_bytes!("../../tests/files/password.pdf")[..];
    assert_eq!(read("a.pdf", locked).state, State::Locked);
    // An office file with a password lies in the old container.
    let wrapped = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1, 0, 0];
    for name in ["a.docx", "a.xlsx", "a.pptx"] {
        assert_eq!(read(name, wrapped).state, State::Locked, "{name}");
    }
}

#[test]
fn a_file_of_the_wrong_kind_is_an_error_with_a_reason() {
    for name in [
        "a.pdf", "a.docx", "a.xlsx", "a.pptx", "a.xls", "a.ods", "a.xlsb", "a.odt", "a.odp",
        "a.epub", "a.doc", "a.dot", "a.ppt", "a.pps", "a.rtf", "a.msg", "a.mbox",
    ] {
        let reading = read(name, "kein echtes Dokument");
        assert_eq!(reading.state, State::Error, "{name}");
        assert!(!reading.detail.is_empty(), "{name}");
    }
    for name in ["a.docx", "a.odt", "a.odp", "a.epub", "a.xlsb"] {
        assert_eq!(
            read(name, archive(&[("x", "y")])).state,
            State::Error,
            "{name}"
        );
    }
}

#[test]
fn every_page_reports_that_it_is_done() {
    let done = Cell::new(0);
    extract("a.pdf", pdf(&["", "", ""]), &|| done.set(done.get() + 1));
    assert_eq!(done.get(), 3);
}

#[test]
fn a_flood_of_text_is_cut_and_says_so() {
    let reading = read("a.txt", "wort ".repeat(MAX_TEXT_BYTES / 5 + 10));
    assert_eq!(
        (reading.state, reading.detail.as_str()),
        (State::Read, "cut")
    );
    assert_eq!(reading.pages[0].text.len(), MAX_TEXT_BYTES);
}
