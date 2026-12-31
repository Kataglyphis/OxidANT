//! The SQLite file: its tables, who writes to it, and how a text goes in once however many files hold it.

use std::fs::{File, OpenOptions, TryLockError};
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::sync::{MutexGuard, PoisonError};
use std::time::Duration;

use rusqlite::hooks::Wal;
use rusqlite::{
    params, Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior,
};

use crate::kinds::State;
use crate::{meaning, AtWork, Busy, Knowledge, KnowledgeError};

pub const INDEX_FILE: &str = "index.sqlite";
const JOB_FILE: &str = "job.lock";
/// "KNOW": tells our file from any other SQLite database.
const APPLICATION_ID: i32 = 0x4b4e_4f57;
const SCHEMA_VERSION: i32 = 2;
/// Raised when a reader gets better, so the files it read before are read again.
const READER_VERSION: i64 = 1;
/// Another connection's short write is waited for, never reported.
const BUSY_WAIT: Duration = Duration::from_secs(5);
/// SQLite itself asks only every 100 ms after a while, and would miss the short time between two turns of an erasing.
const ASK_AGAIN: Duration = Duration::from_millis(5);
/// So many pages in the side file are moved to their place, as SQLite does by itself.
const SIDE_FILE_PAGES: i32 = 1_000;
/// The longest piece of text in one row; an answer cuts its excerpts out of these.
pub(crate) const PART_CHARS: usize = 2_400;
/// A longer document belongs to the library, where it cannot push a letter out of an answer.
const PAPER_PAGES: usize = 40;

const SCHEMA: &str = "
CREATE TABLE source(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,                 -- 'folder', the only one
    root TEXT NOT NULL,                 -- may change: the files keep their numbers
    skip TEXT NOT NULL,                 -- JSON list of relative folders nobody finds
    apart TEXT NOT NULL,                -- JSON list of relative folders whose files are no papers
    crowded TEXT NOT NULL DEFAULT '[]', -- what the last walk proposes for `apart`
    approved INTEGER NOT NULL,          -- the user said: read it
    removed INTEGER NOT NULL DEFAULT 0, -- waits for `settle` to erase it
    revision INTEGER NOT NULL DEFAULT 0,-- a job stops when this moves under it
    round INTEGER NOT NULL DEFAULT 0,   -- counts the walks
    looked_at INTEGER,                  -- seconds since 1970, empty before the first whole walk
    note TEXT NOT NULL DEFAULT '');
CREATE UNIQUE INDEX source_name ON source(name) WHERE removed = 0;
CREATE TABLE content(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    sha256 BLOB NOT NULL UNIQUE,
    reader INTEGER NOT NULL,
    state TEXT NOT NULL,
    detail TEXT NOT NULL,
    pages INTEGER NOT NULL,
    shelf TEXT NOT NULL,                -- paper | library: which of the two tables holds its text
    due INTEGER NOT NULL DEFAULT 0);    -- its files changed: `settle` moves or erases it
CREATE INDEX content_due ON content(id) WHERE due = 1;
CREATE TABLE file(
    id INTEGER PRIMARY KEY AUTOINCREMENT, -- never used twice, so an old answer never opens another file
    source_id INTEGER NOT NULL REFERENCES source(id),
    path TEXT NOT NULL,                 -- relative, with forward slashes
    size INTEGER NOT NULL,
    mtime_ns INTEGER NOT NULL,
    kind TEXT NOT NULL,
    state TEXT NOT NULL,
    detail TEXT NOT NULL DEFAULT '',
    apart INTEGER NOT NULL,             -- lies in an `apart` folder
    attempts INTEGER NOT NULL DEFAULT 0,-- how often the reader died on it
    round INTEGER NOT NULL,             -- the last walk that saw it
    content_id INTEGER REFERENCES content(id),
    UNIQUE(source_id, path));
CREATE INDEX file_content ON file(content_id);
CREATE INDEX file_state ON file(source_id, state, kind, size);
CREATE TABLE passage(
    id INTEGER PRIMARY KEY,             -- the rowid in paper_text or library_text
    content_id INTEGER NOT NULL REFERENCES content(id),
    page INTEGER,                       -- empty where the format has no pages
    part INTEGER NOT NULL,
    origin TEXT NOT NULL);              -- text; later ocr, caption, speech
