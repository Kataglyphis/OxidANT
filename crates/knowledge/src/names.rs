//! The files a question speaks of, by their names, folders, kinds and dates. A count or a list is only as good as this
//! set, so it says which of the question's words it could not place.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use kataglyphis_text::CancelToken;
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::cues;
use crate::days::{in_name, in_text, Day};
use crate::plan::{Need, Plan, Wish, Word};
use crate::prompt::reads_like_orders;
use crate::shelf::Shelf;
use crate::sources::{file_from, FileRef, FILE_COLUMNS, FINDABLE};
use crate::words::{fold, tokens, Term};
use crate::{prompt, KnowledgeError};

/// The dates of so many files are looked up in their texts; of more only the names and the disk are asked.
const DATED_BY_TEXT: usize = 2_000;
/// A name of fewer letters stands in too many longer words: "Auto" in "Automat".
const PART_CHARS: usize = 5;

/// When the steps of a question have to end: at a stop, or when their time is over.
#[derive(Clone)]
pub(crate) struct Clock {
    pub(crate) cancel: CancelToken,
    pub(crate) until: Instant,
}

impl Clock {
    pub(crate) fn is_over(&self) -> bool {
        self.cancel.is_cancelled() || Instant::now() >= self.until
    }
}

/// A file with what a step has to know about it.
#[derive(Debug, Clone)]
pub(crate) struct Known {
    pub(crate) file: FileRef,
    /// Its text, if it was read.
    pub(crate) text: Option<(i64, Shelf)>,
    pub(crate) day: Day,
}

/// The files a plan speaks of.
#[derive(Debug, Default)]
pub(crate) struct FileSet {
    /// The oldest first.
    pub(crate) files: Vec<Known>,
    /// The question's own words no file of the set has in its name.
    pub(crate) left: Vec<Word>,
    /// The words that stand in the files' texts, where no name holds them.
    pub(crate) by_text: Vec<String>,
    /// The folder the question names, as its files spell it.
    pub(crate) folder: Option<String>,
    /// Files no text is known of, so that `by_text` cannot tell whether they belong.
    pub(crate) unread: usize,
    /// The files in the folder and of the kind the question names, whatever their time; `None` without such a limit.
    limits: Option<HashSet<i64>>,
}

type Ids = Rc<HashSet<i64>>;

/// The names in an index, looked at for one question.
pub(crate) struct Names<'a> {
    db: &'a Connection,
    clock: &'a Clock,
    all: f64,
    by_term: HashMap<String, Ids>,
}

impl<'a> Names<'a> {
    pub(crate) fn new(db: &'a Connection, clock: &'a Clock) -> Result<Self, KnowledgeError> {
        let all: i64 = db.query_row("SELECT count(*) FROM file", [], |row| row.get(0))?;
        Ok(Self {
            db,
            clock,
            all: all.max(1) as f64,
            by_term: HashMap::new(),
        })
    }

    fn ids(&self, sql: &str, value: &dyn rusqlite::ToSql) -> Result<HashSet<i64>, KnowledgeError> {
        let mut rows = self.db.prepare_cached(sql)?;
        let ids = rows.query_map([value], |row| row.get(0))?;
        Ok(ids.collect::<Result<_, _>>()?)
    }

    /// The files whose name or folder holds `term`. A German compound is met by its beginning, but only when nothing
    /// holds the whole: "Zahnarztbesuch" by "Zahnarzt 2024.pdf".
    pub(crate) fn named(&mut self, term: &Term) -> Result<Ids, KnowledgeError> {
        let query = term.query();
        if let Some(known) = self.by_term.get(&query) {
            return Ok(known.clone());
        }
        let sql = format!(
            "SELECT f.id FROM file_name n CROSS JOIN file f ON f.id = n.rowid CROSS JOIN source s ON s.id = f.source_id
             WHERE n.file_name MATCH ?1 AND {FINDABLE}"
        );
        let mut found = self.ids(&sql, &query)?;
        if let ([word], true, true) = (&term.spellings[0][..], term.prefix, found.is_empty()) {
            let ends = word.char_indices().map(|(at, _)| at).skip(PART_CHARS);
            let parts: Vec<String> = ends.map(|end| format!("\"{}\"", &word[..end])).collect();
            if !parts.is_empty() {
                found = self.ids(&sql, &format!("name : ({})", parts.join(" OR ")))?;
            }
        }
        let found = Rc::new(found);
        self.by_term.insert(query, found.clone());
        Ok(found)
    }

