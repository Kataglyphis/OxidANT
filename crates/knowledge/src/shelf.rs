//! The two shelves of the search, and which texts a question may find on them.

use rusqlite::Connection;

use crate::sources::FINDABLE;
use crate::KnowledgeError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Shelf {
    Paper,
    Library,
}

impl Shelf {
    pub(crate) const BOTH: [Self; 2] = [Self::Paper, Self::Library];

    /// As the column `content.shelf` names it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Paper => "paper",
            Self::Library => "library",
        }
    }

    pub(crate) fn named(name: &str) -> Self {
        if name == Self::Paper.name() {
            Self::Paper
        } else {
            Self::Library
        }
    }

    pub(crate) fn table(self) -> &'static str {
        match self {
            Self::Paper => "paper_text",
            Self::Library => "library_text",
        }
    }

    pub(crate) fn other(self) -> Self {
        match self {
            Self::Paper => Self::Library,
            Self::Library => Self::Paper,
        }
    }
}

/// The texts a search may show, by the number of their content, each with its shelf.
pub(crate) struct Texts(Vec<Option<Shelf>>);

impl Texts {
    /// Those that at least one findable file holds. A filter by date, kind or folder adds its condition on `f` here.
    pub(crate) fn findable(db: &Connection) -> Result<Self, KnowledgeError> {
        let mut rows = db.prepare_cached(&format!(
            "SELECT c.id, c.shelf FROM file f CROSS JOIN source s ON s.id = f.source_id
                CROSS JOIN content c ON c.id = f.content_id WHERE f.content_id IS NOT NULL AND {FINDABLE}"
        ))?;
        let mut rows = rows.query([])?;
        let mut texts = Vec::new();
        while let Some(row) = rows.next()? {
            let content: usize = row.get(0)?;
            if texts.len() <= content {
                texts.resize(content + 1, None);
            }
            let shelf = row.get_ref(1)?.as_str().map_err(rusqlite::Error::from)?;
            texts[content] = Some(Shelf::named(shelf));
        }
        Ok(Self(texts))
    }

    /// `None` for a text no search may show.
    pub(crate) fn shelf(&self, content: i64) -> Option<Shelf> {
        let content = usize::try_from(content).ok()?;
        self.0.get(content).copied().flatten()
    }
}
