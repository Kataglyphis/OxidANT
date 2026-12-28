//! PDF page by page, with the pages only a picture holds named for the reader that comes later.

use std::panic::{catch_unwind, AssertUnwindSafe};

use pdf_oxide::PdfDocument;

use super::{Found, Refusal};
use crate::store::Page;

/// A page with a picture and fewer letters than this is a scan with a stamp or a page number on it.
const LETTERS_OF_A_PAGE: usize = 50;
/// More replacement marks than one in five letters: the text layer is broken, the picture is not.
const BROKEN_SHARE: usize = 5;

pub fn read(bytes: Vec<u8>, page_done: &dyn Fn()) -> Result<Found, Refusal> {
    let pdf = PdfDocument::from_bytes(bytes).map_err(Refusal::broken)?;
    // Many letters from banks forbid copying but open without a password; that is not locked.
    if pdf.is_encrypted() && !matches!(pdf.authenticate(b""), Ok(true)) {
        return Err(Refusal::Locked);
    }
    let count = pdf.page_count().map_err(Refusal::broken)?;
    let mut found = Found {
        page_count: count,
        ..Found::default()
    };
    let mut failed = None;
    for index in 0..count {
        let number = u32::try_from(index + 1).map_err(Refusal::broken)?;
        match page_text(&pdf, index) {
            Ok(text) if is_broken(&text) => found.todo.push((number, "broken_text".into())),
            Ok(text) => {
                if letters(&text) < LETTERS_OF_A_PAGE && has_picture(&pdf, index) {
                    found.todo.push((number, "picture".into()));
                }
                found.pages.push(Page {
                    number: Some(number),
                    text,
                });
            }
            Err(why) => {
                found.todo.push((number, "unreadable".into()));
                failed = Some(why);
            }
        }
        page_done();
    }
    match failed {
        Some(why) if found.todo.len() == count => Err(Refusal::Broken(why)),
        _ => Ok(found),
    }
}

/// One bad page costs that page, not the document.
fn page_text(pdf: &PdfDocument, index: usize) -> Result<String, String> {
    match catch_unwind(AssertUnwindSafe(|| pdf.extract_text(index))) {
        Ok(text) => text.map_err(|e| e.to_string()),
        Err(_) => Err("the reader panicked".into()),
    }
}

fn has_picture(pdf: &PdfDocument, index: usize) -> bool {
    catch_unwind(AssertUnwindSafe(|| pdf.page_image_handles(index)))
        .is_ok_and(|pictures| pictures.is_ok_and(|pictures| !pictures.is_empty()))
}

fn letters(text: &str) -> usize {
    text.chars().filter(|c| c.is_alphanumeric()).count()
}

fn is_broken(text: &str) -> bool {
    let bad = text
        .chars()
        .filter(|c| matches!(c, '\u{0}' | '\u{fffd}'))
        .count();
    bad > 0 && bad * BROKEN_SHARE > text.chars().count()
}
