//! Search by meaning: a model gives every stretch of a passage a point, and the stretches nearest to the question's point
//! are its hits. "Der Vertrag endet" lies near "Vertragsende", which no search for words finds.

use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashSet};
use std::panic::resume_unwind;

use rusqlite::blob::{Blob, ZeroBlob};
use rusqlite::{params, Connection, OptionalExtension, MAIN_DB};

use crate::shelf::{Shelf, Texts};
use crate::title::{self, title};
use crate::words::goes_on;
use crate::{Knowledge, KnowledgeError, LocalEmbedder};

/// The signs pick so many points of each shelf, and their bytes put these in order. Each costs a read somewhere on the disk.
const CANDIDATES: usize = 1_000;
/// So many threads read the points: after a start of the computer a single one waits for the disk most of the time.
const READERS: usize = 4;
/// Points in one block of `meaning_signs`: four megabytes, which a disk reads without a jump.
pub(crate) const BLOCK: i64 = 32_768;
/// What stands before the signs of a point: the number of its text, 0 where no point is.
const CONTENT_BYTES: usize = 8;
/// A small computer reads about 3,000 letters a second, and a search has two.
const QUESTION_CHARS: usize = 600;

/// Added in layout 2. An index without points is searched by words alone.
pub(crate) const SCHEMA: &str = "
CREATE TABLE meaning_model(             -- one row, a `MeaningModel`: points made in two ways cannot be compared
    id INTEGER PRIMARY KEY CHECK (id = 1),
    name TEXT NOT NULL,
    digest TEXT NOT NULL,
    question_prefix TEXT NOT NULL,
    passage_prefix TEXT NOT NULL,
    near_enough REAL NOT NULL,
    stretch INTEGER NOT NULL,
    numbers INTEGER NOT NULL);          -- of one point
CREATE TABLE meaning(                   -- one row per point
    id INTEGER PRIMARY KEY,
    passage_id INTEGER NOT NULL REFERENCES passage(id),
    start INTEGER NOT NULL,             -- the byte of the passage its stretch begins at
    numbers BLOB NOT NULL);             -- one byte per number
CREATE INDEX meaning_passage ON meaning(passage_id);
CREATE TABLE meaning_signs(             -- read whole for every question, so it lies in blocks and not between the large rows
    id INTEGER PRIMARY KEY,             -- the number of a point is this * 32768 + its place in the block
    points BLOB NOT NULL);              -- for each place the text's number, then one bit per number of the point
CREATE TABLE meaning_failed(            -- passages the model gives no point for
    passage_id INTEGER PRIMARY KEY REFERENCES passage(id),
    why TEXT NOT NULL);
";

/// What the points of an index depend on. It is stored beside them, and an index refuses another one.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MeaningModel {
    pub(crate) name: String,
    /// As its server reports it, empty when it reports none.
    pub(crate) digest: String,
    pub(crate) question_prefix: String,
    /// What stands before a passage, with [`TITLE`] where the model wants one: so an index says how it was made.
    pub(crate) passage_prefix: String,
    /// A stretch less near than this to the question is about something else.
    pub(crate) near_enough: f32,
    /// The longest text of one point, in letters.
    pub(crate) stretch: usize,
}

/// The place of the title in a [`MeaningModel::passage_prefix`].
const TITLE: &str = "{title}";

impl MeaningModel {
    pub(crate) fn wants_title(&self) -> bool {
        self.passage_prefix.contains(TITLE)
    }

    /// A stretch as the model gets it; `path` leads to the file it stands in.
    pub(crate) fn passage(&self, path: Option<&str>, stretch: &str) -> String {
        let title = title(path.unwrap_or_default());
        self.passage_prefix.replacen(TITLE, &title, 1) + stretch
    }

    /// How near counts as a hit matters to a search and to no point, so it may change without days of work.
    fn makes_same_points(&self, other: &Self) -> bool {
        let near_enough = other.near_enough;
        *other
            == Self {
                near_enough,
                ..self.clone()
            }
    }

    /// Refuses points of `now` in an index with points of this one, and the other way round.
    pub(crate) fn must_be(&self, now: &Self) -> Result<(), KnowledgeError> {
        if self.name != now.name {
            Err(KnowledgeError::OtherMeaning(self.name.clone()))
        } else if !self.makes_same_points(now) {
            Err(KnowledgeError::MeaningChanged(self.name.clone()))
        } else {
            Ok(())
        }
    }
}

