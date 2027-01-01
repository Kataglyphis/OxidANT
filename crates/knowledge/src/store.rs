//! The SQLite file: its tables, who opens it, and which of them holds a text.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{params, Connection, OpenFlags, Transaction, TransactionBehavior};

use crate::kinds::State;
use crate::{meaning, title, Knowledge, KnowledgeError};

pub const INDEX_FILE: &str = "index.sqlite";
const JOB_FILE: &str = "job.lock";
/// "KNOW": tells our file from any other SQLite database.
const APPLICATION_ID: i32 = 0x4b4e_4f57;
const SCHEMA_VERSION: i32 = 3;
/// Another connection's short write is waited for, never reported.
const BUSY_WAIT: Duration = Duration::from_secs(5);
/// SQLite itself asks only every 100 ms after a while, and would miss the short time between two turns of an erasing.
const ASK_AGAIN: Duration = Duration::from_millis(5);
/// A longer document belongs to the library, where it cannot push a letter out of an answer.
pub(crate) const PAPER_PAGES: usize = 40;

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
    if is_new {
        // Only an empty file takes it. Free pages can then go back to the disk without writing the whole index anew.
        db.pragma_update(None, "auto_vacuum", "INCREMENTAL")?;
    }
    db.pragma_update(None, "journal_mode", "WAL")?;
    db.pragma_update(None, "synchronous", "NORMAL")?;
    db.pragma_update(None, "foreign_keys", true)?;
    db.pragma_update(None, "secure_delete", true)?;
    db.pragma_update(None, "temp_store", "MEMORY")?;
    if version != SCHEMA_VERSION {
        // No layout takes anything away: what was read stays read, and points stay where they are.
        let tx = db.transaction()?;
        // Another program may have done it since the version was read.
        let now: i32 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if now == 0 {
            tx.execute_batch(SCHEMA)?;
            tx.pragma_update(None, "application_id", APPLICATION_ID)?;
        }
        if now < 2 {
            tx.execute_batch(FILES_OF_A_TEXT)?;
            tx.execute_batch(meaning::SCHEMA)?;
        }
        if now < 3 {
            tx.execute_batch(title::SCHEMA)?;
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

pub(crate) fn shelf_of(tx: &Transaction<'_>, content: i64) -> Result<String, KnowledgeError> {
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
        "DELETE FROM meaning_title WHERE content_id = ?1",
        "DELETE FROM content WHERE id = ?1",
    ] {
        tx.prepare_cached(sql)?.execute([content])?;
    }
    Ok(true)
}

impl Knowledge {
    pub(crate) fn index_file(&self) -> PathBuf {
        self.dir.join(INDEX_FILE)
    }

    /// The right to work in the index, held until the file is dropped; the operating system frees it after a crash.
    pub(crate) fn job(&self) -> Result<File, KnowledgeError> {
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
}