    /// How much it says that a name holds `term`: a word in every name tells no file from another.
    pub(crate) fn worth(&mut self, term: &Term) -> Result<f64, KnowledgeError> {
        let files = self.named(term)?.len().max(1);
        Ok((self.all / files as f64).ln())
    }

    /// The files in a folder of this name, wherever it lies, with the folder's own spelling.
    fn folder(&self, words: &[String]) -> Result<Option<(String, HashSet<i64>)>, KnowledgeError> {
        let mut rows = self.db.prepare_cached(&format!(
            "SELECT f.id, f.path FROM file_name n CROSS JOIN file f ON f.id = n.rowid
                CROSS JOIN source s ON s.id = f.source_id WHERE n.file_name MATCH ?1 AND {FINDABLE}"
        ))?;
        let mut rows = rows.query([format!("folder : \"{}\"", words.join(" "))])?;
        let (mut name, mut files) = (None, HashSet::new());
        // Many files lie in the same few folders, and folding a name takes longer than comparing it.
        let mut known: HashMap<String, bool> = HashMap::new();
        while let Some(row) = rows.next()? {
            let path = row.get_ref(1)?.as_str().map_err(rusqlite::Error::from)?;
            let folders = path.rsplit_once('/').map_or("", |(folders, _)| folders);
            for part in folders.split('/') {
                let is_it = known.get(part).copied().unwrap_or_else(|| {
                    let own = tokens(part).into_iter().map(|(_, word)| word);
                    let is_it = own.eq(words.iter().cloned());
                    known.insert(part.into(), is_it);
                    is_it
                });
                if is_it {
                    name.get_or_insert_with(|| part.to_string());
                    files.insert(row.get(0)?);
                }
            }
        }
        Ok(name.map(|name| (name, files)))
    }

    /// The files the question limits itself to by a folder or a kind; `None` when it names neither.
    fn limits(
        &self,
        plan: &Plan,
    ) -> Result<(Option<HashSet<i64>>, Option<String>), KnowledgeError> {
        let (mut limits, mut name) = (None, None);
        for (words, is_called) in &plan.folders {
            // "In London" beside a second question limits only the first one.
            if plan.is_double && !is_called {
                continue;
            }
            if let Some((folder, files)) = self.folder(words)? {
                (limits, name) = (Some(files), Some(folder));
                break;
            }
        }
        // "The photo of the cat" may be a page about it: only a count or a list means the kind.
        let is_set = matches!(plan.need, Need::Count | Need::List);
        if let Some(kind) = plan.kind.filter(|_| is_set) {
            let sql = format!(
                "SELECT f.id FROM file f JOIN source s ON s.id = f.source_id WHERE f.kind = ?1 AND {FINDABLE}"
            );
            let files = self.ids(&sql, &kind)?;
            limits = Some(match limits {
                Some(limits) => limits.intersection(&files).copied().collect(),
                None => files,
            });
        }
        Ok((limits, name))
    }

    /// The files with these numbers that lie in the plan's time, the oldest first.
    pub(crate) fn known(
        &self,
        ids: &HashSet<i64>,
        plan: &Plan,
    ) -> Result<Vec<Known>, KnowledgeError> {
        let sql = format!(
            "SELECT {FILE_COLUMNS}, c.id, c.shelf FROM file f JOIN source s ON s.id = f.source_id
                LEFT JOIN content c ON c.id = f.content_id AND f.state = 'read' WHERE f.id = ?1 AND {FINDABLE}"
        );
        let mut row = self.db.prepare_cached(&sql)?;
        let by_text = ids.len() <= DATED_BY_TEXT;
        let mut files = Vec::new();
        for id in ids {
            if self.clock.is_over() {
                break;
            }
            let Some((file, text)) = row.query_row([id], with_text).optional()? else {
                continue;
            };
            let day = self.day(&file, text.filter(|_| by_text))?;
            let is_in_time = (plan.years.is_empty() || plan.years.contains(&day.year))
                && (plan.month.is_none() || plan.month == day.month);
            if is_in_time {
                files.push(Known { file, text, day });
            }
        }
        files.sort_by(|a, b| {
            let key = |known: &Known| (known.day.last(), known.file.mtime_ns);
            key(a)
                .cmp(&key(b))
                .then_with(|| a.file.path.cmp(&b.file.path))
        });
        Ok(files)
    }

