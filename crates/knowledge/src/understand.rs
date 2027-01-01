//! The long job behind the search by meaning: every passage gets its points. It takes days for a large index, so it
//! outlives a model server that starts again, and stops at a model that only fails.

use std::collections::HashMap;
use std::time::Instant;

use kataglyphis_text::TextError;
use rusqlite::{params, Connection, Row, ToSql, Transaction};

use crate::gate::{Gate, LOOK_AGAIN};
use crate::meaning::{keep, stored, MeaningModel, Pointed};
use crate::patience::unless;
use crate::shelf::Shelf;
use crate::title::{path_of, renamed};
use crate::{Control, Knowledge, KnowledgeError, LocalEmbedder};

/// Passages in one request.
const BATCH: usize = 16;
/// So often something that may pass is tried in all.
const TRIES: usize = 5;
/// So many passages in a row without a point, and it is the model that is wrong for them.
const REFUSED_IN_A_ROW: usize = 50;
/// A text no model stumbles over: it tells a broken server from a passage that breaks it.
const PROBE: &str = "Test";
/// The letters of a server's reason that are kept; some send whole pages.
const WHY_CHARS: usize = 200;

/// What one [`Knowledge::understand`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Understood {
    pub passages: u64,
    /// Passages the model gave no point for; after [`Knowledge::forget_meaning`] they are tried again.
    pub failed: u64,
    pub stopped: bool,
}

struct Passage {
    /// Where it stands in the order of the work.
    place: Place,
    id: i64,
    content: i64,
    text: String,
}

/// The number of an old path, 0 in the first round, and the number of the passage.
type Place = (i64, i64);

/// `text` in stretches of about one length, at most `longest` letters each, with the byte each begins at. The cuts lie
/// between sentences where one ends nearby, else between words.
fn stretches(text: &str, longest: usize) -> Vec<(usize, &str)> {
    let slack = longest / 8;
    let (mut stretches, mut start) = (Vec::new(), 0);
    loop {
        let rest = &text[start..];
        let letters = rest.chars().count();
        if letters <= longest {
            stretches.push((start, rest));
            return stretches;
        }
        let end = cut_near(rest, letters / letters.div_ceil(longest - slack), slack);
        stretches.push((start, rest[..end].trim_end()));
        start = text.len() - rest[end..].trim_start().len();
    }
}

/// The byte of the best cut at most `slack` letters away from letter `ideal`.
fn cut_near(text: &str, ideal: usize, slack: usize) -> usize {
    let near = text.char_indices().enumerate();
    let near = near.skip(ideal - slack).take(2 * slack + 1);
    let cut = near.min_by_key(|(letter, (at, c))| {
        let kind = match c.is_whitespace() {
            true if ends_sentence(&text[..*at], &text[*at..]) => 0,
            true => 1,
            false => 2,
        };
        (kind, letter.abs_diff(ideal))
    });
    cut.map_or(text.len(), |(_, (at, _))| at)
}

/// Whether a sentence or a paragraph ends between the two. "Nr. 5", "z. B." and "31. Mai" end none.
fn ends_sentence(before: &str, after: &str) -> bool {
    let long_word = |text: &str| {
        let end = text.chars().rev().take(4);
        end.filter(|c| c.is_alphanumeric()).count() == 4
    };
    let sign = before.strip_suffix(['.', '!', '?']).is_some_and(long_word);
    let next = after.trim_start().chars().next();
    let goes_on = next.is_some_and(|c| c.is_lowercase() || c.is_numeric());
    (sign && !goes_on) || after.starts_with("\n\n")
}

/// The next passages of a shelf without a point, in the order they were read.
fn waiting(
    db: &Connection,
    shelf: Shelf,
    after: Place,
    most: usize,
) -> Result<Vec<Passage>, KnowledgeError> {
    let sql = format!(
        "SELECT 0, p.id, p.content_id, t.text FROM passage p CROSS JOIN content c ON c.id = p.content_id
             CROSS JOIN {} t ON t.rowid = p.id
         WHERE p.id > ?1 AND c.shelf = ?2
             AND NOT EXISTS (SELECT 1 FROM meaning WHERE passage_id = p.id)
             AND NOT EXISTS (SELECT 1 FROM meaning_failed WHERE passage_id = p.id)
         ORDER BY p.id LIMIT ?3",
        shelf.table()
    );
    passages(db, &sql, params![after.1, shelf.name(), most])
}

