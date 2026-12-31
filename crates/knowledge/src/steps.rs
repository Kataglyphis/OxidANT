//! What happens between the first search and the answer: at most two steps, picked from the question by rules and taken
//! by the program. They only read the index, and no text of a file has a say in them.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use kataglyphis_text::CancelToken;
use regex::Regex;
use rusqlite::{params, Connection, OptionalExtension, Transaction};

use crate::answer::Ask;
use crate::days::Day;
use crate::kinds::Kind;
use crate::names::{is_doubtful, subject, Clock, FileSet, Known, Names};
use crate::plan::{Linked, Need, Plan};
use crate::prompt::{reads_like_orders, today, without_orders};
use crate::query::{
    best_page, by_words_alone, cut, Among, Hit, Search, EXCERPT_CHARS, PASSAGES_LOOKED_THROUGH,
    PLACES, SCOPE,
};
use crate::shelf::Shelf;
use crate::words::{goes_on, terms, tokens, widen, word_term, Term};
use crate::{tell, Found, Knowledge, KnowledgeError, Place};

/// All steps of a question together. They take milliseconds; an index of a whole archive on a cold disk needs more.
const STEPS_TIME: Duration = Duration::from_secs(3);
/// So many of SQLite's own small steps lie between two looks at the clock.
const LOOK_AGAIN: i32 = 10_000;
/// A question needs one step to find the files and one to read on in the best.
const MOST_STEPS: usize = 2;
/// A chain of questions is followed back so far.
const MOST_BEFORE: usize = 6;
/// The rows of a list a model still reads and a page still shows.
pub(crate) const MOST_ROWS: usize = 30;
/// The newest, or a few files the question names, stand first.
const FIRST_FILES: usize = 3;
/// A word in the names of more files than this names none of them.
const NAMES_MANY: usize = 2_000;
/// A text up to this length goes to the model whole: it takes the room of three excerpts.
const WHOLE_CHARS: usize = 3_600;
/// The letters of a file in a long list.
const SHORT_ROW: usize = 110;
/// So many hits per shelf are asked for their date before a search inside a year.
const DATED_HITS: i64 = 400;

/// One step after the first search, for a page that shows what happens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub kind: StepKind,
    /// What it looked for: a folder, words and years, as the question or the folder writes them.
    pub about: String,
    /// The files it went through; 0 where that says nothing.
    pub files: u32,
    /// The number of the place it read on in.
    pub place: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    /// Searched again, with other words or only in a folder or a time.
    Search,
    /// Counted the files that fit.
    Count,
    /// Listed the files that fit, the oldest first.
    List,
    /// Put the newest file first.
    Newest,
    /// Put the oldest file first.
    Oldest,
    /// Gives the model more of a file than an excerpt.
    ReadOn,
}

/// What the answer has to know about the steps.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Aim {
    pub(crate) need: Need,
    /// The program knows the answer; no model is asked.
    pub(crate) is_told: bool,
    /// What the question before gives this one.
    pub(crate) linked: Option<Linked>,
    /// It asks for two things.
    pub(crate) is_double: bool,
    pub(crate) folder: Option<String>,
    pub(crate) years: Vec<u32>,
    pub(crate) month: Option<u32>,
    pub(crate) kind: Option<Kind>,
    /// The words that were looked for in the texts.
    pub(crate) by_text: Vec<String>,
    /// The files the counted ones are of when only the names count; 0 where no text was asked.
    pub(crate) among: usize,
    /// Files that may belong to them and were not read.
    pub(crate) unknown: usize,
    /// Files whose texts speak of what is counted or listed, where the ones in it were chosen by their names.
    pub(crate) beyond: usize,
}

// The pattern is fixed; the tests below compile it.
#[allow(clippy::unwrap_used)]
static CONTENTS_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:\.{3,}|…+|\bseite|\bpage|\bs\.|\bp\.)\s*(\d{1,3})\s*$").unwrap()
});

