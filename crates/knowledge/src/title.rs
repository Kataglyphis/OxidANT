//! What a model that wants a title gets with a passage: the folders and the name of its file. A letter that never says which
//! flat it is about is found by its folder that way. After a renaming only the points of that text are due again.

use rusqlite::{params, Connection, OptionalExtension};

use crate::sources::FINDABLE;
use crate::KnowledgeError;

/// A model gets no longer title: of a deep path the end says the most.
const TITLE_CHARS: usize = 200;
/// What the documentation of `embeddinggemma-2` wants where there is no title.
const NO_TITLE: &str = "none";

/// Added in layout 3. The path is kept, not the title: whether a file still has it is then a question to the index alone.
pub(crate) const SCHEMA: &str = "
CREATE TABLE meaning_title(             -- the paths a text had when its points were made
    id INTEGER PRIMARY KEY,
    content_id INTEGER NOT NULL REFERENCES content(id),
    path TEXT NOT NULL,                 -- as in `file`, empty where no file held the text any more
    UNIQUE(content_id, path));
ALTER TABLE meaning ADD COLUMN title INTEGER; -- its row in `meaning_title`, empty for a model that wants no title
";

/// "Wohnung/Mieterhöhung 2024.docx" becomes "Wohnung, Mieterhöhung 2024".
pub(crate) fn title(path: &str) -> String {
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", path));
    let name = name.rsplit_once('.').map_or(name, |(name, _)| name);
    let parts = folders.split('/').chain([name]);
    let parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
    let title = parts.join(", ");
    let too_long = title.chars().count().saturating_sub(TITLE_CHARS);
    match title.char_indices().nth(too_long) {
        Some((at, _)) => title[at..].into(),
        None => NO_TITLE.into(),
    }
}

/// The path of the file a hit in this text shows, so that a copy with another name changes nothing. A file that is away
/// for a while still has the best name for it.
pub(crate) fn path_of(db: &Connection, content: i64) -> Result<String, KnowledgeError> {
    let mut row = db.prepare_cached(&format!(
        "SELECT f.path FROM file f JOIN source s ON s.id = f.source_id WHERE f.content_id = ?1
         ORDER BY ({FINDABLE}) DESC, f.apart, f.mtime_ns DESC, f.id LIMIT 1"
    ))?;
    let path = row.query_row([content], |row| row.get(0)).optional()?;
    Ok(path.unwrap_or_default())
}

/// The number of a text's path in `meaning_title`.
pub(crate) fn number(db: &Connection, content: i64, path: &str) -> Result<i64, KnowledgeError> {
    db.prepare_cached("INSERT OR IGNORE INTO meaning_title(content_id, path) VALUES (?1, ?2)")?
        .execute(params![content, path])?;
    let mut row =
        db.prepare_cached("SELECT id FROM meaning_title WHERE content_id = ?1 AND path = ?2")?;
    Ok(row.query_row(params![content, path], |row| row.get(0))?)
}

/// Forgets the paths of a text no point was made with any more: a name somebody changed shall not stay behind.
pub(crate) fn forget_unused(db: &Connection, content: i64) -> Result<(), KnowledgeError> {
    db.prepare_cached(
        "DELETE FROM meaning_title WHERE content_id = ?1 AND NOT EXISTS (
             SELECT 1 FROM passage p CROSS JOIN meaning m ON m.passage_id = p.id
             WHERE p.content_id = ?1 AND m.title = meaning_title.id)",
    )?
    .execute([content])?;
    Ok(())
}

/// The passages `p` whose points were made with a path `t` that no file of their text has any more, while another file
/// still holds the text. Those the model gave no new point for keep the old ones.
pub(crate) fn renamed() -> String {
    let file = format!(
        "SELECT 1 FROM file f CROSS JOIN source s ON s.id = f.source_id
         WHERE f.content_id = t.content_id AND {FINDABLE}"
    );
    format!(
        "meaning_title t CROSS JOIN passage p ON p.content_id = t.content_id
         WHERE NOT EXISTS ({file} AND f.path = t.path) AND EXISTS ({file})
             AND EXISTS (SELECT 1 FROM meaning WHERE passage_id = p.id AND title = t.id)
             AND NOT EXISTS (SELECT 1 FROM meaning_failed WHERE passage_id = p.id)"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_names_the_folders_and_the_file() {
        for (path, wanted) in [
            (
                "Wohnung/Mieterhöhung 2024.docx",
                "Wohnung, Mieterhöhung 2024",
            ),
            ("a/b c/d.tar.gz", "a, b c, d.tar"),
            ("Brief.pdf", "Brief"),
            ("Ordner/ohne Endung", "Ordner, ohne Endung"),
            ("Ordner/.txt", "Ordner"),
            (".txt", "none"),
            ("", "none"),
        ] {
            assert_eq!(title(path), wanted, "{path}");
        }
    }

    #[test]
    fn a_title_that_is_too_long_keeps_its_end() {
        let long = title(&format!("{}Übergabe 2024.pdf", "Ordnerü/".repeat(60)));
        assert_eq!(long.chars().count(), TITLE_CHARS);
        assert!(long.ends_with(", Übergabe 2024"), "{long}");
    }
}