/// The next passages whose points were made with a name their file has no more.
fn waiting_for_a_title(
    db: &Connection,
    after: Place,
    most: usize,
) -> Result<Vec<Passage>, KnowledgeError> {
    let sql = format!(
        "SELECT t.id, p.id, p.content_id, ifnull((SELECT text FROM paper_text WHERE rowid = p.id),
             (SELECT text FROM library_text WHERE rowid = p.id))
         FROM {} AND (t.id, p.id) > (?1, ?2) ORDER BY t.id, p.id LIMIT ?3",
        renamed()
    );
    passages(db, &sql, params![after.0, after.1, most])
}

fn passages(
    db: &Connection,
    sql: &str,
    asked: &[&dyn ToSql],
) -> Result<Vec<Passage>, KnowledgeError> {
    let passage = |row: &Row<'_>| {
        Ok(Passage {
            place: (row.get(0)?, row.get(1)?),
            id: row.get(1)?,
            content: row.get(2)?,
            text: row.get(3)?,
        })
    };
    let mut rows = db.prepare_cached(sql)?;
    let rows = rows.query_map(asked, passage)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// What the model says. A stop does not wait for it: then this is a failure of the model, which nobody is told of.
fn asked<T: Send + 'static>(
    embedder: &LocalEmbedder,
    control: &Control,
    ask: impl FnOnce(&LocalEmbedder) -> Result<T, KnowledgeError> + Send + 'static,
) -> Result<T, KnowledgeError> {
    let embedder = embedder.clone();
    let said = unless(|| control.is_stopped(), move || ask(&embedder))?;
    said.unwrap_or_else(|| Err(TextError::GenerationFailed("stopped".into()).into()))
}

/// `None` for a job that ended early because the user stopped it.
fn unless_stopped<T>(
    control: &Control,
    done: Result<T, KnowledgeError>,
) -> Result<Option<T>, KnowledgeError> {
    match done {
        Err(KnowledgeError::Model(_)) if control.is_stopped() => Ok(None),
        done => done.map(Some),
    }
}

struct Work<'a> {
    knowledge: &'a Knowledge,
    embedder: &'a LocalEmbedder,
    model: MeaningModel,
    control: &'a Control,
    gate: Gate,
    report: Understood,
    refused_in_a_row: usize,
}

