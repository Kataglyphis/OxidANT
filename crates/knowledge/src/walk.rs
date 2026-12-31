//! *Look*: every name, size and date of a source, and what changed since the last time. No file is opened.

use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{sync_channel, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, OptionalExtension, Transaction};

use crate::files::{EntryKind, Files};
use crate::kinds::{self, Kind, State};
use crate::patience::{join as wait_for, spawn, unless, LOOK_AGAIN};
use crate::sources::{self, Source};
use crate::{Control, Knowledge, KnowledgeError};

/// Folders are listed side by side: over a network each one waits for the answer, not for the disk.
const LISTERS: usize = 8;
const FILES_PER_COMMIT: usize = 1_000;
/// More than one file in five missing looks like half a share, not like tidying up.
const MISSING_SHARE: u64 = 5;
const SHOWN_FOLDERS: usize = 20;

/// What to do when a walk misses many files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Missing {
    /// Keep them and say so in [`LookReport::held`].
    #[default]
    Ask,
    /// The user confirmed: they were deleted.
    Forget,
}

/// Why files the walk did not see are kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    /// The folder is empty or cannot be listed: a share that is not connected looks the same.
    NothingFound,
    ManyMissing {
        missing: u64,
        known: u64,
    },
    /// The walk was stopped, so it says nothing about the rest.
    Stopped,
}

/// One walk. `new`, `changed`, `moved` and `missing` compare it with the walk before.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LookReport {
    pub files: u64,
    pub folders: u64,
    pub new: u64,
    pub changed: u64,
    /// Found again under another name or in another folder: nothing has to be read.
    pub moved: u64,
    pub missing: u64,
    /// Links, junctions and devices, never followed.
    pub not_followed: u64,
    /// Names that are no Unicode, which no answer could show.
    pub bad_names: u64,
    /// The first folders that could not be listed, with the reason; the files below them stay as they were.
    pub unreadable: Vec<String>,
    pub unreadable_count: u64,
    pub held: Option<Held>,
    /// Folders with so many documents that they should stand apart.
    pub crowded: Vec<String>,
}

struct Seen {
    path: String,
    size: u64,
    mtime_ns: i64,
}

#[derive(Default)]
struct Folder {
    files: Vec<Seen>,
    not_followed: u64,
    bad_names: u64,
}

struct Listing {
    folder: String,
    result: io::Result<Folder>,
}

#[derive(Default)]
struct Pending {
    folders: Vec<String>,
    busy: usize,
    stopped: bool,
}

/// The folders still to list; it is done when none waits and nobody can find more.
#[derive(Default)]
struct Queue {
    pending: Mutex<Pending>,
    changed: Condvar,
}

impl Queue {
    fn lock(&self) -> std::sync::MutexGuard<'_, Pending> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn next(&self) -> Option<String> {
        let mut pending = self.lock();
        loop {
            if pending.stopped {
                return None;
            }
            if let Some(folder) = pending.folders.pop() {
                pending.busy += 1;
                return Some(folder);
            }
            if pending.busy == 0 {
                return None;
            }
            pending = self
                .changed
                .wait(pending)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn done(&self, found: Vec<String>) {
        let mut pending = self.lock();
        pending.folders.extend(found);
        pending.busy -= 1;
        self.changed.notify_all();
    }

    fn stop(&self) {
        self.lock().stopped = true;
        self.changed.notify_all();
    }
}

/// Ends the walk with the thread that holds it: the listers would go on for nobody, or wait for ever for the folders
/// that one of them, which fell over, may find.
struct EndsWalk<'a>(&'a Queue);

impl Drop for EndsWalk<'_> {
    fn drop(&mut self) {
        self.0.stop();
    }
}

fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_string()
    } else {
        format!("{folder}/{name}")
    }
}

