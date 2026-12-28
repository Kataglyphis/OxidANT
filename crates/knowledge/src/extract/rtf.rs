//! Rich Text: groups of control words around bytes, and what letter a byte is depends on its font.

use std::collections::{HashMap, HashSet};

use encoding_rs::{MACINTOSH, UTF_16LE, WINDOWS_1252};

use super::letters::CodePage;
use super::{Found, Refusal, MAX_TEXT_BYTES};

pub const MARK: &[u8] = b"{\\rtf";
/// Honest files nest some thirty deep.
const MAX_DEPTH: usize = 10_000;

/// Groups whose text stands nowhere on paper; those a `\*` marks are left out without being named here.
const UNSEEN: [&str; 37] = [
    "annotation",
    "atnauthor",
    "atndate",
    "atnicn",
    "atnid",
    "atnref",
    "atntime",
    "bkmkend",
    "bkmkstart",
    "colorschememapping",
    "colortbl",
    "datafield",
    "datastore",
    "falt",
    "ffdeftext",
    "ffname",
    "filetbl",
    "fldinst",
    "fontemb",
    "generator",
    "info",
    "listname",
    "nonesttables",
    "nonshppict",
    "objclass",
    "objdata",
    "objname",
    "pict",
    "revtbl",
    "rxe",
    "shprslt",
    "sp",
    "stylesheet",
    "tc",
    "themedata",
    "txe",
    "xe",
];
/// Marked with `\*` for old programs, and yet they hold text boxes.
const SEEN_ALL_THE_SAME: [&str; 2] = ["shpinst", "do"];
/// Heads, feet and notes, which stand in the middle of the text they belong to.
const BESIDE: [&str; 9] = [
    "footer", "footerf", "footerl", "footerr", "footnote", "header", "headerf", "headerl",
    "headerr",
];

const WESTERN: CodePage = CodePage::Known(WINDOWS_1252);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Body,
    Beside,
    Fonts,
    Nowhere,
}

/// What a group inherits, and what ends with it.
#[derive(Clone, Copy)]
struct Group {
    place: Place,
    /// `None` is the file's standard font.
    font: Option<i32>,
    /// How many letters stand behind each Unicode letter for programs that know none.
    fallback: usize,
    deleted: bool,
    in_table: bool,
    /// Where the text of a head, a foot or a note begins, when this group is one.
    begins: Option<usize>,
}

struct Rtf {
    groups: Vec<Group>,
    now: Group,
    /// The next control word is the first of its group and may name it.
    is_first: bool,
    is_starred: bool,
    standard: CodePage,
    standard_font: i32,
    fonts: HashMap<i32, CodePage>,
    /// The font the table of fonts is describing.
    described: i32,
    /// Bytes and UTF-16 units that are no letters yet: some take two of them. One of the two is always empty.
    bytes: Vec<u8>,
    units: Vec<u8>,
    /// Letters still to leave out, because a Unicode letter stood before them.
    skip: usize,
    body: String,
    beside: String,
    seen: HashSet<String>,
}

/// The code page a font names by its character set; `None` leaves it to the file.
pub fn page_of_charset(charset: i32) -> Option<u16> {
    Some(match charset {
        0 => 1252,
        77 => 10000,
        128 => 932,
        129 => 949,
        134 => 936,
        136 => 950,
        161 => 1253,
        162 => 1254,
        163 => 1258,
        177 => 1255,
        178 => 1256,
        186 => 1257,
        204 => 1251,
        222 => 874,
        238 => 1250,
        _ => return None,
    })
}

impl Rtf {
    fn new() -> Self {
        Self {
            groups: Vec::new(),
            now: Group {
                place: Place::Body,
                font: None,
                fallback: 1,
                deleted: false,
                in_table: false,
                begins: None,
            },
            is_first: false,
            is_starred: false,
            standard: WESTERN,
            standard_font: 0,
            fonts: HashMap::new(),
            described: 0,
            bytes: Vec::new(),
            units: Vec::new(),
            skip: 0,
            body: String::new(),
            beside: String::new(),
            seen: HashSet::new(),
        }
    }

    /// The text that grows now, `None` where nothing is seen.
    fn out(&mut self) -> Option<&mut String> {
        match self.now.place {
            _ if self.now.deleted => None,
            Place::Body => Some(&mut self.body),
            Place::Beside => Some(&mut self.beside),
            Place::Fonts | Place::Nowhere => None,
        }
    }

