//! The file formats of the household, written piece by piece so that every computer writes the same bytes.

use std::io::{Cursor, Write as _};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, System};

const LETTERS_PER_LINE: usize = 92;
const LINES_PER_PAGE: usize = 60;

/// Year, month and day.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day(pub i64, pub i64, pub i64);

const MONTHS: [[&str; 2]; 12] = [
    ["Januar", "January"],
    ["Februar", "February"],
    ["März", "March"],
    ["April", "April"],
    ["Mai", "May"],
    ["Juni", "June"],
    ["Juli", "July"],
    ["August", "August"],
    ["September", "September"],
    ["Oktober", "October"],
    ["November", "November"],
    ["Dezember", "December"],
];

impl Day {
    /// "14.05.2025"
    pub fn short(self) -> String {
        format!("{:02}.{:02}.{}", self.2, self.1, self.0)
    }

    /// "14. Mai 2025"
    pub fn german(self) -> String {
        format!("{}. {} {}", self.2, self.month(0), self.0)
    }

    fn month(self, language: usize) -> &'static str {
        MONTHS[self.1 as usize - 1][language]
    }

    /// Some days later in the same month, or on its last safe day.
    pub fn plus(self, days: i64) -> Self {
        Self(self.0, self.1, (self.2 + days).min(28))
    }

    /// Noon of the day, in UTC.
    pub fn time(self) -> SystemTime {
        // Howard Hinnant's days_from_civil, with the year starting in March.
        let year = if self.1 <= 2 { self.0 - 1 } else { self.0 };
        let (era, month) = (year.div_euclid(400), (self.1 + 9) % 12);
        let of_era = year.rem_euclid(400);
        let of_year = (153 * month + 2) / 5 + self.2 - 1;
        let days = era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468;
        UNIX_EPOCH + Duration::from_secs(days as u64 * 86_400 + 43_200)
    }
}

/// One file of the household; `day` is when it was last changed.
pub struct File {
    pub path: String,
    pub day: Day,
    pub bytes: Vec<u8>,
}

pub fn file(path: impl Into<String>, day: Day, bytes: impl Into<Vec<u8>>) -> File {
    File {
        path: path.into(),
        day,
        bytes: bytes.into(),
    }
}

/// 118764 as "1.187,64".
pub fn euro(cents: i64) -> String {
    let (whole, rest) = (cents / 100, cents % 100);
    match whole {
        0..1_000 => format!("{whole},{rest:02}"),
        _ => format!("{}.{:03},{rest:02}", whole / 1_000, whole % 1_000),
    }
}

/// `text` in lines a page holds; its own line ends stay.
fn lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split(' ') {
            let longer = line.chars().count() + word.chars().count() >= LETTERS_PER_LINE;
            if longer && !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    assert!(lines.len() <= LINES_PER_PAGE, "too long for a page: {text}");
    lines
}

/// `text` as a PDF string in Windows-1252, the encoding of the font.
fn pdf_string(text: &str) -> Vec<u8> {
    let mut out = vec![b'('];
    for c in text.chars() {
        match c {
            '(' | ')' | '\\' => out.extend([b'\\', c as u8]),
            '€' => out.push(0x80),
            '„' => out.push(0x84),
            '“' => out.push(0x93),
            '–' => out.push(0x96),
            c => out.push(u8::try_from(u32::from(c)).expect("a letter of Windows-1252")),
        }
    }
    out.push(b')');
    out
}

fn stream(content: &[u8]) -> Vec<u8> {
    let mut object = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
    object.extend_from_slice(content);
    object.extend_from_slice(b"\nendstream");
    object
}

/// A PDF whose pages run these drawing commands.
fn pdf_of(pages: Vec<Vec<u8>>) -> Vec<u8> {
    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 5 + i * 2))
        .collect();
    let mut objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            pages.len()
        )
        .into(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
        b"<< /Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceGray \
          /BitsPerComponent 8 /Length 1 >>\nstream\n0\nendstream"
            .to_vec(),
    ];
    for (i, commands) in pages.iter().enumerate() {
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents {} 0 R \
                 /Resources << /Font << /F 3 0 R >> /XObject << /P 4 0 R >> >> >>",
                6 + i * 2
            )
            .into(),
        );
        objects.push(stream(commands));
    }
    let (mut out, mut places) = (b"%PDF-1.4\n".to_vec(), Vec::new());
    for (i, object) in objects.iter().enumerate() {
        places.push(out.len());
        out.extend(format!("{} 0 obj\n", i + 1).bytes());
        out.extend_from_slice(object);
        out.extend_from_slice(b"\nendobj\n");
    }
    let (start, size) = (out.len(), objects.len() + 1);
    out.extend(format!("xref\n0 {size}\n0000000000 65535 f \n").bytes());
    for place in places {
        out.extend(format!("{place:010} 00000 n \n").bytes());
    }
    out.extend(
        format!("trailer << /Size {size} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n").bytes(),
    );
    out
}