/// How many passages have their points, and by which model.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Meaning {
    /// Empty before the first [`Knowledge::understand`].
    pub model: Option<String>,
    /// The model that is set, by the same way of writing its name; another one finds nothing by meaning.
    pub asked: Option<String>,
    pub passages: u64,
    /// Those with points that are up to date: after a renaming the old ones are used until there are new ones.
    pub understood: u64,
    /// Passages the model gives no point for, counted by its reason.
    pub failed: BTreeMap<String, u64>,
    /// The points are of this model, but made in another way than today's. They have to be made anew.
    pub is_outdated: bool,
}

/// A passage with its points, each with the byte its stretch begins at.
pub(crate) struct Pointed {
    pub(crate) passage: i64,
    pub(crate) content: i64,
    /// Where the file of its title lies, for a model that wants one.
    pub(crate) path: Option<String>,
    pub(crate) points: Vec<(usize, Vec<f32>)>,
}

/// A question as the model for meaning sees it.
pub(crate) struct Asked {
    pub(crate) point: Vec<f32>,
    pub(crate) near_enough: f32,
}

/// A passage that says something like the question.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Near {
    pub(crate) passage: i64,
    /// The byte its nearest stretch begins at.
    pub(crate) start: usize,
    pub(crate) nearness: f32,
}

/// One bit per number, filled up to whole words of 64 bits.
fn signs(point: &[f32]) -> Vec<u8> {
    let word = |numbers: &[f32]| {
        let bits = numbers.iter().enumerate();
        bits.map(|(at, number)| u64::from(*number > 0.0) << at)
            .sum::<u64>()
    };
    point
        .chunks(64)
        .flat_map(|numbers| word(numbers).to_le_bytes())
        .collect()
}

/// One byte per number, the largest at 127; the length is lost, and nearness needs none.
fn small(point: &[f32]) -> Vec<u8> {
    let largest = point
        .iter()
        .fold(f32::MIN_POSITIVE, |most, n| most.max(n.abs()));
    let byte = |number: &f32| (number / largest * 127.0).round() as i8;
    point
        .iter()
        .map(|number| byte(number).cast_unsigned())
        .collect()
}

/// In how many signs two points differ.
fn apart(a: &[u8], b: &[u8]) -> u32 {
    let (a, b) = (a.as_chunks::<8>().0, b.as_chunks::<8>().0);
    let pairs = a.iter().zip(b);
    pairs
        .map(|(a, b)| (u64::from_le_bytes(*a) ^ u64::from_le_bytes(*b)).count_ones())
        .sum()
}

/// The cosine of the angle between the question and a stored point: 1 for the same direction.
fn nearness(question: &[f32], stored: &[u8]) -> f32 {
    let (mut product, mut length) = (0.0, 0.0);
    for (a, b) in question.iter().zip(stored) {
        let b = f32::from(b.cast_signed());
        product += a * b;
        length += b * b;
    }
    product / length.sqrt().max(f32::MIN_POSITIVE)
}

/// The points with the fewest differing signs so far, at most `room` of them.
struct Nearest {
    room: usize,
    heap: BinaryHeap<(u32, i64)>,
}

impl Nearest {
    fn new(room: usize) -> Self {
        Self {
            room,
            heap: BinaryHeap::with_capacity(room),
        }
    }

    fn offer(&mut self, apart: u32, point: i64) {
        let new = (apart, point);
        if self.heap.len() < self.room {
            self.heap.push(new);
        } else if let Some(mut farthest) = self.heap.peek_mut().filter(|most| new < **most) {
            *farthest = new;
        }
    }
}

/// The model whose points the index holds, and how many numbers each has.
pub(crate) fn stored(db: &Connection) -> Result<Option<(MeaningModel, usize)>, KnowledgeError> {
    let mut row = db.prepare_cached(
        "SELECT name, digest, question_prefix, passage_prefix, near_enough, stretch, numbers FROM meaning_model",
    )?;
    let model = row.query_row([], |row| {
        let model = MeaningModel {
            name: row.get(0)?,
            digest: row.get(1)?,
            question_prefix: row.get(2)?,
            passage_prefix: row.get(3)?,
            near_enough: row.get(4)?,
            stretch: row.get(5)?,
        };
        Ok((model, row.get(6)?))
    });
    Ok(model.optional()?)
}