/// Lists one folder and returns its subfolders beside its files.
fn list(files: &dyn Files, source: &Source, folder: &str) -> io::Result<(Folder, Vec<String>)> {
    let mut path = PathBuf::from(&source.root);
    path.extend(folder.split('/').filter(|part| !part.is_empty()));
    let (mut found, mut below) = (Folder::default(), Vec::new());
    for entry in files.list(&path)? {
        if entry.kind == EntryKind::Special {
            found.not_followed += 1;
            continue;
        }
        let Ok(name) = entry.name.into_string() else {
            found.bad_names += 1;
            continue;
        };
        let path = join(folder, &name);
        let is_folder = entry.kind == EntryKind::Folder;
        let left_out = if is_folder {
            kinds::is_left_out_folder(&name)
        } else {
            kinds::is_left_out_file(&name)
        };
        if left_out || sources::in_any(&path, &source.skip) {
            continue;
        }
        if is_folder {
            below.push(path);
        } else {
            found.files.push(Seen {
                path,
                size: entry.size,
                mtime_ns: entry.mtime_ns,
            });
        }
    }
    Ok((found, below))
}

fn list_all(files: &dyn Files, source: &Source, queue: &Queue, out: &SyncSender<Listing>) {
    let _fallen = EndsWalk(queue);
    while let Some(folder) = queue.next() {
        let (result, below) = match list(files, source, &folder) {
            Ok((found, below)) => (Ok(found), below),
            Err(e) => (Err(e), Vec::new()),
        };
        queue.done(below);
        if out.send(Listing { folder, result }).is_err() {
            return;
        }
    }
}

/// The deepest folders that hold more than `limit` of `documents` with everything below them.
fn crowded_folders<'a>(documents: impl Iterator<Item = &'a str>, limit: usize) -> Vec<String> {
    let mut held: HashMap<&str, usize> = HashMap::new();
    for path in documents {
        let mut folder = path;
        while let Some((parent, _)) = folder.rsplit_once('/') {
            *held.entry(parent).or_default() += 1;
            folder = parent;
        }
        *held.entry("").or_default() += 1;
    }
    let crowded: Vec<&str> = held
        .into_iter()
        .filter_map(|(folder, count)| (count > limit).then_some(folder))
        .collect();
    let holds_another = |folder: &str| {
        crowded
            .iter()
            .any(|other| *other != folder && sources::lies_in(other, folder))
    };
    let mut deepest: Vec<String> = crowded
        .iter()
        .filter(|folder| !holds_another(folder))
        .map(|folder| (*folder).to_string())
        .collect();
    deepest.sort();
    deepest
}

/// One walk's writer: it holds what the walk compares with.
struct Recorder<'a> {
    knowledge: &'a Knowledge,
    source: Source,
    round: i64,
    unreadable: Vec<String>,
    report: LookReport,
}

struct Known {
    id: i64,
    size: u64,
    mtime_ns: i64,
    state: State,
    content: Option<i64>,
    content_state: Option<State>,
}

