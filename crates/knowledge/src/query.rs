//! From a question to the five passages that may hold its answer, and to files whose name fits.

use std::collections::{HashMap, HashSet, VecDeque};
use std::panic::resume_unwind;

use rusqlite::{params, Connection, OptionalExtension, Row, Transaction};

use crate::cues::names_no_time;
use crate::meaning::{Asked, Near};
use crate::prompt::reads_like_orders;
use crate::ranking::Ranking;
use crate::shelf::Shelf;
use crate::sources::{file_from, FileRef, FILE_COLUMNS, FINDABLE};
use crate::steps::{Aim, Step};
use crate::weighing::{held_by, in_order, newest_first, worth};
use crate::words::{fold, terms, tokens, widen, Term};
use crate::{Knowledge, KnowledgeError};

/// Papers and library take turns: of five places three go to papers. A shelf without a hit leaves its places.
pub(crate) const PLACES: [Shelf; 5] = [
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
pub(crate) const PASSAGES_LOOKED_THROUGH: usize = 2_000;
/// In the library a word on more than one of twenty pages costs seconds and tells no page from another.
const COMMON_SHARE: i64 = 20;
const WORDS_KEPT: usize = 2;
/// A smaller library is searched for every word: there it costs nothing.
const SMALL_LIBRARY: i64 = 20_000;
/// The letters of a page the model and the user see.
pub const EXCERPT_CHARS: usize = 1_200;

/// One passage an answer may cite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub file: FileRef,
    /// Empty where the format has no pages.
    pub page: Option<u32>,
    /// The part of the page around the question's words; of a page that only its meaning found the nearest stretch.
    pub excerpt: String,
    /// Other files with the same content.
    pub also: u32,
    /// With `passage` for [`Knowledge::page_text`], which shows more than the excerpt.
    pub content: i64,
    pub passage: i64,
    /// The whole piece the excerpt was cut from.
    pub(crate) text: String,
    /// As in [`Hit`].
    pub(crate) near: Option<usize>,
    /// As in [`Hit`].
    pub(crate) whole: bool,
}

/// What a question found, the best first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Found {
    pub places: Vec<Place>,
    /// Files whose name fits and that are not among the places.
    pub by_name: Vec<FileRef>,
    /// Files with a fitting passage that gives orders to the model; it does not get to see them.
    pub withheld: Vec<FileRef>,
    /// Why this search knew words only, although a model for meaning is set. Empty when all went well.
    pub words_only: Option<KnowledgeError>,
    /// The steps after the first search that led to these places, in their order; see [`Knowledge::go_on`].
    pub steps: Vec<Step>,
    /// Files whose name fits and whose text no search can know, the best first.
    pub unread: Vec<FileRef>,
    /// So many files fit a question for a number or a list. The places may hold only the first of them.
    pub counted: Option<u32>,
    pub(crate) terms: Vec<Term>,
    pub(crate) aim: Aim,
}

/// One passage that matched, before its file is known.
pub(crate) struct Hit {
    pub(crate) passage: i64,
    pub(crate) content: i64,
    pub(crate) page: Option<u32>,
    pub(crate) text: String,
    /// The byte its stretch nearest to the question begins at, when only its meaning found it.
    pub(crate) near: Option<usize>,
    /// The file whose name fits; else the newest one with this content is shown.
    pub(crate) file: Option<FileRef>,
    /// The model gets all of the text and no excerpt.
    pub(crate) whole: bool,
}

impl From<Place> for Hit {
    fn from(place: Place) -> Self {
        Self {
            passage: place.passage,
            content: place.content,
            page: place.page,
            text: place.text,
            near: place.near,
            file: Some(place.file),
            whole: place.whole,
        }
    }
}