impl Work<'_> {
    /// Does `work` again after a failure that `may_pass`, each time after a longer wait. A stop ends the waiting.
    fn patiently<T>(
        &self,
        may_pass: impl Fn(&KnowledgeError) -> bool,
        work: impl Fn() -> Result<T, KnowledgeError>,
    ) -> Result<T, KnowledgeError> {
        let mut wait = self.knowledge.pace.model_wait;
        for _ in 1..TRIES {
            match work() {
                Err(e) if may_pass(&e) && !self.control.is_stopped() => {
                    let start = Instant::now();
                    while start.elapsed() < wait && !self.control.is_stopped() {
                        std::thread::sleep(LOOK_AGAIN.min(wait));
                    }
                    wait *= 2;
                }
                done => return done,
            }
        }
        work()
    }

    fn asked<T: Send + 'static>(
        &self,
        ask: impl FnOnce(&LocalEmbedder) -> Result<T, KnowledgeError> + Send + 'static,
    ) -> Result<T, KnowledgeError> {
        asked(self.embedder, self.control, ask)
    }

    fn write(
        &self,
        work: impl Fn(&Transaction<'_>) -> Result<(), KnowledgeError>,
    ) -> Result<(), KnowledgeError> {
        // Another program may write for minutes, as when it takes out a large folder.
        let is_busy = |e: &KnowledgeError| *e == KnowledgeError::IndexBusy;
        self.patiently(is_busy, || {
            let mut db = self.knowledge.batch_writer();
            let tx = db.transaction()?;
            work(&tx)?;
            Ok(tx.commit()?)
        })?;
        let is_stopped = || self.control.is_stopped();
        self.knowledge.move_side_file_after_a_batch(is_stopped)
    }

    /// Returns once the model gives a point for a harmless text, or says why it does not.
    fn wait_for_model(&self) -> Result<(), KnowledgeError> {
        // A server may start again, but a folder that is no model stays none.
        let cannot_be = |why: &TextError| matches!(why, TextError::ModelLoadFailed(_));
        let may_pass =
            |e: &KnowledgeError| matches!(e, KnowledgeError::Model(why) if !cannot_be(why));
        let answers = self.patiently(may_pass, || {
            // First: what answers after a pause may be a model that hands its texts on.
            self.model.must_be(&self.asked(LocalEmbedder::model)?)?;
            self.asked(|embedder| Ok(embedder.embed(&[PROBE.into()])?))
        });
        match answers {
            Ok(_) => Ok(()),
            Err(KnowledgeError::Model(why)) if !cannot_be(&why) => {
                Err(KnowledgeError::MeaningFails(why.to_string()))
            }
            Err(e) => Err(e),
        }
    }

    /// The path each text gets its title from, for a model that wants one.
    fn paths(&self, passages: &[Passage]) -> Result<HashMap<i64, String>, KnowledgeError> {
        let mut paths = HashMap::new();
        if self.model.wants_title() {
            let db = self.knowledge.reader()?;
            for Passage { content, .. } in passages {
                if !paths.contains_key(content) {
                    paths.insert(*content, path_of(&db, *content)?);
                }
            }
        }
        Ok(paths)
    }

    fn points(&self, passages: &[Passage]) -> Result<Vec<Pointed>, KnowledgeError> {
        let paths = self.paths(passages)?;
        let path = |passage: &Passage| paths.get(&passage.content);
        let (mut cuts, mut texts) = (Vec::new(), Vec::new());
        for passage in passages {
            let cut = stretches(&passage.text, self.model.stretch);
            let path = path(passage).map(String::as_str);
            texts.extend(cut.iter().map(|(_, text)| self.model.passage(path, text)));
            cuts.push(cut);
        }
        let gate = self.gate.clone();
        let points = self.asked(move |embedder| Ok(embedder.embed_modestly(&texts, &gate)?))?;
        // Asked afterwards: these points may come from a model that was replaced a moment ago.
        self.model.must_be(&self.asked(LocalEmbedder::model)?)?;
        let mut points = points.into_iter();
        let pointed = passages.iter().zip(&cuts).map(|(passage, cut)| Pointed {
            passage: passage.id,
            content: passage.content,
            path: path(passage).cloned(),
            points: cut.iter().map(|(at, _)| *at).zip(&mut points).collect(),
        });
        Ok(pointed.collect())
    }

    /// Every passage `next` names. A batch the model refuses is asked for again one by one, and a passage is given up when
    /// it fails alone twice while the model answers otherwise.
    fn all(
        &mut self,
        next: impl Fn(&Connection, Place, usize) -> Result<Vec<Passage>, KnowledgeError>,
    ) -> Result<(), KnowledgeError> {
        let (mut after, mut alone_until, mut failed_once) = ((0, 0), (0, 0), None);
        while self.gate.may_go_on() {
            let most = if after < alone_until { 1 } else { BATCH };
            let batch = next(&self.knowledge.reader()?, after, most)?;
            let Some((last, id)) = batch.last().map(|passage| (passage.place, passage.id)) else {
                break;
            };
            match self.points(&batch) {
                Ok(pointed) => {
                    self.write(|tx| keep(tx, &self.model, &pointed))?;
                    self.report.passages += batch.len() as u64;
                    self.refused_in_a_row = 0;
                }
                Err(KnowledgeError::Model(why)) => {
                    let answers = self.wait_for_model();
                    if self.control.is_stopped() {
                        break;
                    }
                    answers?;
                    if failed_once != Some(last) {
                        alone_until = last;
                        failed_once = (batch.len() == 1).then_some(last);
                        continue;
                    }
                    self.give_up(id, &why.to_string())?;
                }
                Err(e) => return Err(e),
            }
            after = last;
            self.control.add_seen(batch.len() as u64);
        }
        Ok(())
    }

    fn give_up(&mut self, passage: i64, why: &str) -> Result<(), KnowledgeError> {
        let why: String = why.chars().take(WHY_CHARS).collect();
        self.write(|tx| {
            tx.execute(
                "INSERT INTO meaning_failed VALUES (?1, ?2)",
                params![passage, why],
            )?;
            Ok(())
        })?;
        self.report.failed += 1;
        self.refused_in_a_row += 1;
        if self.refused_in_a_row == REFUSED_IN_A_ROW {
            return Err(KnowledgeError::MeaningFails(why));
        }
        Ok(())
    }
}

impl Knowledge {
    /// Gives every passage its points, papers before the library, and at last new ones to what was renamed. It may be
    /// stopped, and goes on where it was.
    pub fn understand(&self, control: &Control) -> Result<Understood, KnowledgeError> {
        let _job = self.job()?;
        let Some(mut work) = unless_stopped(control, self.work(control))? else {
            return Ok(Understood {
                stopped: true,
                ..Understood::default()
            });
        };
        if let Some((known, _)) = stored(&self.reader()?)? {
            known.must_be(&work.model)?;
        }
        for shelf in Shelf::BOTH {
            work.all(|db, after, most| waiting(db, shelf, after, most))?;
        }
        if work.model.wants_title() {
            work.all(waiting_for_a_title)?;
        }
        work.report.stopped = control.is_stopped();
        Ok(work.report)
    }

