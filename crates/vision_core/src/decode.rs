//! A model's raw output in any layout ModelANT names to detections in frame pixels: one decoder for every detector of
//! the family. The rules are the `decode` and `raw_decode` sections of ModelANT's `contracts/inference-v1.json`.

use crate::detection::Detection;
use crate::postprocess::{parse_yolo_like_detections, to_frame, DecodeError};
use crate::preprocess::ImageMapping;

/// How a model lays out its output; the export decides, and `kataglyphis.output` in the model's metadata names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputLayout {
    /// End-to-end exports (DEIM, YOLOv10): rows of x1, y1, x2, y2, score and class, one per object.
    XyxyScoreClass,
    /// YOLOv5: rows of cx, cy, w, h, objectness, then one score per class.
    CxcywhObjectnessScores,
    /// YOLOv8 and YOLO11: `[1, 4 + classes, anchors]`, each column cx, cy, w, h, then one score per class.
    CxcywhScoresByAnchor,
}

impl OutputLayout {
    pub const ALL: [Self; 3] = [
        Self::XyxyScoreClass,
        Self::CxcywhObjectnessScores,
        Self::CxcywhScoresByAnchor,
    ];

    /// The layout's name in a model's `kataglyphis.output` metadata.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::XyxyScoreClass => "xyxy_score_class",
            Self::CxcywhObjectnessScores => "cxcywh_objectness_scores",
            Self::CxcywhScoresByAnchor => "cxcywh_scores_by_anchor",
        }
    }

    /// The layout a metadata value names, or `None` for one no detector here decodes.
    pub fn from_metadata(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|layout| layout.as_str() == name)
    }
}

/// What a caller chooses per call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecodeOptions {
    pub layout: OutputLayout,
    pub score_threshold: f32,
    /// Two boxes of one class overlapping by more than this are one object; end-to-end rows are never suppressed.
    pub iou_threshold: f32,
    pub class_count: usize,
}

/// A candidate of a raw head, its corners in model-input pixels.
type Candidate = Detection;

/// The detections of a `[rows, values]` or `[1, rows, values]` output that `data` fills exactly: end-to-end rows in
/// row order, a raw head's by descending score, and every box cut to `mapping`'s frame.
pub fn decode(
    shape: &[usize],
    data: &[f32],
    options: &DecodeOptions,
    mapping: ImageMapping,
) -> Result<Vec<Detection>, DecodeError> {
    // Without a frame there is no edge to cut at: an error, not uncut boxes.
    if mapping.src_w == 0 || mapping.src_h == 0 {
        return Err(DecodeError::NoFrame);
    }
    let (rows, values) = matrix(shape, data.len())?;
    let candidates = match options.layout {
        OutputLayout::XyxyScoreClass => {
            let (threshold, classes) = (options.score_threshold, options.class_count);
            return parse_yolo_like_detections(shape, data, threshold, mapping, false, classes);
        }
        OutputLayout::CxcywhObjectnessScores => {
            if values < 5 {
                return Err(DecodeError::TooFewColumns {
                    shape: shape.to_vec(),
                    needed: 5,
                });
            }
            objectness_rows(data, values, options)
        }
        OutputLayout::CxcywhScoresByAnchor => {
            // The rows are channels here: four box values, then exactly one per class.
            if options.class_count.checked_add(4) != Some(rows) {
                return Err(DecodeError::ClassCount {
                    shape: shape.to_vec(),
                    class_count: options.class_count,
                });
            }
            anchor_columns(data, values, options)
        }
    };
    // Suppressed on the model's own boxes, then cut: cut first, two slivers at an edge would become one.
    let mut kept = suppress(candidates, options.iou_threshold);
    for detection in &mut kept {
        *detection = to_frame(*detection, mapping);
    }
    Ok(kept)
}