    fn day(&self, file: &FileRef, text: Option<(i64, Shelf)>) -> Result<Day, KnowledgeError> {
        let name = file.path.rsplit('/').next().unwrap_or(&file.path);
        if let Some(day) = in_name(name) {
            return Ok(day);
        }
        let first = text.map(|(content, shelf)| self.first_piece(content, shelf));
        let day = first
            .transpose()?
            .flatten()
            .and_then(|(_, text)| in_text(&text));
        Ok(day.unwrap_or_else(|| Day::of_time(file.mtime_ns)))
    }

    /// The first piece of a text, with its number.
    pub(crate) fn first_piece(
        &self,
        content: i64,
        shelf: Shelf,
    ) -> Result<Option<(i64, String)>, KnowledgeError> {
        let mut row = self.db.prepare_cached(&format!(
            "SELECT p.id, t.text FROM passage p CROSS JOIN {} t ON t.rowid = p.id
             WHERE p.content_id = ?1 ORDER BY p.page, p.part LIMIT 1",
            shelf.table()
        ))?;
        let first = row.query_row([content], |row| Ok((row.get(0)?, row.get(1)?)));
        Ok(first.optional()?)
    }

    /// The texts that hold `term` somewhere.
    fn texts_with(&self, term: &Term) -> Result<HashSet<i64>, KnowledgeError> {
        let mut texts = HashSet::new();
        for shelf in Shelf::BOTH {
            texts.extend(self.ids(
                &format!(
                    "SELECT p.content_id FROM {0} t CROSS JOIN passage p ON p.id = t.rowid WHERE t.{0} MATCH ?1",
                    shelf.table()
                ),
                &term.query(),
            )?);
        }
        Ok(texts)
    }

    /// The files a plan speaks of.
    pub(crate) fn set(&mut self, plan: &Plan) -> Result<FileSet, KnowledgeError> {
        let (limits, folder) = self.limits(plan)?;
        let subject = subject(plan, folder.as_deref());
        let mut candidates = HashSet::new();
        for word in &subject {
            let named = self.named(&word.term)?;
            let inside = named
                .iter()
                .filter(|id| limits.as_ref().is_none_or(|l| l.contains(id)));
            candidates.extend(inside);
        }
        if !candidates.is_empty() {
            let files = self.known(&candidates, plan)?;
            if !files.is_empty() {
                let (files, left) = if plan.follows {
                    self.own_first(files, &subject, plan)?
                } else {
                    self.fitting(files, subject)?
                };
                return Ok(FileSet {
                    files,
                    left,
                    folder,
                    limits,
                    ..FileSet::default()
                });
            }
        }
        let files = match &limits {
            Some(limits) => self.known(limits, plan)?,
            None => Vec::new(),
        };
        let set = FileSet {
            files,
            left: subject,
            folder,
            limits,
            ..FileSet::default()
        };
        // In a folder of receipts nothing is called a receipt; of mails the words say which are meant.
        if plan.kind.is_some() && !set.left.is_empty() {
            return self.by_text(set);
        }
        Ok(set)
    }