    /// Turns the collected bytes into letters; due before the font, the group or the kind of letter changes.
    fn flush(&mut self) {
        if self.bytes.is_empty() && self.units.is_empty() {
            return;
        }
        let font = self.now.font.unwrap_or(self.standard_font);
        let page = self.fonts.get(&font).copied().unwrap_or(self.standard);
        let bytes = std::mem::take(&mut self.bytes);
        let units = std::mem::take(&mut self.units);
        if let Some(out) = self.out() {
            out.push_str(&page.decode(&bytes).0);
            out.push_str(&UTF_16LE.decode_without_bom_handling(&units).0);
        }
    }

    /// Whether a letter or a word is only there for programs without Unicode.
    fn is_fallback(&mut self) -> bool {
        let is_one = self.skip > 0;
        self.skip -= usize::from(is_one);
        is_one
    }

    fn byte(&mut self, byte: u8) {
        self.is_first = false;
        if self.is_fallback() || self.out().is_none() {
            return;
        }
        if !self.units.is_empty() {
            self.flush();
        }
        self.bytes.push(byte);
    }

    fn letter(&mut self, letter: char) {
        self.flush();
        if let Some(out) = self.out() {
            out.push(letter);
        }
    }

    fn open(&mut self) -> Result<(), Refusal> {
        self.flush();
        if self.groups.len() >= MAX_DEPTH {
            return Err(Refusal::broken("its groups nest too deep"));
        }
        self.groups.push(self.now);
        self.now.begins = None;
        (self.is_first, self.is_starred, self.skip) = (true, false, 0);
        Ok(())
    }

    /// Ends a group; false when it was the outermost one.
    fn close(&mut self) -> bool {
        self.flush();
        (self.is_first, self.skip) = (false, 0);
        if let Some(begins) = self.now.begins {
            // First page, even and odd pages often carry the same head.
            let text = self.beside.split_off(begins);
            if self.seen.insert(text.clone()) {
                self.beside.push_str(&text);
                self.beside.push('\n');
            }
        }
        match self.groups.pop() {
            Some(group) => self.now = group,
            None => return false,
        }
        !self.groups.is_empty()
    }

    /// Lets the first word of a group say what the group is.
    fn name_group(&mut self, word: &str) {
        let is_starred = std::mem::take(&mut self.is_starred);
        if self.now.place == Place::Nowhere {
            return;
        }
        if word == "fonttbl" {
            self.now.place = Place::Fonts;
        } else if BESIDE.contains(&word) {
            // One inside another stays part of it: a long text in many of them would be kept once for each.
            if self.now.place == Place::Body {
                self.now.place = Place::Beside;
                self.now.begins = Some(self.beside.len());
            }
        } else if UNSEEN.contains(&word) || (is_starred && !SEEN_ALL_THE_SAME.contains(&word)) {
            self.now.place = Place::Nowhere;
        }
    }

    fn word(&mut self, word: &str, value: Option<i32>) {
        if self.is_fallback() {
            return;
        }
        if std::mem::take(&mut self.is_first) {
            self.name_group(word);
        }
        if self.now.place == Place::Nowhere {
            return;
        }
        match word {
            "u" => {
                if !self.bytes.is_empty() {
                    self.flush();
                }
                // Letters beyond 32767 are written as negative numbers.
                let unit = (value.unwrap_or(0) & 0xffff) as u16;
                if self.out().is_some() {
                    self.units.extend(unit.to_le_bytes());
                }
                self.skip = self.now.fallback;
            }
            "uc" => self.now.fallback = value.and_then(|n| usize::try_from(n).ok()).unwrap_or(1),
            "f" | "plain" | "fcharset" | "cpg" | "deff" | "ansicpg" | "mac" | "pc" | "pca" => {
                self.flush();
                self.font_word(word, value);
            }
            "deleted" => {
                self.flush();
                self.now.deleted = value != Some(0);
            }
            "intbl" => self.now.in_table = true,
            "pard" => self.now.in_table = false,
            "par" if self.now.in_table => self.letter(' '),
            "par" | "line" | "sect" | "page" | "column" | "row" | "nestrow" => self.letter('\n'),
            "tab" | "cell" | "nestcell" => self.letter('\t'),
            "emspace" | "enspace" | "qmspace" => self.letter(' '),
            "emdash" => self.letter('—'),
            "endash" => self.letter('–'),
            "bullet" => self.letter('•'),
            "lquote" => self.letter('‘'),
            "rquote" => self.letter('’'),
            "ldblquote" => self.letter('“'),
            "rdblquote" => self.letter('”'),
            _ => {}
        }
    }