    /// Lets the next [`Self::understand`] try again what failed. After a change of the model it forgets every point.
    /// A stop leaves everything as it was.
    pub fn forget_meaning(&self, control: &Control) -> Result<(), KnowledgeError> {
        let _job = self.job()?;
        let Some(work) = unless_stopped(control, self.work(control))? else {
            return Ok(());
        };
        // Points of many days are not given away for a model that gives none.
        let answers = work.asked(|embedder| Ok(embedder.embed(&[PROBE.into()])?));
        if unless_stopped(control, answers)?.is_none() {
            return Ok(());
        }
        work.write(|tx| {
            tx.execute("DELETE FROM meaning_failed", [])?;
            if stored(tx)?.is_some_and(|(known, _)| known.must_be(&work.model).is_err()) {
                tx.execute_batch(
                    "DELETE FROM meaning_signs; DELETE FROM meaning; DELETE FROM meaning_title;
                     DELETE FROM meaning_model;",
                )?;
            }
            Ok(())
        })
    }

    fn work<'a>(&'a self, control: &'a Control) -> Result<Work<'a>, KnowledgeError> {
        let embedder = self.embedder.as_ref().ok_or(KnowledgeError::NoMeaning)?;
        Ok(Work {
            knowledge: self,
            embedder,
            model: asked(embedder, control, LocalEmbedder::model)?,
            control,
            gate: Gate::new(self, control),
            report: Understood::default(),
            refused_in_a_row: 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intake::PART_CHARS;

    #[test]
    fn stretches_are_short_enough_and_lose_nothing() {
        let sentence = "Der Stromvertrag über 1.234,50 € läuft weiter. ";
        let text = sentence.repeat(PART_CHARS / sentence.chars().count() + 1);
        for letters in 1..=PART_CHARS {
            let end = text.char_indices().nth(letters).unwrap().0;
            let text = text[..end].trim_end();
            let cut = stretches(text, 1_200);
            assert!(cut.iter().all(|(_, part)| part.chars().count() <= 1_200));
            assert!(cut.iter().all(|(at, part)| text[*at..].starts_with(part)));
            let parts: Vec<&str> = cut.iter().map(|(_, part)| *part).collect();
            assert_eq!(parts.join(" "), text);
            let shortest = parts.iter().map(|part| part.chars().count()).min();
            assert!(cut.len() == 1 || shortest >= Some(400), "{letters}");
        }
    }

    #[test]
    fn a_cut_lies_between_sentences_where_one_ends_nearby() {
        let cuts = |text: &str| {
            let cut = stretches(text, 80);
            let parts = cut.into_iter().map(|(_, part)| part.to_owned());
            parts.collect::<Vec<_>>()
        };
        let front = "Wir danken für Ihren Brief und melden uns bald.";
        let back = "Der Vertrag endet am 31.12.2027 ohne eine Kündigung.";
        assert_eq!(cuts(&format!("{front} {back}")), [front, back]);
        let paragraphs = "Mit freundlichen Grüßen an die ganze Familie\n\nPS: Die Rechnung liegt dem Brief noch bei";
        assert_eq!(
            cuts(paragraphs)[1],
            "PS: Die Rechnung liegt dem Brief noch bei"
        );
        // No sentence ends at any of these signs, so the cut is the space nearest to the middle.
        let text = "Der Anhang nennt unter Punkt sieben die Nr. 5 vom 31. Mai und z. B. auch bzgl. der Miete alles";
        assert_eq!(
            cuts(text)[1],
            "vom 31. Mai und z. B. auch bzgl. der Miete alles"
        );
    }

    #[test]
    fn a_wall_of_blanks_makes_no_stretch_of_its_own() {
        let text = format!("{}{}Ende", "Wort ".repeat(120), " ".repeat(1_700));
        let cut = stretches(&text, 1_200);
        let parts: Vec<&str> = cut.into_iter().map(|(_, part)| part).collect();
        assert_eq!(parts, ["Wort ".repeat(120).trim_end(), "Ende"]);
    }

    #[test]
    fn a_text_without_a_space_is_cut_all_the_same() {
        let text = "ä€𝄞".repeat(300);
        let cut = stretches(&text, 300);
        assert_eq!(cut.len(), 4);
        assert_eq!(cut.iter().map(|(_, part)| *part).collect::<String>(), text);
    }
}