    /// The files that hold every word some file holds, else those that hold what says most.
    fn fitting(
        &mut self,
        files: Vec<Known>,
        subject: Vec<Word>,
    ) -> Result<(Vec<Known>, Vec<Word>), KnowledgeError> {
        let mut held = vec![(0.0, 0_usize); files.len()];
        let mut usable = 0;
        for word in &subject {
            let (named, worth) = (self.named(&word.term)?, self.worth(&word.term)?);
            let mut is_usable = false;
            for (file, held) in files.iter().zip(&mut held) {
                if named.contains(&i64::from(file.file.id)) {
                    held.0 += worth;
                    held.1 += 1;
                    is_usable = true;
                }
            }
            usable += usize::from(is_usable);
        }
        let has_all = held.iter().any(|(_, words)| *words == usable);
        let most = held.iter().map(|(worth, _)| *worth).fold(0.0, f64::max);
        let fits = |(worth, words): &(f64, usize)| match has_all {
            true => *words == usable,
            false => *worth > most - 0.01,
        };
        let files = files.into_iter().zip(&held).filter(|(_, held)| fits(held));
        let mut files: Vec<Known> = files.map(|(file, _)| file).collect();
        let mut left = Vec::new();
        for word in subject {
            let named = self.named(&word.term)?;
            let is_in = |known: &Known| named.contains(&i64::from(known.file.id));
            if files.first().is_some_and(is_in) {
                continue;
            }
            // "The bills for power" are called "Stromrechnung": no search by beginnings meets the end of a compound.
            let end = &word.term.spellings[0].join(" ");
            let ends = |known: &Known| {
                let name = known.file.path.rsplit('/').next().unwrap_or_default();
                end.len() >= PART_CHARS && fold(name).contains(end.as_str())
            };
            if files.iter().any(ends) {
                files.retain(ends);
            } else {
                left.push(word);
            }
        }
        Ok((files, left))
    }

    /// For a question that goes on: its own words choose, and those it took along only narrow the choice down.
    fn own_first(
        &mut self,
        mut files: Vec<Known>,
        subject: &[Word],
        plan: &Plan,
    ) -> Result<(Vec<Known>, Vec<Word>), KnowledgeError> {
        let mut left = Vec::new();
        for word in subject {
            let named = self.named(&word.term)?;
            let is_in = |known: &Known| named.contains(&i64::from(known.file.id));
            if files.iter().any(is_in) {
                files.retain(is_in);
            } else if plan.words[..plan.own].contains(word) {
                left.push(word.clone());
            }
        }
        Ok((files, left))
    }

    /// Of files that were limited by their kind those whose text holds the question's words.
    fn by_text(&self, mut set: FileSet) -> Result<FileSet, KnowledgeError> {
        let mut left = Vec::new();
        let unread = set.files.len() - set.read().count();
        for word in std::mem::take(&mut set.left) {
            let texts = self.texts_with(&word.term)?;
            let holds = |known: &Known| known.text.is_some_and(|(text, _)| texts.contains(&text));
            if set.files.iter().any(holds) {
                set.unread = unread;
                set.files.retain(holds);
                set.by_text.push(word.written);
            } else {
                left.push(word);
            }
        }
        set.left = left;
        Ok(set)
    }

    /// Files that were not read and whose name holds at least as much of the question as any of the `shown` texts.
    pub(crate) fn unread(
        &mut self,
        plan: &Plan,
        set: &FileSet,
        shown: &[String],
    ) -> Result<Vec<FileRef>, KnowledgeError> {
        /// A word in one of twenty names is a chance hit.
        const SAYS_ENOUGH: f64 = 3.0;
        const LOOKED_AT: i64 = 200;
        let subject = subject(plan, set.folder.as_deref());
        if subject.is_empty() {
            return Ok(Vec::new());
        }
        let any: Vec<String> = subject.iter().map(|word| word.term.query()).collect();
        let sql = format!(
            "SELECT f.id FROM file_name n CROSS JOIN file f ON f.id = n.rowid CROSS JOIN source s ON s.id = f.source_id
             WHERE n.file_name MATCH ?1 AND f.state NOT IN ('read', 'empty') AND {FINDABLE}
                AND f.kind NOT IN ('photo', 'sound', 'film', 'other') ORDER BY n.rank LIMIT ?2"
        );
        let mut rows = self.db.prepare_cached(&sql)?;
        let ids = rows.query_map(params![any.join(" OR "), LOOKED_AT], |row| row.get(0))?;
        let mut ids: HashSet<i64> = ids.collect::<Result<_, _>>()?;
        ids.retain(|id| set.limits.as_ref().is_none_or(|limits| limits.contains(id)));
        let files = self.known(&ids, plan)?;
        let shown: Vec<_> = shown.iter().map(|text| tokens(text)).collect();
        let (mut found, mut said) = (vec![0.0; shown.len()], vec![0.0; files.len()]);
        for word in &subject {
            let (named, worth) = (self.named(&word.term)?, self.worth(&word.term)?);
            for (text, found) in shown.iter().zip(&mut found) {
                if (0..text.len()).any(|at| word.term.matches(&text[at..])) {
                    *found += worth;
                }
            }
            for (known, said) in files.iter().zip(&mut said) {
                if named.contains(&i64::from(known.file.id)) {
                    *said += worth;
                }
            }
        }
        let most = found.into_iter().fold(0.0, f64::max);
        // Among a dozen files a word in one name alone says all it can.
        let enough = SAYS_ENOUGH.min(self.all.ln() - 0.01);
        let files = files.into_iter().map(|known| known.file);
        let scored = said.into_iter().zip(files);
        let scored = scored.filter(|(said, _)| *said > enough && *said >= most);
        let mut scored: Vec<(f64, FileRef)> = scored.collect();
        scored.sort_by(|a, b| b.0.total_cmp(&a.0));
        Ok(scored.into_iter().map(|(_, file)| file).collect())
    }
}