/// The nearest points of each shelf in every [`READERS`]th block, from block `part` on.
fn scan(
    db: &Connection,
    wanted: &[u8],
    texts: &Texts,
    part: usize,
) -> Result<[Nearest; 2], KnowledgeError> {
    let mut nearest = Shelf::BOTH.map(|_| Nearest::new(CANDIDATES));
    let mut blocks =
        db.prepare_cached("SELECT id * ?1, points FROM meaning_signs WHERE id % ?2 = ?3")?;
    let mut blocks = blocks.query(params![BLOCK, READERS, part])?;
    while let Some(block) = blocks.next()? {
        let points = block.get_ref(1)?.as_blob().map_err(rusqlite::Error::from)?;
        let points = points.chunks_exact(CONTENT_BYTES + wanted.len());
        for (point, record) in (block.get(0)?..).zip(points) {
            let Some((content, signs)) = record.split_first_chunk() else {
                break;
            };
            if let Some(shelf) = texts.shelf(i64::from_le_bytes(*content)) {
                nearest[shelf as usize].offer(apart(signs, wanted), point);
            }
        }
    }
    Ok(nearest)
}

/// How near these points really are to the question. One that was erased meanwhile is left out.
fn measured(
    db: &Connection,
    question: &Asked,
    points: &[(i64, Shelf)],
) -> Result<Vec<(Shelf, Near)>, KnowledgeError> {
    let mut numbers =
        db.prepare_cached("SELECT passage_id, start, numbers FROM meaning WHERE id = ?1")?;
    let near = points.iter().map(|(point, shelf)| {
        let near = numbers.query_row([point], |row| {
            Ok(Near {
                passage: row.get(0)?,
                start: row.get(1)?,
                nearness: nearness(&question.point, row.get_ref(2)?.as_blob()?),
            })
        });
        Ok(near.optional()?.map(|near| (*shelf, near)))
    });
    near.filter_map(Result::transpose).collect()
}

/// Each passage once, at its nearest stretch, the nearest passage first.
fn in_order(mut near: Vec<Near>) -> Vec<Near> {
    near.sort_by(|a, b| {
        let order = b.nearness.total_cmp(&a.nearness);
        order.then((a.passage, a.start).cmp(&(b.passage, b.start)))
    });
    let mut passages = HashSet::new();
    near.retain(|near| passages.insert(near.passage));
    near
}

/// The blocks of signs, open at one of them.
struct Blocks<'a> {
    db: &'a Connection,
    /// The bytes of one point.
    width: usize,
    open: Option<(i64, Blob<'a>)>,
}

impl<'a> Blocks<'a> {
    fn new(db: &'a Connection, numbers: usize) -> Self {
        Self {
            db,
            width: CONTENT_BYTES + signs(&vec![0.0; numbers]).len(),
            open: None,
        }
    }

    /// Writes one point's place, all of it.
    fn write(&mut self, point: i64, record: &[u8]) -> Result<(), KnowledgeError> {
        let (block, place) = (point / BLOCK, (point % BLOCK) as usize);
        let blob = match self.open.take() {
            Some((open, blob)) if open == block => blob,
            _ => {
                // Whole from the start: SQLite then takes its pages one after the other.
                let bytes = ZeroBlob(BLOCK as u64 * self.width as u64);
                self.db
                    .prepare_cached("INSERT OR IGNORE INTO meaning_signs VALUES (?1, ?2)")?
                    .execute(params![block, bytes])?;
                self.db
                    .blob_open(MAIN_DB, "meaning_signs", "points", block, false)?
            }
        };
        let (_, blob) = self.open.insert((block, blob));
        Ok(blob.write_all_at(record, place * self.width)?)
    }
}

/// How many numbers a point of the index has; its first ones, with `numbers` each, decide it.
fn numbers_of(
    db: &Connection,
    model: &MeaningModel,
    numbers: usize,
) -> Result<usize, KnowledgeError> {
    if let Some((known, numbers)) = stored(db)? {
        known.must_be(model)?;
        return Ok(numbers);
    }
    db.execute(
        "INSERT INTO meaning_model VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            model.name,
            model.digest,
            model.question_prefix,
            model.passage_prefix,
            model.near_enough,
            model.stretch,
            numbers
        ],
    )?;
    Ok(numbers)
}

