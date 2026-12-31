//! How a text goes into the index, once however many files hold it. A long one goes in many steps, for one step would keep
//! everybody waiting who wants to change something meanwhile.

use rusqlite::{params, OptionalExtension, Transaction};

use crate::shelf::Shelf;
use crate::store::{settle_shelf, shelf_of, Page, Reading, PAPER_PAGES};
use crate::KnowledgeError;

/// Raised when a reader gets better, so the files it read before are read again.
const READER_VERSION: i64 = 1;
/// The longest piece of text in one row; an answer cuts its excerpts out of these.
pub(crate) const PART_CHARS: usize = 2_400;
/// About 40 ms of work.
const PIECES_PER_STEP: usize = 40;

/// What [`take_in`] did with a file.
#[derive(Debug)]
pub(crate) enum Taken {
    New,
    /// The index had this text; the file is only linked to it.
    Known,
    /// The caller relied on a text that was erased meanwhile: the file has to be read after all.
    TextNeeded,
    /// The text has begun to go in, and [`LongText::go_on`] brings it to its end.
    Begun(LongText),
}

/// A piece of a text with its page and its place on it.
type Piece = (Option<u32>, usize, String);

/// A text on its way into the index. Before its end no file holds it and it is marked as due, so whatever cuts it, the next
/// `settle` erases what is there.
#[derive(Debug)]
pub(crate) struct LongText {
    content: i64,
    pieces: std::vec::IntoIter<Piece>,
}

impl LongText {
    /// Writes the next pieces; returns whether they were the last. From then on `file` holds the text with this hash.
    pub(crate) fn go_on(
        &mut self,
        tx: &Transaction<'_>,
        file: i64,
        sha256: &[u8; 32],
    ) -> Result<bool, KnowledgeError> {
        let next = self.pieces.by_ref().take(PIECES_PER_STEP);
        add(tx, self.content, Shelf::Library, next)?;
        if self.pieces.len() > 0 {
            return Ok(false);
        }
        tx.prepare_cached("UPDATE content SET sha256 = ?2, due = 0 WHERE id = ?1")?
            .execute(params![self.content, sha256])?;
        link(tx, file, self.content)?;
        Ok(true)
    }
}

/// Gives file `file` the text with this hash; `reading` may be missing when the index knew the hash.
pub(crate) fn take_in(
    tx: &Transaction<'_>,
    file: i64,
    sha256: &[u8; 32],
    reading: Option<Reading>,
) -> Result<Taken, KnowledgeError> {
    let known: Option<i64> = tx
        .prepare_cached("SELECT id FROM content WHERE sha256 = ?1")?
        .query_row([sha256], |row| row.get(0))
        .optional()?;
    if let Some(content) = known {
        link(tx, file, content)?;
        settle_shelf(tx, content)?;
        return Ok(Taken::Known);
    }
    let Some(reading) = reading else {
        return Ok(Taken::TextNeeded);
    };
    let pieces = pieces_of(&reading.pages);
    // So many pages belong to the library whatever its files say, so its shelf is known before a file holds it.
    let is_long = pieces.len() > PAPER_PAGES;
    tx.prepare_cached(
        "INSERT INTO content(sha256, reader, state, detail, pages, shelf, due)
         VALUES (CASE WHEN ?6 THEN randomblob(16) ELSE ?1 END, ?2, ?3, ?4, ?5, 'library', ?6)",
    )?
    .execute(params![
        sha256,
        READER_VERSION,
        reading.state,
        reading.detail,
        reading.page_count.max(pieces.len()),
        is_long
    ])?;
    let content = tx.last_insert_rowid();
    for (page, why) in &reading.todo {
        tx.prepare_cached("INSERT OR IGNORE INTO page_todo VALUES (?1, ?2, ?3)")?
            .execute(params![content, page, why])?;
    }
    if is_long {
        let pieces = pieces.into_iter();
        return Ok(Taken::Begun(LongText { content, pieces }));
    }
    link(tx, file, content)?;
    let shelf = shelf_of(tx, content)?;
    tx.prepare_cached("UPDATE content SET shelf = ?2 WHERE id = ?1")?
        .execute(params![content, shelf])?;
    add(tx, content, Shelf::named(&shelf), pieces.into_iter())?;
    Ok(Taken::New)
}

fn add(
    tx: &Transaction<'_>,
    content: i64,
    shelf: Shelf,
    pieces: impl Iterator<Item = Piece>,
) -> Result<(), KnowledgeError> {
    let mut passage = tx.prepare_cached(
        "INSERT INTO passage(content_id, page, part, origin) VALUES (?1, ?2, ?3, 'text')",
    )?;
    let table = shelf.table();
    let mut words =
        tx.prepare_cached(&format!("INSERT INTO {table}(rowid, text) VALUES (?1, ?2)"))?;
    for (page, part, text) in pieces {
        passage.execute(params![content, page, part])?;
        words.execute(params![tx.last_insert_rowid(), text])?;
    }
    Ok(())
}

/// Every page's text in pieces; pages without a number count on, so each piece of a document has its own place.
fn pieces_of(pages: &[Page]) -> Vec<Piece> {
    let (mut pieces, mut unnumbered) = (Vec::new(), 0);
    for page in pages {
        for (part, text) in split(&page.text).into_iter().enumerate() {
            let part = if page.number.is_some() {
                part
            } else {
                unnumbered
            };
            unnumbered += usize::from(page.number.is_none());
            pieces.push((page.number, part, text.to_string()));
        }
    }
    pieces
}

fn link(tx: &Transaction<'_>, file: i64, content: i64) -> Result<(), KnowledgeError> {
    tx.prepare_cached(
        "UPDATE file SET content_id = c.id, state = c.state, detail = c.detail, attempts = 0
         FROM content c WHERE file.id = ?1 AND c.id = ?2",
    )?
    .execute([file, content])?;
    Ok(())
}

/// `text` in pieces of at most [`PART_CHARS`] letters, cut at a space where one is near.
fn split(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let end = match rest.char_indices().nth(PART_CHARS) {
            None => rest.len(),
            Some((limit, _)) => rest[..limit]
                .rfind(char::is_whitespace)
                .filter(|space| *space > limit / 2)
                .unwrap_or(limit),
        };
        let (part, tail) = rest.split_at(end);
        parts.push(part.trim_end());
        rest = tail.trim_start();
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_is_cut_at_spaces_and_loses_nothing() {
        let text = "Stromvertrag über 1.234,50 € ".repeat(500);
        let parts = split(&text);
        assert!(parts.len() > 5);
        assert!(parts.iter().all(|part| part.chars().count() <= PART_CHARS));
        assert_eq!(parts.join(" "), text.trim());
    }

    #[test]
    fn a_text_without_a_space_still_ends() {
        let text = "ä".repeat(PART_CHARS * 2 + 1);
        let parts = split(&text);
        assert_eq!(parts.len(), 3);
        assert_eq!(parts.concat(), text);
        assert!(split(" \n ").is_empty());
    }
}
