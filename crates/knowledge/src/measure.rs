//! How often a question finds its file, and whether another version of the search finds more. Two measurements of one
//! question file are compared question by question.

use std::collections::HashMap;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::grade::Graded;
use crate::query::PLACES;
use crate::questions::Right;
use crate::words::holds;
use crate::{
    Author, Found, Knowledge, KnowledgeError, LocalEmbedder, Place, Question, QuestionKind, Ranking,
};

/// So deep a right file is looked for, to tell a near miss from a file that is not found at all.
const DEEPEST: usize = 50;

/// What became of one question. It quotes nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    /// [`Question::id`].
    pub id: String,
    pub kind: QuestionKind,
    pub by: Author,
    /// The first passage of a right file among the first fifty, 1 for the first of all.
    pub place: Option<usize>,
    /// A right file is listed for its name alone.
    pub by_name: bool,
    /// Whether a right file's excerpt among the five holds the answer; empty when the question tells none.
    pub answer_shown: Option<bool>,
    /// Whether a user sees any passage or file.
    pub anything_shown: bool,
    pub millis: u64,
    /// What became of the model's answer, when it was asked for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply: Option<Graded>,
}

impl Outcome {
    /// Whether a right file is among the five places a user sees; empty when none is right.
    pub fn found(&self) -> Option<bool> {
        let found = self.place.is_some_and(|place| place <= PLACES.len());
        (self.kind != QuestionKind::NoAnswer).then_some(found)
    }

    /// More for an earlier place; empty when no file is right.
    pub fn height(&self) -> Option<usize> {
        let height = self
            .place
            .map_or(0, |place| (DEEPEST + 1).saturating_sub(place));
        (self.kind != QuestionKind::NoAnswer).then_some(height)
    }

    /// Whether the model's answer is right; empty when it was not asked.
    pub fn right(&self) -> Option<bool> {
        self.reply.as_ref().map(|reply| reply.miss.is_none())
    }

    /// Whether a question that nothing answers shows nothing; empty for every other one.
    pub fn silent(&self) -> Option<bool> {
        (self.kind == QuestionKind::NoAnswer).then_some(!self.anything_shown)
    }
}

/// One measurement, as it is saved. It holds numbers, and of the questions only their ids.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Measured {
    pub version: String,
    pub ranking: String,
    /// The model for meaning; empty when words alone were searched.
    pub meaning: Option<String>,
    pub passages: u64,
    /// Those with a point.
    pub understood: u64,
    /// Questions that were left out: the index holds none of their files.
    pub without_file: usize,
    /// The model whose answers were graded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered_by: Option<String>,
    pub outcomes: Vec<Outcome>,
}

/// Question by question, how a measurement stands against an earlier one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Comparison {
    pub won: usize,
    pub lost: usize,
    pub unchanged: usize,
}

impl Comparison {
    /// The exact two-sided sign test: how often chance alone would part won and lost at least this far.
    pub fn p_value(&self) -> f64 {
        let (fewer, all) = (self.won.min(self.lost), self.won + self.lost);
        // In logarithms: the share of one outcome is too small a number from about a thousand questions on.
        let mut share = -(all as f64) * std::f64::consts::LN_2;
        let mut sum = 0.0;
        for i in 0..=fewer {
            sum += share.exp();
            share += ((all - i) as f64 / (i + 1) as f64).ln();
        }
        (2.0 * sum).min(1.0)
    }
}

impl Measured {
    /// A saved measurement.
    pub fn read(text: &str) -> Result<Self, KnowledgeError> {
        serde_json::from_str(text)
            .map_err(|e| KnowledgeError::BadQuestions(format!("this is no saved measurement: {e}")))
    }

