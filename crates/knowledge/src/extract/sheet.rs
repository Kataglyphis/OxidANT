//! Tables: each piece names its sheet and repeats the first row, so a number keeps the word above it.

use std::io::Cursor;

use calamine::{Cell, DataRef, DataType, ExcelDateTime, Reader, Xlsb, Xlsx};

use super::ole::u32_at;
use super::{office, plain, Found, Refusal, MAX_TEXT_BYTES};
use crate::intake::PART_CHARS;
use crate::store::Page;

/// The pieces of one sheet, cut between rows.
struct Pieces<'a> {
    sheet: &'a str,
    head: Option<String>,
    piece: String,
    pages: Vec<Page>,
}

impl<'a> Pieces<'a> {
    fn new(sheet: &'a str) -> Self {
        Self {
            sheet,
            head: None,
            piece: String::new(),
            pages: Vec::new(),
        }
    }

    fn row(&mut self, cells: &[String]) {
        let row = cells.join("\t");
        if row.trim().is_empty() {
            return;
        }
        let head = self
            .head
            .get_or_insert_with(|| row.chars().take(PART_CHARS / 4).collect());
        let full = self.piece.len() + row.len() > PART_CHARS;
        if full && !self.piece.is_empty() {
            self.pages.push(Page {
                number: None,
                text: std::mem::take(&mut self.piece),
            });
            self.piece = format!("{}\n{head}", self.sheet);
        } else if self.piece.is_empty() {
            self.piece = self.sheet.to_string();
        }
        self.piece.push('\n');
        self.piece.push_str(&row);
    }

    fn done(mut self) -> Vec<Page> {
        if !self.piece.is_empty() {
            self.pages.push(Page {
                number: None,
                text: self.piece,
            });
        }
        self.pages
    }
}

/// A number as a person would type it: `0.1 + 0.2` is no `0.30000000000000004`.
fn number(value: f64) -> String {
    let text = format!("{value:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn date(value: &ExcelDateTime) -> String {
    if value.is_duration() {
        return number(value.as_f64());
    }
    let (year, month, day, hour, minute, _, _) = value.to_ymd_hms_milli();
    let day = format!("{year:04}-{month:02}-{day:02}");
    match (hour, minute) {
        (0, 0) => day,
        _ => format!("{day} {hour:02}:{minute:02}"),
    }
}

fn text_of(cell: &impl DataType) -> String {
    if let Some(value) = cell.get_datetime() {
        date(&value)
    } else if let Some(value) = cell.get_float() {
        number(value)
    } else if cell.is_error() {
        String::new()
    } else {
        cell.as_string()
            .unwrap_or_default()
            .replace(['\n', '\r', '\t'], " ")
    }
}

/// Cell by cell: one cell in the last row of a sheet must not reserve the million rows above it. Returns whether the
/// file may give more text.
fn read_cells<'a, E: std::fmt::Display>(
    found: &mut Found,
    sheet: &str,
    mut next: impl FnMut() -> Result<Option<Cell<DataRef<'a>>>, E>,
    page_done: &dyn Fn(),
) -> Result<bool, Refusal> {
    let (mut pieces, mut row, mut at) = (Pieces::new(sheet), Vec::new(), None);
    // A million cells may share one long text.
    let mut left = MAX_TEXT_BYTES;
    while let Some(cell) = next().map_err(Refusal::broken)? {
        if matches!(cell.get_value(), DataRef::Empty) {
            continue;
        }
        if at != Some(cell.get_position().0) {
            pieces.row(&row);
            row.clear();
            at = Some(cell.get_position().0);
            page_done();
        }
        let text = text_of(cell.get_value());
        let used = text.len();
        row.push(text);
        match left.checked_sub(used) {
            Some(rest) => left = rest,
            None => break,
        }
    }
    pieces.row(&row);
    Ok(pieces
        .done()
        .into_iter()
        .all(|page| found.add(None, page.text)))
}

pub fn xlsx(bytes: Vec<u8>, page_done: &dyn Fn()) -> Result<Found, Refusal> {
    if office::is_locked(&bytes) {
        return Err(Refusal::Locked);
    }
    let mut book = Xlsx::new(Cursor::new(bytes)).map_err(Refusal::broken)?;
    let mut found = Found::default();
    for sheet in book.sheet_names() {
        // Charts are sheets without cells.
        let Ok(mut cells) = book.worksheet_cells_reader(&sheet) else {
            continue;
        };
        if !read_cells(&mut found, &sheet, || cells.next_cell(), page_done)? {
            break;
        }
    }
    Ok(found)
}

/// Where the library finds the parts it reads as records, in small letters: it does not mind the case of a name.
const KEPT: [&str; 4] = [
    "xl/workbook.bin",
    "xl/sharedstrings.bin",
    "xl/styles.bin",
    "xl/externallinks/",
];
/// Read cell by cell; nothing of these is kept.
const SHEETS: [&str; 4] = [
    "xl/worksheets/",
    "xl/chartsheets/",
    "xl/dialogsheets/",
    "xl/macrosheets/",
];

const LINKS: &str = "xl/_rels/workbook.bin.rels";
/// The names of sheets and formulas the library may make of a workbook; real ones take a few megabytes.
const MAX_KEPT_BYTES: usize = 512 << 20;
/// About what a name takes beside its letters.
const NAME_BYTES: usize = 64;

