//! Tables: each piece names its sheet and repeats the first row, so a number keeps the word above it.

use std::io::Cursor;

use calamine::{DataRef, DataType, ExcelDateTime, Reader, Xlsx};

use super::{office, Found, Refusal};
use crate::store::{Page, PART_CHARS};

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

/// Cell by cell: one cell in the last row of a sheet must not reserve the million rows above it.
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
        let (mut pieces, mut row, mut at) = (Pieces::new(&sheet), Vec::new(), None);
        while let Some(cell) = cells.next_cell().map_err(Refusal::broken)? {
            if matches!(cell.get_value(), DataRef::Empty) {
                continue;
            }
            if at != Some(cell.get_position().0) {
                pieces.row(&row);
                row.clear();
                at = Some(cell.get_position().0);
                page_done();
            }
            row.push(text_of(cell.get_value()));
        }
        pieces.row(&row);
        found.pages.extend(pieces.done());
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
