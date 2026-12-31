//! The files a question speaks of, by their names, folders, kinds and dates. A count or a list is only as good as this
//! set, so it says which of the question's words it could not place.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use kataglyphis_text::CancelToken;
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::called::{are_papers, called, is_nothing_else, Called};
use crate::cues;
use crate::days::{in_name, in_text, Day};
use crate::plan::{Need, Plan, Wish, Word};
use crate::prompt::reads_like_orders;
use crate::shelf::Shelf;
use crate::sources::{file_from, FileRef, FILE_COLUMNS, FINDABLE};
use crate::steps::MOST_ROWS;
use crate::words::{fold, tokens, Term, ENDINGS};
use crate::{prompt, KnowledgeError};

/// The dates of so many files are looked up in their texts; of more only the names and the disk are asked.
const DATED_BY_TEXT: usize = 2_000;
/// More files than are counted.
pub(crate) const MANY: usize = usize::MAX;
/// A name of fewer letters stands in too many longer words: "Auto" in "Automat".
const PART_CHARS: usize = 5;
/// A loose name only decides between files the question's own words leave equal.
const LOOSE_SHARE: f64 = 0.01;
/// More words that end alike tell nothing any more.
const MOST_COMPOUNDS: usize = 200;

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

impl Known {
    fn id(&self) -> i64 {
        self.file.id.into()
    }
}

/// Which words of a question a file holds, by their places in it, and how much they say together.
#[derive(Debug, Clone, Default)]
struct Held {
    worth: f64,
    by_name: Vec<usize>,
    by_text: Vec<usize>,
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
    /// The question calls it a folder; "on holiday in Rome" may only seem to name one.
    pub(crate) is_folder_called: bool,
    /// The files these are of when only the names count.
    pub(crate) among: usize,
    /// Files no text is known of, so that `by_text` cannot tell whether they belong.
    pub(crate) unread: usize,
    /// The files in the folder and of the kind the question names, whatever their time; `None` without such a limit.
    limits: Option<HashSet<i64>>,
    /// The least any of the files is called of what the question counts; `None` when one is not called so at all.
    called: Option<Called>,
}

type Ids = Rc<HashSet<i64>>;

/// The names in an index, looked at for one question.
pub(crate) struct Names<'a> {
    db: &'a Connection,
    clock: &'a Clock,
    all: f64,
    by_term: HashMap<String, Ids>,
    /// The long words of all names, read when first needed.
    words: Option<Rc<Vec<String>>>,
}

impl<'a> Names<'a> {
    pub(crate) fn new(db: &'a Connection, clock: &'a Clock) -> Result<Self, KnowledgeError> {
        let all: i64 = db.query_row("SELECT count(*) FROM file", [], |row| row.get(0))?;
        Ok(Self {
            db,
            clock,
            all: all.max(1) as f64,
            by_term: HashMap::new(),
            words: None,
        })
    }

    /// The words of the names that end with one of `term`'s, as German calls a kind of contract: "Mietvertrag".
    fn compounds(&mut self, term: &Term) -> Result<Vec<String>, KnowledgeError> {
        // The forms of a short English word end other words: "rents" and "grandparents".
        let own = term.spellings.iter().filter(|_| term.prefix);
        let ends: Vec<&String> = own
            .chain(&term.kin)
            .chain(term.wide.iter().map(|(name, _)| name))
            .filter_map(|words| words.first().filter(|_| words.len() == 1))
            .filter(|word| word.len() >= PART_CHARS && word.chars().all(char::is_alphabetic))
            .collect();
        if ends.is_empty() {
            return Ok(Vec::new());
        }
        let words = match &self.words {
            Some(words) => words.clone(),
            None => {
                self.db.execute_batch(
                    "CREATE VIRTUAL TABLE IF NOT EXISTS temp.name_word USING fts5vocab(main, file_name, row)",
                )?;
                let sql = "SELECT term FROM temp.name_word WHERE length(term) > ?1 AND term > 'a'";
                let mut rows = self.db.prepare_cached(sql)?;
                let words = rows.query_map([PART_CHARS as i64], |row| row.get(0))?;
                let words = Rc::new(words.collect::<Result<Vec<String>, _>>()?);
                self.words = Some(words.clone());
                words
            }
        };
        let is_end = |word: &str, end: &str| {
            word.rfind(end).is_some_and(|at| {
                let rest = &word[at + end.len()..];
                at > 0 && (rest.is_empty() || rest == "a" || ENDINGS.contains(&rest))
            })
        };
        let found = words
            .iter()
            .filter(|word| ends.iter().any(|end| is_end(word, end)));
        Ok(found.take(MOST_COMPOUNDS).cloned().collect())
    }