/// Writes the points of some passages of the index, in the place of older ones.
pub(crate) fn keep(
    db: &Connection,
    model: &MeaningModel,
    passages: &[Pointed],
) -> Result<(), KnowledgeError> {
    let points = passages.iter().flat_map(|passage| &passage.points);
    let Some(numbers) = points.clone().next().map(|(_, point)| point.len()) else {
        return Ok(());
    };
    let known = numbers_of(db, model, numbers)?;
    if points.clone().any(|(_, point)| point.len() != known) {
        return Err(KnowledgeError::MeaningChanged(model.name.clone()));
    }
    let next = "SELECT ifnull(max(id) + 1, 0) FROM meaning";
    let mut next: i64 = db.query_row(next, [], |row| row.get(0))?;
    let mut row =
        db.prepare_cached("INSERT OR REPLACE INTO meaning VALUES (?1, ?2, ?3, ?4, ?5)")?;
    let mut blocks = Blocks::new(db, known);
    let mut renamed = BTreeSet::new();
    for passage in passages {
        let path = passage.path.as_deref();
        let title = path.map(|path| title::number(db, passage.content, path));
        let title = title.transpose()?;
        let mut old = points_of(db, passage.passage)?;
        if !old.is_empty() {
            renamed.insert(passage.content);
        }
        // A text is cut the same way every time, so the new points fill the places of the old ones.
        if old.len() != passage.points.len() {
            erase(db, &[passage.passage])?;
            old.clear();
        }
        let mut old = old.into_iter();
        for (start, point) in &passage.points {
            let place = old.next().unwrap_or(next);
            next = next.max(place + 1);
            row.execute(params![place, passage.passage, start, small(point), title])?;
            let mut record = passage.content.to_le_bytes().to_vec();
            record.extend(signs(point));
            blocks.write(place, &record)?;
        }
    }
    renamed
        .into_iter()
        .try_for_each(|content| title::forget_unused(db, content))
}

/// The numbers of a passage's points, in the order of its stretches.
fn points_of(db: &Connection, passage: i64) -> Result<Vec<i64>, KnowledgeError> {
    let mut points =
        db.prepare_cached("SELECT id FROM meaning WHERE passage_id = ?1 ORDER BY id")?;
    let points = points.query_map([passage], |row| row.get(0))?;
    Ok(points.collect::<Result<_, _>>()?)
}

/// Erases the points of `passages`, for their text goes too: from a point its words can be guessed.
pub(crate) fn erase(db: &Connection, passages: &[i64]) -> Result<(), KnowledgeError> {
    if let Some((_, numbers)) = stored(db)? {
        let mut blocks = Blocks::new(db, numbers);
        let nothing = vec![0; blocks.width];
        for passage in passages {
            for point in points_of(db, *passage)? {
                blocks.write(point, &nothing)?;
            }
        }
    }
    for passage in passages {
        for table in ["meaning", "meaning_failed"] {
            db.prepare_cached(&format!("DELETE FROM {table} WHERE passage_id = ?1"))?
                .execute([passage])?;
        }
    }
    Ok(())
}

impl Knowledge {
    /// The same index with a model for meaning: [`Knowledge::understand`] and every search use it from now on.
    pub fn with_meaning(self, embedder: LocalEmbedder) -> Self {
        Self {
            embedder: Some(embedder),
            ..self
        }
    }

    /// The question's own point.
    pub(crate) fn point_of(
        &self,
        embedder: &LocalEmbedder,
        question: &str,
        before: Option<&str>,
    ) -> Result<Asked, KnowledgeError> {
        let stored = stored(&self.reader()?)?;
        let (model, numbers) = stored.ok_or(KnowledgeError::NothingUnderstood)?;
        let now = embedder.model()?;
        model.must_be(&now)?;
        let short = |text: &str| text.chars().take(QUESTION_CHARS).collect::<String>();
        let mut asked = model.question_prefix.clone();
        if let Some(before) = before.filter(|_| goes_on(question)) {
            asked += &short(before);
            asked.push(' ');
        }
        asked += &short(question);
        // A job that makes points beside it would make this one later.
        let _job_waits = self.answers.begin();
        let point = embedder.embed(&[asked])?.pop();
        let Some(point) = point.filter(|point| point.len() == numbers) else {
            return Err(KnowledgeError::MeaningChanged(model.name));
        };
        Ok(Asked {
            point,
            near_enough: now.near_enough,
        })
    }

    /// Does `work` for each part at the same time, each with a view of the index of its own.
    fn in_parts<T: Send>(
        &self,
        work: impl Fn(&Connection, usize) -> Result<T, KnowledgeError> + Sync,
    ) -> Result<Vec<T>, KnowledgeError> {
        let work = &work;
        std::thread::scope(|scope| {
            let start = |part| scope.spawn(move || work(&self.reader()?, part));
            let running: Vec<_> = (0..READERS).map(start).collect();
            let done = running.into_iter().map(|thread| {
                let done = thread.join();
                done.unwrap_or_else(|e| resume_unwind(e))
            });
            done.collect()
        })
    }