/// What the library keeps of the parts that are no sheets. Entries of a few bytes each copy the name of a sheet, so
/// one long name in a small file fills the memory.
#[derive(Default)]
struct Kept {
    records: usize,
    copies: usize,
    longest: usize,
    /// The most sheets that one other workbook names, and how many links lead to other workbooks.
    tabs: usize,
    links: usize,
}

impl Kept {
    /// Notes the name at `at` and gives the place behind it.
    fn name(&mut self, record: &[u8], at: usize) -> Option<usize> {
        let units = u32_at(record, at)? as usize;
        let end = Some(at + 4 + units * 2).filter(|end| *end <= record.len())?;
        // One unit is at most three bytes of UTF-8.
        self.longest = self.longest.max(units * 3);
        Some(end)
    }

    fn record(&mut self, kind: u16, record: &[u8]) {
        self.records += 1;
        match kind {
            // A sheet: its number, the name of its link, its own name.
            0x9c => {
                let link = u32_at(record, 8).unwrap_or(0) as usize;
                self.name(record, 12 + link * 2);
            }
            // The sheets that formulas refer to.
            0x16a => self.copies += record.len() / 12,
            // A named formula; a mark in it that stands for a name takes five bytes.
            0x27 => {
                let formula = self.name(record, 9).unwrap_or(0);
                self.copies += (record.len() - formula) / 5;
            }
            // The sheets of another workbook.
            0x167 => {
                let (mut at, mut tabs) = (4, 0);
                while let Some(next) = self.name(record, at) {
                    (at, tabs) = (next, tabs + 1);
                }
                self.tabs = self.tabs.max(tabs);
            }
            _ => {}
        }
    }

    fn bytes(&self) -> usize {
        let names = self
            .copies
            .saturating_add(self.tabs.saturating_mul(self.links));
        names
            .saturating_mul(self.longest + NAME_BYTES)
            .saturating_add(self.records.saturating_mul(NAME_BYTES))
    }
}

/// The kind of the first of these records, its bytes and what follows it; `None` where it claims more than there is.
fn next_record(bytes: &[u8]) -> Option<(u16, &[u8], &[u8])> {
    // Kind and length take seven bits of each byte; the eighth says that one more follows.
    let (first, mut rest) = bytes.split_first()?;
    let mut kind = u16::from(first & 0x7f);
    if first & 0x80 != 0 {
        let (second, after) = rest.split_first()?;
        kind |= u16::from(second & 0x7f) << 7;
        rest = after;
    }
    let mut length = 0;
    for shift in [0, 7, 14, 21] {
        let (byte, after) = rest.split_first()?;
        length |= usize::from(byte & 0x7f) << shift;
        rest = after;
        if byte & 0x80 == 0 {
            break;
        }
    }
    let (record, rest) = rest.split_at_checked(length)?;
    Some((kind, record, rest))
}

/// The library reserves what a record claims and keeps every name and shared text, so both are measured before.
fn check_records(bytes: &[u8]) -> Result<(), Refusal> {
    let (mut parts, mut kept) = (office::open(bytes)?, Kept::default());
    for name in parts.names()? {
        let raw = office::raw(&mut parts, &name)?.unwrap_or_default();
        let place = name.replace('\\', "/").to_lowercase();
        if place == LINKS {
            office::for_each(&plain::decode(&raw)?, "Relationship", |link| {
                let target = office::value(link, "Target").unwrap_or_default();
                kept.links += usize::from(target.starts_with("externalLinks/"));
            })?;
        }
        let is_in = |places: [&str; 4]| places.iter().any(|start| place.starts_with(start));
        let is_kept = is_in(KEPT);
        if place.ends_with(".rels") || !(is_kept || is_in(SHEETS)) {
            continue;
        }
        let mut rest = raw.as_slice();
        while !rest.is_empty() {
            let (kind, record, after) = next_record(rest)
                .ok_or_else(|| Refusal::broken(format!("{name} claims more than it holds")))?;
            if is_kept {
                kept.record(kind, record);
            }
            rest = after;
        }
    }
    match kept.bytes() > MAX_KEPT_BYTES {
        true => Err(Refusal::broken("its names would fill the memory")),
        false => Ok(()),
    }
}

pub fn xlsb(bytes: Vec<u8>, page_done: &dyn Fn()) -> Result<Found, Refusal> {
    check_records(&bytes)?;
    let mut book = Xlsb::new(Cursor::new(bytes)).map_err(Refusal::broken)?;
    let mut found = Found::default();
    for sheet in book.sheet_names() {
        let Ok(mut cells) = book.worksheet_cells_reader(&sheet) else {
            continue;
        };
        if !read_cells(&mut found, &sheet, || cells.next_cell(), page_done)? {
            break;
        }
    }
    Ok(found)
}

/// `.xls` and `.ods`.
pub fn other(bytes: Vec<u8>, page_done: &dyn Fn()) -> Result<Found, Refusal> {
    let mut book = calamine::open_workbook_auto_from_rs(Cursor::new(bytes)).map_err(|e| {
        let why = e.to_string();
        match why.to_lowercase().contains("password") {
            true => Refusal::Locked,
            false => Refusal::Broken(why),
        }
    })?;
    let mut found = Found::default();
    for sheet in book.sheet_names() {
        let Ok(range) = book.worksheet_range(&sheet) else {
            continue;
        };
        let mut pieces = Pieces::new(&sheet);
        for row in range.rows() {
            let row: Vec<String> = row
                .iter()
                .filter(|cell| !cell.is_empty())
                .map(text_of)
                .collect();
            pieces.row(&row);
            page_done();
        }
        found.pages.extend(pieces.done());
    }
    Ok(found)
}
