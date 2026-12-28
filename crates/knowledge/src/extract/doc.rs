//! Word 6 to 2003: the text lies in pieces all over one stream, and a table elsewhere names their order.

use std::collections::BTreeSet;
use std::ops::Range;

use encoding_rs::{Encoding, MACINTOSH, UTF_16LE, WINDOWS_1252};

use super::ole::{cut, u16_at, u32_at, Ole};
use super::{rtf, Found, Refusal, MAX_TEXT_BYTES};

const ENCRYPTED: u16 = 0x0100;
const SECOND_TABLE: u16 = 0x0200;
const IN_PIECES: u16 = 0x0004;
/// Word 95 for East Asia: two bytes a letter all the same.
const WIDE: u16 = 0x1000;
/// Word 95: one byte a letter, and the tables stand in the stream of the text.
const LAST_OLD_VERSION: u16 = 104;
/// The text is one row of letters: body, footnotes, heads and feet, macros, comments, endnotes, two kinds of boxes.
const PARTS: usize = 8;
const COMMENTS: usize = 4;
/// Word keeps the format of letters in pages of this size.
const PAGE: usize = 512;
/// The mark of a deleted word in a file with tracked changes.
const DELETED: u16 = 0x0800;

/// Where the numbers stand that differ between the versions.
struct Layout {
    counts: usize,
    pieces: usize,
}

const OLD: Layout = Layout {
    counts: 0x34,
    pieces: 0x160,
};
const NEW: Layout = Layout {
    counts: 0x4c,
    pieces: 0x1a2,
};
/// Where Word 97 and later say which pages hold the format of letters.
const FORMATS: usize = 0xfa;

/// Where Word 95 keeps its fonts, and what stands for a Mac in its field for the character set.
const OLD_FONTS: usize = 0xd0;
const OLD_CHARSET: usize = 0x14;
const MAC: u16 = 256;
/// Polish, Turkish and Baltic; German umlauts have the same place in them as in the Western page.
const EASTERN_LATIN: [u16; 3] = [1250, 1254, 1257];

struct Piece {
    letters: Range<u32>,
    start: usize,
    /// Bytes a letter takes.
    width: usize,
}

pub fn read(bytes: Vec<u8>) -> Result<Found, Refusal> {
    let mut file = Ole::open(bytes)?;
    let main = file.main_stream("WordDocument")?;
    let damaged = || Refusal::broken("its tables are damaged");
    let flags = u16_at(&main, 0x0a).ok_or_else(damaged)?;
    if flags & ENCRYPTED != 0 {
        return Err(Refusal::Locked);
    }
    let table = match flags & SECOND_TABLE {
        0 => file.stream("0Table")?,
        _ => file.stream("1Table")?,
    };
    let raw = letters_of(&main, &table.unwrap_or_default(), flags).ok_or_else(damaged)?;
    let mut found = Found::default();
    found.add(None, visible(&raw));
    Ok(found)
}

/// Every letter in reading order, without comments and deleted words.
fn letters_of(main: &[u8], table: &[u8], flags: u16) -> Option<String> {
    let is_old = u16_at(main, 2)? <= LAST_OLD_VERSION;
    let (layout, table) = if is_old { (OLD, main) } else { (NEW, table) };
    let mut ends = [0_u32; PARTS];
    let mut end = 0_u32;
    for (part, place) in ends.iter_mut().enumerate() {
        end = end.saturating_add(u32_at(main, layout.counts + part * 4)?);
        *place = end;
    }
    let comments = ends[COMMENTS - 1]..ends[COMMENTS];
    let old_width = if flags & WIDE == 0 { 1 } else { 2 };
    let pieces = if is_old && flags & IN_PIECES == 0 {
        vec![Piece {
            letters: 0..end,
            start: u32_at(main, 0x18)? as usize,
            width: old_width,
        }]
    } else {
        let list = cut(
            table,
            u32_at(main, layout.pieces)?,
            u32_at(main, layout.pieces + 4)?,
        )?;
        pieces_of(list, is_old.then_some(old_width))?
    };
    let narrow = if is_old {
        page_of(main, &pieces)
    } else {
        WINDOWS_1252
    };
    let deleted = match is_old {
        true => Vec::new(),
        false => deleted_letters(main, table).unwrap_or_default(),
    };
    // Pieces of an honest file do not lie over each other.
    let (mut out, mut left) = (String::new(), main.len());
    for Piece {
        letters,
        start,
        width,
    } in pieces
    {
        let before = letters.start..letters.end.min(comments.start);
        let after = letters.start.max(comments.end)..letters.end;
        for part in [before, after] {
            let place = |letter: u32| start + (letter - letters.start) as usize * width;
            if part.is_empty() || place(part.start) >= main.len() {
                continue;
            }
            let part = place(part.start)..place(part.end).min(main.len());
            left = match left.checked_sub(part.len()) {
                Some(left) if out.len() <= MAX_TEXT_BYTES => left,
                _ => return Some(out),
            };
            for seen in without(part, &deleted) {
                let encoding = if width == 1 { narrow } else { UTF_16LE };
                out.push_str(&encoding.decode_without_bom_handling(&main[seen]).0);
            }
        }
    }
    Some(out)
}