    /// For each shelf the passages near enough to the question, the nearest first. Only texts a search may
    /// show take part, so no other takes a place from them.
    pub(crate) fn nearest(&self, question: &Asked) -> Result<[Vec<Near>; 2], KnowledgeError> {
        let texts = &Texts::findable(&self.reader()?)?;
        let wanted = signs(&question.point);
        let mut nearest = Shelf::BOTH.map(|_| Nearest::new(CANDIDATES));
        for part in self.in_parts(|db, part| scan(db, &wanted, texts, part))? {
            for (nearest, part) in nearest.iter_mut().zip(part) {
                for (apart, point) in part.heap {
                    nearest.offer(apart, point);
                }
            }
        }
        let points = Shelf::BOTH.into_iter().zip(nearest);
        let mut points: Vec<(i64, Shelf)> = points
            .flat_map(|(shelf, nearest)| nearest.heap.into_iter().map(move |near| (near.1, shelf)))
            .collect();
        // In the order of the file a disk reads them faster.
        points.sort_unstable_by_key(|(point, _)| *point);
        let shares: Vec<_> = points
            .chunks(points.len().div_ceil(READERS).max(1))
            .collect();
        let mut near = Shelf::BOTH.map(|_| Vec::new());
        for part in self.in_parts(|db, part| {
            measured(db, question, shares.get(part).copied().unwrap_or_default())
        })? {
            for (shelf, passage) in part {
                if passage.nearness >= question.near_enough {
                    near[shelf as usize].push(passage);
                }
            }
        }
        Ok(near.map(in_order))
    }

    pub fn meaning(&self) -> Result<Meaning, KnowledgeError> {
        let mut db = self.reader()?;
        // One view of the index, so that the numbers belong together.
        let db = db.transaction()?;
        let count = |sql: &str| db.query_row(sql, [], |row| row.get(0));
        let mut failed = db.prepare("SELECT why, count(*) FROM meaning_failed GROUP BY why")?;
        let failed = failed.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        let with_points: u64 = count("SELECT count(DISTINCT passage_id) FROM meaning")?;
        // After a renaming the model may give a passage no new point: then it counts as failed.
        let failed_again: u64 = count(
            "SELECT count(*) FROM meaning_failed f
             WHERE EXISTS (SELECT 1 FROM meaning WHERE passage_id = f.passage_id)",
        )?;
        let renamed: u64 = count(&format!("SELECT count(*) FROM {}", title::renamed()))?;
        let model = stored(&db)?.map(|(model, _)| model);
        let asked = self.embedder.as_ref();
        let is_outdated = asked.zip(model.as_ref());
        Ok(Meaning {
            asked: asked.map(|asked| asked.name().into()),
            passages: count("SELECT count(*) FROM passage")?,
            understood: with_points - failed_again - renamed,
            failed: failed.collect::<Result<_, _>>()?,
            is_outdated: is_outdated.is_some_and(|(asked, model)| asked.makes_others(model)),
            model: model.map(|model| model.name),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A point with a third of its numbers turned around for every step of `seed`.
    fn point(seed: usize) -> Vec<f32> {
        (0..1_024)
            .map(|i| ((i * 37 + 11) % 101) as f32 / 101.0 - 0.5 + ((i * seed) % 7) as f32 * 0.1)
            .collect()
    }

    #[test]
    fn a_stored_point_keeps_its_direction() {
        for seed in 0..20 {
            let (a, b) = (point(seed), point(seed + 1));
            let length = |p: &[f32]| p.iter().map(|n| n * n).sum::<f32>().sqrt();
            let exact = a.iter().zip(&b).map(|(a, b)| a * b).sum::<f32>() / length(&a) / length(&b);
            let unit: Vec<f32> = a.iter().map(|n| n / length(&a)).collect();
            assert!((nearness(&unit, &small(&b)) - exact).abs() < 0.01, "{seed}");
        }
        // Every byte is used, however short the point is.
        assert_eq!(
            small(&[0.02, -0.01, 0.0]),
            [127, (-64_i8).cast_unsigned(), 0]
        );
    }

    #[test]
    fn signs_differ_where_the_numbers_do() {
        let (a, mut b) = (point(3), point(3));
        assert_eq!(apart(&signs(&a), &signs(&b)), 0);
        for at in [0, 7, 8, 500, 1_023] {
            b[at] = -b[at];
        }
        assert_eq!(apart(&signs(&a), &signs(&b)), 5);
        // A length that is no multiple of 64 bits loses nothing either.
        assert_eq!(apart(&signs(&[1.0; 77]), &signs(&[-1.0; 77])), 77);
    }

    #[test]
    fn the_nearest_stay_and_of_equals_the_first() {
        let mut nearest = Nearest::new(3);
        for (point, apart) in [9, 4, 7, 7, 8, 2, 7].into_iter().enumerate() {
            nearest.offer(apart, point as i64);
        }
        assert_eq!(nearest.heap.into_sorted_vec(), [(2, 5), (4, 1), (7, 2)]);
    }
}