impl Recorder<'_> {
    fn batch(&mut self, control: &Control, listings: &[Listing]) -> Result<(), KnowledgeError> {
        let mut found = Vec::new();
        for listing in listings {
            let folder = match &listing.result {
                Ok(folder) => folder,
                Err(e) => {
                    self.report.unreadable_count += 1;
                    if self.report.unreadable.len() < SHOWN_FOLDERS {
                        self.report
                            .unreadable
                            .push(format!("{}: {e}", listing.folder));
                    }
                    self.unreadable.push(listing.folder.clone());
                    continue;
                }
            };
            self.report.folders += 1;
            self.report.files += folder.files.len() as u64;
            self.report.not_followed += folder.not_followed;
            self.report.bad_names += folder.bad_names;
            found.extend(&folder.files);
        }
        // One folder may hold very many.
        for files in found.chunks(FILES_PER_COMMIT) {
            let mut db = self.knowledge.batch_writer();
            let tx = db.transaction()?;
            self.check_unchanged(&tx)?;
            for seen in files {
                self.record(&tx, seen)?;
            }
            tx.commit()?;
            drop(db);
            control.add_seen(files.len() as u64);
            let is_stopped = || control.is_stopped();
            self.knowledge.move_side_file_after_a_batch(is_stopped)?;
            if is_stopped() {
                break;
            }
        }
        Ok(())
    }

    /// A walk over old settings would bring a folder back that was skipped a moment ago.
    fn check_unchanged(&self, tx: &Transaction<'_>) -> Result<(), KnowledgeError> {
        match sources::one(tx, self.source.id) {
            Ok(now) if now.revision == self.source.revision => Ok(()),
            Ok(_) | Err(KnowledgeError::NoSuchSource(_)) => Err(KnowledgeError::SourceChanged),
            Err(e) => Err(e),
        }
    }

    fn known(&self, tx: &Transaction<'_>, path: &str) -> Result<Option<Known>, KnowledgeError> {
        Ok(tx
            .prepare_cached(
                "SELECT f.id, f.size, f.mtime_ns, f.state, f.content_id, c.state
                 FROM file f LEFT JOIN content c ON c.id = f.content_id
                 WHERE f.source_id = ?1 AND f.path = ?2",
            )?
            .query_row(params![self.source.id, path], |row| {
                Ok(Known {
                    id: row.get(0)?,
                    size: row.get(1)?,
                    mtime_ns: row.get(2)?,
                    state: row.get(3)?,
                    content: row.get(4)?,
                    content_state: row.get(5)?,
                })
            })
            .optional()?)
    }

    fn record(&mut self, tx: &Transaction<'_>, seen: &Seen) -> Result<(), KnowledgeError> {
        let (folder, name) = seen.path.rsplit_once('/').unwrap_or(("", &seen.path));
        let limit = self.knowledge.limits.max_file_bytes;
        let first = kinds::state_before_reading(name, seen.size, limit);
        // Written anew at every walk: an older version may not have known what this file is.
        let kind = kinds::kind_of(name).0;
        let Some(known) = self.known(tx, &seen.path)? else {
            self.report.new += 1;
            return self.insert(tx, seen, (folder, name), first);
        };
        if (known.size, known.mtime_ns) == (seen.size, seen.mtime_ns) {
            let state = match known.state {
                // Back after a walk that missed it, or taken in again: its text may still be here.
                State::Missing | State::Gone => known.content_state.unwrap_or(first),
                // Name and size alone gave this state, and a new version may read more.
                State::Later | State::Unsupported | State::TooLarge => first,
                state => state,
            };
            tx.prepare_cached("UPDATE file SET round = ?2, state = ?3, kind = ?4 WHERE id = ?1")?
                .execute(params![known.id, self.round, state, kind])?;
            return Ok(());
        }
        self.report.changed += 1;
        tx.prepare_cached("UPDATE content SET due = 1 WHERE id = ?1")?
            .execute([known.content])?;
        tx.prepare_cached(
            "UPDATE file SET size = ?2, mtime_ns = ?3, state = ?4, detail = '', attempts = 0, content_id = NULL,
                round = ?5, kind = ?6 WHERE id = ?1",
        )?
        .execute(params![known.id, seen.size, seen.mtime_ns, first, self.round, kind])?;
        Ok(())
    }

    fn insert(
        &self,
        tx: &Transaction<'_>,
        seen: &Seen,
        (folder, name): (&str, &str),
        state: State,
    ) -> Result<(), KnowledgeError> {
        let kind = kinds::kind_of(name).0;
        tx.prepare_cached(
            "INSERT INTO file(source_id, path, size, mtime_ns, kind, state, apart, round)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )?
        .execute(params![
            self.source.id,
            seen.path,
            seen.size,
            seen.mtime_ns,
            kind,
            state,
            sources::in_any(&seen.path, &self.source.apart),
            self.round
        ])?;
        let id = tx.last_insert_rowid();
        tx.prepare_cached("INSERT INTO file_name(rowid, name, folder) VALUES (?1, ?2, ?3)")?
            .execute(params![id, name, folder])?;
        tx.prepare_cached("INSERT INTO fresh VALUES (?1, ?2, ?3, ?4)")?
            .execute(params![id, seen.size, seen.mtime_ns, kind])?;
        Ok(())
    }

    /// Files this walk did not see become *missing*, unless there is a doubt or they only moved.
    fn finish(&mut self, stopped: bool, missing: Missing) -> Result<(), KnowledgeError> {
        let knowledge = self.knowledge;
        if stopped {
            self.report.held = Some(Held::Stopped);
        } else {
            {
                let mut db = knowledge.batch_writer();
                let tx = db.transaction()?;
                self.check_unchanged(&tx)?;
                self.find_moved(&tx)?;
                self.judge_missing(&tx, missing)?;
                tx.commit()?;
            }
            while self.report.held.is_none() && self.mark_missing()? {}
        }
        let mut db = knowledge.batch_writer();
        let tx = db.transaction()?;
        self.check_unchanged(&tx)?;
        if !stopped {
            self.report.crowded = self.crowded(&tx)?;
            tx.execute(
                "UPDATE source SET looked_at = ?2, crowded = ?3 WHERE id = ?1",
                params![
                    self.source.id,
                    now(),
                    sources::json_of(&self.report.crowded)
                ],
            )?;
        }
        let note = self.report.held.as_ref().map(note_of).unwrap_or_default();
        tx.execute(
            "UPDATE source SET note = ?2 WHERE id = ?1",
            params![self.source.id, note],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Pairs a file that vanished with a new one of the same size, date and kind, if there is exactly one of each.
    fn find_moved(&mut self, tx: &Transaction<'_>) -> Result<(), KnowledgeError> {
        let vanished: Vec<(i64, String, u64, i64, Kind)> = {
            let mut rows = tx.prepare(
                "SELECT id, path, size, mtime_ns, kind FROM file
                 WHERE source_id = ?1 AND round < ?2 AND state NOT IN ('missing', 'gone')",
            )?;
            let found = rows.query_map(params![self.source.id, self.round], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            })?;
            found.collect::<Result<_, _>>()?
        };
        for (id, path, size, mtime_ns, kind) in vanished {
            // Nothing is known about a folder that did not open, so its files did not vanish.
            if !sources::in_any(&path, &self.unreadable) {
                tx.prepare_cached("INSERT INTO vanished VALUES (?1, ?2, ?3, ?4)")?
                    .execute(params![id, size, mtime_ns, kind])?;
            }
        }
        let moved: Vec<(i64, i64)> = {
            let mut rows = tx.prepare(
                "SELECT v.id, f.id FROM vanished v JOIN fresh f USING (size, mtime_ns, kind)
                 WHERE size > 0 GROUP BY size, mtime_ns, kind HAVING count(*) = 1",
            )?;
            let found = rows.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            found.collect::<Result<_, _>>()?
        };
        for (old, new) in &moved {
            self.rename(tx, *old, *new)?;
        }
        self.report.moved = moved.len() as u64;
        self.report.new -= self.report.moved;
        Ok(())
    }

    /// Gives the old row the new row's place, so number, text and every mark stay with the file.
    fn rename(&self, tx: &Transaction<'_>, old: i64, new: i64) -> Result<(), KnowledgeError> {
        let (path, apart): (String, bool) = tx
            .prepare_cached("SELECT path, apart FROM file WHERE id = ?1")?
            .query_row([new], |row| Ok((row.get(0)?, row.get(1)?)))?;
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", &path));
        for sql in [
            "DELETE FROM file WHERE id = ?1",
            "DELETE FROM file_name WHERE rowid = ?1",
        ] {
            tx.prepare_cached(sql)?.execute([new])?;
        }
        tx.prepare_cached("DELETE FROM vanished WHERE id = ?1")?
            .execute([old])?;
        tx.prepare_cached("UPDATE file SET path = ?2, apart = ?3, round = ?4 WHERE id = ?1")?
            .execute(params![old, path, apart, self.round])?;
        tx.prepare_cached("UPDATE file_name SET name = ?2, folder = ?3 WHERE rowid = ?1")?
            .execute(params![old, name, folder])?;
        tx.prepare_cached(
            "UPDATE content SET due = 1 WHERE id = (SELECT content_id FROM file WHERE id = ?1)",
        )?
        .execute([old])?;
        Ok(())
    }

    fn judge_missing(
        &mut self,
        tx: &Transaction<'_>,
        order: Missing,
    ) -> Result<(), KnowledgeError> {
        let missing: u64 = tx.query_row("SELECT count(*) FROM vanished", [], |row| row.get(0))?;
        let known = self.report.files + missing;
        self.report.held = if missing == 0 || order == Missing::Forget {
            None
        } else if self.report.files == 0 {
            Some(Held::NothingFound)
        } else if missing > self.knowledge.limits.missing_unasked && missing * MISSING_SHARE > known
        {
            Some(Held::ManyMissing { missing, known })
        } else {
            None
        };
        self.report.missing = missing;
        Ok(())
    }

    /// Marks the next of the files that vanished; returns whether there were any.
    fn mark_missing(&self) -> Result<bool, KnowledgeError> {
        let mut db = self.knowledge.batch_writer();
        let tx = db.transaction()?;
        self.check_unchanged(&tx)?;
        let last: Option<i64> = tx.query_row(
            "SELECT max(id) FROM (SELECT id FROM vanished ORDER BY id LIMIT ?1)",
            [FILES_PER_COMMIT],
            |row| row.get(0),
        )?;
        // Without a text there is nothing that could move, so the row can go at once.
        tx.execute(
            "UPDATE file SET state = CASE WHEN content_id IS NULL THEN 'gone' ELSE 'missing' END
             WHERE id IN (SELECT id FROM vanished WHERE id <= ?1)",
            [last],
        )?;
        tx.execute("DELETE FROM vanished WHERE id <= ?1", [last])?;
        tx.commit()?;
        Ok(last.is_some())
    }

    fn crowded(&self, tx: &Transaction<'_>) -> Result<Vec<String>, KnowledgeError> {
        let mut rows = tx.prepare(
            "SELECT path, kind FROM file WHERE source_id = ?1 AND apart = 0 AND state NOT IN ('missing', 'gone')",
        )?;
        let found = rows.query_map([self.source.id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Kind>(1)?))
        })?;
        let files: Vec<(String, Kind)> = found.collect::<Result<_, _>>()?;
        let documents = files
            .iter()
            .filter(|(_, kind)| kind.is_document())
            .map(|(path, _)| path.as_str());
        Ok(crowded_folders(
            documents,
            self.knowledge.limits.crowded_folder,
        ))
    }
}

