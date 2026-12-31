//! The folders the user named, what is known about each, and one file by its number.

use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension, Row, Transaction};

use crate::kinds::{may_open, Kind, State};
use crate::read::DENIED;
use crate::walk::{held_from, Held};
use crate::{place, Control, Knowledge, KnowledgeError};

/// A folder to take in, or with an `id` the new settings of one.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NewSource {
    pub id: Option<u32>,
    /// Shown under an answer; empty takes the folder's own name.
    pub name: String,
    pub root: String,
    /// Folders below the root nobody shall find anything from; they count at once, without a walk.
    pub skip: Vec<String>,
    /// Folders below the root whose files are searched with the library, not with the papers.
    pub apart: Vec<String>,
    /// The user saw the count and wants it read.
    pub approved: bool,
}

impl From<Source> for NewSource {
    fn from(source: Source) -> Self {
        Self {
            id: Some(source.id),
            name: source.name,
            root: source.root,
            skip: source.skip,
            apart: source.apart,
            approved: source.approved,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub id: u32,
    pub name: String,
    pub root: String,
    pub skip: Vec<String>,
    pub apart: Vec<String>,
    pub approved: bool,
    /// Seconds since 1970 of the last whole walk.
    pub looked_at: Option<i64>,
    /// Folders the last walk proposes to set apart, each with more documents than an answer could tell apart.
    pub crowded: Vec<String>,
    /// Why the last walk kept files it did not see.
    pub held: Option<Held>,
    pub(crate) revision: i64,
}

/// How many files of one kind are in one state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateCount {
    pub kind: Kind,
    pub state: State,
    pub files: u64,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceStatus {
    pub source: Source,
    pub counts: Vec<StateCount>,
}

/// One file behind an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRef {
    pub id: u32,
    pub source: String,
    /// Relative to the source, with forward slashes.
    pub path: String,
    pub full_path: PathBuf,
    pub kind: Kind,
    pub state: State,
    pub size: u64,
    pub mtime_ns: i64,
    /// False for programs, web pages and macro files: the app shows their folder instead.
    pub may_open: bool,
}

#[cfg(test)]
impl FileRef {
    /// A read file of which only the path matters.
    pub(crate) fn named(path: &str) -> Self {
        Self {
            id: 1,
            source: "NAS".into(),
            path: path.into(),
            full_path: path.into(),
            kind: Kind::Text,
            state: State::Read,
            size: 1,
            mtime_ns: 0,
            may_open: true,
        }
    }
}

/// Whether `path` lies in `folder` or is it; the empty folder is the whole source.
pub(crate) fn lies_in(path: &str, folder: &str) -> bool {
    let (path, folder) = (same_case(path), same_case(folder));
    folder.is_empty()
        || path
            .strip_prefix(folder.as_str())
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

pub(crate) fn in_any(path: &str, folders: &[String]) -> bool {
    folders.iter().any(|folder| lies_in(path, folder))
}

// Windows does not tell Privat from privat, and a skipped folder must not leak over its spelling.
fn same_case(path: &str) -> String {
    if cfg!(windows) {
        path.to_lowercase()
    } else {
        path.to_string()
    }
}

fn tidy(folders: &[String]) -> Vec<String> {
    let mut tidy: Vec<String> = folders
        .iter()
        .map(|folder| folder.replace('\\', "/").trim_matches('/').to_string())
        .collect();
    tidy.sort();
    tidy.dedup();
    tidy
}

fn list_of(json: &str) -> Vec<String> {
    serde_json::from_str(json).unwrap_or_default()
}

pub(crate) fn json_of(list: &[String]) -> String {
    serde_json::Value::from(list.to_vec()).to_string()
}

const SOURCE_COLUMNS: &str =
    "id, name, root, skip, apart, approved, looked_at, crowded, note, revision";

fn source_from(row: &Row<'_>) -> rusqlite::Result<Source> {
    Ok(Source {
        id: row.get(0)?,
        name: row.get(1)?,
        root: row.get(2)?,
        skip: list_of(&row.get::<_, String>(3)?),
        apart: list_of(&row.get::<_, String>(4)?),
        approved: row.get(5)?,
        looked_at: row.get(6)?,
        crowded: list_of(&row.get::<_, String>(7)?),
        held: held_from(&row.get::<_, String>(8)?),
        revision: row.get(9)?,
    })
}

pub(crate) fn all(db: &Connection) -> Result<Vec<Source>, KnowledgeError> {
    let mut rows = db.prepare_cached(&format!(
        "SELECT {SOURCE_COLUMNS} FROM source WHERE removed = 0 ORDER BY id"
    ))?;
    let sources = rows.query_map([], source_from)?;
    Ok(sources.collect::<Result<_, _>>()?)
}

pub(crate) fn one(db: &Connection, id: u32) -> Result<Source, KnowledgeError> {
    db.prepare_cached(&format!(
        "SELECT {SOURCE_COLUMNS} FROM source WHERE id = ?1 AND removed = 0"
    ))?
    .query_row([id], source_from)
    .optional()?
    .ok_or(KnowledgeError::NoSuchSource(id))
}

/// Writes `new` over its old settings, or as a new source.
fn store(tx: &Transaction<'_>, new: &NewSource, known: &[Source]) -> Result<u32, KnowledgeError> {
    let (skip, apart) = (json_of(&new.skip), json_of(&new.apart));
    let Some(old) = known.iter().find(|source| Some(source.id) == new.id) else {
        tx.execute(
            "INSERT INTO source(name, kind, root, skip, apart, approved) VALUES (?1, 'folder', ?2, ?3, ?4, ?5)",
            params![new.name, new.root, skip, apart, new.approved],
        )?;
        return u32::try_from(tx.last_insert_rowid())
            .map_err(|_| KnowledgeError::Storage("no source number is left".into()));
    };
    tx.execute(
        "UPDATE source SET name = ?2, root = ?3, skip = ?4, apart = ?5, approved = ?6,
            revision = revision + 1 WHERE id = ?1",
        params![old.id, new.name, new.root, skip, apart, new.approved],
    )?;
    if (&old.skip, &old.apart) != (&new.skip, &new.apart) {
        apply_lists(tx, &one(tx, old.id)?)?;
    }
    Ok(old.id)
}

/// Applies changed `skip` and `apart` lists to the files already known; no walk, so it counts while the share is off.
fn apply_lists(tx: &Transaction<'_>, source: &Source) -> Result<(), KnowledgeError> {
    let files: Vec<(i64, String, bool)> = {
        let mut rows = tx
            .prepare("SELECT id, path, apart FROM file WHERE source_id = ?1 AND state <> 'gone'")?;
        let found = rows.query_map([source.id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        found.collect::<Result<_, _>>()?
    };
    for (id, path, was_apart) in files {
        if in_any(&path, &source.skip) {
            tx.prepare_cached("UPDATE file SET state = 'gone' WHERE id = ?1")?
                .execute([id])?;
            continue;
        }
        let apart = in_any(&path, &source.apart);
        if apart != was_apart {
            tx.prepare_cached("UPDATE file SET apart = ?2 WHERE id = ?1")?
                .execute(params![id, apart])?;
            tx.prepare_cached(
                "UPDATE content SET due = 1 WHERE id = (SELECT content_id FROM file WHERE id = ?1)",
            )?
            .execute([id])?;
        }
    }
    Ok(())
}

/// What [`file_from`] reads, with `f` for the file and `s` for its source.
pub(crate) const FILE_COLUMNS: &str =
    "f.id, s.name, f.path, s.root, f.kind, f.state, f.size, f.mtime_ns";
/// Whether a question may still find file `f` of source `s`.
pub(crate) const FINDABLE: &str = "s.removed = 0 AND f.state NOT IN ('missing', 'gone')";

pub(crate) fn file_from(row: &Row<'_>) -> rusqlite::Result<FileRef> {
    let path: String = row.get(2)?;
    let mut full_path = PathBuf::from(row.get::<_, String>(3)?);
    full_path.extend(path.split('/'));
    Ok(FileRef {
        id: row.get(0)?,
        source: row.get(1)?,
        may_open: may_open(path.rsplit('/').next().unwrap_or(&path)),
        path,
        full_path,
        kind: row.get(4)?,
        state: row.get(5)?,
        size: row.get(6)?,
        mtime_ns: row.get(7)?,
    })
}

impl Knowledge {
    /// Like every question about the index this waits for no job: only a change does, for one batch of it, and for an erasing
    /// no longer than a moment.
    pub fn sources(&self) -> Result<Vec<Source>, KnowledgeError> {
        all(&self.reader()?)
    }

    /// Adds a folder or changes one; returns its number. After a change of `skip` or `apart` call [`Self::settle`].
    pub fn put_source(&self, new: &NewSource) -> Result<u32, KnowledgeError> {
        self.put(|_| Ok(new.clone()))
    }

    /// Lets `change` alter the settings of source `id`. Of two changes at the same time both count: the later one gets the
    /// settings the first one left, so `change` may be called again.
    pub fn change_source(
        &self,
        id: u32,
        change: impl Fn(&mut NewSource),
    ) -> Result<(), KnowledgeError> {
        let changed = |known: &[Source]| {
            let source = known.iter().find(|source| source.id == id).cloned();
            let mut source = NewSource::from(source.ok_or(KnowledgeError::NoSuchSource(id))?);
            change(&mut source);
            Ok(source)
        };
        self.put(changed).map(drop)
    }

    /// Stores what `new` makes of the known sources.
    fn put(
        &self,
        new: impl Fn(&[Source]) -> Result<NewSource, KnowledgeError>,
    ) -> Result<u32, KnowledgeError> {
        loop {
            let known = self.sources()?;
            // It may wait for a share, so it holds nobody up. Whoever came first meanwhile makes it worthless.
            let new = self.checked(new(&known)?, &known)?;
            let mut db = self.writer();
            let tx = db.transaction()?;
            if all(&tx)? == known {
                let id = store(&tx, &new, &known)?;
                tx.commit()?;
                return Ok(id);
            }
        }
    }

    /// `new` as the index keeps it, if it may stand beside the `known` sources.
    fn checked(&self, new: NewSource, known: &[Source]) -> Result<NewSource, KnowledgeError> {
        let root = std::path::absolute(&new.root)
            .map_err(|_| KnowledgeError::SourceMissing(new.root.clone()))?;
        let old = known.iter().find(|source| Some(source.id) == new.id);
        if let (None, Some(id)) = (old, new.id) {
            return Err(KnowledgeError::NoSuchSource(id));
        }
        if old.is_none_or(|old| Path::new(&old.root) != root) {
            self.check_root(&root, new.id, known)?;
        }
        let name = match new.name.trim() {
            "" => root.file_name().map_or_else(
                || root.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            ),
            name => name.to_string(),
        };
        if known.iter().any(|s| s.name == name && Some(s.id) != new.id) {
            return Err(KnowledgeError::NameTaken(name));
        }
        // A path that is no Unicode cannot be stored, and would name another folder after the way through the app.
        let root = root
            .to_str()
            .ok_or_else(|| KnowledgeError::SourceMissing(root.display().to_string()))?;
        Ok(NewSource {
            name,
            root: root.into(),
            skip: tidy(&new.skip),
            apart: tidy(&new.apart),
            ..new
        })
    }

    fn check_root(
        &self,
        root: &Path,
        id: Option<u32>,
        known: &[Source],
    ) -> Result<(), KnowledgeError> {
        self.files
            .list(root)
            .map_err(|e| KnowledgeError::SourceMissing(format!("{} ({e})", root.display())))?;
        if place::overlap(&self.dir, root) {
            return Err(KnowledgeError::IndexInsideSource);
        }
        let other = known
            .iter()
            .find(|s| Some(s.id) != id && place::overlap(Path::new(&s.root), root));
        other.map_or(Ok(()), |s| {
            Err(KnowledgeError::SourceOverlaps(s.name.clone()))
        })
    }

    /// Refuses a file that would lie in a source: the program writes to none, and a search would find the file itself.
    pub fn check_outside(&self, file: &Path) -> Result<(), KnowledgeError> {
        let file = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
        let folder = place::real(file.parent().unwrap_or(&file));
        let mut sources = self.sources()?.into_iter();
        let source =
            sources.find(|source| folder.starts_with(place::real(Path::new(&source.root))));
        source.map_or(Ok(()), |source| {
            Err(KnowledgeError::InsideSource(source.name))
        })
    }

    /// Takes a source out: nothing of it is found from now on. [`Self::settle`] then erases it.
    pub fn remove_source(&self, id: u32) -> Result<(), KnowledgeError> {
        let mut db = self.writer();
        let tx = db.transaction()?;
        one(&tx, id)?;
        tx.execute("UPDATE file SET state = 'gone' WHERE source_id = ?1", [id])?;
        tx.execute(
            "UPDATE source SET removed = 1, revision = revision + 1 WHERE id = ?1",
            [id],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Every source with its files by kind and state.
    pub fn status(&self) -> Result<Vec<SourceStatus>, KnowledgeError> {
        let mut db = self.reader()?;
        // One view: a source that is taken out meanwhile keeps its numbers in this answer.
        let db = db.transaction()?;
        let mut rows = db.prepare_cached(
            "SELECT kind, state, count(*), sum(size) FROM file
             WHERE source_id = ?1 AND state NOT IN ('missing', 'gone') GROUP BY state, kind",
        )?;
        all(&db)?
            .into_iter()
            .map(|source| {
                let counts = rows.query_map([source.id], |row| {
                    Ok(StateCount {
                        kind: row.get(0)?,
                        state: row.get(1)?,
                        files: row.get(2)?,
                        bytes: row.get(3)?,
                    })
                })?;
                let counts = counts.collect::<Result<_, _>>()?;
                Ok(SourceStatus { source, counts })
            })
            .collect()
    }

    /// The files a [`Self::read`] with this `control` tries: in the approved sources those that wait, and at the beginning
    /// of a job those the system refused.
    pub fn waiting(&self, control: &Control) -> Result<u64, KnowledgeError> {
        let sql = "SELECT count(*) FROM source s JOIN file f ON f.source_id = s.id AND f.state IN ('waiting', 'error')
            WHERE s.approved = 1 AND s.removed = 0 AND (f.state = 'waiting' OR (?1 AND f.detail = ?2))";
        let refused = params![control.tries_denied(), DENIED];
        Ok(self.reader()?.query_row(sql, refused, |row| row.get(0))?)
    }

    /// The file an answer named, as long as it may still be found.
    pub fn file(&self, id: u32) -> Result<FileRef, KnowledgeError> {
        let sql = format!(
            "SELECT {FILE_COLUMNS} FROM file f JOIN source s ON s.id = f.source_id
             WHERE f.id = ?1 AND {FINDABLE}"
        );
        self.reader()?
            .query_row(&sql, [id], file_from)
            .optional()?
            .ok_or(KnowledgeError::NoSuchFile(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_holds_only_whole_names() {
        assert!(lies_in("a/b/c.pdf", "a/b") && lies_in("a/b", "a/b") && lies_in("a", ""));
        assert!(!lies_in("a/bc/c.pdf", "a/b") && !lies_in("a", "a/b"));
        assert_eq!(lies_in("Privat/x.pdf", "privat"), cfg!(windows));
    }

    #[test]
    fn folder_lists_are_tidied() {
        let given = ["\\b\\c\\", "a/", "a"].map(String::from);
        assert_eq!(tidy(&given), ["a", "b/c"]);
        assert_eq!(list_of(&json_of(&tidy(&given))), ["a", "b/c"]);
    }
}