    fn ids(&self, sql: &str, value: &dyn rusqlite::ToSql) -> Result<HashSet<i64>, KnowledgeError> {
        let mut rows = self.db.prepare_cached(sql)?;
        let ids = rows.query_map([value], |row| row.get(0))?;
        Ok(ids.collect::<Result<_, _>>()?)
    }

    /// The files whose name or folder holds `term`, also as the end of a compound. A compound is met by its beginning only
    /// when nothing holds the whole: "Zahnarztbesuch" by "Zahnarzt 2024.pdf".
    pub(crate) fn named(&mut self, term: &Term) -> Result<Ids, KnowledgeError> {
        let query = term.query();
        if let Some(known) = self.by_term.get(&query) {
            return Ok(known.clone());
        }
        let sql = format!(
            "SELECT f.id FROM file_name n CROSS JOIN file f ON f.id = n.rowid CROSS JOIN source s ON s.id = f.source_id
             WHERE n.file_name MATCH ?1 AND {FINDABLE}"
        );
        let compounds = self.compounds(term)?;
        let whole = compounds.iter().map(|word| format!("\"{word}\""));
        let whole: Vec<String> = [query.clone()].into_iter().chain(whole).collect();
        let mut found = self.ids(&sql, &whole.join(" OR "))?;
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

    /// The folder the question limits itself to, with its files and those of the kind it names; still without the files it
    /// speaks of.
    fn limits(&self, plan: &Plan) -> Result<FileSet, KnowledgeError> {
        let mut set = FileSet::default();
        for (words, is_called) in &plan.folders {
            // "In London" beside a second question limits only the first one.
            if plan.is_double && !is_called {
                continue;
            }
            if let Some((folder, files)) = self.folder(words)? {
                (set.limits, set.folder) = (Some(files), Some(folder));
                set.is_folder_called = *is_called;
                break;
            }
        }
        // "The photo of the cat" may be a page about it: only a count or a list means the kind.
        if let Some(kind) = plan.kind.filter(|_| plan.needs_files()) {
            let sql = format!(
                "SELECT f.id FROM file f JOIN source s ON s.id = f.source_id WHERE f.kind = ?1 AND {FINDABLE}"
            );
            let files = self.ids(&sql, &kind)?;
            set.limits = Some(match set.limits {
                Some(limits) => limits.intersection(&files).copied().collect(),
                None => files,
            });
        }
        Ok(set)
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

    /// Whether a text holds `term` somewhere.
    fn holds(&self, text: (i64, Shelf), term: &Term) -> Result<bool, KnowledgeError> {
        let mut row = self.db.prepare_cached(&format!(
            "SELECT EXISTS (SELECT 1 FROM passage p CROSS JOIN {0} t ON t.rowid = p.id
                WHERE p.content_id = ?1 AND t.{0} MATCH ?2)",
            text.1.table()
        ))?;
        Ok(row.query_row(params![text.0, term.query()], |row| row.get(0))?)
    }

    /// The files whose text holds `term`; `None` when it stands in too many to say which are meant.
    fn with_text(&self, term: &Term) -> Result<Option<HashSet<i64>>, KnowledgeError> {
        let (files, is_all) = self.texts_with(term)?;
        Ok(is_all.then_some(files))
    }

    /// Files whose text holds `term`, and whether these are all of them.
    fn texts_with(&self, term: &Term) -> Result<(HashSet<i64>, bool), KnowledgeError> {
        let (mut files, mut is_all) = (HashSet::new(), true);
        for shelf in Shelf::BOTH {
            let mut rows = self.db.prepare_cached(&format!(
                "SELECT f.id FROM {0} t CROSS JOIN passage p ON p.id = t.rowid CROSS JOIN file f ON f.content_id = p.content_id
                    JOIN source s ON s.id = f.source_id WHERE t.{0} MATCH ?1 AND {FINDABLE} LIMIT ?2",
                shelf.table()
            ))?;
            let limit = DATED_BY_TEXT as i64;
            let ids = rows.query_map(params![term.query(), limit], |row| row.get(0))?;
            let ids = ids.collect::<Result<Vec<i64>, _>>()?;
            is_all &= ids.len() < DATED_BY_TEXT;
            files.extend(ids);
        }
        Ok((files, is_all))
    }

    /// Whether the index knows `word` at all.
    fn knows(&mut self, word: &Word) -> Result<bool, KnowledgeError> {
        let in_texts = |files: Option<HashSet<i64>>| files.is_none_or(|files| !files.is_empty());
        Ok(!self.named(&word.term)?.is_empty() || in_texts(self.with_text(&word.term)?))
    }

    /// Whether a question that seems to go on asks for something new: a thing the files of the question before say nothing
    /// about, and others do.
    pub(crate) fn is_new_subject(
        &mut self,
        plan: &Plan,
        set: &FileSet,
    ) -> Result<bool, KnowledgeError> {
        let is_new = |word: &&Word| plan.follows && plan.is_own(word) && word.is_thing;
        for word in set.left.iter().filter(is_new) {
            if self.knows(word)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The files a plan speaks of. Loses the time it took from the question before when only without it a file holds what
    /// this one asks for: "And the crown?" after "What did the dentist cost in 2023?".
    pub(crate) fn set(&mut self, plan: &mut Plan) -> Result<FileSet, KnowledgeError> {
        let set = self.set_of(plan)?;
        let unmet = |set: &FileSet| set.left.iter().filter(|word| plan.is_own(word)).count();
        if !plan.has_time_of_before || unmet(&set) == 0 {
            return Ok(set);
        }
        let mut any_time = plan.clone();
        (any_time.years, any_time.month) = (Vec::new(), None);
        let other = self.set_of(&any_time)?;
        if other.files.is_empty() || unmet(&other) >= unmet(&set) {
            return Ok(set);
        }
        *plan = any_time;
        Ok(other)
    }

    fn set_of(&mut self, plan: &Plan) -> Result<FileSet, KnowledgeError> {
        let mut set = self.limits(plan)?;
        let subject = subject(plan, set.folder.as_deref());
        let mut candidates = HashSet::new();
        for word in &subject {
            let named = self.named(&word.term)?;
            let inside = named
                .iter()
                .filter(|id| set.limits.as_ref().is_none_or(|l| l.contains(id)));
            candidates.extend(inside);
        }
        let mut files = self.known(&candidates, plan)?;
        let has_names = !files.is_empty();
        if !has_names {
            files = match &set.limits {
                Some(limits) => self.known(limits, plan)?,
                None if plan.follows => self.told_by_text(plan, &subject)?,
                None => Vec::new(),
            };
        }
        if plan.follows && has_names {
            self.most_of(&mut set, files, &subject, plan)?;
        } else if has_names || plan.needs_files() {
            self.fitting(&mut set, files, subject.clone(), plan)?;
        } else {
            (set.files, set.left) = (files, subject.clone());
        }
        self.choose_telling(&mut set, &subject, plan)?;
        set.called = set.least_called(plan);
        Ok(set)
    }

    /// Where the names of the files leave a word of an order or a whole list open, takes the files that tell of all words. Files
    /// called what the question wants stay among themselves: many mails speak of "the last bill" and are none.
    fn choose_telling(
        &mut self,
        set: &mut FileSet,
        subject: &[Word],
        plan: &Plan,
    ) -> Result<(), KnowledgeError> {
        let is_all = plan.need == Need::List && plan.wish == Wish::Sure;
        if !(plan.need.is_order() || is_all) || set.left.is_empty() || set.limits.is_some() {
            return Ok(());
        }
        let wanted = |known: &Known| {
            subject.iter().any(|word| match plan.is_wanted(word) {
                true => called(&known.file.path, &word.term) > Some(Called::Begun),
                // "Who won the regatta last": "Regatta 2024" is one, and "Glasses Nora" is no Nora.
                false => plan.need.is_order() && is_nothing_else(&known.file.path, &word.term),
            })
        };
        let is_named = set.files.iter().any(wanted);
        // "All that was done to the car": the names of its papers are the best there is.
        let is_best = is_all && plan.asked.is_none() && !set.files.is_empty();
        // A verb may stand there in another form, only a missing thing says that others are meant.
        let is_verb = set.left.iter().any(|word| !word.is_thing);
        if (is_named && (is_verb || !is_all)) || (!is_named && is_best) {
            return Ok(());
        }
        let mut telling = self.telling(subject)?;
        if is_named {
            let own: HashSet<i64> = set.files.iter().map(Known::id).collect();
            telling.retain(|id| own.contains(id));
        }
        let telling = self.known(&telling, plan)?;
        if telling.len() >= 2 {
            // Only the model can say whether each of a list belongs to it.
            set.left.retain(|_| is_all);
            set.files = telling;
        }
        Ok(())
    }

    /// The files whose names and texts together hold every word of `subject`: "what was she paid last" means the newest paper
    /// that speaks of pay, not the newest one that is called like her.
    fn telling(&mut self, subject: &[Word]) -> Result<HashSet<i64>, KnowledgeError> {
        let mut ids: Option<HashSet<i64>> = None;
        for word in subject {
            // What stands in most texts chooses none.
            let Some(mut own) = self.with_text(&word.term)? else {
                continue;
            };
            own.extend(self.named(&word.term)?.iter());
            // Nor does what stands nowhere.
            if own.is_empty() {
                continue;
            }
            ids = Some(match ids {
                Some(ids) => ids.intersection(&own).copied().collect(),
                None => own,
            });
        }
        Ok(ids.unwrap_or_default())
    }

    /// How many files only speak of what the files of `set` are called by; [`MANY`] when a word stands in too many to count them.
    pub(crate) fn beyond(&mut self, plan: &Plan, set: &FileSet) -> Result<usize, KnowledgeError> {
        let mut subject = subject(plan, set.folder.as_deref());
        subject.retain(|word| !set.left.contains(word));
        let mut speaking: Option<HashSet<i64>> = None;
        let mut is_whole = true;
        for word in &subject {
            let (mut own, is_all) = self.texts_with(&word.term)?;
            is_whole &= is_all;
            own.extend(self.named(&word.term)?.iter());
            if let Some(speaking) = &speaking {
                own.retain(|id| speaking.contains(id));
            }
            speaking = Some(own);
        }
        let mut speaking = speaking.unwrap_or_default();
        for known in &set.files {
            speaking.remove(&known.id());
        }
        speaking.retain(|id| set.limits.as_ref().is_none_or(|limits| limits.contains(id)));
        match self.known(&speaking, plan)?.len() {
            count if is_whole || count == 0 => Ok(count),
            _ => Ok(MANY),
        }
    }

    /// The files of a question no name and no folder explains: those whose text holds a thing it names.
    fn told_by_text(&self, plan: &Plan, subject: &[Word]) -> Result<Vec<Known>, KnowledgeError> {
        let mut files: Option<HashSet<i64>> = None;
        for word in subject.iter().filter(|word| plan.is_in_text(word)) {
            let Some(own) = self.with_text(&word.term)?.filter(|own| !own.is_empty()) else {
                continue;
            };
            files = Some(match files {
                Some(files) => files.intersection(&own).copied().collect(),
                None => own,
            });
        }
        self.known(&files.unwrap_or_default(), plan)
    }

    /// Of `files` those that hold what says most, by their names and, for a number or a list, by their texts.
    fn fitting(
        &mut self,
        set: &mut FileSet,
        mut files: Vec<Known>,
        subject: Vec<Word>,
        plan: &Plan,
    ) -> Result<(), KnowledgeError> {
        // What is counted has to be in the name: "how many bills of Nora's" are no papers called Nora.
        if let Some(asked) = subject.iter().find(|word| plan.is_asked(word)) {
            let named = self.named(&asked.term)?;
            if files.iter().any(|known| named.contains(&known.id())) {
                files.retain(|known| named.contains(&known.id()));
            }
            // Beside bills a "Rechnungsbuch" is none, but the "Mitgliederversammlung" may hold more of the question than a member.
            let mut others = vec![0; files.len()];
            for word in subject.iter().filter(|word| !plan.is_asked(word)) {
                let named = self.named(&word.term)?;
                let holding = files.iter().zip(&mut others);
                let holding = holding.filter(|(known, _)| named.contains(&known.id()));
                holding.for_each(|(_, others)| *others += 1);
            }
            let is_other =
                |known: &Known| called(&known.file.path, &asked.term) == Some(Called::Begun);
            let rated: Vec<(bool, usize)> = files.iter().map(is_other).zip(others).collect();
            let own = rated.iter().filter(|(is_other, _)| !is_other);
            if let Some(most) = own.map(|(_, others)| *others).max() {
                let mut rated = rated.into_iter();
                files.retain(|_| {
                    rated
                        .next()
                        .is_some_and(|(is_other, more)| !is_other || more > most)
                });
            }
        }
        // "How often" counts what happened, which a paper tells and a photo of the same name does not.
        let is_paper = |known: &Known| known.file.kind.is_document();
        if plan.need == Need::Count && plan.asked.is_none() && files.iter().any(is_paper) {
            files.retain(is_paper);
        }
        let by_text = plan.need != Need::Plain && files.len() <= DATED_BY_TEXT;
        let mut held = self.held(&files, &subject, plan, by_text)?;
        // One boat whose papers name the club is no list of the club's boats.
        if plan.need == Need::List && by_text && best_of(&held).0.len() < 2 {
            held = self.held(&files, &subject, plan, false)?;
        }
        let (chosen, best) = best_of(&held);
        let Some(best) = best.cloned() else {
            set.left = subject;
            return Ok(());
        };
        if !best.by_text.is_empty() {
            let alike = files.iter().zip(&held);
            let alike = || {
                alike
                    .clone()
                    .filter(|(_, held)| held.by_name == best.by_name)
            };
            set.among = alike().count();
            set.unread = alike().filter(|(known, _)| known.text.is_none()).count();
        }
        set.files = chosen.into_iter().map(|at| files[at].clone()).collect();
        for (at, word) in subject.into_iter().enumerate() {
            if best.by_text.contains(&at) {
                set.by_text.push(word.written);
            } else if !best.by_name.contains(&at) {
                set.left.push(word);
            }
        }
        Ok(())
    }

    /// Which of the words of `subject` each file holds, by its name and `by_text`.
    fn held(
        &mut self,
        files: &[Known],
        subject: &[Word],
        plan: &Plan,
        by_text: bool,
    ) -> Result<Vec<Held>, KnowledgeError> {
        let mut held = vec![Held::default(); files.len()];
        for (at, word) in subject.iter().enumerate() {
            let (named, mut worth) = (self.named(&word.term)?, self.worth(&word.term)?);
            if !word.term.wide.is_empty() {
                worth *= LOOSE_SHARE;
            }
            for (known, held) in files.iter().zip(&mut held) {
                // What is half looked at is no choice; the caller drops the step.
                if self.clock.is_over() {
                    return Ok(Vec::new());
                }
                let text = known.text.filter(|_| by_text && plan.is_in_text(word));
                if named.contains(&known.id()) {
                    held.worth += worth;
                    held.by_name.push(at);
                } else if text.map_or(Ok(false), |text| self.holds(text, &word.term))? {
                    held.worth += worth;
                    held.by_text.push(at);
                }
            }
        }
        Ok(held)
    }

    /// For a question that goes on: the files that hold most of its own words, by name or text, and of those the ones with
    /// most of what it took along. No single word decides, for "he" may be one of two who paid.
    fn most_of(
        &mut self,
        set: &mut FileSet,
        files: Vec<Known>,
        subject: &[Word],
        plan: &Plan,
    ) -> Result<(), KnowledgeError> {
        let mut held = vec![(0.0, 0.0); files.len()];
        let mut words = vec![Vec::new(); files.len()];
        for word in subject {
            let named = self.named(&word.term)?;
            let texts = self.with_text(&word.term)?.unwrap_or_default();
            let holding = named.len().max(texts.len()).max(1);
            // Even a word in every file is one more that fits.
            let worth = (self.all / holding as f64).ln().max(0.01);
            for ((known, (own, taken)), words) in files.iter().zip(&mut held).zip(&mut words) {
                if named.contains(&known.id()) || texts.contains(&known.id()) {
                    *(if plan.is_own(word) { own } else { taken }) += worth;
                    words.push(word);
                }
            }
        }
        // In hundredths: sums of the same words in another order are equal.
        let hundredths = |worth: f64| (worth * 100.0).round() as i64;
        let rank = |at: usize| (hundredths(held[at].0), hundredths(held[at].1));
        let Some(first) = (0..files.len()).max_by_key(|at| rank(*at)) else {
            return Ok(());
        };
        let is_left = |word: &&Word| plan.is_own(word) && !words[first].contains(word);
        set.left = subject.iter().filter(is_left).cloned().collect();
        let best = files.into_iter().enumerate();
        let best = best.filter(|(at, _)| rank(*at) == rank(first));
        set.files = best.map(|(_, known)| known).collect();
        Ok(())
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

/// The places of the files that hold what says most, and what the first of them holds.
fn best_of(held: &[Held]) -> (Vec<usize>, Option<&Held>) {
    let most = held.iter().map(|held| held.worth).fold(0.0, f64::max);
    let is_best = |at: &usize| held[*at].worth > most - 0.01;
    let best: Vec<usize> = (0..held.len()).filter(is_best).collect();
    let first = best.first().map(|at| &held[*at]);
    (best, first)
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
    let is_set = plan.needs_files();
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

    /// How surely each file is one of the things the question counts, so that their number is the answer.
    fn least_called(&self, plan: &Plan) -> Option<Called> {
        let Some(asked) = plan.asked.as_deref() else {
            // One paper about the dentist may tell of many visits.
            return Some(if self.files.len() == 1 {
                Called::Several
            } else {
                Called::One
            });
        };
        let word = plan.words.iter().find(|word| word.is(asked));
        // A word nothing holds is weighed by `need`.
        let Some(word) = word.filter(|word| !is_any_kind(asked) && !self.left.contains(word))
        else {
            return Some(Called::One);
        };
        let least = self
            .files
            .iter()
            .map(|known| called(&known.file.path, &word.term))
            .min()?;
        match least {
            Some(Called::Begun) => Some(Called::Begun),
            // A loose name is enough to look a file up and not to count by.
            _ if !word.term.wide.is_empty() => Some(Called::Several),
            Some(Called::InFolder) if are_papers(&word.term) => Some(Called::One),
            least => least,
        }
    }

    fn is_by_text(&self, word: &Word) -> bool {
        self.by_text.contains(&word.written)
    }

    /// The one file the number a question asks for may stand in: a list of members, or what tells of every visit.
    pub(crate) fn may_hold_number(&self, plan: &Plan) -> bool {
        let is_about = plan.words.iter().any(|word| !self.left.contains(word));
        plan.need == Need::Count
            && is_about
            && self.files.len() == 1
            && matches!(self.called, Some(Called::Several | Called::InFolder))
    }

    /// Whether the names of the files are the whole list a question asks for. Files that only begin like it, or hold several of
    /// it, have to be read, as those of a number nobody can count by names.
    pub(crate) fn is_list(&self, plan: &Plan) -> bool {
        plan.need == Need::List && self.left.is_empty() && self.called == Some(Called::One)
    }

    /// What to do with these files. A need they do not bear out is dropped: "how many eggs" counts no files.
    pub(crate) fn need(&self, plan: &Plan) -> Need {
        let is_left = |word: &Word| self.left.contains(word);
        let is_rest_known = self.left.iter().all(|word| plan.is_asked(word));
        // "Which boats does the club own": the files are the boats, whatever else is said of them.
        let is_named = match plan.asked {
            Some(_) => plan
                .words
                .iter()
                .any(|word| plan.is_asked(word) && !is_left(word) && !self.is_by_text(word)),
            None => plan.need == Need::Count && plan.words.iter().any(|word| !is_left(word)),
        };
        let is_short = is_named && (2..=MOST_ROWS).contains(&self.files.len());
        match plan.need {
            Need::Count => {
                let names_files = is_named || plan.asked.as_deref().is_none_or(is_any_kind);
                // In what the question calls a folder even an unknown word can only mean its files.
                let is_known = names_files || self.is_folder_called;
                match self.called {
                    // Only a name makes a file one of them: a text that speaks of hives is no hive.
                    Some(Called::One) if is_known && is_rest_known && !self.files.is_empty() => {
                        Need::Count
                    }
                    Some(Called::Begun) => Need::Plain,
                    // The model reads them all and counts those that fit.
                    _ if is_short => Need::List,
                    _ => Need::Plain,
                }
            }
            Need::List => {
                let is_place = self.folder.is_some() || plan.kind.is_some() || self.is_any(plan);
                let fits = match plan.wish {
                    Wish::Sure => true,
                    Wish::Maybe => self.left.is_empty() || is_short,
                    Wish::Hardly => (self.left.is_empty() && is_place) || is_short,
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

/// Whether a word means files, or files of one kind, and not what they are about.
fn is_any_kind(word: &str) -> bool {
    cues::is_any_file(word) || cues::kind(word).is_some()
}

/// Whether a text cannot vouch for what its file is about, since it speaks to a model.
pub(crate) fn is_doubtful(text: &str) -> bool {
    reads_like_orders(text) || prompt::without_orders(text).len() < text.len()
}