CREATE INDEX passage_content ON passage(content_id, page, part);
CREATE TABLE page_todo(
    content_id INTEGER NOT NULL REFERENCES content(id),
    page INTEGER NOT NULL,
    why TEXT NOT NULL,
    PRIMARY KEY(content_id, page)) WITHOUT ROWID;
CREATE VIRTUAL TABLE paper_text USING fts5(text, tokenize = 'unicode61 remove_diacritics 2');
CREATE VIRTUAL TABLE library_text USING fts5(text, tokenize = 'unicode61 remove_diacritics 2');
CREATE VIRTUAL TABLE file_name USING fts5(name, folder, tokenize = 'unicode61 remove_diacritics 2');
INSERT INTO paper_text(paper_text, rank) VALUES('secure-delete', 1);
INSERT INTO library_text(library_text, rank) VALUES('secure-delete', 1);
INSERT INTO file_name(file_name, rank) VALUES('secure-delete', 1);
";

/// Layout 2: whether a search may show a text is asked for all of them at once, and this index alone answers it.
const FILES_OF_A_TEXT: &str = "DROP INDEX file_content;
    CREATE INDEX file_content ON file(content_id, source_id, state);";

/// The shelf of content `?1`: a paper is short and lies in at least one folder that is not set apart.
const SHELF_OF: &str = "SELECT CASE WHEN c.pages <= ?2 AND EXISTS (
        SELECT 1 FROM file f WHERE f.content_id = c.id AND f.apart = 0 AND f.kind <> 'data'
            AND f.state NOT IN ('missing', 'gone'))
    THEN 'paper' ELSE 'library' END FROM content c WHERE c.id = ?1";

/// One page of text, or a whole document without pages.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Page {
    pub number: Option<u32>,
    pub text: String,
}

/// What a reader found in one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub state: State,
    /// Why it is not simply read.
    pub detail: String,
    pub pages: Vec<Page>,
    /// The document's own page count, 0 where the format has none.
    pub page_count: usize,
    /// Pages whose text only a picture holds, each with the reason.
    pub todo: Vec<(u32, String)>,
}

/// Opens the index at `path`, or creates it in an empty or missing file.
pub fn open(path: &Path) -> Result<Connection, KnowledgeError> {
    let mut db = Connection::open(path)?;
    db.busy_handler(Some(|asked: i32| {
        std::thread::sleep(ASK_AGAIN);
        ASK_AGAIN * asked.unsigned_abs() < BUSY_WAIT
    }))?;
    // A transaction that reads first and then wants to write gets no wait: it fails while another program writes.
    db.set_transaction_behavior(TransactionBehavior::Immediate);
    // One statement sees one state, whatever another program does meanwhile.
    let (id, version, tables): (i32, i32, i64) = db.query_row(
        "SELECT (SELECT application_id FROM pragma_application_id), (SELECT user_version FROM pragma_user_version),
            (SELECT count(*) FROM sqlite_schema)",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    let is_new = tables == 0 && id == 0;
    if !is_new && id != APPLICATION_ID {
        return Err(KnowledgeError::IndexUnusable(
            "another program's database".into(),
        ));
    }
    if !is_new && !(1..=SCHEMA_VERSION).contains(&version) {
        return Err(KnowledgeError::IndexUnusable(format!(
            "its layout is {version}, this version knows {SCHEMA_VERSION}"
        )));
    }
    db.pragma_update(None, "journal_mode", "WAL")?;
    db.pragma_update(None, "synchronous", "NORMAL")?;
    db.pragma_update(None, "foreign_keys", true)?;
    db.pragma_update(None, "secure_delete", true)?;
    db.pragma_update(None, "temp_store", "MEMORY")?;
    if version != SCHEMA_VERSION {
        // Layout 2 changes no table there was: what was read stays read.
        let tx = db.transaction()?;
        // Another program may have done it since the version was read.
        let now: i32 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if now == 0 {
            tx.execute_batch(SCHEMA)?;
            tx.pragma_update(None, "application_id", APPLICATION_ID)?;
        }
        if now != SCHEMA_VERSION {
            tx.execute_batch(FILES_OF_A_TEXT)?;
            tx.execute_batch(meaning::SCHEMA)?;
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        }
        tx.commit()?;
    }
    Ok(db)
}

/// A connection that can only read, for work beside the writer.
pub fn open_reader(path: &Path) -> Result<Connection, KnowledgeError> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(BUSY_WAIT)?;
    Ok(db)
}

