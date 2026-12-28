//! From a question to the five passages that may hold its answer, and to files whose name fits.

use std::collections::{HashMap, HashSet, VecDeque};

use rusqlite::{params, Connection, OptionalExtension, Transaction};

use crate::prompt::reads_like_orders;
use crate::sources::{file_from, FileRef, FILE_COLUMNS, FINDABLE};
use crate::words::{fold, terms, tokens, Term};
use crate::{Knowledge, KnowledgeError};

/// Papers and library take turns: of five places three go to papers. A shelf without a hit leaves its places.
const PLACES: [Shelf; 5] = [
    Shelf::Paper,
    Shelf::Paper,
    Shelf::Library,
    Shelf::Paper,
    Shelf::Library,
];
const PAGES_PER_DOCUMENT: usize = 2;
/// What a search looks at beyond the places, for copies and pages that fall out.
const HITS_PER_SHELF: usize = 60;
const NAME_HITS: usize = 100;
/// Files listed because of their name alone, photos and films among them.
const NAMES_SHOWN: usize = 10;
/// Documents per shelf that get in by their name; the text of each is looked through for its best page.
const NAMED_DOCUMENTS: usize = 2;
const PASSAGES_LOOKED_THROUGH: usize = 2_000;
/// In the library a word on more than one of twenty pages costs seconds and tells no page from another.
const COMMON_SHARE: i64 = 20;
const WORDS_KEPT: usize = 2;
/// A smaller library is searched for every word: there it costs nothing.
const SMALL_LIBRARY: i64 = 20_000;
/// The letters of a page the model and the user see.
pub const EXCERPT_CHARS: usize = 1_200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Shelf {
    Paper,
    Library,
}

impl Shelf {
    fn table(self) -> &'static str {
        match self {
            Self::Paper => "paper_text",
            Self::Library => "library_text",
        }
    }

    fn other(self) -> Self {
        match self {
            Self::Paper => Self::Library,
            Self::Library => Self::Paper,
        }
    }
}

/// One passage an answer may cite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub file: FileRef,
    /// Empty where the format has no pages.
    pub page: Option<u32>,
    /// The part of the page around the question's words.
    pub excerpt: String,
    /// Other files with the same content.
    pub also: u32,
    /// The whole piece the excerpt was cut from.
    pub(crate) text: String,
}

/// What a question found, the best first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Found {
    pub places: Vec<Place>,
    /// Files whose name fits and that are not among the places.
    pub by_name: Vec<FileRef>,
    /// Files with a fitting passage that gives orders to the model; it does not get to see them.
    pub withheld: Vec<FileRef>,
    pub(crate) terms: Vec<Term>,
}

/// One passage that matched, before its file is known.
struct Hit {
    content: i64,
    page: Option<u32>,
    text: String,
    /// The file whose name fits; else the newest one with this content is shown.
    file: Option<FileRef>,
}

/// The part of `text` with most of the question's words, about `chars` letters long and cut between words.
pub fn excerpt(text: &str, terms: &[Term], chars: usize) -> String {
    let words = tokens(text);
    let hits: Vec<(usize, usize)> = (0..words.len())
        .flat_map(|at| {
            let words = &words[at..];
            let found = terms
                .iter()
                .enumerate()
                .filter(|(_, term)| term.matches(words));
            found.map(|(term, _)| (words[0].0.start, term))
        })
        .collect();
    // Bytes stand in for letters here; German text has few letters of two bytes.
    let (mut best, mut most) = ((0, 0), (0, 0));
    for (i, (start, _)) in hits.iter().enumerate() {
        let inside = hits[i..].iter().take_while(|(at, _)| at - start < chars);
        let (mut kinds, mut count, mut end) = (HashSet::new(), 0, *start);
        for (at, term) in inside {
            kinds.insert(term);
            count += 1;
            end = *at;
        }
        if (kinds.len(), count) > most {
            (best, most) = ((*start, end), (kinds.len(), count));
        }
    }
    let spare = chars.saturating_sub(best.1 - best.0);
    cut(text, best.0.saturating_sub(spare / 2), chars)
}

