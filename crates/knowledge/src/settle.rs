//! *Settle*: erases what was taken out and moves texts whose folders changed. It may take an hour and nobody waits for it,
//! so it works in short turns on a connection of its own, and whoever else wants the index goes first.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use kataglyphis_text::CancelToken;
use rusqlite::hooks::Wal;
use rusqlite::{params, Connection, OptionalExtension, Transaction};

use crate::patience::{unless, LOOK_AGAIN};
use crate::shelf::Shelf;
use crate::store;
use crate::{Busy, Control, Knowledge, KnowledgeError};

/// A turn ends with the first step after this time.
const TURN: Duration = Duration::from_millis(200);
/// Who waits longer than this breaks a turn off, for on a slow disk a single step may take seconds.
const PATIENCE: Duration = Duration::from_millis(100);
/// The index is free for so long between two turns, so another program that asks again and again gets in.
const GAP: Duration = Duration::from_millis(40);
/// Between so many instructions of SQLite a turn looks whether somebody waits.
const LOOK_EVERY: i32 = 100;
/// About 30 ms of work: to erase a word means to rewrite its place in the list of all words.
const PASSAGES_PER_STEP: usize = 4;
const FILES_PER_STEP: usize = 50;
/// Pages of a word list that one step puts together.
const PAGES_PER_STEP: i64 = 64;
/// 128 MB. The first commit after the side file was emptied waits for the disk and holds the index, so it is rare.
const SIDE_FILE_PAGES: i32 = 32_768;
/// So long the end waits for connections that still read.
const SIDE_FILE_WAIT: Duration = Duration::from_secs(5);
/// A missing file's text goes after this many walks at the latest, even while other files still wait.
const MISSING_ROUNDS: i64 = 3;

/// The files of source `s` that nobody may find any more.
const TO_ERASE: &str = "(f.state = 'gone' OR (f.state = 'missing' AND (f.round <= s.round - ?1
    OR NOT EXISTS (SELECT 1 FROM file w WHERE w.source_id = s.id AND w.state = 'waiting'))))";

/// What one `settle` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SettleReport {
    pub files_erased: u64,
    pub texts_erased: u64,
    /// Texts that went from the papers to the library or back.
    pub texts_moved: u64,
    /// False after a stop, and while another connection still reads: then the next `settle` has to go on.
    pub side_file_emptied: bool,
}

/// Everybody an erasing stands aside for.
#[derive(Clone)]
struct Others {
    changes: Busy,
    answers: Busy,
    stop: CancelToken,
}

impl Others {
    fn wait(&self) -> bool {
        self.changes.any() || self.answers.any() || self.stop.is_cancelled()
    }
}

struct Eraser<'a> {
    knowledge: &'a Knowledge,
    db: Connection,
    others: Others,
    /// Whether somebody ended the last turn in the middle of a step.
    broken_off: Arc<AtomicBool>,
    /// How long the side file was after the last turn.
    pages: Arc<AtomicI32>,
    report: SettleReport,
}

impl<'a> Eraser<'a> {
    fn new(knowledge: &'a Knowledge, control: &Control) -> Result<Self, KnowledgeError> {
        let mut db = store::open(&knowledge.index_file())?;
        let others = Others {
            changes: knowledge.changes.clone(),
            answers: knowledge.answers.clone(),
            stop: control.cancel.clone(),
        };
        let (broken_off, pages) = (Arc::<AtomicBool>::default(), Arc::<AtomicI32>::default());
        let (waiting, broken, mut since) = (others.clone(), broken_off.clone(), None);
        #[cfg(test)]
        let slow_disk = knowledge.slow_disk.clone();
        let is_over = move || {
            #[cfg(test)]
            std::thread::sleep(Duration::from_micros(slow_disk.load(Ordering::SeqCst)));
            if !waiting.wait() {
                since = None;
                return false;
            }
            let is_over = since.get_or_insert_with(Instant::now).elapsed() > PATIENCE;
            broken.fetch_or(is_over, Ordering::SeqCst);
            is_over
        };
        db.progress_handler(LOOK_EVERY, Some(is_over))?;
        let length = pages.clone();
        // Without this hook a commit would itself move the pages to their place, and hold the index meanwhile.
        db.wal_hook(Some(move |_: &mut Wal, pages| {
            length.store(pages, Ordering::SeqCst);
            Ok(())
        }))?;
        Ok(Self {
            knowledge,
            db,
            others,
            broken_off,
            pages,
            report: SettleReport::default(),
        })
    }