/// What [`take_in`] did with a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taken {
    New,
    /// The index had this text; the file is only linked to it.
    Known,
    /// The caller relied on a text that was erased meanwhile: the file has to be read after all.
    TextNeeded,
}

/// Gives file `file` the text with this hash; `reading` may be missing when the index knew the hash.
pub fn take_in(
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
    tx.prepare_cached(
        "INSERT INTO content(sha256, reader, state, detail, pages, shelf) VALUES (?1, ?2, ?3, ?4, ?5, 'library')",
    )?
    .execute(params![
        sha256,
        READER_VERSION,
        reading.state,
        reading.detail,
        reading.page_count.max(pieces.len())
    ])?;
    let content = tx.last_insert_rowid();
    link(tx, file, content)?;
    let shelf = shelf_of(tx, content)?;
    tx.prepare_cached("UPDATE content SET shelf = ?2 WHERE id = ?1")?
        .execute(params![content, shelf])?;
    for (page, part, text) in pieces {
        tx.prepare_cached(
            "INSERT INTO passage(content_id, page, part, origin) VALUES (?1, ?2, ?3, 'text')",
        )?
        .execute(params![content, page, part])?;
        tx.prepare_cached(&format!(
            "INSERT INTO {shelf}_text(rowid, text) VALUES (?1, ?2)"
        ))?
        .execute(params![tx.last_insert_rowid(), text])?;
    }
    for (page, why) in &reading.todo {
        tx.prepare_cached("INSERT OR IGNORE INTO page_todo VALUES (?1, ?2, ?3)")?
            .execute(params![content, page, why])?;
    }
    Ok(Taken::New)
}

/// Every page's text in pieces; pages without a number count on, so each piece of a document has its own place.
fn pieces_of(pages: &[Page]) -> Vec<(Option<u32>, usize, &str)> {
    let (mut pieces, mut unnumbered) = (Vec::new(), 0);
    for page in pages {
        for (part, text) in split(&page.text).into_iter().enumerate() {
            let part = if page.number.is_some() {
                part
            } else {
                unnumbered
            };
            unnumbered += usize::from(page.number.is_none());
            pieces.push((page.number, part, text));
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

fn shelf_of(tx: &Transaction<'_>, content: i64) -> Result<String, KnowledgeError> {
    Ok(tx
        .prepare_cached(SHELF_OF)?
        .query_row(params![content, PAPER_PAGES], |row| row.get(0))?)
}

/// Puts a text into the table its files now ask for, without opening one of them; returns whether it moved.
pub(crate) fn settle_shelf(tx: &Transaction<'_>, content: i64) -> Result<bool, KnowledgeError> {
    let now: String = tx
        .prepare_cached("SELECT shelf FROM content WHERE id = ?1")?
        .query_row([content], |row| row.get(0))?;
    let wanted = shelf_of(tx, content)?;
    tx.prepare_cached("UPDATE content SET shelf = ?2, due = 0 WHERE id = ?1")?
        .execute(params![content, wanted])?;
    if now == wanted {
        return Ok(false);
    }
    tx.prepare_cached(&format!(
        "INSERT INTO {wanted}_text(rowid, text) SELECT rowid, text FROM {now}_text
         WHERE rowid IN (SELECT id FROM passage WHERE content_id = ?1)"
    ))?
    .execute([content])?;
    tx.prepare_cached(&format!(
        "DELETE FROM {now}_text WHERE rowid IN (SELECT id FROM passage WHERE content_id = ?1)"
    ))?
    .execute([content])?;
    Ok(true)
}

/// Erases at most `most` passages of a text no file holds any more; returns whether nothing of it is left.
pub(crate) fn erase_part(
    tx: &Transaction<'_>,
    content: i64,
    most: usize,
) -> Result<bool, KnowledgeError> {
    // The same file may come back in between. It has to be read anew then, for half of its text is gone.
    tx.prepare_cached(
        "UPDATE content SET sha256 = CAST('gone ' || id AS BLOB) WHERE id = ?1 AND length(sha256) = 32",
    )?
    .execute([content])?;
    let shelf: String = tx
        .prepare_cached("SELECT shelf FROM content WHERE id = ?1")?
        .query_row([content], |row| row.get(0))?;
    let mut passages: Vec<i64> = {
        let mut rows =
            tx.prepare_cached("SELECT id FROM passage WHERE content_id = ?1 LIMIT ?2")?;
        let found = rows.query_map(params![content, most], |row| row.get(0))?;
        found.collect::<Result<_, _>>()?
    };
    // The word list collects only rising numbers.
    passages.sort_unstable();
    meaning::erase(tx, &passages)?;
    for passage in &passages {
        tx.prepare_cached(&format!("DELETE FROM {shelf}_text WHERE rowid = ?1"))?
            .execute([passage])?;
        tx.prepare_cached("DELETE FROM passage WHERE id = ?1")?
            .execute([passage])?;
    }
    if passages.len() == most {
        return Ok(false);
    }
    for sql in [
        "DELETE FROM page_todo WHERE content_id = ?1",
        "DELETE FROM content WHERE id = ?1",
    ] {
        tx.prepare_cached(sql)?.execute([content])?;
    }
    Ok(true)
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

/// A job that writes much through the connection for changes.
#[derive(Debug)]
pub(crate) struct Job {
    _turn: File,
    _works: AtWork,
}

/// The connection for changes, and the sign for an erasing that somebody wants the index.
pub(crate) struct Writing<'a> {
    db: MutexGuard<'a, Connection>,
    _change: AtWork,
}

impl Deref for Writing<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.db
    }
}

impl DerefMut for Writing<'_> {
    fn deref_mut(&mut self) -> &mut Connection {
        &mut self.db
    }
}