/// `old_width` is what every letter of an old file takes; newer ones say it for each piece.
fn pieces_of(mut list: &[u8], old_width: Option<usize>) -> Option<Vec<Piece>> {
    // Formats of whole pieces come first, each with its length.
    while list.first() == Some(&1) {
        list = list.get(3 + usize::from(u16_at(list, 1)?)..)?;
    }
    let list = cut(list, 5, u32_at(list, 1)?).filter(|_| list[0] == 2)?;
    let count = list.len().checked_sub(4)? / 12;
    let piece = |i: usize| {
        let letters = u32_at(list, i * 4)?..u32_at(list, i * 4 + 4)?;
        let place = u32_at(list, (count + 1) * 4 + i * 8 + 2)?;
        let (start, width) = match (old_width, place & 0x4000_0000) {
            (Some(width), _) => (place, width),
            (None, 0) => (place, 2),
            (None, _) => ((place & 0x3fff_ffff) / 2, 1),
        };
        Some(Piece {
            letters,
            start: start as usize,
            width,
        })
    };
    (0..count).map(piece).collect()
}

/// The code page of an old file. Only its fonts name another one, and a font may be listed without being used.
fn page_of(main: &[u8], pieces: &[Piece]) -> &'static Encoding {
    if u16_at(main, OLD_CHARSET) == Some(MAC) {
        return MACINTOSH;
    }
    page_of_fonts(main)
        .filter(|page| EASTERN_LATIN.contains(page) || is_other_alphabet(main, pieces))
        .and_then(codepage::to_encoding_no_replacement)
        .unwrap_or(WINDOWS_1252)
}

/// The first page a font asks for that is not the Western one.
fn page_of_fonts(main: &[u8]) -> Option<u16> {
    let list = cut(main, u32_at(main, OLD_FONTS)?, u32_at(main, OLD_FONTS + 4)?)?;
    let mut fonts = list.get(2..)?;
    while let Some(length) = fonts.first() {
        let page = fonts
            .get(4)
            .and_then(|charset| rtf::page_of_charset(i32::from(*charset)))
            .filter(|page| *page != 1252);
        if page.is_some() {
            return page;
        }
        fonts = fonts.get(1 + usize::from(*length)..)?;
    }
    None
}

/// Two umlauts may stand side by side, as in "Grüße"; the letters of another alphabet fill whole words.
fn is_other_alphabet(main: &[u8], pieces: &[Piece]) -> bool {
    let is_high = |at: usize| main.get(at).is_some_and(|byte| *byte >= 0xc0);
    let places = pieces.iter().flat_map(|piece| {
        piece.start
            ..piece
                .start
                .saturating_add(piece.letters.len())
                .min(main.len())
    });
    let (mut high, mut inside) = (0_usize, 0_usize);
    // Pieces that lie over each other must not make this longer than the file.
    for at in places.take(main.len()).filter(|at| is_high(*at)) {
        high += 1;
        inside += usize::from(at > 0 && is_high(at - 1) && is_high(at + 1));
    }
    inside * 4 > high
}