    fn all(&mut self) -> Result<(), KnowledgeError> {
        while self.turn(mark)? {}
        let sources: Vec<i64> = {
            let mut rows = self.db.prepare("SELECT id FROM source")?;
            let ids = rows.query_map([], |row| row.get(0))?;
            ids.collect::<Result<_, _>>()?
        };
        for source in sources {
            while self.turn(|tx, report| erase_files(tx, source, report))? {}
        }
        while self.turn(settle_text)? {}
        for table in ["paper_text", "library_text", "file_name"] {
            while self.turn(|tx, _| finish_merge(tx, table))? {}
        }
        self.report.side_file_emptied = self.empty_side_file()?;
        while self.report.side_file_emptied && self.turn(unmark)? {}
        Ok(())
    }

    /// Does `step` until it has nothing left, the time is over or somebody waits; returns whether to go on.
    fn turn(
        &mut self,
        step: impl Fn(&Transaction<'_>, &mut SettleReport) -> Result<bool, KnowledgeError>,
    ) -> Result<bool, KnowledgeError> {
        if !self.lets_others_go_first()? {
            return Ok(false);
        }
        self.broken_off.store(false, Ordering::SeqCst);
        match self.steps(step) {
            Ok((report, goes_on)) => {
                self.report = report;
                Ok(goes_on)
            }
            // All of the turn is undone. The next one is faster, for the pages this one waited for are in memory now.
            Err(_) if self.broken_off.load(Ordering::SeqCst) => Ok(true),
            Err(e) => Err(e),
        }
    }

    fn steps(
        &mut self,
        step: impl Fn(&Transaction<'_>, &mut SettleReport) -> Result<bool, KnowledgeError>,
    ) -> Result<(SettleReport, bool), KnowledgeError> {
        let (mut report, mut goes_on) = (self.report, true);
        let tx = self.db.transaction()?;
        let start = Instant::now();
        while goes_on && start.elapsed() < TURN && !self.others.wait() {
            goes_on = step(&tx, &mut report)?;
        }
        tx.commit()?;
        Ok((report, goes_on))
    }

    /// Between two turns; `false` after a stop.
    fn lets_others_go_first(&self) -> Result<bool, KnowledgeError> {
        if self.pages.load(Ordering::SeqCst) >= SIDE_FILE_PAGES {
            self.pages.store(0, Ordering::SeqCst);
            self.moves_side_file(&["PASSIVE"])?;
        }
        loop {
            std::thread::sleep(GAP);
            if self.others.stop.is_cancelled() {
                return Ok(false);
            }
            if !self.others.wait() {
                return Ok(true);
            }
        }
    }

    /// Erased words also stand in SQLite's side file until that is emptied.
    fn empty_side_file(&self) -> Result<bool, KnowledgeError> {
        let start = Instant::now();
        // The first moves the pages while others go on; only the second needs the index for itself, for a moment.
        while !self.moves_side_file(&["PASSIVE", "TRUNCATE"])? {
            if start.elapsed() > SIDE_FILE_WAIT || self.others.stop.is_cancelled() {
                return Ok(false);
            }
            std::thread::sleep(LOOK_AGAIN);
        }
        Ok(true)
    }

    /// Moves the pages of the side file to their place, each `way` in turn; returns whether nobody was in the way of the last.
    fn moves_side_file(&self, ways: &'static [&str]) -> Result<bool, KnowledgeError> {
        let index = self.knowledge.index_file();
        let work = move || -> rusqlite::Result<bool> {
            let db = Connection::open(index)?;
            // It would keep the others waiting while it waits for a reader itself.
            db.busy_timeout(Duration::ZERO)?;
            let mut is_done = false;
            for way in ways {
                let sql = format!("PRAGMA wal_checkpoint({way})");
                is_done = db.query_row(&sql, [], |row| row.get::<_, i64>(0))? == 0;
            }
            Ok(is_done)
        };
        // A slow disk may need seconds for it, and a stop waits for none of them.
        let done = unless(|| self.others.stop.is_cancelled(), work)?;
        Ok(done.transpose()?.unwrap_or(false))
    }
}

/// Lets a removed source stand there until the end, for a start after a crash knows by it that there is more to do.
fn mark(tx: &Transaction<'_>, _: &mut SettleReport) -> Result<bool, KnowledgeError> {
    tx.execute(
        "UPDATE source SET name = '', root = '', skip = '[]', apart = '[]', crowded = '[]', note = ''
         WHERE removed = 1",
        [],
    )?;
    let no_source = "INSERT INTO source(name, kind, root, skip, apart, approved, removed)
        SELECT '', 'folder', '', '[]', '[]', 0, 1 WHERE NOT EXISTS (SELECT 1 FROM source WHERE removed = 1)";
    if is_unsettled(tx)? {
        tx.execute(no_source, [])?;
    }
    Ok(false)
}

fn unmark(tx: &Transaction<'_>, _: &mut SettleReport) -> Result<bool, KnowledgeError> {
    tx.execute(
        "DELETE FROM source WHERE removed = 1 AND NOT EXISTS (SELECT 1 FROM file WHERE source_id = source.id)",
        [],
    )?;
    Ok(false)
}

fn is_unsettled(db: &Connection) -> Result<bool, KnowledgeError> {
    let sql = format!(
        "SELECT EXISTS (SELECT 1 FROM source WHERE removed = 1)
            OR EXISTS (SELECT 1 FROM content WHERE due = 1)
            OR EXISTS (SELECT 1 FROM source s JOIN file f ON f.source_id = s.id AND f.state IN ('gone', 'missing')
                WHERE {TO_ERASE})"
    );
    Ok(db.query_row(&sql, [MISSING_ROUNDS], |row| row.get(0))?)
}

/// Erases a few files nobody may find any more; returns whether there may be others.
fn erase_files(
    tx: &Transaction<'_>,
    source: i64,
    report: &mut SettleReport,
) -> Result<bool, KnowledgeError> {
    let files: Vec<(i64, Option<i64>)> = {
        let mut rows = tx.prepare_cached(&format!(
            "SELECT f.id, f.content_id FROM source s JOIN file f ON f.source_id = s.id
                AND f.state IN ('gone', 'missing') WHERE s.id = ?2 AND {TO_ERASE} LIMIT ?3"
        ))?;
        let found = rows.query_map(params![MISSING_ROUNDS, source, FILES_PER_STEP], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;
        found.collect::<Result<_, _>>()?
    };
    for (file, content) in &files {
        tx.prepare_cached("DELETE FROM file_name WHERE rowid = ?1")?
            .execute([file])?;
        tx.prepare_cached("DELETE FROM file WHERE id = ?1")?
            .execute([file])?;
        tx.prepare_cached("UPDATE content SET due = 1 WHERE id = ?1")?
            .execute([content])?;
    }
    flush(tx, "file_name")?;
    report.files_erased += files.len() as u64;
    Ok(files.len() == FILES_PER_STEP)
}

/// Goes on with one text whose files changed; returns whether there was one. A long text takes many steps.
fn settle_text(tx: &Transaction<'_>, report: &mut SettleReport) -> Result<bool, KnowledgeError> {
    let first = "SELECT id, EXISTS (SELECT 1 FROM file WHERE content_id = content.id) FROM content
        WHERE due = 1 LIMIT 1";
    let first: Option<(i64, bool)> = tx
        .prepare_cached(first)?
        .query_row([], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?;
    let Some((content, is_held)) = first else {
        return Ok(false);
    };
    if is_held {
        report.texts_moved += u64::from(store::settle_shelf(tx, content)?);
    } else {
        report.texts_erased += u64::from(store::erase_part(tx, content, PASSAGES_PER_STEP)?);
    }
    for shelf in Shelf::BOTH {
        flush(tx, shelf.table())?;
    }
    Ok(true)
}

/// Has the word list do now what it would leave to the commit, where no clock sees it.
fn flush(tx: &Transaction<'_>, table: &str) -> Result<(), KnowledgeError> {
    let sql = format!("INSERT INTO {table}({table}) VALUES('flush')");
    tx.prepare_cached(&sql)?.execute([])?;
    Ok(())
}

/// SQLite puts its word lists together bit by bit and keeps the old ones until all is done. Erasing passes those over, so
/// their words would stay in the file. Returns whether there may be more to put together.
fn finish_merge(tx: &Transaction<'_>, table: &str) -> Result<bool, KnowledgeError> {
    let before = tx.total_changes();
    let sql = format!("INSERT INTO {table}({table}, rank) VALUES('merge', ?1)");
    tx.prepare_cached(&sql)?.execute([PAGES_PER_STEP])?;
    // The command itself counts as one change.
    Ok(tx.total_changes() - before > 1)
}

impl Knowledge {
    /// Erases what was taken out and moves texts whose folders changed; may run long after a large removal. Nothing found it
    /// any more before this ran. Changes and answers go first, and a stop leaves the rest to the next call.
    pub fn settle(&self, control: &Control) -> Result<SettleReport, KnowledgeError> {
        let _job = self.job_file()?;
        let mut eraser = Eraser::new(self, control)?;
        eraser.all()?;
        Ok(eraser.report)
    }

    /// Whether there is something for [`Self::settle`] to do, also because an earlier one was cut.
    pub fn is_unsettled(&self) -> Result<bool, KnowledgeError> {
        is_unsettled(&self.reader()?)
    }
}