/// The part of `text` from byte `near` on, else the one with most of the question's words, about `chars` letters long and
/// cut between words. In a large index most pages hold one of the words somewhere, far from what is near.
pub fn excerpt(text: &str, terms: &[Term], near: Option<usize>, chars: usize) -> String {
    if let Some(near) = near {
        return cut(text, near, chars);
    }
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
    if hits.is_empty() {
        return cut(text, 0, chars);
    }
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
pub(crate) fn cut(text: &str, from: usize, chars: usize) -> String {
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
    if start > 0 && !text[..start].ends_with(char::is_whitespace) {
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

/// The passages of an index, and how many of them are counted for one word.
fn sizes(db: &Connection) -> Result<(i64, i64), KnowledgeError> {
    let all: i64 = db.query_row("SELECT ifnull(max(id), 0) FROM passage", [], |row| {
        row.get(0)
    })?;
    let limit = match all < SMALL_LIBRARY {
        true => SMALL_LIBRARY,
        false => all / COMMON_SHARE,
    };
    Ok((all, limit))
}

/// The words worth searching the library for: those fewer than `limit` pages hold. Two stay in any case, else a contract named
/// only by common words is lost.
fn rare_terms(terms: &[Term], pages: &[i64], limit: i64) -> Vec<Term> {
    let mut counted: Vec<(i64, &Term)> = pages.iter().copied().zip(terms).collect();
    // Counting stops at the limit; among common words the longer one says more.
    counted.sort_by_key(|(pages, term)| (*pages, std::cmp::Reverse(term.length())));
    let kept = counted.into_iter().enumerate();
    let kept = kept.filter(|(rank, (pages, _))| *rank < WORDS_KEPT || *pages < limit);
    kept.map(|(_, (_, term))| term.clone()).collect()
}

const HIT_SQL: &str = "SELECT p.id, p.content_id, p.page, t.text
    FROM {table} t CROSS JOIN passage p ON p.id = t.rowid
    WHERE t.{table} MATCH ?1 AND EXISTS (
        SELECT 1 FROM file f CROSS JOIN source s ON s.id = f.source_id
        WHERE f.content_id = p.content_id AND {findable})
    ORDER BY t.rank LIMIT ?2";

/// The files a search may find: all that are findable, or of those the ones in [`SCOPE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Among {
    All,
    Scope,
}

/// A table of this connection alone, so that a folder of any size limits a search inside SQLite.
pub(crate) const SCOPE: &str = "CREATE TEMP TABLE IF NOT EXISTS scope(id INTEGER PRIMARY KEY)";

impl Among {
    /// The condition on file `f` of source `s`.
    fn findable(self) -> String {
        match self {
            Self::All => FINDABLE.into(),
            Self::Scope => format!("{FINDABLE} AND f.id IN (SELECT id FROM temp.scope)"),
        }
    }
}

fn sql(template: &str, shelf: Shelf, among: Among) -> String {
    template
        .replace("{table}", shelf.table())
        .replace("{findable}", &among.findable())
        .replace("{columns}", FILE_COLUMNS)
}

fn text_hits(
    db: &Connection,
    shelf: Shelf,
    terms: &[Term],
    among: Among,
) -> Result<Vec<Hit>, KnowledgeError> {
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let mut rows = db.prepare_cached(&sql(HIT_SQL, shelf, among))?;
    let found = rows.query_map(params![any_of(terms), HITS_PER_SHELF], hit_from)?;
    Ok(found.collect::<Result<_, _>>()?)
}

fn hit_from(row: &Row<'_>) -> rusqlite::Result<Hit> {
    Ok(Hit {
        passage: row.get(0)?,
        content: row.get(1)?,
        page: row.get(2)?,
        text: row.get(3)?,
        near: None,
        file: None,
        whole: false,
    })
}

fn near_hits(db: &Connection, shelf: Shelf, near: &[Near]) -> Result<Vec<Hit>, KnowledgeError> {
    let mut row = db.prepare_cached(&format!(
        "SELECT p.id, p.content_id, p.page, t.text FROM passage p CROSS JOIN {} t ON t.rowid = p.id WHERE p.id = ?1",
        shelf.table()
    ))?;
    let nearest = near.iter().take(HITS_PER_SHELF);
    let hits = nearest.map(|near| {
        // The points come from younger views of the index than `db`, so a passage may be missing here.
        let hit = row.query_row([near.passage], hit_from).optional()?;
        Ok(hit.map(|hit| Hit {
            near: Some(near.start),
            ..hit
        }))
    });
    hits.filter_map(Result::transpose).collect()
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

fn name_hits(db: &Connection, terms: &[Term], among: Among) -> Result<Vec<Named>, KnowledgeError> {
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let mut rows = db.prepare_cached(&sql(NAME_SQL, Shelf::Paper, among))?;
    let found = rows.query_map(params![any_of(terms), NAME_HITS], |row| {
        let shelf: Option<String> = row.get(9)?;
        let named = Named {
            file: file_from(row)?,
            content: row.get(8)?,
            shelf: shelf.map(|shelf| Shelf::named(&shelf)),
        };
        Ok((row.get::<_, f64>(10)?, named))
    })?;
    let mut found: Vec<(f64, Named)> = found.collect::<Result<_, _>>()?;
    // Contracts of one name differ by their year: among names that fit equally well the newest file comes first.
    found.sort_by_key(|(rank, named)| ((rank * 2.0).round() as i64, -named.file.mtime_ns));
    Ok(found.into_iter().map(|(_, named)| named).collect())
}

/// The page of a file's document that holds most of the question's words, else its first; it looks through the first
/// `most`.
pub(crate) fn best_page(
    db: &Connection,
    shelf: Shelf,
    (content, file): (i64, &FileRef),
    terms: &[Term],
    most: usize,
) -> Result<Option<Hit>, KnowledgeError> {
    let mut rows = db.prepare_cached(&format!(
        "SELECT p.id, p.content_id, p.page, t.text FROM passage p CROSS JOIN {} t ON t.rowid = p.id
         WHERE p.content_id = ?1 ORDER BY p.page, p.part LIMIT ?2",
        shelf.table()
    ))?;
    let mut rows = rows.query(params![content, most])?;
    let mut best: Option<(usize, Hit)> = None;
    while let Some(row) = rows.next()? {
        let hit = hit_from(row)?;
        let words = tokens(&hit.text);
        let is_in = |term: &&Term| (0..words.len()).any(|at| term.matches(&words[at..]));
        let held = terms.iter().filter(is_in).count();
        if best.as_ref().is_none_or(|(most, _)| held > *most) {
            best = Some((held, hit));
        }
    }
    Ok(best.map(|(_, hit)| Hit {
        file: Some(file.clone()),
        ..hit
    }))
}

/// Turns hits into places, whichever way they were found.
pub(crate) struct Search<'a> {
    db: &'a Transaction<'a>,
    among: Among,
    pub(crate) found: Found,
    /// Pages chosen so far, by document.
    pages: HashMap<i64, usize>,
    texts: HashSet<String>,
}

impl<'a> Search<'a> {
    pub(crate) fn new(db: &'a Transaction<'a>, terms: Vec<Term>, among: Among) -> Self {
        Self {
            db,
            among,
            found: Found {
                terms,
                ..Found::default()
            },
            pages: HashMap::new(),
            texts: HashSet::new(),
        }
    }

    /// Takes hits in their order until there are `most` places.
    pub(crate) fn take(&mut self, hits: Vec<Hit>, most: usize) -> Result<(), KnowledgeError> {
        let mut hits = hits.into();
        while self.found.places.len() < most && self.choose(&mut hits)? {}
        Ok(())
    }

    /// Gives out places until there are `most` of them or no hit is left.
    fn fill(
        &mut self,
        shelves: &mut [VecDeque<Hit>; 2],
        most: usize,
    ) -> Result<(), KnowledgeError> {
        while self.found.places.len() < most {
            let shelf = PLACES[self.found.places.len() % PLACES.len()];
            if !self.choose(&mut shelves[shelf as usize])?
                && !self.choose(&mut shelves[shelf.other() as usize])?
            {
                break;
            }
        }
        Ok(())
    }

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
            let Some(file) = hit.file.map_or_else(
                || newest(self.db, hit.content, self.among),
                |file| Ok(Some(file)),
            )?
            else {
                continue;
            };
            let excerpt = excerpt(&hit.text, &self.found.terms, hit.near, EXCERPT_CHARS);
            // The whole text: a shorter excerpt for a small model may come from another part of it.
            if reads_like_orders(&hit.text) || reads_like_orders(&file.path) {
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
                content: hit.content,
                passage: hit.passage,
                text: hit.text,
                near: hit.near,
                whole: hit.whole,
            });
            return Ok(true);
        }
        Ok(false)
    }
}