/// `chars` letters of `text` from the word at or after byte `from`; what is missing is shown by "…".
fn cut(text: &str, from: usize, chars: usize) -> String {
    let count = text.chars().count();
    if count <= chars {
        return text.to_string();
    }
    let mut start = text.floor_char_boundary(from);
    // Near the end the window moves back, so it stays full.
    let last_start = text
        .char_indices()
        .nth(count - chars)
        .map_or(0, |(at, _)| at);
    if start >= last_start {
        start = last_start;
    }
    if start > 0 {
        start += text[start..].find(char::is_whitespace).unwrap_or(0);
    }
    let rest = &text[start..];
    let end = rest
        .char_indices()
        .nth(chars)
        .map_or(rest.len(), |(limit, _)| {
            rest[..limit]
                .rfind(char::is_whitespace)
                .filter(|at| *at > limit / 2)
                .unwrap_or(limit)
        });
    let before = if start > 0 { "… " } else { "" };
    let after = if end < rest.len() { " …" } else { "" };
    format!("{before}{}{after}", rest[..end].trim())
}

fn any_of(terms: &[Term]) -> String {
    let queries: Vec<String> = terms.iter().map(Term::query).collect();
    queries.join(" OR ")
}

/// The words worth searching the library for. Two stay in any case, else a contract named only by common words is lost.
fn rare_terms(db: &Connection, terms: &[Term]) -> Result<Vec<Term>, KnowledgeError> {
    let passages: i64 = db.query_row("SELECT ifnull(max(id), 0) FROM passage", [], |row| {
        row.get(0)
    })?;
    let limit = passages / COMMON_SHARE;
    if passages < SMALL_LIBRARY || terms.len() <= WORDS_KEPT {
        return Ok(terms.to_vec());
    }
    let mut count = db.prepare_cached(
        "SELECT count(*) FROM (SELECT 1 FROM library_text WHERE library_text MATCH ?1 LIMIT ?2)",
    )?;
    let mut counted: Vec<(i64, usize)> = Vec::new();
    for (at, term) in terms.iter().enumerate() {
        counted.push((
            count.query_row(params![term.query(), limit], |row| row.get(0))?,
            at,
        ));
    }
    // Counting stops at the limit; among common words the longer one says more.
    counted.sort_by_key(|(pages, at)| (*pages, std::cmp::Reverse(terms[*at].length())));
    let kept = counted.iter().enumerate();
    let kept = kept.filter(|(rank, (pages, _))| *rank < WORDS_KEPT || *pages < limit);
    Ok(kept.map(|(_, (_, at))| terms[*at].clone()).collect())
}

const HIT_SQL: &str = "SELECT p.content_id, p.page, t.text
    FROM {table} t CROSS JOIN passage p ON p.id = t.rowid
    WHERE t.{table} MATCH ?1 AND EXISTS (
        SELECT 1 FROM file f CROSS JOIN source s ON s.id = f.source_id
        WHERE f.content_id = p.content_id AND {findable})
    ORDER BY t.rank LIMIT ?2";

fn sql(template: &str, shelf: Shelf) -> String {
    template
        .replace("{table}", shelf.table())
        .replace("{findable}", FINDABLE)
        .replace("{columns}", FILE_COLUMNS)
}

fn text_hits(db: &Connection, shelf: Shelf, terms: &[Term]) -> Result<Vec<Hit>, KnowledgeError> {
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let mut rows = db.prepare_cached(&sql(HIT_SQL, shelf))?;
    let found = rows.query_map(params![any_of(terms), HITS_PER_SHELF], |row| {
        Ok(Hit {
            content: row.get(0)?,
            page: row.get(1)?,
            text: row.get(2)?,
            file: None,
        })
    })?;
    Ok(found.collect::<Result<_, _>>()?)
}