    pub fn text(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// This measurement against an `earlier` one, by a `score` of which more is better. A question without one, or that
    /// only one of the two asked, does not count.
    pub fn against<T: Ord>(
        &self,
        earlier: &Self,
        score: impl Fn(&Outcome) -> Option<T>,
    ) -> Comparison {
        let earlier = earlier.outcomes.iter();
        let earlier: HashMap<_, _> = earlier.map(|outcome| (&outcome.id, outcome)).collect();
        let mut comparison = Comparison::default();
        for now in &self.outcomes {
            let before = earlier.get(&now.id).and_then(|before| score(before));
            let (Some(now), Some(before)) = (score(now), before) else {
                continue;
            };
            match now.cmp(&before) {
                std::cmp::Ordering::Greater => comparison.won += 1,
                std::cmp::Ordering::Less => comparison.lost += 1,
                std::cmp::Ordering::Equal => comparison.unchanged += 1,
            }
        }
        comparison
    }
}

impl Knowledge {
    /// Searches for every question with `ranking` and looks where its files stand. `on_outcome` gets what a user would
    /// see. Without the model for meaning a search goes on with the words; a measurement ends, for its numbers would mix
    /// the two.
    pub fn measure(
        &self,
        questions: &[Question],
        ranking: &Ranking,
        on_outcome: &mut dyn FnMut(&Question, &Outcome, &Found),
    ) -> Result<Measured, KnowledgeError> {
        let _reading_waits = self.answers.begin();
        let mut measured = self.measured(ranking)?;
        for question in questions {
            let Some(right) = Right::of(&self.reader()?, question)? else {
                measured.without_file += 1;
                continue;
            };
            let (outcome, found) = self.look_up(question, &right, ranking)?;
            on_outcome(question, &outcome, &found);
            measured.outcomes.push(outcome);
        }
        Ok(measured)
    }

    /// The head of a measurement with this ranking, before the first question.
    pub(crate) fn measured(&self, ranking: &Ranking) -> Result<Measured, KnowledgeError> {
        let embedder = self.embedder_for(ranking)?;
        let meaning = self.meaning()?;
        if embedder.is_some() && meaning.understood == 0 {
            return Err(KnowledgeError::NothingUnderstood);
        }
        Ok(Measured {
            version: env!("CARGO_PKG_VERSION").into(),
            ranking: ranking.to_string(),
            meaning: meaning.model.filter(|_| embedder.is_some()),
            passages: meaning.passages,
            understood: meaning.understood,
            ..Measured::default()
        })
    }

    /// Where the right files of one question stand, and what a user would see of the search.
    pub(crate) fn look_up(
        &self,
        question: &Question,
        right: &Right,
        ranking: &Ranking,
    ) -> Result<(Outcome, Found), KnowledgeError> {
        let before = question.before.as_deref();
        let start = Instant::now();
        let asked = &question.question;
        let embedder = self.embedder_for(ranking)?;
        let point = embedder.map(|embedder| self.point_of(embedder, asked, before));
        let mut found = self.search(asked, before, point.transpose()?, ranking, DEEPEST)?;
        let millis = start.elapsed().as_millis() as u64;
        let place = right.place(found.places.iter().map(|place| place.file.id));
        found.places.truncate(PLACES.len());
        let answer_shown = question.answer.as_ref().map(|answer| {
            let shows = |place: &Place| right.holds(place.file.id) && holds(&place.excerpt, answer);
            found.places.iter().any(shows)
        });
        let outcome = Outcome {
            id: question.id(),
            kind: question.kind,
            by: question.by,
            place,
            by_name: found.by_name.iter().any(|file| right.holds(file.id)),
            answer_shown,
            anything_shown: !(found.places.is_empty() && found.by_name.is_empty()),
            millis,
            reply: None,
        };
        Ok((outcome, found))
    }

    /// The model for meaning if this ranking asks one; an error when it has nothing else.
    fn embedder_for(&self, ranking: &Ranking) -> Result<Option<&LocalEmbedder>, KnowledgeError> {
        let is_wanted = ranking.meaning > 0.0;
        match &self.embedder {
            None if is_wanted && ranking.words == 0.0 => Err(KnowledgeError::NoMeaning),
            embedder => Ok(embedder.as_ref().filter(|_| is_wanted)),
        }
    }
}
