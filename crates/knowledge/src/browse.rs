//! What a page shows beside an answer: a source's folders, what is not read and why, and the page a passage stands on.

use std::collections::BTreeMap;

use rusqlite::{params, OptionalExtension};

use crate::kinds::{Kind, Unread};
use crate::shelf::Shelf;
use crate::sources::{file_from, one, FileRef, FILE_COLUMNS, FINDABLE};
use crate::{Knowledge, KnowledgeError};

/// A folder of a source with everything below it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Folder {
    /// Relative to the source, as [`crate::NewSource::skip`] and `apart` take it.
    pub path: String,
    pub files: u64,
    /// Those among them that have, or could have, text.
    pub documents: u64,
    pub bytes: u64,
}

/// Files of one kind that are not, or not wholly, read for one reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnreadCount {
    pub why: Unread,
    pub kind: Kind,
    pub files: u64,
    pub bytes: u64,
}

/// The text the index holds of one page; a stranger may have written it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageText {
    /// Empty where the format has no pages: then the text is the passage with the ones beside it.
    pub page: Option<u32>,
    pub text: String,
}

/// The name of an [`Unread`] for file `f`; every state but these two is a reason by itself.
const WHY: &str =
    "CASE WHEN f.state = 'error' AND f.detail IN ('too_slow', 'denied', 'crashed') THEN f.detail
    WHEN f.state = 'read' THEN 'some_pages' ELSE f.state END";
const IS_UNREAD: &str = "f.state NOT IN ('missing', 'gone') AND (f.state <> 'read'
    OR EXISTS (SELECT 1 FROM page_todo t WHERE t.content_id = f.content_id))";

impl Knowledge {
    /// The folders right below `below` (empty for the source itself) as the last walk saw them, so that a user may
    /// leave some out. A skipped folder is not among them any more: it stands in [`crate::Source::skip`].
    pub fn folders(&self, id: u32, below: &str) -> Result<Vec<Folder>, KnowledgeError> {
        let db = self.reader()?;
        one(&db, id)?;
        let below = below.replace('\\', "/");
        let (from, to) = match below.trim_matches('/') {
            "" => (String::new(), char::MAX.to_string()),
            // '0' is the sign after '/'.
            below => (format!("{below}/"), format!("{below}0")),
        };
        let mut rows = db.prepare(
            "SELECT path, kind, size FROM file
             WHERE source_id = ?1 AND path >= ?2 AND path < ?3 AND state NOT IN ('missing', 'gone')",
        )?;
        let mut rows = rows.query(params![id, from, to])?;
        let mut folders: BTreeMap<String, Folder> = BTreeMap::new();
        while let Some(row) = rows.next()? {
            let path = row.get_ref(0)?.as_str().unwrap_or_default();
            let Some((name, _)) = path[from.len()..].split_once('/') else {
                continue;
            };
            let folder = folders.entry(format!("{from}{name}")).or_default();
            folder.files += 1;
            folder.documents += u64::from(row.get::<_, Kind>(1)?.is_document());
            folder.bytes += row.get::<_, u64>(2)?;
        }
        let folders = folders.into_iter();
        Ok(folders
            .map(|(path, folder)| Folder { path, ..folder })
            .collect())
    }

    /// The files of a source nothing, or not everything, is known of, by reason and kind.
    pub fn unread(&self, id: u32) -> Result<Vec<UnreadCount>, KnowledgeError> {
        let db = self.reader()?;
        one(&db, id)?;
        let mut rows = db.prepare(&format!(
            "SELECT {WHY} AS why, f.kind, count(*), sum(f.size) FROM file f
             WHERE f.source_id = ?1 AND {IS_UNREAD} GROUP BY why, f.kind ORDER BY count(*) DESC, why, f.kind"
        ))?;
        let counts = rows.query_map([id], |row| {
            Ok(UnreadCount {
                why: row.get(0)?,
                kind: row.get(1)?,
                files: row.get(2)?,
                bytes: row.get(3)?,
            })
        })?;
        Ok(counts.collect::<Result<_, _>>()?)
    }

    /// The first `most` of these files, by their path.
    pub fn unread_files(
        &self,
        id: u32,
        why: Unread,
        most: u32,
    ) -> Result<Vec<FileRef>, KnowledgeError> {
        let db = self.reader()?;
        one(&db, id)?;
        let mut rows = db.prepare(&format!(
            "SELECT {FILE_COLUMNS} FROM file f JOIN source s ON s.id = f.source_id
             WHERE f.source_id = ?1 AND {IS_UNREAD} AND {WHY} = ?2 ORDER BY f.path LIMIT ?3"
        ))?;
        let files = rows.query_map(params![id, why, most], file_from)?;
        Ok(files.collect::<Result<_, _>>()?)
    }

    /// The page of file `file` that holds `passage`, all three as a [`crate::Place`] names them. An old answer whose
    /// file was read anew since gets [`KnowledgeError::NoSuchFile`]: a passage's number is used again, a content's never.
    pub fn page_text(
        &self,
        file: u32,
        content: i64,
        passage: i64,
    ) -> Result<PageText, KnowledgeError> {
        let mut db = self.reader()?;
        let db = db.transaction()?;
        let place = format!(
            "SELECT p.page, p.part, c.shelf FROM file f JOIN source s ON s.id = f.source_id
                 JOIN passage p ON p.content_id = f.content_id JOIN content c ON c.id = p.content_id
             WHERE f.id = ?1 AND c.id = ?2 AND p.id = ?3 AND {FINDABLE}"
        );
        let place = db.query_row(&place, params![file, content, passage], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        });
        let place: Option<(Option<u32>, i64, String)> = place.optional()?;
        let (page, part, shelf) = place.ok_or(KnowledgeError::NoSuchFile(file))?;
        let mut rows = db.prepare(&format!(
            "SELECT t.text FROM passage p CROSS JOIN {} t ON t.rowid = p.id
             WHERE p.content_id = ?1 AND p.page IS ?2 AND (?2 IS NOT NULL OR p.part BETWEEN ?3 - 1 AND ?3 + 1)
             ORDER BY p.part",
            Shelf::named(&shelf).table()
        ))?;
        let parts = rows.query_map(params![content, page, part], |row| row.get(0))?;
        let parts: Vec<String> = parts.collect::<Result<_, _>>()?;
        Ok(PageText {
            page,
            text: parts.join(" "),
        })
    }
}