/// A typed document, one text a page.
pub fn pdf<T: AsRef<str>>(pages: &[T]) -> Vec<u8> {
    let page = |text: &T| {
        let mut commands = b"BT /F 10 Tf 13 TL 50 805 Td\n".to_vec();
        for line in lines(text.as_ref()) {
            commands.extend(pdf_string(&line));
            commands.extend_from_slice(b" Tj T*\n");
        }
        commands.extend_from_slice(b"ET");
        commands
    };
    pdf_of(pages.iter().map(page).collect())
}

/// Pages from a scanner: a picture, and no letter to read.
pub fn scan(pages: usize) -> Vec<u8> {
    pdf_of(vec![b"q 495 0 0 740 50 50 cm /P Do Q".to_vec(); pages])
}

fn archive(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    // A date of today, another packer or another system would change the bytes.
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(DateTime::default())
        .system(System::Unix);
    for (name, text) in parts {
        zip.start_file(*name, options).expect("a part begins");
        zip.write_all(text.as_bytes()).expect("a part is written");
    }
    zip.finish().expect("the archive ends").into_inner()
}

/// A backup nobody can look into.
pub fn zipped(name: &str, text: &str) -> Vec<u8> {
    archive(&[(name, text)])
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// A Word document, one paragraph a line of `text`.
pub fn docx(text: &str) -> Vec<u8> {
    let paragraphs: String = text
        .lines()
        .map(|line| format!("<w:p><w:r><w:t>{}</w:t></w:r></w:p>", escaped(line)))
        .collect();
    let document = format!(
        r#"<?xml version="1.0"?><w:document xmlns:w="w"><w:body>{paragraphs}</w:body></w:document>"#
    );
    archive(&[("word/document.xml", &document)])
}

const SHEETS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

/// A table with one sheet. A cell that reads as a number is one.
pub fn xlsx(sheet: &str, rows: &[Vec<String>]) -> Vec<u8> {
    let cell = |(at, text): (usize, &String)| {
        let column = char::from(b'A' + at as u8);
        match text.parse::<f64>() {
            Ok(number) => format!(r#"<c r="{column}ROW"><v>{number}</v></c>"#),
            Err(_) => format!(
                r#"<c r="{column}ROW" t="inlineStr"><is><t>{}</t></is></c>"#,
                escaped(text)
            ),
        }
    };
    let rows: String = rows
        .iter()
        .zip(1..)
        .map(|(cells, number)| {
            let cells: String = cells.iter().enumerate().map(cell).collect();
            let cells = cells.replace("ROW\"", &format!("{number}\""));
            format!(r#"<row r="{number}">{cells}</row>"#)
        })
        .collect();
    archive(&[
        (
            "_rels/.rels",
            &format!(
                r#"<Relationships xmlns="{PACKAGE}"><Relationship Id="b" Type="{OFFICE}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
            ),
        ),
        (
            "xl/workbook.xml",
            &format!(
                r#"<workbook xmlns="{SHEETS}" xmlns:r="{OFFICE}"><sheets><sheet name="{sheet}" sheetId="1" r:id="r1"/></sheets></workbook>"#
            ),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            &format!(
                r#"<Relationships xmlns="{PACKAGE}"><Relationship Id="r1" Type="{OFFICE}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#
            ),
        ),
        (
            "xl/worksheets/sheet1.xml",
            &format!(r#"<worksheet xmlns="{SHEETS}"><sheetData>{rows}</sheetData></worksheet>"#),
        ),
    ])
}

/// A mail as a program saves it.
pub fn mail(from: &str, subject: &str, day: Day, body: &str) -> Vec<u8> {
    let Day(year, _, date) = day;
    let month = &day.month(1)[..3];
    format!(
        "From: {from}\r\nTo: Nora Sommerfeld <nora@sommerfeld.example>\r\nSubject: {subject}\r\n\
         Date: {date} {month} {year} 09:12:00 +0100\r\nMIME-Version: 1.0\r\n\
         Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: 8bit\r\n\r\n{}\r\n",
        body.replace('\n', "\r\n")
    )
    .into()
}