fn note_of(held: &Held) -> String {
    match held {
        Held::NothingFound => "nothing_found".into(),
        Held::ManyMissing { missing, known } => format!("many_missing {missing} {known}"),
        Held::Stopped => "stopped".into(),
    }
}

/// The doubt [`note_of`] wrote; an empty note is none.
pub(crate) fn held_from(note: &str) -> Option<Held> {
    let mut words = note.split(' ');
    let what = words.next();
    let mut numbers = words.map_while(|word| word.parse().ok());
    match what {
        Some("nothing_found") => Some(Held::NothingFound),
        Some("many_missing") => Some(Held::ManyMissing {
            missing: numbers.next()?,
            known: numbers.next()?,
        }),
        Some("stopped") => Some(Held::Stopped),
        _ => None,
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
        })
}

impl Knowledge {
    /// Walks one source and brings the list of its files up to date. Opens no file, and leaves what it found to be gone to
    /// [`Self::settle`].
    pub fn look(
        &self,
        id: u32,
        missing: Missing,
        control: &Control,
    ) -> Result<LookReport, KnowledgeError> {
        let _job = self.job()?;
        let mut recorder = self.start_round(id)?;
        let (files, root) = (self.files.clone(), PathBuf::from(&recorder.source.root));
        let is_there = unless(|| control.is_stopped(), move || files.list(&root).map(drop))?;
        // An unreachable root is no empty source: nothing is compared and nothing is noted.
        if let Some(is_there) = is_there {
            let root = &recorder.source.root;
            is_there.map_err(|e| KnowledgeError::SourceMissing(format!("{root} ({e})")))?;
            self.walk(&mut recorder, control)?;
        }
        recorder.finish(control.is_stopped(), missing)?;
        Ok(recorder.report)
    }