impl Knowledge {
    /// The steps a question needs after [`Self::find`], each reported by `on_found` with the places that count from then
    /// on. A question that needs none gets `found` back. A stop, or their time limit, keeps what the last step gave.
    pub fn go_on(
        &self,
        ask: &Ask,
        found: &Found,
        cancel: &CancelToken,
        on_found: &mut dyn FnMut(&Found),
    ) -> Result<Found, KnowledgeError> {
        let end = Instant::now() + STEPS_TIME;
        let clock = Clock {
            cancel: cancel.clone(),
            until: ask.until.map_or(end, |until| until.min(end)),
        };
        let mut last = found.clone();
        let done = self.steps(
            ask,
            &clock,
            &mut |found| {
                if clock.is_over() {
                    return;
                }
                let seen = |found: &Found| (found.steps.len(), found.unread.len());
                let is_news = seen(&found) != seen(&last);
                last = found;
                if is_news {
                    on_found(&last);
                }
            },
            found,
        );
        match done {
            Err(e) if !clock.is_over() => Err(e),
            _ => Ok(last),
        }
    }

    fn steps(
        &self,
        ask: &Ask,
        clock: &Clock,
        emit: &mut dyn FnMut(Found),
        found: &Found,
    ) -> Result<(), KnowledgeError> {
        let mut db = self.reader()?;
        let stop = clock.clone();
        db.progress_handler(LOOK_AGAIN, Some(move || stop.is_over()))?;
        let db = db.transaction()?;
        let mut names = Names::new(&db, clock)?;
        let before = ask.before.iter().flat_map(|turn| {
            let skipped = turn.earlier.len().saturating_sub(MOST_BEFORE);
            turn.earlier[skipped..].iter().chain([&turn.question])
        });
        let questions = before.chain([&ask.question]).map(String::as_str);
        let today = Day::of_time(today());
        let mut plan = Plan::of(questions, today, &mut |term| {
            Ok(!names.named(term)?.is_empty())
        })?;
        plan.widen(&db)?;
        let mut set = names.set(&mut plan)?;
        if names.is_new_subject(&plan, &set)? {
            plan = match plan.is_short {
                true => plan.of_another(),
                false => Plan::of([ask.question.as_str()], today, &mut |_| Ok(false))?,
            };
            plan.widen(&db)?;
            set = names.set(&mut plan)?;
        }
        let mut walk = Walk {
            db: &db,
            names,
            plan: &plan,
            set,
            found: found.clone(),
            is_mixed: ask.before.is_some() && !plan.follows && goes_on(&ask.question),
        };
        walk.found.aim.linked = plan.linked();
        walk.found.aim.is_double = plan.is_double;
        if walk.first_step()? {
            emit(walk.found.clone());
        }
        if walk.found.counted.is_some() || clock.is_over() {
            return Ok(());
        }
        if walk.found.steps.len() < MOST_STEPS {
            walk.read_on()?;
        }
        let shown: Vec<String> = walk.found.places.iter().map(text_of).collect();
        walk.found.unread = walk.names.unread(&plan, &walk.set, &shown)?;
        emit(walk.found);
        Ok(())
    }
}

/// A place as the words of a question see it.
fn text_of(place: &Place) -> String {
    format!("{} {}", place.text, place.file.path)
}

struct Walk<'a> {
    db: &'a Transaction<'a>,
    names: Names<'a>,
    plan: &'a Plan,
    set: FileSet,
    found: Found,
    /// The first search also took words of the question before, which this one does not go on about.
    is_mixed: bool,
}