/// Of several files with one content the one outside the mass folders, then the newest.
fn newest(db: &Connection, content: i64, among: Among) -> Result<Option<FileRef>, KnowledgeError> {
    let mut row = db.prepare_cached(&format!(
        "SELECT {FILE_COLUMNS} FROM file f JOIN source s ON s.id = f.source_id
         WHERE f.content_id = ?1 AND {} ORDER BY f.apart, f.mtime_ns DESC, f.id LIMIT 1",
        among.findable()
    ))?;
    Ok(row.query_row([content], file_from).optional()?)
}

/// What the words of a question find on one shelf, in one order: the pages that hold them, and the best page of each file
/// with a fitting name.
fn by_words(
    db: &Connection,
    shelf: Shelf,
    terms: &[Term],
    names: &[Named],
    ranking: &Ranking,
    among: Among,
) -> Result<Vec<Hit>, KnowledgeError> {
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let looked_through = match ranking.names == 0.0 {
        true => 0,
        false => ranking.named,
    };
    let mut seen = HashSet::new();
    let documents = names.iter().filter(|name| name.shelf == Some(shelf));
    let documents = documents.filter_map(|name| Some((name.content?, &name.file)));
    let documents = documents.filter(|(content, _)| seen.insert(*content));
    // First: a page found both ways is shown as the file whose name fits.
    let mut hits = Vec::new();
    for (content, file) in documents.take(looked_through) {
        let most = (PASSAGES_LOOKED_THROUGH / looked_through).max(1);
        hits.extend(best_page(db, shelf, (content, file), terms, most)?);
    }
    let (all, limit) = sizes(db)?;
    let pages = held_by(db, shelf.table(), terms, limit)?;
    if ranking.words > 0.0 {
        let words = match shelf {
            Shelf::Paper => terms.to_vec(),
            Shelf::Library => rare_terms(terms, &pages, limit),
        };
        for hit in text_hits(db, shelf, &words, among)? {
            let file = newest(db, hit.content, among)?;
            hits.push(Hit { file, ..hit });
        }
    }
    // A word in every name tells as little as one on every page.
    let names = held_by(db, "file_name", terms, limit)?;
    let few = pages
        .iter()
        .zip(names)
        .map(|(pages, names)| names.max(*pages));
    let worths: Vec<f64> = few.map(|few| worth(all, few)).collect();
    Ok(in_order(terms, &worths, ranking.names, hits))
}