    /// Lists every folder and records what stands in it. After a stop no lister is waited for: on a share that sleeps one
    /// may hang for minutes.
    fn walk(&self, recorder: &mut Recorder<'_>, control: &Control) -> Result<(), KnowledgeError> {
        let source = Arc::new(recorder.source.clone());
        let queue = Arc::new(Queue::default());
        queue.lock().folders.push(String::new());
        let _end = EndsWalk(&queue);
        let (out, listings) = sync_channel::<Listing>(LISTERS * 4);
        let listers = (0..LISTERS).map(|_| {
            let (files, source) = (self.files.clone(), source.clone());
            let (queue, out) = (queue.clone(), out.clone());
            spawn("knowledge-list", move || {
                list_all(&*files, &source, &queue, &out);
            })
        });
        let listers: Vec<_> = listers.collect::<Result<_, _>>()?;
        drop(out);
        let (mut batch, mut files) = (Vec::new(), 0);
        while !control.is_stopped() {
            let listing = match listings.recv_timeout(LOOK_AGAIN) {
                Ok(listing) => listing,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    listers.into_iter().for_each(wait_for);
                    break;
                }
            };
            files += listing
                .result
                .as_ref()
                .map_or(0, |folder| folder.files.len());
            batch.push(listing);
            if files >= FILES_PER_COMMIT || batch.len() >= FILES_PER_COMMIT {
                recorder.batch(control, &batch)?;
                (batch, files) = (Vec::new(), 0);
            }
        }
        recorder.batch(control, &batch)
    }

    fn start_round(&self, id: u32) -> Result<Recorder<'_>, KnowledgeError> {
        let db = self.batch_writer();
        let source = sources::one(&db, id)?;
        db.execute_batch(
            "DROP TABLE IF EXISTS temp.fresh; DROP TABLE IF EXISTS temp.vanished;
             CREATE TEMP TABLE fresh(id INTEGER, size INTEGER, mtime_ns INTEGER, kind TEXT);
             CREATE TEMP TABLE vanished(id INTEGER PRIMARY KEY, size INTEGER, mtime_ns INTEGER, kind TEXT);",
        )?;
        db.execute("UPDATE source SET round = round + 1 WHERE id = ?1", [id])?;
        let round = db.query_row("SELECT round FROM source WHERE id = ?1", [id], |row| {
            row.get(0)
        })?;
        Ok(Recorder {
            knowledge: self,
            source,
            round,
            unreadable: Vec::new(),
            report: LookReport::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_deepest_crowded_folder_is_proposed() {
        let many = |folder: &str, count: usize| {
            (0..count)
                .map(|i| format!("{folder}/{i}.docx"))
                .collect::<Vec<_>>()
        };
        let files = [
            many("akten/massen", 12),
            many("akten", 3),
            many("briefe", 5),
        ]
        .concat();
        let crowded = |limit| crowded_folders(files.iter().map(String::as_str), limit);
        assert_eq!(crowded(10), ["akten/massen"]);
        assert_eq!(crowded(4), ["akten/massen", "briefe"]);
        assert_eq!(crowded(19), [""]);
        assert!(crowded(20).is_empty());
        // Split over many small folders, only the folder above them holds them all.
        let spread: Vec<String> = (0..12).map(|i| format!("kunden/{i}/a.docx")).collect();
        assert_eq!(
            crowded_folders(spread.iter().map(String::as_str), 10),
            ["kunden"]
        );
    }

    #[test]
    fn every_doubt_has_its_note() {
        assert_eq!(note_of(&Held::NothingFound), "nothing_found");
        let many = Held::ManyMissing {
            missing: 3,
            known: 9,
        };
        assert_eq!(note_of(&many), "many_missing 3 9");
        assert_eq!(note_of(&Held::Stopped), "stopped");
    }
}