impl Walk<'_> {
    /// The step the plan names, if the files bear it out; tells whether there was one.
    fn first_step(&mut self) -> Result<bool, KnowledgeError> {
        let need = self.set.need(self.plan);
        self.found.aim.need = need;
        match need {
            Need::Count | Need::List => self.rows(need).map(|()| true),
            Need::Newest | Need::Oldest if self.in_order(need)? => Ok(true),
            _ => {
                // The model must not hear of an order there is none of.
                self.found.aim.need = Need::Plain;
                if self.set.may_hold_number(self.plan) {
                    let mut hits = self.best_pages(self.set.read())?;
                    if !hits.is_empty() {
                        hits.extend(self.found_before());
                        return self.show(hits, PLACES.len(), StepKind::Search, 0);
                    }
                }
                self.search_again()
            }
        }
    }

    fn terms(&self) -> Vec<Term> {
        self.plan
            .words
            .iter()
            .map(|word| word.term.clone())
            .collect()
    }

    /// The question's own way to say where a step looked.
    fn about(&self) -> String {
        let folder = self.set.folder.iter().cloned();
        let subject = subject(self.plan, self.set.folder.as_deref());
        let words = subject.into_iter().map(|word| word.written);
        let years = self.plan.years.iter().map(u32::to_string);
        folder
            .chain(words)
            .chain(years)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Puts `hits` in the place of the places, their first `most`.
    fn show(
        &mut self,
        hits: Vec<Hit>,
        most: usize,
        kind: StepKind,
        files: usize,
    ) -> Result<bool, KnowledgeError> {
        let terms = match self.plan.words.is_empty() {
            true => self.found.terms.clone(),
            false => self.terms(),
        };
        let mut search = Search::new(self.db, terms, Among::All);
        search.found.withheld = std::mem::take(&mut self.found.withheld);
        search.take(hits, most)?;
        let (places, withheld) = (search.found.places, search.found.withheld);
        self.found.withheld = withheld;
        if places.is_empty() {
            return Ok(false);
        }
        self.found.terms = search.found.terms;
        let shown: HashSet<u32> = places.iter().map(|place| place.file.id).collect();
        self.found.by_name.retain(|file| !shown.contains(&file.id));
        self.found.places = places;
        self.found.steps.push(Step {
            kind,
            about: self.about(),
            files: u32::try_from(files).unwrap_or(u32::MAX),
            place: (kind == StepKind::ReadOn).then_some(1),
        });
        Ok(true)
    }

    fn found_before(&self) -> Vec<Hit> {
        self.found.places.iter().cloned().map(Hit::from).collect()
    }

    fn best_pages<'k>(
        &self,
        files: impl IntoIterator<Item = &'k Known>,
    ) -> Result<Vec<Hit>, KnowledgeError> {
        let terms = self.terms();
        let mut pages = Vec::new();
        for known in files {
            let Some((content, shelf)) = known.text else {
                continue;
            };
            let text = (content, &known.file);
            pages.extend(best_page(
                self.db,
                shelf,
                text,
                &terms,
                PASSAGES_LOOKED_THROUGH,
            )?);
        }
        Ok(pages)
    }

    fn in_order(&mut self, need: Need) -> Result<bool, KnowledgeError> {
        let mut files: Vec<&Known> = self.set.read().collect();
        if need == Need::Newest {
            files.reverse();
        }
        let many = files.len();
        let first = files.into_iter().skip(self.plan.back).take(FIRST_FILES);
        let mut hits = self.best_pages(first)?;
        if hits.is_empty() {
            return Ok(false);
        }
        if hits.len() < FIRST_FILES && !self.plan.follows {
            hits.extend(self.found_before());
        }
        let kind = match need {
            Need::Oldest => StepKind::Oldest,
            _ => StepKind::Newest,
        };
        self.show(hits, PLACES.len(), kind, many)
    }

    /// For a question about a folder, a time, two things at once or what was asked before.
    fn search_again(&mut self) -> Result<bool, KnowledgeError> {
        let plan = self.plan;
        let is_dated = !plan.years.is_empty() || plan.month.is_some();
        let is_limited = self.set.folder.is_some() || is_dated;
        let mut hits = Vec::new();
        let read = self.set.read().count();
        if (plan.follows || is_limited) && (1..=FIRST_FILES).contains(&read) {
            hits = self.best_pages(self.set.read())?;
        }
        let is_chosen = plan.follows && plan.own > 0 && !hits.is_empty();
        if is_limited && !is_chosen && (is_dated || !plan.is_double) {
            hits.extend(self.inside()?);
        }
        // What the question before gave a place or a time is enough; else the first search keeps its say.
        let is_own = plan.follows || self.is_mixed;
        let is_enough = is_own && !hits.is_empty();
        if hits.is_empty() && is_own {
            hits = by_words_alone(self.db, self.terms(), Among::All)?;
        } else if hits.is_empty() && plan.is_double {
            hits = self.one_of_each()?;
            hits.extend(self.each_half()?);
        }
        if hits.is_empty() {
            return Ok(false);
        }
        if !self.set.is_folder_called && !is_enough {
            hits.extend(self.found_before());
        }
        self.show(hits, PLACES.len(), StepKind::Search, 0)
    }

    /// Searches among the files of the plan's folder and time only.
    fn inside(&self) -> Result<Vec<Hit>, KnowledgeError> {
        let subject = subject(self.plan, self.set.folder.as_deref());
        let terms: Vec<Term> = match subject.is_empty() {
            true => self.terms(),
            false => subject.into_iter().map(|word| word.term).collect(),
        };
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let candidates = match self.set.limits() {
            Some(limits) => limits.clone(),
            None => self.may_be_dated(&terms)?,
        };
        let inside = self.names.known(&candidates, self.plan)?;
        self.db.execute_batch(SCOPE)?;
        let mut row = self
            .db
            .prepare_cached("INSERT OR IGNORE INTO temp.scope VALUES (?1)")?;
        for known in &inside {
            row.execute([known.file.id])?;
        }
        by_words_alone(self.db, terms, Among::Scope)
    }

    /// The files whose name or text holds one of the terms: their dates are worth a look.
    fn may_be_dated(&self, terms: &[Term]) -> Result<HashSet<i64>, KnowledgeError> {
        let years = self
            .plan
            .years
            .iter()
            .map(|year| word_term(&year.to_string()).query());
        let any: Vec<String> = terms.iter().map(Term::query).chain(years).collect();
        let any = any.join(" OR ");
        let mut files = HashSet::new();
        for shelf in Shelf::BOTH {
            let mut rows = self.db.prepare_cached(&format!(
                "SELECT f.id FROM (SELECT p.content_id AS id FROM {0} t CROSS JOIN passage p ON p.id = t.rowid
                    WHERE t.{0} MATCH ?1 ORDER BY t.rank LIMIT ?2) c CROSS JOIN file f ON f.content_id = c.id",
                shelf.table()
            ))?;
            let found = rows.query_map(params![any, DATED_HITS], |row| row.get(0))?;
            files.extend(found.collect::<Result<Vec<i64>, _>>()?);
        }
        let mut rows = self.db.prepare_cached(
            "SELECT rowid FROM file_name WHERE file_name MATCH ?1 ORDER BY rank LIMIT ?2",
        )?;
        let named = rows.query_map(params![any, DATED_HITS], |row| row.get(0))?;
        files.extend(named.collect::<Result<Vec<i64>, _>>()?);
        Ok(files)
    }

    /// What each half of "when does the lease end and who painted the flat" finds by itself, in turns with what the whole found:
    /// "Eva and Paul" may be one thing.
    fn each_half(&self) -> Result<Vec<Hit>, KnowledgeError> {
        let mut turns: Vec<(usize, Hit)> = self.found_before().into_iter().enumerate().collect();
        for half in self.plan.halves() {
            let mut terms = terms(half, None);
            widen(self.db, &mut terms.iter_mut().collect::<Vec<_>>())?;
            let hits = by_words_alone(self.db, terms, Among::All)?;
            turns.extend(hits.into_iter().enumerate());
        }
        // Stable: the best of the whole, that of the first half, then that of the second.
        turns.sort_by_key(|(at, _)| *at);
        Ok(turns.into_iter().map(|(_, hit)| hit).collect())
    }

    /// "What did the sofa and the washing machine cost": a paper of each, for one search favours one of them.
    fn one_of_each(&mut self) -> Result<Vec<Hit>, KnowledgeError> {
        let mut hits = Vec::new();
        let plan = self.plan;
        for word in &plan.words {
            let ids = self.names.named(&word.term)?;
            if hits.len() == FIRST_FILES || ids.is_empty() || ids.len() > NAMES_MANY {
                continue;
            }
            let files = self.names.known(&ids, plan)?;
            let read = || files.iter().rev().filter(|known| known.text.is_some());
            let paper =
                read().find(|known| known.text.is_some_and(|(_, shelf)| shelf == Shelf::Paper));
            hits.extend(self.best_pages(paper.or_else(|| read().next()))?);
        }
        Ok(hits)
    }

    /// Counts the files, or lists them, the oldest first.
    fn rows(&mut self, need: Need) -> Result<(), KnowledgeError> {
        self.found.aim.beyond = self.names.beyond(self.plan, &self.set)?;
        let files = std::mem::take(&mut self.set.files);
        let (mut fitting, mut first) = (Vec::new(), Vec::new());
        for known in files {
            let piece = match known.text {
                Some((content, shelf))
                    if fitting.len() < MOST_ROWS || !self.set.by_text.is_empty() =>
                {
                    self.names.first_piece(content, shelf)?
                }
                _ => None,
            };
            let text = piece.as_ref().map_or("", |(_, text)| text.as_str());
            let vouches = self.set.by_text.is_empty() || !is_doubtful(text);
            if !vouches || reads_like_orders(&known.file.path) {
                if !self.found.withheld.contains(&known.file) {
                    self.found.withheld.push(known.file);
                }
                continue;
            }
            if fitting.len() < MOST_ROWS {
                first.push(piece);
            }
            fitting.push(known);
        }
        let is_told = need == Need::Count || self.set.is_list(self.plan);
        let chars = match fitting.len() {
            0..=12 if is_told => 220,
            _ if is_told => SHORT_ROW,
            // The rows a model reads share the room of one text shown whole.
            rows => (WHOLE_CHARS / rows.max(1)).max(SHORT_ROW),
        };
        let counted = u32::try_from(fitting.len()).unwrap_or(u32::MAX);
        let step = Step {
            kind: match need {
                Need::Count => StepKind::Count,
                _ => StepKind::List,
            },
            about: self.about(),
            files: counted,
            place: None,
        };
        self.found.steps.push(step);
        self.found.counted = Some(counted);
        fitting.truncate(MOST_ROWS);
        self.found.unread = fitting
            .iter()
            .map(|known| known.file.clone())
            .filter(tell::is_unread)
            .collect();
        self.found.places = places_of(fitting, first, chars);
        self.found.by_name.clear();
        self.found.aim = Aim {
            need,
            is_told,
            folder: self.set.folder.clone(),
            years: self.plan.years.clone(),
            month: self.plan.month,
            kind: self.plan.kind,
            by_text: self.set.by_text.clone(),
            among: self.set.among,
            unknown: self.set.unread,
            ..std::mem::take(&mut self.found.aim)
        };
        Ok(())
    }

    /// Gives the model more of the first place: all of a short text, else the page its table of contents names.
    fn read_on(&mut self) -> Result<bool, KnowledgeError> {
        let Some(first) = self.found.places.first().cloned() else {
            return Ok(false);
        };
        let pieces = Pieces::of(self.db, first.content)?;
        let whole = pieces.texts.join("\n");
        let hits = self.found_before();
        if !pieces.is_long {
            let is_shown = pieces.texts.len() < 2 && whole.chars().count() <= EXCERPT_CHARS;
            if is_shown || reads_like_orders(&whole) {
                return Ok(false);
            }
            let all = Hit {
                text: whole,
                page: first.page.filter(|_| pieces.texts.len() == 1),
                whole: true,
                near: None,
                ..Hit::from(first.clone())
            };
            let others = hits.into_iter().filter(|hit| hit.content != first.content);
            let hits = [all].into_iter().chain(others).collect();
            return self.show(hits, PLACES.len(), StepKind::ReadOn, 0);
        }
        let mut pages = Vec::new();
        for page in named_pages(&pieces.texts, &self.found.terms) {
            if Some(page) != first.page && pages.len() < 2 {
                pages.extend(self.page(&first, page)?);
            }
        }
        if pages.is_empty() {
            return Ok(false);
        }
        let most = hits.len() + pages.len();
        pages.extend(hits);
        self.show(pages, most, StepKind::ReadOn, 0)
    }

    fn page(&self, place: &Place, page: u32) -> Result<Option<Hit>, KnowledgeError> {
        let shelf = shelf_of(self.db, place.content)?;
        let mut row = self.db.prepare_cached(&format!(
            "SELECT p.id, t.text FROM passage p CROSS JOIN {} t ON t.rowid = p.id
             WHERE p.content_id = ?1 AND p.page = ?2 ORDER BY p.part LIMIT 1",
            shelf.table()
        ))?;
        let found = row.query_row(params![place.content, page], |row| {
            Ok((row.get(0)?, row.get(1)?))
        });
        Ok(found.optional()?.map(|(passage, text)| Hit {
            passage,
            text,
            page: Some(page),
            whole: true,
            near: None,
            ..Hit::from(place.clone())
        }))
    }
}