/// Where deleted letters lie in the stream, in order and apart from each other.
fn deleted_letters(main: &[u8], table: &[u8]) -> Option<Vec<Range<usize>>> {
    let places = cut(table, u32_at(main, FORMATS)?, u32_at(main, FORMATS + 4)?)?;
    let count = places.len().checked_sub(4)? / 8;
    // A set: a page is read once, however often the table names it.
    let pages: BTreeSet<u32> = (0..count)
        .filter_map(|i| u32_at(places, (count + 1 + i) * 4))
        .collect();
    let mut deleted: Vec<Range<usize>> = Vec::new();
    for page in pages {
        let Some(page) = cut(
            main,
            (page & 0x3f_ffff).saturating_mul(PAGE as u32),
            PAGE as u32,
        ) else {
            continue;
        };
        let runs = usize::from(page[PAGE - 1]);
        for run in 0..runs {
            // Place 0 is the run's way to say that it has no marks.
            let place = page.get((runs + 1) * 4 + run).filter(|place| **place > 0);
            let marks = place.and_then(|place| {
                let marks = page.get(usize::from(*place) * 2..)?;
                marks.get(1..1 + usize::from(marks[0]))
            });
            if marks.is_some_and(is_deleted) {
                let place = |i: usize| u32_at(page, i * 4).map(|place| place as usize);
                deleted.push(place(run)?..place(run + 1)?);
            }
        }
    }
    deleted.sort_by_key(|run| run.start);
    let mut apart: Vec<Range<usize>> = Vec::new();
    for run in deleted {
        match apart.last_mut() {
            Some(last) if run.start <= last.end => last.end = last.end.max(run.end),
            _ => apart.push(run),
        }
    }
    Some(apart)
}

/// Whether one of these format marks says that its letters are deleted.
fn is_deleted(mut marks: &[u8]) -> bool {
    while let Some(mark) = u16_at(marks, 0) {
        let value = marks.get(2).copied().unwrap_or(0);
        // Bit 7 means the opposite of the style, and a style deletes nothing.
        if mark == DELETED && value & 1 == 1 {
            return true;
        }
        let size = match mark >> 13 {
            0 | 1 => 1,
            3 => 4,
            6 => 1 + usize::from(value),
            7 => 3,
            _ => 2,
        };
        marks = marks.get(2 + size..).unwrap_or_default();
    }
    false
}

/// `whole` without the parts of it in `gaps`.
fn without(whole: Range<usize>, gaps: &[Range<usize>]) -> Vec<Range<usize>> {
    let (mut seen, mut start) = (Vec::new(), whole.start);
    let first = gaps.partition_point(|run| run.end <= whole.start);
    for run in gaps[first..].iter().take_while(|run| run.start < whole.end) {
        seen.push(start..run.start.max(start));
        start = run.end;
    }
    seen.push(start.min(whole.end)..whole.end);
    seen
}

/// The letters as they stand on paper: no field codes, and line ends instead of Word's own marks.
fn visible(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    // One entry per open field: whether its code is still running; the result comes after it.
    let (mut fields, mut codes) = (Vec::new(), 0_usize);
    let mut letters = raw.chars().peekable();
    while let Some(c) = letters.next() {
        match c {
            '\u{13}' => {
                fields.push(true);
                codes += 1;
            }
            '\u{14}' => {
                if let Some(code @ true) = fields.last_mut() {
                    *code = false;
                    codes -= 1;
                }
            }
            '\u{15}' => codes -= usize::from(fields.pop() == Some(true)),
            _ if codes > 0 => {}
            // The end of a cell; a second one ends the row.
            '\u{7}' => out.push(match letters.next_if_eq(&'\u{7}') {
                Some(_) => '\n',
                None => '\t',
            }),
            '\r' | '\u{e}' => out.push('\n'),
            '\u{1e}' => out.push('-'),
            // Pictures, notes and the hyphen that shows only at a line's end.
            '\u{1}'..='\u{8}' | '\u{1f}' => {}
            c => out.push(c),
        }
    }
    out
}