fn with_text(row: &Row<'_>) -> rusqlite::Result<(FileRef, Option<(i64, Shelf)>)> {
    let shelf: Option<String> = row.get(9)?;
    let text: Option<i64> = row.get(8)?;
    let text = text.zip(shelf.map(|shelf| Shelf::named(&shelf)));
    Ok((file_from(row)?, text))
}

/// The words that tell one file from another, without the folder and the kind the question limits itself to.
pub(crate) fn subject(plan: &Plan, folder: Option<&str>) -> Vec<Word> {
    let folder: Vec<String> = tokens(&fold(folder.unwrap_or_default()))
        .into_iter()
        .map(|(_, word)| word)
        .collect();
    let is_set = matches!(plan.need, Need::Count | Need::List);
    let says_which = |word: &&Word| {
        let own = word.term.spellings[0].join(" ");
        !cues::is_any_file(&own)
            && !folder.contains(&own)
            && !(is_set && plan.kind.is_some() && cues::kind(&own).is_some())
    };
    plan.words.iter().filter(says_which).cloned().collect()
}

impl FileSet {
    /// Whether the question limits itself to a folder.
    pub(crate) fn limits(&self) -> Option<&HashSet<i64>> {
        self.limits.as_ref()
    }

    /// What to do with these files. A need they do not bear out is dropped: "how many eggs" counts no files.
    pub(crate) fn need(&self, plan: &Plan) -> Need {
        let is_counted = |word: &&Word| plan.counted.as_deref().is_some_and(|own| word.is(own));
        let rest = self.left.iter().filter(|word| !is_counted(word)).count();
        match plan.need {
            Need::Count => {
                let counted = plan.counted.as_deref();
                let names_files = counted.is_none_or(|word| {
                    cues::is_any_file(word)
                        || cues::kind(word).is_some()
                        || !self.left.iter().any(|left| left.is(word))
                });
                // In a folder even an unknown word can only mean its files.
                let is_known = names_files || self.folder.is_some();
                let fits = is_known && rest == 0 && !self.files.is_empty();
                if fits {
                    Need::Count
                } else {
                    Need::Plain
                }
            }
            Need::List => {
                let is_place = self.folder.is_some() || plan.kind.is_some() || self.is_any(plan);
                let fits = match plan.wish {
                    Wish::Sure => true,
                    Wish::Maybe => self.left.is_empty(),
                    Wish::Hardly => self.left.is_empty() && is_place,
                };
                if fits && self.files.len() >= 2 {
                    Need::List
                } else {
                    Need::Plain
                }
            }
            Need::Newest | Need::Oldest if self.files.len() < 2 => Need::Plain,
            need => need,
        }
    }

    /// Whether the question asks for "files", whatever they are about.
    fn is_any(&self, plan: &Plan) -> bool {
        let said = tokens(&plan.base);
        said.iter().any(|(_, word)| cues::is_any_file(word))
    }

    pub(crate) fn read(&self) -> impl DoubleEndedIterator<Item = &Known> {
        self.files.iter().filter(|known| known.text.is_some())
    }
}

/// Whether a text cannot vouch for what its file is about, since it speaks to a model.
pub(crate) fn is_doubtful(text: &str) -> bool {
    reads_like_orders(text) || prompt::without_orders(text).len() < text.len()
}