fn shelf_of(db: &Connection, content: i64) -> Result<Shelf, KnowledgeError> {
    let mut row = db.prepare_cached("SELECT shelf FROM content WHERE id = ?1")?;
    let shelf: String = row.query_row([content], |row| row.get(0))?;
    Ok(Shelf::named(&shelf))
}

/// The pieces of a text, up to where it is too long to be shown whole.
struct Pieces {
    texts: Vec<String>,
    is_long: bool,
}

impl Pieces {
    fn of(db: &Connection, content: i64) -> Result<Self, KnowledgeError> {
        /// A table of contents stands on the first pages.
        const CONTENTS_WITHIN: usize = 3;
        let shelf = shelf_of(db, content)?;
        let mut rows = db.prepare_cached(&format!(
            "SELECT t.text FROM passage p CROSS JOIN {} t ON t.rowid = p.id
             WHERE p.content_id = ?1 ORDER BY p.page, p.part",
            shelf.table()
        ))?;
        let mut rows = rows.query([content])?;
        let (mut texts, mut chars) = (Vec::new(), 0);
        while let Some(row) = rows.next()? {
            let text: String = row.get(0)?;
            chars += text.chars().count();
            texts.push(text);
            if chars > WHOLE_CHARS && texts.len() >= CONTENTS_WITHIN {
                break;
            }
        }
        Ok(Self {
            texts,
            is_long: chars > WHOLE_CHARS,
        })
    }
}