/// Opens the index for changes. Only the commits of `jobs` empty the side file, as SQLite would have every commit do: a page
/// that adds a folder would wait for all that an erasing wrote, of this program or another.
pub(crate) fn open_writer(path: &Path, jobs: Busy) -> Result<Connection, KnowledgeError> {
    let mut db = open(path)?;
    db.wal_hook(Some(move |side_file: &mut Wal, pages| {
        if pages >= SIDE_FILE_PAGES && jobs.any() {
            // Somebody else may do it right now; the next commit asks again.
            let _ = side_file.checkpoint();
        }
        Ok(())
    }))?;
    Ok(db)
}

impl Knowledge {
    pub(crate) fn index_file(&self) -> PathBuf {
        self.dir.join(INDEX_FILE)
    }

    // A panic in one job leaves a transaction that rolled back, not a broken connection.
    pub(crate) fn writer(&self) -> Writing<'_> {
        let change = self.changes.begin();
        Writing {
            db: self.writer.lock().unwrap_or_else(PoisonError::into_inner),
            _change: change,
        }
    }

    /// The right to look, read or understand, until it is dropped.
    pub(crate) fn job(&self) -> Result<Job, KnowledgeError> {
        Ok(Job {
            _turn: self.job_file()?,
            _works: self.jobs.begin(),
        })
    }

    /// The right to work in the index, held until the file is dropped; the operating system frees it after a crash.
    pub(crate) fn job_file(&self) -> Result<File, KnowledgeError> {
        let failed = |e: std::io::Error| KnowledgeError::Storage(format!("{JOB_FILE}: {e}"));
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.dir.join(JOB_FILE))
            .map_err(failed)?;
        match file.try_lock() {
            Ok(()) => Ok(file),
            Err(TryLockError::WouldBlock) => Err(KnowledgeError::IndexBusy),
            Err(TryLockError::Error(e)) => Err(failed(e)),
        }
    }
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
    fn programs_that_make_the_index_at_the_same_time_see_no_half_of_it() {
        for _ in 0..40 {
            let dir = tempfile::tempdir().unwrap();
            let (path, start) = (dir.path().join("x"), std::sync::Barrier::new(4));
            std::thread::scope(|scope| {
                let program = || {
                    start.wait();
                    open(&path).map(drop)
                };
                let programs = [(); 4].map(|()| scope.spawn(program));
                for program in programs {
                    let opened = program.join().unwrap();
                    let is_fine = matches!(opened, Ok(()) | Err(KnowledgeError::IndexBusy));
                    assert!(is_fine, "{opened:?}");
                }
            });
            assert_eq!(open(&path).map(drop), Ok(()));
        }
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