/// A file whose name or folder fits, with the shelf of its text if it has one.
struct Named {
    file: FileRef,
    content: Option<i64>,
    shelf: Option<Shelf>,
}

const NAME_SQL: &str = "SELECT {columns}, f.content_id, c.shelf, n.rank
    FROM file_name n CROSS JOIN file f ON f.id = n.rowid CROSS JOIN source s ON s.id = f.source_id
        LEFT JOIN content c ON c.id = f.content_id AND c.state <> 'scan'
    WHERE n.file_name MATCH ?1 AND n.rank MATCH 'bm25(4.0, 1.0)' AND {findable}
    ORDER BY n.rank LIMIT ?2";

fn name_hits(db: &Connection, terms: &[Term]) -> Result<Vec<Named>, KnowledgeError> {
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let mut rows = db.prepare_cached(&sql(NAME_SQL, Shelf::Paper))?;
    let found = rows.query_map(params![any_of(terms), NAME_HITS], |row| {
        let shelf: Option<String> = row.get(9)?;
        let named = Named {
            file: file_from(row)?,
            content: row.get(8)?,
            shelf: shelf.map(|shelf| match shelf.as_str() {
                "paper" => Shelf::Paper,
                _ => Shelf::Library,
            }),
        };
        Ok((row.get::<_, f64>(10)?, named))
    })?;
    let mut found: Vec<(f64, Named)> = found.collect::<Result<_, _>>()?;
    // Contracts of one name differ by their year: among names that fit equally well the newest file comes first.
    found.sort_by_key(|(rank, named)| ((rank * 2.0).round() as i64, -named.file.mtime_ns));
    Ok(found.into_iter().map(|(_, named)| named).collect())
}

/// The page of a document that holds most of the question's words, else its first.
fn best_page(
    db: &Connection,
    shelf: Shelf,
    content: i64,
    terms: &[Term],
) -> Result<Option<(Option<u32>, String)>, KnowledgeError> {
    let mut rows = db.prepare_cached(&format!(
        "SELECT p.page, t.text FROM passage p CROSS JOIN {} t ON t.rowid = p.id
         WHERE p.content_id = ?1 ORDER BY p.page, p.part LIMIT ?2",
        shelf.table()
    ))?;
    let mut rows = rows.query(params![content, PASSAGES_LOOKED_THROUGH])?;
    let mut best: Option<(usize, Option<u32>, String)> = None;
    while let Some(row) = rows.next()? {
        let text: String = row.get(1)?;
        let words = tokens(&text);
        let is_in = |term: &&Term| (0..words.len()).any(|at| term.matches(&words[at..]));
        let held = terms.iter().filter(is_in).count();
        if best.as_ref().is_none_or(|(most, ..)| held > *most) {
            best = Some((held, row.get(0)?, text));
        }
    }
    Ok(best.map(|(_, page, text)| (page, text)))
}

/// The text's own ranking and the names' take turns, the text first: six contracts of one name must not push out the
/// letter that answers.
fn take_turns(text: Vec<Hit>, named: Vec<Hit>) -> VecDeque<Hit> {
    let (mut text, mut named) = (text.into_iter(), named.into_iter());
    let mut merged = VecDeque::new();
    loop {
        let pair = [text.next(), named.next()];
        if pair.iter().all(Option::is_none) {
            return merged;
        }
        merged.extend(pair.into_iter().flatten());
    }
}

struct Search<'a> {
    db: &'a Transaction<'a>,
    found: Found,
    /// Pages chosen so far, by document.
    pages: HashMap<i64, usize>,
    texts: HashSet<String>,
}