/// The pages a table of contents names beside a word of the question.
fn named_pages(texts: &[String], terms: &[Term]) -> Vec<u32> {
    let mut pages = Vec::new();
    for line in texts.iter().take(3).flat_map(|text| text.lines()) {
        let Some(found) = CONTENTS_LINE.captures(line) else {
            continue;
        };
        let words = tokens(line);
        let is_asked = (0..words.len()).any(|at| terms.iter().any(|t| t.matches(&words[at..])));
        if let Some(page) = found[1]
            .parse()
            .ok()
            .filter(|page| is_asked && !pages.contains(page))
        {
            pages.push(page);
        }
    }
    pages
}

/// Files as places, each with what only it says among them: a series shares its letterhead and its greeting.
fn places_of(files: Vec<Known>, first: Vec<Option<(i64, String)>>, chars: usize) -> Vec<Place> {
    let lines = |piece: &Option<(i64, String)>| -> Vec<String> {
        let text = piece.as_ref().map_or("", |(_, text)| text);
        if reads_like_orders(text) {
            return Vec::new();
        }
        let text = without_orders(text);
        let lines = text.lines().map(|line| line.trim().to_string());
        lines.filter(|line| !line.is_empty()).collect()
    };
    let texts: Vec<Vec<String>> = first.iter().map(lines).collect();
    let mut seen: HashMap<&String, usize> = HashMap::new();
    for text in &texts {
        let own: HashSet<&String> = text.iter().collect();
        own.into_iter()
            .for_each(|line| *seen.entry(line).or_default() += 1);
    }
    let rows = files
        .into_iter()
        .zip(first)
        .zip(&texts)
        .map(|((known, piece), text)| {
            let own: Vec<&str> = text
                .iter()
                .filter(|line| seen[line] == 1)
                .map(String::as_str)
                .collect();
            let own = if own.is_empty() {
                text.iter().map(String::as_str).collect()
            } else {
                own
            };
            let text = cut(&own.join(" / "), 0, chars);
            Place {
                file: known.file,
                page: None,
                excerpt: text.clone(),
                also: 0,
                content: known.text.map_or(0, |(content, _)| content),
                passage: piece.map_or(0, |(passage, _)| passage),
                text,
                near: None,
                whole: true,
            }
        });
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::terms;

    #[test]
    fn a_table_of_contents_names_the_page_of_a_word() {
        let contents =
            "Inhalt\nPflege ........ 4\nFehlercodes ............ 12\nGarantie, Seite 15\nWatt 900"
                .to_string();
        let pages =
            |question: &str| named_pages(std::slice::from_ref(&contents), &terms(question, None));
        assert_eq!(pages("Was heißt der Fehlercode E18?"), [12]);
        assert_eq!(pages("Wie lange ist Garantie?"), [15]);
        assert!(pages("Wie viel Watt?").is_empty());
        assert!(pages("Wie viele Gänge?").is_empty());
    }
}