/// The places the words find by themselves, for a further search inside one that is under way.
pub(crate) fn by_words_alone(
    db: &Transaction<'_>,
    terms: Vec<Term>,
    among: Among,
) -> Result<Vec<Hit>, KnowledgeError> {
    let ranking = Ranking::default();
    let names = name_hits(db, &terms, among)?;
    let mut shelves: [VecDeque<Hit>; 2] = Default::default();
    for shelf in Shelf::BOTH {
        shelves[shelf as usize] = by_words(db, shelf, &terms, &names, &ranking, among)?.into();
    }
    let mut search = Search::new(db, terms, among);
    search.fill(&mut shelves, PLACES.len())?;
    Ok(search.found.places.into_iter().map(Hit::from).collect())
}

impl Knowledge {
    /// The passages and files that fit a question. `before` is the last question, for one that only goes on.
    pub fn find(&self, question: &str, before: Option<&str>) -> Result<Found, KnowledgeError> {
        // Before the transaction: a model may take a second, and a long view keeps the side file from being emptied.
        let point = self.embedder.as_ref().map(|embedder| {
            let embedder = embedder.within(self.pace.question_wait);
            self.point_of(&embedder, question, before)
        });
        let (point, words_only) = match point.transpose() {
            Ok(point) => (point, None),
            // Words still find most files, so a model that is off costs hits, not the answer.
            Err(e) => (None, Some(e)),
        };
        let ranking = Ranking::default();
        let found = self.search(question, before, point, &ranking, PLACES.len())?;
        Ok(Found {
            words_only,
            ..found
        })
    }

    /// [`Self::find`] by the words alone, which asks no model: for a page that shows something meanwhile.
    pub fn find_by_words(
        &self,
        question: &str,
        before: Option<&str>,
    ) -> Result<Found, KnowledgeError> {
        self.search(question, before, None, &Ranking::default(), PLACES.len())
    }

    /// The first `most` passages in the order of `ranking`; those after the fifth are only for a measurement.
    pub(crate) fn search(
        &self,
        question: &str,
        before: Option<&str>,
        point: Option<Asked>,
        ranking: &Ranking,
        most: usize,
    ) -> Result<Found, KnowledgeError> {
        let mut db = self.reader()?;
        // One view of the index, however much a reading writes meanwhile.
        let db = db.transaction()?;
        let mut terms = terms(question, before);
        widen(&db, &mut terms.iter_mut().collect::<Vec<_>>())?;
        let names = name_hits(&db, &terms, Among::All)?;
        // Side by side: both wait for the disk, and a search has two seconds.
        let (near, by_words) = std::thread::scope(|scope| {
            let near = point.filter(|_| ranking.meaning > 0.0);
            let near = near.map(|point| scope.spawn(move || self.nearest(&point)));
            let by_words =
                Shelf::BOTH.map(|shelf| by_words(&db, shelf, &terms, &names, ranking, Among::All));
            let near = near.map(|near| near.join().unwrap_or_else(|e| resume_unwind(e)));
            (near.transpose(), by_words)
        });
        let near = near?.unwrap_or_default();
        let wants_newest = ranking.names > 0.0 && names_no_time(question, before);
        let mut shelves: [VecDeque<Hit>; 2] = Default::default();
        for (shelf, by_words) in Shelf::BOTH.into_iter().zip(by_words) {
            let mut meaning = near_hits(&db, shelf, &near[shelf as usize])?;
            if wants_newest {
                for hit in &mut meaning {
                    hit.file = newest(&db, hit.content, Among::All)?;
                }
                meaning = newest_first(&terms, ranking.damping, meaning);
            }
            shelves[shelf as usize] = ranking.fuse(by_words?, meaning).into();
        }
        let mut search = Search::new(&db, terms, Among::All);
        search.fill(&mut shelves, most)?;
        let mut found = search.found;
        let shown = found.places.iter().take(PLACES.len());
        let shown: HashSet<u32> = shown.map(|place| place.file.id).collect();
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
        let part = excerpt(&text, &terms("Wann endet der Vertrag?", None), None, 300);
        assert!(part.contains("Vertrag endet am 31.12.2027"), "{part}");
        assert!(part.starts_with('…') && part.ends_with('…'), "{part}");
        assert!(part.chars().count() <= 304, "{}", part.chars().count());
    }