impl Search<'_> {
    /// Takes the next hit that is neither the third page of a document nor a page already chosen.
    fn choose(&mut self, hits: &mut VecDeque<Hit>) -> Result<bool, KnowledgeError> {
        while let Some(hit) = hits.pop_front() {
            if self
                .pages
                .get(&hit.content)
                .is_some_and(|n| *n >= PAGES_PER_DOCUMENT)
                || !self.texts.insert(fold(&hit.text))
            {
                continue;
            }
            let Some(file) = hit
                .file
                .map_or_else(|| self.newest(hit.content), |file| Ok(Some(file)))?
            else {
                continue;
            };
            let excerpt = excerpt(&hit.text, &self.found.terms, EXCERPT_CHARS);
            if reads_like_orders(&excerpt) || reads_like_orders(&file.path) {
                if !self.found.withheld.contains(&file) {
                    self.found.withheld.push(file);
                }
                continue;
            }
            *self.pages.entry(hit.content).or_default() += 1;
            let also = self.db.prepare_cached(&format!(
                "SELECT count(*) - 1 FROM file f JOIN source s ON s.id = f.source_id
                 WHERE f.content_id = ?1 AND {FINDABLE}"
            ))?;
            let also = { also }.query_row([hit.content], |row| row.get(0))?;
            self.found.places.push(Place {
                file,
                page: hit.page,
                excerpt,
                also,
                text: hit.text,
            });
            return Ok(true);
        }
        Ok(false)
    }

    /// Of several files with one content the one outside the mass folders, then the newest.
    fn newest(&self, content: i64) -> Result<Option<FileRef>, KnowledgeError> {
        let mut row = self.db.prepare_cached(&format!(
            "SELECT {FILE_COLUMNS} FROM file f JOIN source s ON s.id = f.source_id
             WHERE f.content_id = ?1 AND {FINDABLE} ORDER BY f.apart, f.mtime_ns DESC, f.id LIMIT 1"
        ))?;
        Ok(row.query_row([content], file_from).optional()?)
    }
}