/// Rows and values per row of an output whose data fills its shape exactly.
fn matrix(shape: &[usize], got: usize) -> Result<(usize, usize), DecodeError> {
    let named = || shape.to_vec();
    let (rows, values) = match *shape {
        [rows, values] | [1, rows, values] => (rows, values),
        [_, _, _] => return Err(DecodeError::BatchNotOne { shape: named() }),
        _ => return Err(DecodeError::UnsupportedRank { shape: named() }),
    };
    let needed = rows
        .checked_mul(values)
        .ok_or_else(|| DecodeError::SizeOverflow { shape: named() })?;
    if got < needed {
        return Err(DecodeError::ShorterThanShape {
            values: got,
            needed,
            shape: named(),
        });
    }
    if got > needed {
        return Err(DecodeError::LongerThanShape {
            values: got,
            needed,
            shape: named(),
        });
    }
    Ok((rows, values))
}

/// The first class holding the best score; class 0 at 0 when none is above it, NaN included.
fn best_class(scores: impl Iterator<Item = f32>) -> (usize, f32) {
    scores
        .enumerate()
        .fold((0, 0.0), |best, (class, score)| match score > best.1 {
            true => (class, score),
            false => best,
        })
}

/// A box by its centre as a candidate, unless a rule drops it: a score that is not finite or under the threshold, a
/// value that is not finite, or a negative side, whose corners would be in the wrong order.
fn candidate(
    [cx, cy, w, h]: [f32; 4],
    (class, score): (usize, f32),
    threshold: f32,
) -> Option<Candidate> {
    let kept = score.is_finite() && score >= threshold;
    let usable = [cx, cy, w, h].iter().all(|v| v.is_finite()) && w >= 0.0 && h >= 0.0;
    (kept && usable).then_some(Detection {
        x1: cx - w / 2.0,
        y1: cy - h / 2.0,
        x2: cx + w / 2.0,
        y2: cy + h / 2.0,
        score,
        class_id: class as i64,
    })
}

fn objectness_rows(data: &[f32], values: usize, options: &DecodeOptions) -> Vec<Candidate> {
    data.chunks_exact(values)
        .filter_map(|row| {
            let [cx, cy, w, h, objectness, ref scores @ ..] = *row else {
                return None;
            };
            // Before the classes are read: most rows of a head are background.
            if objectness.is_nan() || objectness < options.score_threshold {
                return None;
            }
            // Scores past the class count belong to no class; a row without any has its objectness alone.
            let scores = &scores[..scores.len().min(options.class_count)];
            let (class, best) = best_class(scores.iter().copied());
            let score = if scores.is_empty() {
                objectness
            } else {
                objectness * best
            };
            candidate([cx, cy, w, h], (class, score), options.score_threshold)
        })
        .collect()
}

fn anchor_columns(data: &[f32], anchors: usize, options: &DecodeOptions) -> Vec<Candidate> {
    let (boxes, scores) = data.split_at(4 * anchors);
    (0..anchors)
        .filter_map(|anchor| {
            let at = |channel: usize| boxes[channel * anchors + anchor];
            let best = best_class(scores.iter().skip(anchor).step_by(anchors).copied());
            candidate([at(0), at(1), at(2), at(3)], best, options.score_threshold)
        })
        .collect()
}

fn area(d: &Candidate) -> f32 {
    (d.x2 - d.x1) * (d.y2 - d.y1)
}

/// The shared area over the joint one, 0 for boxes that only touch.
fn iou(a: &Candidate, b: &Candidate) -> f32 {
    let width = a.x2.min(b.x2) - a.x1.max(b.x1);
    let height = a.y2.min(b.y2) - a.y1.max(b.y1);
    if width <= 0.0 || height <= 0.0 {
        return 0.0;
    }
    let shared = width * height;
    shared / (area(a) + area(b) - shared)
}

/// The strongest first, ties to the lower candidate; each drops every later one of its class it overlaps too much.
fn suppress(mut candidates: Vec<Candidate>, iou_threshold: f32) -> Vec<Candidate> {
    // sort_by is stable, which keeps ties in the model's order.
    candidates.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut kept: Vec<Candidate> = Vec::with_capacity(candidates.len().min(64));
    for next in candidates {
        let covered = kept
            .iter()
            .any(|k| k.class_id == next.class_id && iou(k, &next) > iou_threshold);
        if !covered {
            kept.push(next);
        }
    }
    kept
}

#[cfg(test)]
mod tests;