    fn font_word(&mut self, word: &str, value: Option<i32>) {
        let number = value.unwrap_or(0);
        let page_of = |number: i32| u16::try_from(number).ok().and_then(CodePage::of);
        match word {
            "f" if self.now.place == Place::Fonts => self.described = number,
            "f" => self.now.font = Some(number),
            "plain" => self.now.font = None,
            "deff" => self.standard_font = number,
            "mac" => self.standard = CodePage::Known(MACINTOSH),
            "pc" => self.standard = page_of(437).unwrap_or(WESTERN),
            "pca" => self.standard = page_of(850).unwrap_or(WESTERN),
            "ansicpg" => self.standard = page_of(number).unwrap_or(WESTERN),
            _ => {
                let page = match word {
                    "fcharset" => match number {
                        254 => page_of(437),
                        255 => page_of(850),
                        _ => page_of_charset(number).and_then(CodePage::of),
                    },
                    _ => page_of(number),
                };
                if let Some(page) = page {
                    self.fonts.insert(self.described, page);
                }
            }
        }
    }

    /// The sign behind a backslash that is no word.
    fn sign(&mut self, sign: u8) {
        match sign {
            b'*' => self.is_starred = true,
            _ if self.is_fallback() => {}
            b'~' => self.letter(' '),
            b'_' => self.letter('-'),
            b'\n' | b'\r' => self.letter('\n'),
            _ => {}
        }
    }
}

/// A control word at the start of `rest`, its number, and how many bytes both take.
fn word_at(rest: &[u8]) -> (&str, Option<i32>, usize) {
    let letters = rest.iter().take_while(|b| b.is_ascii_alphabetic()).count();
    let word = std::str::from_utf8(&rest[..letters]).unwrap_or("");
    let is_minus = rest.get(letters) == Some(&b'-');
    let from = letters + usize::from(is_minus);
    let digits = rest[from..].iter().take_while(|b| b.is_ascii_digit());
    let (mut number, mut end) = (0_i32, from);
    for digit in digits {
        number = number
            .saturating_mul(10)
            .saturating_add(i32::from(digit - b'0'));
        end += 1;
    }
    if end == from {
        return (
            word,
            None,
            letters + usize::from(rest.get(letters) == Some(&b' ')),
        );
    }
    let number = if is_minus { -number } else { number };
    (
        word,
        Some(number),
        end + usize::from(rest.get(end) == Some(&b' ')),
    )
}

fn hex(digits: Option<&[u8]>) -> Option<u8> {
    u8::from_str_radix(std::str::from_utf8(digits?).ok()?, 16).ok()
}

pub fn read(bytes: &[u8]) -> Result<Found, Refusal> {
    let bytes = bytes.trim_ascii_start();
    if !bytes.starts_with(MARK) {
        return Err(Refusal::broken("not rich text"));
    }
    let (mut rtf, mut at) = (Rtf::new(), 0);
    while let Some(byte) = bytes.get(at) {
        at += 1;
        match byte {
            b'{' => rtf.open()?,
            b'}' if !rtf.close() => break,
            b'}' | b'\r' | b'\n' => {}
            b'\\' => match bytes.get(at) {
                Some(b'\'') => {
                    // A sign without its number stands for nothing.
                    if let Some(byte) = hex(bytes.get(at + 1..at + 3)) {
                        rtf.byte(byte);
                    }
                    at += 3;
                }
                Some(byte @ (b'\\' | b'{' | b'}')) => {
                    rtf.byte(*byte);
                    at += 1;
                }
                Some(b) if b.is_ascii_alphabetic() => {
                    let (word, number, length) = word_at(&bytes[at..]);
                    rtf.word(word, number);
                    at += length;
                    if word == "bin" {
                        at = at.saturating_add(usize::try_from(number.unwrap_or(0)).unwrap_or(0));
                    }
                }
                Some(sign) => {
                    rtf.sign(*sign);
                    at += 1;
                }
                None => break,
            },
            byte => rtf.byte(*byte),
        }
        if rtf.body.len() + rtf.beside.len() > MAX_TEXT_BYTES {
            break;
        }
    }
    rtf.flush();
    let mut found = Found::default();
    found.add(None, format!("{}\n{}", rtf.body, rtf.beside));
    Ok(found)
}