impl Knowledge {
    /// The passages and files that fit a question. `before` is the last question, for one that only goes on.
    pub fn find(&self, question: &str, before: Option<&str>) -> Result<Found, KnowledgeError> {
        let mut db = self.reader()?;
        // One view of the index, however much a reading writes meanwhile.
        let db = db.transaction()?;
        let terms = terms(question, before);
        let names = name_hits(&db, &terms)?;
        let mut shelves = HashMap::new();
        for shelf in [Shelf::Paper, Shelf::Library] {
            let words = match shelf {
                Shelf::Paper => terms.clone(),
                Shelf::Library => rare_terms(&db, &terms)?,
            };
            let mut named = Vec::new();
            let mut seen = HashSet::new();
            for name in names.iter().filter(|name| name.shelf == Some(shelf)) {
                let Some(content) = name.content.filter(|content| seen.insert(*content)) else {
                    continue;
                };
                if seen.len() > NAMED_DOCUMENTS {
                    break;
                }
                let page = best_page(&db, shelf, content, &terms)?;
                named.extend(page.map(|(page, text)| Hit {
                    content,
                    page,
                    text,
                    file: Some(name.file.clone()),
                }));
            }
            shelves.insert(shelf, take_turns(text_hits(&db, shelf, &words)?, named));
        }
        let mut search = Search {
            db: &db,
            found: Found {
                terms,
                ..Found::default()
            },
            pages: HashMap::new(),
            texts: HashSet::new(),
        };
        for shelf in PLACES {
            for shelf in [shelf, shelf.other()] {
                let hits = shelves.entry(shelf).or_default();
                if search.choose(hits)? {
                    break;
                }
            }
        }
        let mut found = search.found;
        let shown: HashSet<u32> = found.places.iter().map(|place| place.file.id).collect();
        let others = names.into_iter().map(|name| name.file);
        found.by_name = others
            .filter(|file| !shown.contains(&file.id))
            .take(NAMES_SHOWN)
            .collect();
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_excerpt_shows_the_words_that_were_asked_for() {
        let filler = "Lorem ipsum dolor sit amet. ".repeat(60);
        let text = format!("Vertrag ganz vorn. {filler}Der Vertrag endet am 31.12.2027. {filler}");
        let part = excerpt(&text, &terms("Wann endet der Vertrag?", None), 300);
        assert!(part.contains("Vertrag endet am 31.12.2027"), "{part}");
        assert!(part.starts_with('…') && part.ends_with('…'), "{part}");
        assert!(part.chars().count() <= 304, "{}", part.chars().count());
    }

    #[test]
    fn an_excerpt_at_an_end_is_as_long_as_one_in_the_middle() {
        let filler = "wort ".repeat(400);
        for text in [format!("Vertrag {filler}"), format!("{filler} Vertrag")] {
            let part = excerpt(&text, &terms("Vertrag", None), 500);
            assert!(part.contains("Vertrag"), "{part}");
            assert!(
                (480..=504).contains(&part.chars().count()),
                "{}",
                part.chars().count()
            );
        }
        assert_eq!(excerpt("Kurz.", &terms("Vertrag", None), 500), "Kurz.");
    }

    #[test]
    fn an_excerpt_never_cuts_a_letter_in_two() {
        let text = "ä€𝄞".repeat(900);
        for chars in [1, 7, 100, 999] {
            assert!(
                excerpt(&text, &terms("nichts", None), chars)
                    .chars()
                    .count()
                    <= chars + 4
            );
        }
    }

    #[test]
    fn the_word_that_names_the_contract_stays_however_common_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::store::open(&dir.path().join("x")).unwrap();
        db.execute_batch(
            "INSERT INTO content(id, sha256, reader, state, detail, pages, shelf)
                VALUES (1, x'00', 1, 'read', '', 30000, 'library');
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 30000)
             INSERT INTO passage(id, content_id, page, part, origin) SELECT i, 1, i, 0, 'text' FROM n;
             INSERT INTO library_text(rowid, text) SELECT id,
                CASE WHEN id % 3 = 0 THEN 'Vertrag ' ELSE '' END ||
                CASE WHEN id % 7 = 0 THEN 'Stromvertrag ' ELSE '' END ||
                CASE WHEN id % 11 = 0 THEN 'Anbieter ' ELSE '' END ||
                CASE WHEN id % 900 = 0 THEN 'Ablesung ' ELSE '' END || 'Seite' FROM passage;",
        )
        .unwrap();
        let kept = |question: &str| {
            let rare = rare_terms(&db, &terms(question, None)).unwrap();
            let own = rare.iter().map(|term| term.spellings[0].join(" "));
            own.collect::<Vec<_>>()
        };
        assert_eq!(
            kept("Wann läuft der Stromvertrag aus?"),
            ["lauft", "stromvertrag"]
        );
        assert_eq!(
            kept("Vertrag Anbieter Stromvertrag"),
            ["stromvertrag", "anbieter"]
        );
        assert_eq!(
            kept("Vertrag Anbieter Ablesung Stromvertrag"),
            ["ablesung", "stromvertrag"]
        );
        assert_eq!(kept("Vertrag Ablesung Zaehler Kaution").len(), 3);
    }

    #[test]
    fn no_search_goes_through_a_whole_table() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::store::open(&dir.path().join("x")).unwrap();
        for (template, shelf) in [
            (HIT_SQL, Shelf::Paper),
            (HIT_SQL, Shelf::Library),
            (NAME_SQL, Shelf::Paper),
        ] {
            let plan = format!("EXPLAIN QUERY PLAN {}", sql(template, shelf));
            let mut rows = db.prepare(&plan).unwrap();
            let steps = rows
                .query_map(params!["\"x\"", 5], |row| row.get::<_, String>(3))
                .unwrap();
            let steps: Vec<String> = steps.collect::<Result<_, _>>().unwrap();
            for table in ["f", "s", "p", "c", "file", "passage", "content"] {
                assert!(!steps.contains(&format!("SCAN {table}")), "{steps:?}");
            }
            assert!(
                !steps.iter().any(|step| step.contains("TEMP B-TREE")),
                "{steps:?}"
            );
        }
    }
}