    #[test]
    fn an_excerpt_at_an_end_is_as_long_as_one_in_the_middle() {
        let filler = "wort ".repeat(400);
        for text in [format!("Vertrag {filler}"), format!("{filler} Vertrag")] {
            let part = excerpt(&text, &terms("Vertrag", None), None, 500);
            assert!(part.contains("Vertrag"), "{part}");
            assert!(
                (480..=504).contains(&part.chars().count()),
                "{}",
                part.chars().count()
            );
        }
        assert_eq!(
            excerpt("Kurz.", &terms("Vertrag", None), None, 500),
            "Kurz."
        );
    }

    #[test]
    fn an_excerpt_never_cuts_a_letter_in_two() {
        let text = "ä€𝄞".repeat(900);
        for chars in [1, 7, 100, 999] {
            assert!(
                excerpt(&text, &terms("nichts", None), None, chars)
                    .chars()
                    .count()
                    <= chars + 4
            );
        }
    }

    #[test]
    fn a_near_page_is_shown_from_its_near_stretch_on() {
        let filler = "Lorem ipsum dolor sit amet. ".repeat(40);
        let text = format!("{filler}Der Vertrag endet am 31.12.2027. {filler}");
        let part = excerpt(&text, &terms("Lorem", None), Some(filler.len()), 300);
        assert!(
            part.starts_with("… Der Vertrag endet am 31.12.2027."),
            "{part}"
        );
        // A cut at the end of the page shows as much as any other.
        let part = excerpt(&text, &terms("Lorem", None), Some(text.len() - 9), 300);
        assert!(part.chars().count() > 280, "{part}");
    }

    #[test]
    fn of_pages_that_fit_equally_well_the_first_is_shown() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::store::open(&dir.path().join("x")).unwrap();
        db.execute_batch(
            "INSERT INTO content(id, sha256, reader, state, detail, pages, shelf) VALUES (1, x'00', 1, 'read', '', 3, 'paper');
             INSERT INTO passage(id, content_id, page, part, origin) VALUES (1, 1, 1, 0, 'text'), (2, 1, 2, 0, 'text'), (3, 1, 3, 0, 'text');
             INSERT INTO paper_text(rowid, text) VALUES (1, 'Deckblatt'), (2, 'Kaution und Miete'), (3, 'Miete und Kaution');",
        )
        .unwrap();
        let file = FileRef::named("a.pdf");
        let page = |question: &str| {
            let best = best_page(&db, Shelf::Paper, (1, &file), &terms(question, None), 100);
            best.unwrap().unwrap().page
        };
        assert_eq!(page("Miete Kaution"), Some(2));
        assert_eq!(page("Garage"), Some(1));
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
            let terms = terms(question, None);
            let (_, limit) = sizes(&db).unwrap();
            let pages = held_by(&db, Shelf::Library.table(), &terms, limit).unwrap();
            let rare = rare_terms(&terms, &pages, limit);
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
        db.execute_batch(SCOPE).unwrap();
        for (template, shelf, among) in [
            (HIT_SQL, Shelf::Paper, Among::All),
            (HIT_SQL, Shelf::Library, Among::All),
            (NAME_SQL, Shelf::Paper, Among::All),
            (HIT_SQL, Shelf::Paper, Among::Scope),
            (HIT_SQL, Shelf::Library, Among::Scope),
            (NAME_SQL, Shelf::Paper, Among::Scope),
        ] {
            let plan = format!("EXPLAIN QUERY PLAN {}", sql(template, shelf, among));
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
