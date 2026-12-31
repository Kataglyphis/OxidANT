//! Text out of files, page by page. Everything read here is untrusted: a reader may fail, hang or panic, and
//! [`crate::Knowledge::read`] is built for all three.

mod doc;
mod epub;
mod letters;
mod mail;
mod odf;
mod office;
mod ole;
mod outlook;
mod pdf;
mod plain;
mod ppt;
mod rtf;
mod sheet;

use crate::kinds::{extension, State};
use crate::store::{Page, Reading};

/// One unpacked part of an office file; a small file can claim to hold far more.
const MAX_PART_BYTES: u64 = 256 << 20;
/// Text beyond this is left out of one file: some 10,000 pages.
const MAX_TEXT_BYTES: usize = 40 << 20;

/// Why a file gave no text.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Refusal {
    Locked,
    Broken(String),
}

impl Refusal {
    fn broken(why: impl std::fmt::Display) -> Self {
        Self::Broken(why.to_string())
    }
}

/// What a reader hands over before its text is cleaned.
#[derive(Default)]
struct Found {
    pages: Vec<Page>,
    page_count: usize,
    todo: Vec<(u32, String)>,
    /// The text that came through [`Found::add`].
    bytes: usize,
}

impl Found {
    /// Takes one more page; false once the file has given all the text one file may, so its reader stops there.
    fn add(&mut self, number: Option<u32>, text: String) -> bool {
        self.bytes += text.len();
        self.pages.push(Page { number, text });
        self.bytes <= MAX_TEXT_BYTES
    }

    fn whole(text: String) -> Self {
        Self {
            pages: vec![Page { number: None, text }],
            ..Self::default()
        }
    }
}

/// Reads the file called `name`. `page_done` is called after every page, so a watcher sees that it still moves.
pub fn extract(name: &str, bytes: Vec<u8>, page_done: &dyn Fn()) -> Reading {
    let result = match format_of(&extension(name), &bytes) {
        "pdf" => pdf::read(bytes, page_done),
        "docx" | "docm" | "dotx" => office::word(&bytes),
        "pptx" | "pptm" | "ppsx" => office::slides(&bytes),
        "xlsx" | "xlsm" => sheet::xlsx(bytes, page_done),
        "xlsb" => sheet::xlsb(bytes, page_done),
        "xls" | "ods" => sheet::other(bytes, page_done),
        "odt" => odf::text(&bytes),
        "odp" => odf::slides(&bytes),
        "doc" | "dot" => doc::read(bytes),
        "ppt" | "pps" => ppt::read(bytes, page_done),
        "rtf" => rtf::read(&bytes),
        "epub" => epub::read(&bytes, page_done),
        "eml" => mail::read(&bytes),
        "mbox" => mail::read_all(&bytes, page_done),
        "msg" => outlook::read(bytes),
        "html" | "htm" => plain::decode(&bytes).map(|text| Found::whole(mail::text_of_html(&text))),
        _ => plain::decode(&bytes).map(Found::whole),
    };
    match result {
        Ok(found) => reading_of(found),
        Err(Refusal::Locked) => without_text(State::Locked, String::new()),
        Err(Refusal::Broken(why)) => without_text(State::Error, why),
    }
}

/// The extension to read a file by: the old names often stand on another format, and Office opens those files too.
fn format_of<'a>(extension: &'a str, bytes: &[u8]) -> &'a str {
    let is_zip = bytes.starts_with(b"PK");
    match extension {
        "doc" | "dot" if bytes.starts_with(rtf::MARK) => "rtf",
        "doc" | "dot" if is_zip => "docx",
        "ppt" | "pps" if is_zip => "pptx",
        "rtf" if office::is_locked(bytes) => "doc",
        _ => extension,
    }
}

/// A file that gave nothing, and why.
pub fn without_text(state: State, detail: String) -> Reading {
    Reading {
        state,
        detail,
        pages: Vec::new(),
        page_count: 0,
        todo: Vec::new(),
    }
}

fn reading_of(found: Found) -> Reading {
    let (mut left, mut cut) = (MAX_TEXT_BYTES, false);
    let mut pages = Vec::new();
    for page in found.pages {
        let mut text = clean(&page.text);
        if text.is_empty() {
            continue;
        }
        if text.len() > left {
            let end = (0..=left).rev().find(|end| text.is_char_boundary(*end));
            text.truncate(end.unwrap_or(0));
            cut = true;
        }
        left -= text.len();
        pages.push(Page {
            number: page.number,
            text,
        });
        if cut {
            break;
        }
    }
    let state = match (pages.is_empty(), found.todo.is_empty()) {
        (false, _) => State::Read,
        (true, false) => State::Scan,
        (true, true) => State::Empty,
    };
    Reading {
        state,
        detail: match cut || found.bytes > MAX_TEXT_BYTES {
            true => "cut".into(),
            false => String::new(),
        },
        pages,
        page_count: found.page_count,
        todo: found.todo,
    }
}

/// Text as a search needs it: no soft hyphens inside words, no ligatures, no walls of blanks.
fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut spaces, mut breaks) = (0, 0);
    for c in text.chars() {
        match c {
            // A cut word would be found under neither half.
            '\u{ad}' | '\u{200b}' | '\u{feff}' | '\u{fffe}' | '\u{0}' | '\r' => {}
            '\n' | '\u{c}' | '\u{b}' | '\u{2028}' | '\u{2029}' => {
                out.truncate(out.trim_end_matches([' ', '\t']).len());
                (spaces, breaks) = (0, breaks + 1);
                if breaks <= 2 && !out.is_empty() {
                    out.push('\n');
                }
            }
            c if c.is_whitespace() => {
                spaces += 1;
                // Two blanks still show where a table's column ends.
                if spaces <= 2 && !out.is_empty() {
                    out.push(if c == '\t' { '\t' } else { ' ' });
                }
            }
            c => {
                (spaces, breaks) = (0, 0);
                match c {
                    'ﬀ' => out.push_str("ff"),
                    'ﬁ' => out.push_str("fi"),
                    'ﬂ' => out.push_str("fl"),
                    'ﬃ' => out.push_str("ffi"),
                    'ﬄ' => out.push_str("ffl"),
                    'ﬅ' | 'ﬆ' => out.push_str("st"),
                    c if c.is_control() => out.push(' '),
                    c => out.push(c),
                }
            }
        }
    }
    out.truncate(out.trim_end().len());
    out
}

#[cfg(test)]
mod ole_tests;
#[cfg(test)]
mod open_tests;
#[cfg(test)]
mod tests;
