//! SQLite's side file, the write-ahead log: every commit goes there first. To move it to its place takes seconds after much
//! work, and a commit that did so would hold the index meanwhile. So no commit does, and the jobs do it beside them.

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use rusqlite::hooks::Wal;
use rusqlite::Connection;

use crate::patience::unless;
use crate::{Knowledge, KnowledgeError};

/// 4 MB. Once so many pages are in their place, SQLite writes from the start of the side file again. On Windows a commit
/// that makes the file longer takes 200 ms instead of 4 while another connection has it open.
const LONG: i32 = 1_000;

/// How many pages the side file had after the last commit of a connection.
#[derive(Debug, Clone, Default)]
pub(crate) struct SideFile(Arc<AtomicI32>);

impl SideFile {
    /// From now on the commits of `db` only count the pages.
    pub(crate) fn follow(&self, db: &mut Connection) -> Result<(), KnowledgeError> {
        let length = self.0.clone();
        db.wal_hook(Some(move |_: &mut Wal, pages| {
            length.store(pages, Ordering::SeqCst);
            Ok(())
        }))?;
        Ok(())
    }

    /// Whether it is time to move its pages; then it counts as short until the next commit.
    pub(crate) fn is_long(&self) -> bool {
        let is_long = self.0.load(Ordering::SeqCst) >= LONG;
        if is_long {
            self.0.store(0, Ordering::SeqCst);
        }
        is_long
    }
}

impl Knowledge {
    /// Moves the pages of the side file to their place, each `way` in turn; returns whether nobody was in the way of the
    /// last. A slow disk may need seconds for it, and `is_over` ends the waiting.
    pub(crate) fn move_side_file(
        &self,
        ways: &'static [&str],
        is_over: impl Fn() -> bool,
    ) -> Result<bool, KnowledgeError> {
        let index = self.index_file();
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
        let done = unless(is_over, work)?;
        Ok(done.transpose()?.unwrap_or(false))
    }

    /// For a job that writes much: between two batches, when it does not hold the index.
    pub(crate) fn move_side_file_after_a_batch(
        &self,
        is_over: impl Fn() -> bool,
    ) -> Result<(), KnowledgeError> {
        if self.side_file.is_long() {
            self.move_side_file(&["PASSIVE"], is_over)?;
        }
        Ok(())
    }
}
